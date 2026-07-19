//! Single source of truth for Coco's on-disk paths.
//!
//! All persisted files live under one **data root**. In the Tauri app the
//! root is `app.path().app_data_dir()` (= `%APPDATA%\coco` on Windows,
//! `~/Library/Application Support/coco` on macOS, `~/.local/share/coco` on
//! Linux) — see [`CocoPaths::with_root`]. Outside Tauri (tests / future CLI)
//! [`CocoPaths::from_dirs`] resolves `<data_dir>/coco` via the `dirs` crate.
//!
//! The app name is defined **once** here ([`APP_DIR_NAME`]); no other module
//! joins a literal app-directory name. This prevents the directory-name drift
//! that previously split data between `deepseek-agent` and
//! `com.deepseek-agent.dev`.

use std::path::{Path, PathBuf};

/// The single on-disk directory name for Coco's data root (used only by the
/// non-Tauri `dirs` fallback; the Tauri path uses the bundle identifier,
/// which is also `coco`).
pub const APP_DIR_NAME: &str = "coco";

/// Resolved set of Coco data paths, all derived from one `data_root`.
#[derive(Debug, Clone)]
pub struct CocoPaths {
    data_root: PathBuf,
}

impl CocoPaths {
    /// Construct from an explicit data root (the Tauri app passes
    /// `app.path().app_data_dir()` here).
    pub fn with_root(data_root: PathBuf) -> Self {
        Self { data_root }
    }

    /// Fallback for non-Tauri contexts (tests, future CLI): `<data_dir>/coco`.
    /// Returns `Err` if the platform data dir cannot be resolved — callers
    /// must surface this, never silently fall back to the current directory.
    pub fn from_dirs() -> Result<Self, PathError> {
        let base = dirs::data_dir().ok_or(PathError::NoDataDir)?;
        Ok(Self {
            data_root: base.join(APP_DIR_NAME),
        })
    }

    /// The data root directory.
    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    /// Create the data root directory if missing. Returns `Err` with the IO
    /// error if creation fails (e.g. permission denied) — callers surface it
    /// rather than degrading to the current directory.
    pub fn ensure_data_root(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_root)
    }

    /// `<root>/state.db`
    pub fn db_path(&self) -> PathBuf {
        self.data_root.join("state.db")
    }
    /// `<root>/mcp.json`
    pub fn mcp_config(&self) -> PathBuf {
        self.data_root.join("mcp.json")
    }
    /// `<root>/settings.json`
    pub fn settings(&self) -> PathBuf {
        self.data_root.join("settings.json")
    }
    /// `<root>/config.toml` (pricing override)
    pub fn pricing_override(&self) -> PathBuf {
        self.data_root.join("config.toml")
    }
    /// `<root>/skills`
    pub fn skills_dir(&self) -> PathBuf {
        self.data_root.join("skills")
    }
    /// `<root>/agents`
    pub fn agents_dir(&self) -> PathBuf {
        self.data_root.join("agents")
    }
    /// `<root>/commands`
    pub fn commands_dir(&self) -> PathBuf {
        self.data_root.join("commands")
    }
    /// `<root>/rules`
    pub fn rules_dir(&self) -> PathBuf {
        self.data_root.join("rules")
    }
    /// `<root>/output-styles`
    pub fn output_styles_dir(&self) -> PathBuf {
        self.data_root.join("output-styles")
    }
    /// `<root>/AGENTS.md` (global memory)
    pub fn global_memory(&self) -> PathBuf {
        self.data_root.join("AGENTS.md")
    }

    /// The default workspace root for project-less threads: `~/.coco`.
    ///
    /// Workspaces here are NOT the app data dir (`data_root`) - that holds
    /// `state.db` / configs / skills. Workspaces are where agent file/shell
    /// operations land, and for threads without an explicit project we drop
    /// them under the user's home so we never inherit the process cwd (which
    /// for an installed Tauri app launched from a shortcut is often the
    /// install dir - the root cause of the "install dir as workspace" bug).
    ///
    /// If the platform home dir cannot be resolved we fall back to
    /// `<data_root>/workspace` - still never the process cwd.
    pub fn default_workspace_root(&self) -> PathBuf {
        dirs::home_dir()
            .map(|h| h.join(".coco"))
            .unwrap_or_else(|| self.data_root.join("workspace"))
    }

    /// Default per-thread workspace: `<~/.coco>/<YYYY-MM-DD>/<thread_id>`.
    ///
    /// `date` must already be formatted (`%Y-%m-%d`, local time) by the
    /// caller so that "today" is determined once, at thread creation, and
    /// stays stable for that thread regardless of when it's reopened.
    pub fn default_workspace_dir(&self, date: &str, thread_id: &str) -> PathBuf {
        self.default_workspace_root()
            .join(date)
            .join(thread_id)
    }

    /// Create the per-thread default workspace dir if missing, returning the
    /// resolved path. Errors (e.g. permission denied) are surfaced to the
    /// caller rather than degrading to the process cwd.
    pub fn ensure_default_workspace_dir(
        &self,
        date: &str,
        thread_id: &str,
    ) -> std::io::Result<PathBuf> {
        let dir = self.default_workspace_dir(date, thread_id);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}

