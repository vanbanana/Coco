//! 文件面板专用的只读文件系统命令。
//!
//! 这里和 agent 的 `read_file` / `list_directory` 工具分开：工具面向模型，返回
//! 带行号和裁剪规则的文本；文件面板面向 UI，需要结构化的目录项和文件预览数据。
//! 目录只做单层读取，前端展开到哪一层才加载哪一层，避免大仓库递归扫描。

use std::path::{Path, PathBuf};

use serde::Serialize;

/// 文件树里的单个目录项。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FsEntryDto {
    /// 文件或目录名。
    pub name: String,
    /// 绝对路径，前端展开目录或读取文件时直接回传。
    pub path: String,
    /// 是否目录。
    pub is_dir: bool,
    /// 文件大小；目录固定为 0。
    pub size: u64,
    /// 修改时间，Unix 毫秒；不可用时为 0。
    pub modified_ms: i64,
}

/// 文件预览内容。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FsFileDto {
    /// UTF-8 文本内容；二进制文件为空。
    pub content: String,
    /// 是否因为超过上限被截断。
    pub truncated: bool,
    /// 文件完整大小。
    pub size: u64,
    /// 是否疑似二进制文件。
    pub is_binary: bool,
}

/// 默认预览上限：256 KiB，足够覆盖常见源码文件，同时限制内存占用。
const DEFAULT_MAX_BYTES: u64 = 256 * 1024;

/// 默认隐藏的构建产物和依赖目录。
const NOISE_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    "__pycache__",
    ".venv",
    "venv",
];

/// Returns the default workspace root (`~/.coco`) for project-less threads,
/// as the file panel's fallback root when no project is active.
///
/// Previously this returned `std::env::current_dir()`, which for an installed
/// Tauri app launched from a shortcut is often the install dir - the root
/// cause of the "install dir as workspace" bug. The default workspace root is
/// captured once at startup in `AppState` and never derives from the process
/// cwd.
#[tauri::command]
pub async fn fs_get_workspace_root(
    state: tauri::State<'_, crate::AppState>,
) -> Result<String, String> {
    Ok(state.default_workspace_root.to_string_lossy().into_owned())
}

fn modified_ms(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 读取单层目录，返回文件面板可直接渲染的结构化条目。
#[tauri::command]
pub async fn fs_list_directory(
    path: String,
    show_hidden: Option<bool>,
) -> Result<Vec<FsEntryDto>, String> {
    let show_hidden = show_hidden.unwrap_or(false);
    let dir = PathBuf::from(&path);

    tokio::task::spawn_blocking(move || list_blocking(&dir, show_hidden))
        .await
        .map_err(|e| format!("list task failed: {e}"))?
}

fn list_blocking(dir: &Path, show_hidden: bool) -> Result<Vec<FsEntryDto>, String> {
    let read = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut out: Vec<FsEntryDto> = Vec::new();

    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = meta.is_dir();

        if !show_hidden {
            if name.starts_with('.') {
                continue;
            }
            if is_dir && NOISE_DIRS.contains(&name.as_str()) {
                continue;
            }
        }

        out.push(FsEntryDto {
            name,
            path: entry.path().to_string_lossy().into_owned(),
            is_dir,
            size: if is_dir { 0 } else { meta.len() },
            modified_ms: modified_ms(&meta),
        });
    }

    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}

/// 读取文本文件内容给 UI 预览，超出上限时截断。
#[tauri::command]
pub async fn fs_read_file(path: String, max_bytes: Option<u64>) -> Result<FsFileDto, String> {
    let cap = max_bytes.unwrap_or(DEFAULT_MAX_BYTES);
    let p = PathBuf::from(&path);

    tokio::task::spawn_blocking(move || read_blocking(&p, cap))
        .await
        .map_err(|e| format!("read task failed: {e}"))?
}

