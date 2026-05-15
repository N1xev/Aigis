use std::path::PathBuf;
use std::time::SystemTime;

use crate::git::GitStatus;
use crate::github::GitHubInfo;

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub last_modified: SystemTime,
    pub git_status: Option<GitStatus>,
    pub github_info: Option<GitHubInfo>,
}

/// Discover git repositories in standard project directories.
///
/// Checks `$HOME/Projects`, `$HOME/dev`, and `$HOME/src`.
/// Only immediate children (1 level) that contain a `.git` directory are included.
/// Results are sorted by last modified time, most recent first.
pub fn discover_projects() -> Vec<Project> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };

    let candidates = [
        home.join("Projects"),
        home.join("dev"),
        home.join("src"),
    ];

    let mut projects = Vec::new();

    for dir in &candidates {
        if !dir.is_dir() {
            continue;
        }

        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) => {
                eprintln!("Warning: could not read {:?}: {e}", dir);
                continue;
            }
        };

        for entry in entries.flatten() {
            let entry_path = entry.path();

            if !entry_path.is_dir() {
                continue;
            }

            if !entry_path.join(".git").exists() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().to_string();
            let metadata = match std::fs::metadata(&entry_path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            let last_modified = match metadata.modified() {
                Ok(t) => t,
                Err(_) => continue,
            };

            projects.push(Project {
                name,
                path: entry_path,
                last_modified,
                git_status: None,
                github_info: None,
            });
        }
    }

    projects.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));
    projects
}
