use serde::{Deserialize, Serialize};

/// A recorded past run of a task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRun {
    pub project_key: String,
    pub task_name: String,
    pub started_at: String, // ISO format
    pub stopped_at: Option<String>,
    pub duration_secs: Option<u64>,
    pub exit_code: Option<i32>,
    pub status: String,
    pub log_path: String,
}

/// Save a task run to history (as JSON in the log directory).
pub fn save_run(run: &TaskRun) -> std::io::Result<()> {
    let dir = crate::task::log::log_dir(&run.project_key, &run.task_name);
    let path = dir.join("runs.json");

    // Load existing runs
    let mut runs: Vec<TaskRun> = if path.exists() {
        let content = std::fs::read_to_string(&path).unwrap_or_else(|_| "[]".to_string());
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        vec![]
    };

    // Add new run
    runs.push(run.clone());

    // Keep only last 50 runs
    if runs.len() > 50 {
        runs = runs.split_off(runs.len() - 50);
    }

    // Write back
    let json = serde_json::to_string_pretty(&runs)?;
    std::fs::write(&path, json)
}

/// Load history for a project/task.
pub fn load_history(project_key: &str, task_name: &str) -> Vec<TaskRun> {
    let dir = crate::task::log::log_dir(project_key, task_name);
    let path = dir.join("runs.json");
    if !path.exists() {
        return vec![];
    }
    let content = std::fs::read_to_string(&path).unwrap_or_else(|_| "[]".to_string());
    serde_json::from_str(&content).unwrap_or_default()
}