fn read_blocking(path: &Path, cap: u64) -> Result<FsFileDto, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.is_dir() {
        return Err(format!("{} is a directory", path.display()));
    }
    let size = meta.len();
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;

    let probe = &bytes[..bytes.len().min(8192)];
    if probe.contains(&0u8) {
        return Ok(FsFileDto {
            content: String::new(),
            truncated: false,
            size,
            is_binary: true,
        });
    }

    let truncated = bytes.len() as u64 > cap;
    let slice = &bytes[..bytes.len().min(cap as usize)];
    let content = String::from_utf8_lossy(slice).into_owned();

    Ok(FsFileDto {
        content,
        truncated,
        size,
        is_binary: false,
    })
}

// ─── 附件输入：选择 / 粘贴文件 / 保存粘贴图片 ──────────────────────────────
//
// 这三个命令面向 ComposeBar 的三个附件入口（点选、Ctrl+V 文件、Ctrl+V 截图），
// 与上面的只读文件面板分开：它们返回的是"要插入到消息里的文件路径"，由
// `send_message` 把路径以 `<attachments>` 块拼到消息文本，再交给 agent 的
// `read_file` 读取。agent 的 `read_file` 没有 cwd 沙箱，能直接读任意绝对路径，
// 所以这里不拷贝文件，原地引用即可。

/// 📎 按钮：原生多文件选择对话框，返回选中的绝对路径列表。
///
/// 复用 `pick_project_directory` 同款 `rfd` 调用模式（spawn_blocking 里跑，
/// 避免 rfd 阻塞 Tauri 的异步运行时）。返回空 Vec 表示用户取消。
#[tauri::command]
pub async fn pick_attach_files() -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(|| {
        // pick_files 返回 Option<Vec<PathBuf>>（None = 用户取消），与 pick_folder 同型。
        let paths = rfd::FileDialog::new().set_title("选择文件…").pick_files();
        Ok(paths
            .unwrap_or_default()
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect())
    })
    .await
    .map_err(|e| format!("pick files task failed: {e}"))?
}

/// 读取剪贴板里资源管理器复制的文件路径列表（Windows `CF_HDROP`）。
///
/// 浏览器的 `ClipboardEvent` 拿不到文件路径（安全限制只给 File blob），
/// 所以 Ctrl+V 文件这一路走 Win32 原生剪贴板：`CF_HDROP` 格式存的是文件
/// 路径数组。前端在 `onPaste` 里探测不到文本/图片项时调用本命令取路径。
///
/// 非剪贴板文件或非 Windows 平台返回空 Vec，前端据此降级为普通粘贴。
#[tauri::command]
pub async fn clipboard_read_file_paths() -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        tokio::task::spawn_blocking(read_file_paths_blocking)
            .await
            .map_err(|e| format!("clipboard task failed: {e}"))?
    }
    #[cfg(not(windows))]
    {
        // 本应用当前仅 Windows 验证（见 README）；非 Windows 不支持粘贴文件路径。
        Ok(Vec::new())
    }
}

/// 把粘贴的截图（前端从 ClipboardEvent 拿到的 PNG 字节）落到磁盘并返回路径。
///
/// 落盘目录用线程的默认 workspace：`<~/.coco>/<YYYY-MM-DD>/<thread_id>/pasted/`，
/// 与 `ensure_default_cwd_for_thread` 同源，确保截图跟线程走、不散落。文件名用
/// ULID 保证唯一与可排序。返回绝对路径，前端把它作为附件路径插进消息。
#[tauri::command]
pub async fn save_pasted_image(
    state: tauri::State<'_, crate::AppState>,
    thread_id: String,
    png_bytes: Vec<u8>,
) -> Result<String, String> {
    if png_bytes.is_empty() {
        return Err("paste image: empty bytes".into());
    }
    if thread_id.is_empty() {
        return Err("paste image: missing threadId".into());
    }

    let root = state.default_workspace_root.clone();
    tokio::task::spawn_blocking(move || save_pasted_image_blocking(root, &thread_id, &png_bytes))
        .await
        .map_err(|e| format!("save image task failed: {e}"))?
}

