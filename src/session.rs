use std::path::PathBuf;
use serde::{Deserialize, Serialize};

/// Serializable session state for save/restore.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionState {
    pub selected_index: usize,
    pub filtered_indices: Vec<usize>,
    pub mode: String,
    pub search_query: String,
    pub task_selected_index: usize,
    pub history_selected_index: usize,
    pub history_log_scroll: usize,
    pub log_dashboard_tab: usize,
    pub log_scroll: usize,
    pub settings_selection: usize,
    pub term_input: String,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            selected_index: 0,
            filtered_indices: vec![],
            mode: "Browse".to_string(),
            search_query: String::new(),
            task_selected_index: 0,
            history_selected_index: 0,
            history_log_scroll: 0,
            log_dashboard_tab: 0,
            log_scroll: 0,
            settings_selection: 0,
            term_input: String::new(),
        }
    }
}

/// Path to session file.
fn session_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("aigis/session.json")
}

/// Save session state to disk.
pub fn save_session(state: &SessionState) {
    let path = session_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(&path, json);
    }
}

/// Load session state from disk. Returns Default on error/missing.
pub fn load_session() -> SessionState {
    let path = session_path();
    if !path.exists() { return SessionState::default(); }
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c, _ => return SessionState::default()
    };
    serde_json::from_str(&content).unwrap_or_default()
}
