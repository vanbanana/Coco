//! Git status tool - structured repository state for the agent.
//!
//! Runs `git status --porcelain=v2 --branch` in the cwd and parses the
//! output into a structured summary (branch, ahead/behind, staged/modified/
//! untracked files). Read-only, parallel-safe.

use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;

use crate::types::ToolError;
use crate::{Tool, ToolContext};

#[derive(Debug, Deserialize)]
struct GitStatusArgs {
    /// Repository path (default cwd).
    #[serde(default)]
    path: Option<String>,
}

/// Get structured git status (branch, staged/modified/untracked files).
pub struct GitStatusTool;

#[async_trait]
impl Tool for GitStatusTool {
    fn name(&self) -> &str {
        "git_status"
    }
    fn is_read_only(&self) -> bool {
        true
    }
    fn is_parallel_safe(&self) -> bool {
        true
    }
    fn timeout(&self) -> Duration {
        Duration::from_secs(15)
    }
    fn interrupt_behavior(&self) -> crate::InterruptBehavior {
        crate::InterruptBehavior::Cancel
    }
    fn get_path(&self, input: &Value) -> Option<String> {
        input.get("path").and_then(|v| v.as_str()).map(String::from)
    }
    async fn check_permissions(
        &self,
        _input: &Value,
        _mode: crate::permission::PermissionMode,
    ) -> crate::permission::PermissionResult {
        crate::permission::PermissionResult::Passthrough {
            message: "read-only git status".into(),
        }
    }
    async fn validate_input(&self, _input: &Value) -> Result<(), String> {
        Ok(())
    }
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
        let args: GitStatusArgs = serde_json::from_value(args).map_err(|e| ToolError::InvalidArgs {
            tool: self.name().into(),
            message: e.to_string(),
        })?;
        let repo_path = args
            .path
            .clone()
            .or_else(|| ctx.cwd.as_ref().map(|p| p.to_string_lossy().into_owned()))
            .unwrap_or_else(|| ".".into());
        let repo = PathBuf::from(&repo_path);

        let output = tokio::process::Command::new("git")
            .arg("status")
            .arg("--porcelain=v2")
            .arg("--branch")
            .current_dir(&repo)
            .output()
            .await
            .map_err(|e| ToolError::ExecutionFailed(format!("failed to run git: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ToolError::ExecutionFailed(format!(
                "git status failed: {}",
                stderr.trim()
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let summary = parse_git_status(&stdout);
        Ok(summary)
    }
    fn spec(&self) -> Option<deepseek_client::types::ToolSpec> {
        Some(deepseek_client::types::ToolSpec {
            tool_type: "function".to_string(),
            function: deepseek_client::types::FunctionSpec {
                name: "git_status".to_string(),
                description: "Get structured git repository status: current branch, \
                              ahead/behind counts, and lists of staged/modified/untracked \
                              files. Read-only, no side effects. Run this before git operations \
                              to understand the working tree state."
                    .to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "Repository path (default: cwd)"
                        }
                    }
                }),
            },
        })
    }
}

/// Parse `git status --porcelain=v2 --branch` output into a readable summary.
fn parse_git_status(output: &str) -> String {
    let mut branch = String::new();
    let mut ahead: Option<u32> = None;
    let mut behind: Option<u32> = None;
    let mut staged: Vec<String> = Vec::new();
    let mut modified: Vec<String> = Vec::new();
    let mut untracked: Vec<String> = Vec::new();

    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("# branch.head ") {
            branch = rest.to_string();
        } else if let Some(rest) = line.strip_prefix("# branch.ab ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 2 {
                ahead = parts[0].trim_start_matches('+').parse().ok();
                behind = parts[1].trim_start_matches('-').parse().ok();
            }
        } else if line.starts_with("1 ") || line.starts_with("2 ") {
            // Changed entry: "1 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <path>"
            let fields: Vec<&str> = line.splitn(9, ' ').collect();
            if fields.len() >= 9 {
                let xy = fields[1];
                let path = fields[8];
                // X = staged status, Y = worktree status
                let x = xy.chars().next().unwrap_or(' ');
                let y = xy.chars().nth(1).unwrap_or(' ');
                if x != '.' && x != '?' {
                    staged.push(path.to_string());
                }
                if y != '.' && y != '?' {
                    modified.push(path.to_string());
                }
            }
        } else if line.starts_with("u ") {
            // Unmerged entry
            let fields: Vec<&str> = line.splitn(11, ' ').collect();
            if fields.len() >= 11 {
                staged.push(format!("{} (unmerged)", fields[10]));
            }
        } else if line.starts_with("? ") {
            // Untracked entry
            let path = &line[2..];
            untracked.push(path.to_string());
        }
    }

    let mut out = String::new();
    out.push_str(&format!("# Git Status\n\n"));
    out.push_str(&format!("- Branch: {}\n", branch));
    if let Some(a) = ahead {
        out.push_str(&format!("- Ahead: {} commit(s)\n", a));
    }
    if let Some(b) = behind {
        out.push_str(&format!("- Behind: {} commit(s)\n", b));
    }

    let total = staged.len() + modified.len() + untracked.len();
    if total == 0 {
        out.push_str("\nWorking tree clean.\n");
    } else {
        out.push_str(&format!("\n{} change(s):\n", total));
        if !staged.is_empty() {
            out.push_str(&format!("\n## Staged ({}):\n", staged.len()));
            for p in &staged {
                out.push_str(&format!("- {}\n", p));
            }
        }
        if !modified.is_empty() {
            out.push_str(&format!("\n## Modified ({}):\n", modified.len()));
            for p in &modified {
                out.push_str(&format!("- {}\n", p));
            }
        }
        if !untracked.is_empty() {
            out.push_str(&format!("\n## Untracked ({}):\n", untracked.len()));
            for p in &untracked {
                out.push_str(&format!("- {}\n", p));
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_clean_tree() {
        let input = "# branch.head main\n# branch.ab +0 -0\n";
        let out = parse_git_status(input);
        assert!(out.contains("Branch: main"));
        assert!(out.contains("Working tree clean"));
    }

    #[test]
    fn parse_staged_and_modified() {
        let input = "\
# branch.head feature\n\
# branch.ab +2 -0\n\
1 M. N... 100644 100644 100644 abc123 def456 src/main.rs\n\
1 .M N... 100644 100644 100644 def456 def456 src/lib.rs\n\
? src/new.rs\n";
        let out = parse_git_status(input);
        assert!(out.contains("Branch: feature"));
        assert!(out.contains("Ahead: 2"));
        assert!(out.contains("Staged (1):"));
        assert!(out.contains("src/main.rs"));
        assert!(out.contains("Modified (1):"));
        assert!(out.contains("src/lib.rs"));
        assert!(out.contains("Untracked (1):"));
        assert!(out.contains("src/new.rs"));
    }
}
