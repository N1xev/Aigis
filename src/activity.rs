use std::path::Path;

use crate::project::Project;

/// A single commit event from any project.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct CommitEvent {
    pub project_name: String,
    pub message: String,
    pub author: String,
    pub time_ago: String,
    pub hash: String,
    pub date_label: String,
    pub timestamp_secs: u64,
}

/// Get recent commits from a single project.
fn get_project_commits(project_name: &str, path: &Path, max_count: usize) -> Vec<CommitEvent> {
    let max_count_arg = format!("--max-count={}", max_count);
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(path.as_os_str())
        .args([
            "log",
            "--all",
            "--since=7 days ago",
            &max_count_arg,
            "--format=%h|%s|%an|%ar|%at|%ad",
            "--date=format:%Y-%m-%d",
        ])
        .output();

    let output = match output {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };

    let stdout = match String::from_utf8(output.stdout) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };

    let mut events = Vec::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.splitn(6, '|').collect();
        if parts.len() < 6 {
            continue;
        }

        let hash = parts[0].to_string();
        let mut message = parts[1].to_string();
        let author = parts[2].to_string();
        let time_ago = parts[3].to_string();
        let timestamp_secs = parts[4].parse().unwrap_or(0);
        let date_str = parts[5].to_string();

        // Truncate long messages (>60 chars → "...")
        if message.len() > 60 {
            message.truncate(57);
            message.push_str("...");
        }

        let date_label = compute_date_label(&date_str);

        events.push(CommitEvent {
            project_name: project_name.to_string(),
            message,
            author,
            time_ago,
            hash,
            date_label,
            timestamp_secs,
        });
    }

    events
}

/// Compute a human-readable date label from YYYY-MM-DD.
fn compute_date_label(date_str: &str) -> String {
    if let Ok(date) = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        let today = chrono::Local::now().date_naive();
        if date == today {
            "Today".to_string()
        } else if date == today - chrono::Duration::days(1) {
            "Yesterday".to_string()
        } else {
            let days = (today - date).num_days();
            format!("{days} days ago")
        }
    } else {
        date_str.to_string()
    }
}

/// Gather recent commits from all projects.
///
/// Collects up to `max_per_project` commits per project, merges them,
/// sorts by timestamp (newest first), and returns the top 50.
pub fn get_recent_commits(projects: &[Project], max_per_project: usize) -> Vec<CommitEvent> {
    let mut all_events = Vec::new();

    for project in projects {
        let commits = get_project_commits(&project.name, &project.path, max_per_project);
        all_events.extend(commits);
    }

    // Sort by timestamp descending (newest first)
    all_events.sort_by(|a, b| b.timestamp_secs.cmp(&a.timestamp_secs));

    // Limit to top 50
    all_events.truncate(50);

    all_events
}
