//! Thread goal commands - set/get/clear a persistent goal that drives the
//! agent across turns until verifiably complete.
//!
//! Ported from Codex's ThreadGoal concept. The user sets a goal via the
//! /goal slash command (frontend), which calls set_thread_goal. The engine
//! checks the goal at turn end and injects a continuation prompt if the
//! goal is still active.

use deepseek_core::thread::{ThreadGoal, ThreadGoalStatus};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::AppState;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadGoalDto {
    pub objective: String,
    pub status: String,
    pub turns_elapsed: u32,
}

impl From<&ThreadGoal> for ThreadGoalDto {
    fn from(g: &ThreadGoal) -> Self {
        Self {
            objective: g.objective.clone(),
            status: match g.status {
                ThreadGoalStatus::Active => "active",
                ThreadGoalStatus::Complete => "complete",
                ThreadGoalStatus::Blocked => "blocked",
            }
            .to_string(),
            turns_elapsed: g.turns_elapsed,
        }
    }
}

/// Set a goal for a thread. Replaces any existing goal.
#[tauri::command]
pub async fn set_thread_goal(
    state: State<'_, AppState>,
    thread_id: String,
    objective: String,
) -> Result<ThreadGoalDto, String> {
    let s = state
        .engine
        .get_or_load(&thread_id)
        .map_err(|e| e.to_string())?;
    let goal = ThreadGoal::new(objective.clone());
    let dto = ThreadGoalDto {
        objective,
        status: "active".to_string(),
        turns_elapsed: 0,
    };
    // Scope the write guard so it doesn't live across any await point.
    *s.goal.write() = Some(goal);
    Ok(dto)
}

/// Get the current goal for a thread (or null if none).
#[tauri::command]
pub async fn get_thread_goal(
    state: State<'_, AppState>,
    thread_id: String,
) -> Result<Option<ThreadGoalDto>, String> {
    let s = state
        .engine
        .get_or_load(&thread_id)
        .map_err(|e| e.to_string())?;
    // Clone the goal data out of the guard so nothing holds the lock.
    let goal_clone = s.goal.read().clone();
    Ok(goal_clone.as_ref().map(ThreadGoalDto::from))
}

/// Clear the goal for a thread (user cancelled or goal was completed).
#[tauri::command]
pub async fn clear_thread_goal(
    state: State<'_, AppState>,
    thread_id: String,
) -> Result<(), String> {
    let s = state
        .engine
        .get_or_load(&thread_id)
        .map_err(|e| e.to_string())?;
    *s.goal.write() = None;
    Ok(())
}
