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

/// Discover git repositories in the given directories.
///
/// Each entry in `dirs` is searched for immediate children that contain a
/// `.git` directory.  Results are sorted by last modified time, most
/// recent first.
pub fn discover_projects(dirs: &[String]) -> Vec<Project> {
    let mut projects = Vec::new();

    for dir_str in dirs {
        let dir = expand_tilde(dir_str);
        if !dir.is_dir() {
            continue;
        }

        let entries = match std::fs::read_dir(&dir) {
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

/// Expand a leading `~/` to the user's home directory.
fn expand_tilde(path: &str) -> std::path::PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    } else if path == "~" && let Some(home) = dirs::home_dir() {
        return home;
    }
    std::path::PathBuf::from(path)
}
