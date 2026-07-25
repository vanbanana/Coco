//! `get_context_remaining` tool - lets the model self-assess its context
//! window budget and decide whether to compact or wrap up.
//!
//! Ported from Codex CLI's `get_context_remaining` handler. Returns the
//! estimated tokens used and remaining in the current context window.

use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use crate::types::ToolError;
use crate::{Tool, ToolContext};

/// Get the remaining context window budget (tokens used / tokens left / ratio).
pub struct GetContextRemainingTool;

#[async_trait]
impl Tool for GetContextRemainingTool {
    fn name(&self) -> &str {
        "get_context_remaining"
    }
    fn is_read_only(&self) -> bool {
        true
    }
    fn is_parallel_safe(&self) -> bool {
        true
    }
    fn timeout(&self) -> Duration {
        Duration::from_secs(5)
    }
    fn interrupt_behavior(&self) -> crate::InterruptBehavior {
        crate::InterruptBehavior::Cancel
    }
    async fn check_permissions(
        &self,
        _input: &Value,
        _mode: crate::permission::PermissionMode,
    ) -> crate::permission::PermissionResult {
        crate::permission::PermissionResult::Passthrough {
            message: "read-only context check".into(),
        }
    }
    async fn validate_input(&self, _input: &Value) -> Result<(), String> {
        Ok(())
    }
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, ToolError> {
        // The context usage is tracked by the engine and passed via ToolContext.
        // We read from the context_usage field if available, otherwise estimate.
        let (used, max) = ctx
            .context_usage
            .as_ref()
            .map(|cu| (cu.used_tokens, cu.max_tokens))
            .unwrap_or((0, 0));

        let remaining = max.saturating_sub(used);
        let ratio = if max > 0 {
            (used as f64 / max as f64 * 100.0).round() as u64
        } else {
            0
        };

        let msg = format!(
            "Context window usage:\n\
             - Tokens used: {used}\n\
             - Tokens remaining: {remaining}\n\
             - Context window: {max}\n\
             - Usage: {ratio}%\n\n\
             If usage is above 75%, consider wrapping up the current task. \
             The system auto-compacts at 90%, but proactive summarization of \
             completed work can help maintain quality."
        );
        Ok(msg)
    }
    fn spec(&self) -> Option<deepseek_client::types::ToolSpec> {
        Some(deepseek_client::types::ToolSpec {
            tool_type: "function".to_string(),
            function: deepseek_client::types::FunctionSpec {
                name: "get_context_remaining".to_string(),
                description: "Check how much context window budget remains. Returns tokens used, \
                              tokens remaining, and usage percentage. Use this to decide whether \
                              to compact context or wrap up the current task. Read-only."
                    .to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
        })
    }
}