fn save_pasted_image_blocking(
    workspace_root: PathBuf,
    thread_id: &str,
    png_bytes: &[u8],
) -> Result<String, String> {
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let dir = workspace_root.join(&date).join(thread_id).join("pasted");
    std::fs::create_dir_all(&dir).map_err(|e| format!("create pasted dir: {e}"))?;

    let id = ulid::Ulid::new().to_string();
    let path = dir.join(format!("{id}.png"));
    std::fs::write(&path, png_bytes).map_err(|e| format!("write image: {e}"))?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(windows)]
fn read_file_paths_blocking() -> Result<Vec<String>, String> {
    // Win32 剪贴板读取文件路径：资源管理器复制文件时剪贴板里放的是 CF_HDROP
    // 格式（一段 DROPFILES 头 + 路径数组）。用 shell32 的 DragQueryFileW 枚举。
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard,
    };
    use windows::Win32::System::Ole::CF_HDROP;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    use windows::Win32::Foundation::HANDLE;

    // OpenClipboard(NULL) - 非窗口线程也能开剪贴板。
    unsafe {
        if OpenClipboard(None).is_err() {
            return Ok(Vec::new());
        }
        // 拿到 CF_HDROP 句柄；没有这个格式说明剪贴板里不是文件复制。
        let handle: HANDLE = match GetClipboardData(CF_HDROP.0.into()) {
            Ok(h) => h,
            Err(_) => {
                let _ = CloseClipboard();
                return Ok(Vec::new());
            }
        };

        // HANDLE 与 HDROP 都是 *mut c_void newtype，位级兼容，直接转。
        let hdrop = HDROP(handle.0);

        // DragQueryFileW(hdrop, 0xFFFFFFFF, None) 返回文件数。
        let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, None);
        let mut paths = Vec::with_capacity(count as usize);
        for i in 0..count {
            // 先查路径长度（不含 NUL），再分配缓冲区取路径。
            let len = DragQueryFileW(hdrop, i, None);
            if len == 0 {
                continue;
            }
            let mut buf = vec![0u16; (len as usize) + 1];
            let written = DragQueryFileW(hdrop, i, Some(&mut buf));
            if written == 0 {
                continue;
            }
            // written 不含 NUL，截断到实际长度再解码。
            let s = String::from_utf16_lossy(&buf[..written as usize]);
            paths.push(s);
        }
        let _ = CloseClipboard();
        Ok(paths)
    }
}

/// 图片缩略图读取上限：32 MiB，覆盖常见截图/照片，同时限制内存占用。
const MAX_IMAGE_BYTES: u64 = 32 * 1024 * 1024;

/// 读取图片文件的字节给前端做缩略图 / 放大预览.
///
/// 为什么不用 Tauri 的 asset 协议（convertFileSrc）：asset 协议在 Windows 上
/// 依赖 scope 匹配，而 scope `["**"]` 对 canonicalize 后的 UNC 路径
/// （`\\?\C:\...`）匹配不可靠，常返回 403 导致缩略图加载失败。这里直接在
/// Rust 侧读字节经 IPC 返回，前端用 `URL.createObjectURL(new Blob(bytes))`
/// 渲染，绕开 asset 协议的 scope / CSP 复杂度，对任意路径稳定可用。
///
/// 超过 `MAX_IMAGE_BYTES` 的文件返回错误（前端会退回文件类型图标）。
#[tauri::command]
pub async fn read_image_bytes(path: String) -> Result<Vec<u8>, String> {
    let p = PathBuf::from(&path);
    tokio::task::spawn_blocking(move || {
        let meta = std::fs::metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if meta.is_dir() {
            return Err(format!("{} is a directory", p.display()));
        }
        if meta.len() > MAX_IMAGE_BYTES {
            return Err(format!(
                "{} is too large ({} bytes > {} limit)",
                p.display(),
                meta.len(),
                MAX_IMAGE_BYTES
            ));
        }
        std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))
    })
    .await
    .map_err(|e| format!("read image task failed: {e}"))?
}
