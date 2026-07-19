//! send_message + abort_turn commands.

use tokio::sync::mpsc;

use deepseek_core::engine::EngineEvent;
use deepseek_core::pricing::ProviderId;
use deepseek_core::thread::ThreadId;
use deepseek_state::{ThreadInsert, ThreadRepo};

use crate::dto::SendMessageInput;
use crate::events::dispatch_engine_event;
use crate::AppState;

/// Run a turn for `input.threadId`, streaming results back as Tauri events.
///
/// If `input.threadId` is empty, a fresh thread is created and the first
/// stream event will carry its real id (P4 debug-UI affordance — task 7.1
/// removes this once the prototype's `create_thread` flow is the entry).
#[tauri::command]
pub async fn send_message(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    input: SendMessageInput,
) -> Result<(), String> {
    let engine = state.engine.clone();

    let resolved_id: ThreadId = if input.thread_id.is_empty() {
        let provider_id = crate::commands::config::read_default_provider_id_pub();
        let model = crate::commands::config::read_default_model_pub();
        let repo = ThreadRepo::new(state.db.as_ref());
        let thread = repo
            .create(ThreadInsert {
                name: None,
                model,
                cwd: None,
                permission_mode: "default".into(),
                provider_id,
                thinking_effort: Some("medium".into()),
                parent_thread_id: None,
                project_id: None,
            })
            .map_err(|e| format!("create_thread: {e}"))?;
        // Project-less auto-created threads need the same default-workspace fix
        // as `create_thread` so they don't inherit the process cwd.
        crate::commands::threads::ensure_default_cwd_for_thread(state.inner(), &thread)?;
        thread.id
    } else {
        input.thread_id
    };

    sync_thread_runtime_from_db(&state, &resolved_id)?;

    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<EngineEvent>();

    let app_clone = app.clone();
    let forward = tokio::spawn(async move {
        while let Some(ev) = event_rx.recv().await {
            dispatch_engine_event(&app_clone, ev);
        }
    });

    let result = engine
        .send_message(resolved_id, append_attachments(input.content, &input.attachments), event_tx)
        .await
        .map_err(|e| format!("Engine error: {e}"));

    let _ = forward.await;

    result
}

/// Append dropped/pasted/attached file paths to the user message text as a
/// delimited `<attachments>` block, so the agent can resolve them with
/// `read_file` without any multimodal / content-parts plumbing.
///
/// The agent's `read_file` has no cwd sandbox and accepts absolute paths, so
/// dropped/picked files are referenced in place (no copy into the workspace).
/// Binary/image paths surface as a recoverable `read_file` tool error rather
/// than an API 400 - the turn keeps going, unlike multimodal content parts on
/// a non-vision model.
///
/// Empty `attachments` is a no-op to preserve the legacy single-text path.
fn append_attachments(content: String, attachments: &[String]) -> String {
    if attachments.is_empty() {
        return content;
    }
    let list = attachments
        .iter()
        .map(|p| format!("- {p}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{content}\n\n<attachments>\n{list}\n</attachments>")
}

fn sync_thread_runtime_from_db(
    state: &tauri::State<'_, AppState>,
    thread_id: &str,
) -> Result<(), String> {
    let repo = ThreadRepo::new(state.db.as_ref());
    let row = repo.get(thread_id).map_err(|e| e.to_string())?;
    if let Some(cached) = state.engine.cache().get(thread_id) {
        *cached.model.write() = row.model.clone();
        *cached.provider_id.write() = row.provider_id.clone();
        *cached.provider.write() = ProviderId::from_str_lossy(&row.provider_id);
        *cached.thinking_effort.write() = row.thinking_effort.clone();
    }
    tracing::info!(
        thread_id = %thread_id,
        provider_id = %row.provider_id,
        model = %row.model,
        thinking_effort = %row.thinking_effort,
        "send_message runtime synced"
    );
    Ok(())
}

#[tauri::command]
pub async fn abort_turn(
    state: tauri::State<'_, AppState>,
    thread_id: String,
) -> Result<(), String> {
    state.engine.abort_turn(&thread_id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::append_attachments;

    #[test]
    fn append_attachments_noop_when_empty() {
        // 空 attachments 必须原样返回 content，保持 legacy 单文本路径不变。
        assert_eq!(append_attachments("hello".into(), &[]), "hello");
        assert_eq!(append_attachments("".into(), &[]), "");
    }

    #[test]
    fn append_attachments_formats_block() {
        let out = append_attachments(
            "读一下这个".into(),
            &["C:\\a\\b.txt".into(), "/c/d.rs".into()],
        );
        assert_eq!(
            out,
            "读一下这个\n\n<attachments>\n- C:\\a\\b.txt\n- /c/d.rs\n</attachments>"
        );
    }

    #[test]
    fn append_attachments_with_empty_content() {
        // 只发附件（无正文）也合法：content 为空，前面不残留空行。
        let out = append_attachments("".into(), &["/x/y.png".into()]);
        assert_eq!(out, "\n\n<attachments>\n- /x/y.png\n</attachments>");
    }
}
