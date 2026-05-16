use std::collections::HashSet;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::git::GitStatus;
use crate::github::GitHubInfo;

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub display_path: String,
    #[allow(dead_code)]
    pub depth: usize,
    pub path: PathBuf,
    #[allow(dead_code)]
    pub last_modified: SystemTime,
    pub git_status: Option<GitStatus>,
    pub github_info: Option<GitHubInfo>,
}

/// Discover git repositories in the given directories, searching recursively
/// up to `max_depth` levels deep.
///
/// Each entry in `dirs` is searched for children that contain a `.git`
/// directory.  Results are sorted by display_path for a hierarchical listing.
pub fn discover_projects(dirs: &[String], max_depth: u64) -> Vec<Project> {
    let mut projects = Vec::new();
    let mut seen = HashSet::new();

    for dir_str in dirs {
        let base = expand_tilde(dir_str);
        if !base.is_dir() {
            continue;
        }
        let base_canonical = std::fs::canonicalize(&base).unwrap_or_else(|_| base.clone());
        scan_dir(
            &base_canonical,
            &base_canonical,
            0,
            max_depth,
            &mut projects,
            &mut seen,
        );
    }

    // Sort by display_path for hierarchical ordering
    projects.sort_by(|a, b| a.display_path.cmp(&b.display_path));
    projects
}

/// Recursively scan `current_dir` for git repositories.
///
/// `base_canonical` is the canonical form of the top-level search directory,
/// used to compute relative display paths.  `current_depth` tracks the
/// recursion level (0 = `base_canonical` itself).
fn scan_dir(
    base_canonical: &std::path::Path,
    current_dir: &std::path::Path,
    current_depth: u64,
    max_depth: u64,
    projects: &mut Vec<Project>,
    seen: &mut HashSet<PathBuf>,
) {
    // If this directory contains a `.git` subdirectory, treat it as a project.
    // Depth > 0 ensures we skip the base directory itself (which would
    // duplicate all nested repos).
    if current_dir.join(".git").exists() && current_depth > 0 {
        let canonical =
            std::fs::canonicalize(current_dir).unwrap_or_else(|_| current_dir.to_path_buf());

        // Deduplicate – skip if we already have this path
        if !seen.insert(canonical) {
            return;
        }

        // Compute display path relative to the base directory
        let display_path = if current_depth == 1 {
            // Direct child – just the directory name
            current_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string()
        } else {
            // Nested deeper – relative path from base
            let rel = current_dir
                .strip_prefix(base_canonical)
                .unwrap_or(current_dir);
            rel.to_string_lossy().to_string()
        };

        let metadata = match std::fs::metadata(current_dir) {
            Ok(m) => m,
            Err(_) => return,
        };
        let last_modified = match metadata.modified() {
            Ok(t) => t,
            Err(_) => return,
        };

        projects.push(Project {
            name: current_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string(),
            display_path,
            depth: current_depth as usize,
            path: current_dir.to_path_buf(),
            last_modified,
            git_status: None,
            github_info: None,
        });

        // Do NOT recurse into this repo's subdirectories – treat as leaf
        return;
    }

    // Recurse into subdirectories (up to max_depth)
    if current_depth < max_depth {
        let entries = match std::fs::read_dir(current_dir) {
            Ok(e) => e,
            Err(_) => return,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                // Skip hidden directories (except .git which is handled above)
                if path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('.'))
                {
                    continue;
                }
                scan_dir(
                    base_canonical,
                    &path,
                    current_depth + 1,
                    max_depth,
                    projects,
                    seen,
                );
            }
        }
    }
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