/// Path resolution error — surfaced instead of degrading to `"."`.
#[derive(Debug, thiserror::Error)]
pub enum PathError {
    /// The platform data directory could not be resolved.
    #[error("could not resolve platform data directory")]
    NoDataDir,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn derives_all_paths_under_root() {
        let p = CocoPaths::with_root(PathBuf::from("/data/coco"));
        assert_eq!(p.db_path(), PathBuf::from("/data/coco/state.db"));
        assert_eq!(p.mcp_config(), PathBuf::from("/data/coco/mcp.json"));
        assert_eq!(p.settings(), PathBuf::from("/data/coco/settings.json"));
        assert_eq!(
            p.pricing_override(),
            PathBuf::from("/data/coco/config.toml")
        );
        assert_eq!(p.skills_dir(), PathBuf::from("/data/coco/skills"));
        assert_eq!(p.agents_dir(), PathBuf::from("/data/coco/agents"));
        assert_eq!(p.commands_dir(), PathBuf::from("/data/coco/commands"));
        assert_eq!(p.rules_dir(), PathBuf::from("/data/coco/rules"));
        assert_eq!(
            p.output_styles_dir(),
            PathBuf::from("/data/coco/output-styles")
        );
        assert_eq!(p.global_memory(), PathBuf::from("/data/coco/AGENTS.md"));
    }

    #[test]
    fn from_dirs_uses_coco_app_name() {
        let p = CocoPaths::from_dirs().expect("data dir resolves on test host");
        assert!(
            p.data_root().ends_with("coco"),
            "root = {:?}",
            p.data_root()
        );
    }

    #[test]
    fn app_dir_name_is_coco() {
        assert_eq!(APP_DIR_NAME, "coco");
    }

    #[test]
    fn ensure_dirs_creates_root() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("coco");
        let p = CocoPaths::with_root(root.clone());
        p.ensure_data_root().expect("create root");
        assert!(root.is_dir());
    }

    #[test]
    fn default_workspace_dir_joins_date_and_thread() {
        let p = CocoPaths::with_root(PathBuf::from("/data/coco"));
        // We can't assert the absolute path (it depends on the test host's
        // home dir), but we can assert the tail components.
        let dir = p.default_workspace_dir("2026-07-19", "01JWABC");
        assert!(dir.ends_with("2026-07-19/01JWABC") || dir.ends_with("2026-07-19\\01JWABC"));
    }

    #[test]
    fn default_workspace_root_is_dot_coco_under_home_when_available() {
        let p = CocoPaths::with_root(PathBuf::from("/data/coco"));
        if let Some(home) = dirs::home_dir() {
            assert_eq!(p.default_workspace_root(), home.join(".coco"));
        }
    }

    #[test]
    fn ensure_default_workspace_dir_creates_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("coco");
        let p = CocoPaths::with_root(root);
        let dir = p
            .ensure_default_workspace_dir("2026-07-19", "01JWABC")
            .expect("create default workspace dir");
        assert!(dir.is_dir());
        assert!(dir.ends_with("2026-07-19/01JWABC") || dir.ends_with("2026-07-19\\01JWABC"));
    }
}
