//! Rewind commands (P2): roll a thread back to a user message, restoring
//! files and truncating the conversation.

use crate::dto::ThreadDto;
use crate::AppState;

/// Rewind a thread to (and excluding) `message_seq`: restore files changed
/// since, truncate messages, evict the in-memory cache so the next load
/// rebuilds from the truncated history. Returns the fresh thread payload.
#[tauri::command]
pub async fn rewind_thread(
    state: tauri::State<'_, AppState>,
    thread_id: String,
    message_seq: i64,
) -> Result<ThreadDto, String> {
    deepseek_core::rewind::rewind_thread(state.db.clone(), &thread_id, message_seq)
        .await
        .map_err(|e| e.to_string())?;
    // Drop cached in-memory state so the next get_or_load rebuilds the log
    // from the now-truncated messages table.
    state.engine.cache().remove(&thread_id);
    super::threads::get_thread(state, thread_id).await
}
