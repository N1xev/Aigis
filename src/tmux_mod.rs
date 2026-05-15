use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct TmuxSession {
    pub name: String,
    pub windows: usize,
    #[allow(dead_code)]
    pub created: String,
}

pub fn tmux_available() -> bool {
    Command::new("tmux").arg("-V").output().is_ok()
}

pub fn list_sessions() -> Vec<TmuxSession> {
    if !tmux_available() {
        return Vec::new();
    }

    let output = Command::new("tmux")
        .args([
            "list-sessions",
            "-F",
            "#{session_name}\t#{session_windows}\t#{session_created}",
        ])
        .output();

    let output = match output {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };

    let stdout = String::from_utf8(output.stdout).unwrap_or_default();
    stdout
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                Some(TmuxSession {
                    name: parts[0].to_string(),
                    windows: parts[1].parse().unwrap_or(0),
                    created: parts[2].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn find_session_for_project(
    project_name: &str,
    sessions: &[TmuxSession],
) -> Option<TmuxSession> {
    sessions.iter().find(|s| s.name == project_name).cloned()
}

pub fn create_session(name: &str, path: &Path) {
    let _ = Command::new("tmux")
        .args([
            "new-session",
            "-d",
            "-s",
            name,
            "-c",
            &path.to_string_lossy(),
        ])
        .status();
}

pub fn kill_session(name: &str) {
    let _ = Command::new("tmux")
        .args(["kill-session", "-t", name])
        .status();
}

pub fn attach_session(name: &str) {
    if std::env::var("TMUX").is_ok() {
        let _ = Command::new("tmux")
            .args(["switch-client", "-t", name])
            .status();
    } else {
        let _ = Command::new("tmux")
            .args(["new-session", "-s", name])
            .status();
    }
}
