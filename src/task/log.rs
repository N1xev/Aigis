use std::io::Write;
use std::path::PathBuf;
use std::time::SystemTime;

/// Get the log directory for a specific project/task combo.
/// Creates directories if they don't exist.
pub fn log_dir(project_key: &str, task_name: &str) -> PathBuf {
    let base = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("aigis/logs")
        .join(sanitize(project_key))
        .join(sanitize(task_name));
    let _ = std::fs::create_dir_all(&base);
    base
}

/// Get the log file path for a specific run.
pub fn log_path(project_key: &str, task_name: &str, timestamp: &SystemTime) -> PathBuf {
    let ts = chrono::DateTime::<chrono::Utc>::from(*timestamp)
        .format("%Y-%m-%dT%H-%M-%S")
        .to_string();
    log_dir(project_key, task_name).join(format!("{}.log", ts))
}

/// Append a log line to a file.
pub fn append_log(path: &PathBuf, stream: u8, text: &str) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    let now = chrono::Local::now().format("%H:%M:%S").to_string();
    let stream_label = if stream == 0 { "stdout" } else { "stderr" };
    writeln!(file, "[{}] [{}] {}", now, stream_label, text)
}

/// Read all log lines from a file.
pub fn read_log(path: &PathBuf) -> Vec<(String, String, String)> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        _ => return vec![],
    };
    content
        .lines()
        .filter_map(|line| {
            // Parse: [HH:MM:SS] [stream] text
            let mut parts = line.splitn(3, "] ");
            let time = parts.next()?.trim_start_matches('[').to_string();
            let stream = parts.next()?.trim_start_matches('[').to_string();
            let text = parts.next()?.to_string();
            Some((time, stream, text))
        })
        .collect()
}

/// List all log files for a project/task (sorted newest first).
#[allow(dead_code)]
pub fn list_runs(project_key: &str, task_name: &str) -> Vec<PathBuf> {
    let dir = log_dir(project_key, task_name);
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "log"))
        .collect();
    files.sort_by_key(|b| std::cmp::Reverse(b.path())); // newest first
    files.into_iter().map(|e| e.path()).collect()
}

/// Sanitize a string for use as a directory/file name.
fn sanitize(s: &str) -> String {
    s.replace(['/', '\\', ':'], "_")
}
