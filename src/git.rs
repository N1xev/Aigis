use std::path::Path;
use std::time::Duration;

/// Git status information for a repository.
#[derive(Debug, Clone)]
pub struct GitStatus {
    pub branch: String,
    pub dirty: bool,
    pub ahead: usize,
    pub behind: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
}

/// Information about a single git commit.
#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub message: String,
    #[allow(dead_code)]
    pub author: String,
    pub time_ago: String,
    pub hash: String,
}

const GIT_TIMEOUT: Duration = Duration::from_secs(10);

fn run_git(args: &[&str], repo_path: &Path, timeout: Duration) -> Option<String> {
    let child = std::process::Command::new("git")
        .arg("-C")
        .arg(repo_path.as_os_str())
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;

    let pid = child.id();

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = child.wait_with_output();
        let _ = tx.send(result);
    });

    match rx.recv_timeout(timeout) {
        Ok(Ok(output)) => {
            if output.status.success() {
                String::from_utf8(output.stdout).ok()
            } else {
                None
            }
        }
        _ => {
            let _ = std::process::Command::new("kill")
                .arg(pid.to_string())
                .output();
            None
        }
    }
}

/// Retrieve git status for the repository at `path`.
///
/// Returns `None` if `path` is not a git repository or if core git commands fail.
pub fn get_git_status(path: &Path) -> Option<GitStatus> {
    let branch = run_git(&["branch", "--show-current"], path, GIT_TIMEOUT)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let branch = match branch {
        Some(b) => b,
        None => {
            run_git(&["rev-parse", "--short", "HEAD"], path, GIT_TIMEOUT)?
                .trim()
                .to_string()
        }
    };

    let status_output = run_git(&["status", "--short"], path, GIT_TIMEOUT)?;
    let dirty = !status_output.trim().is_empty();

    let mut staged = 0usize;
    let mut unstaged = 0usize;
    let mut untracked = 0usize;

    for line in status_output.lines() {
        let chars: Vec<char> = line.chars().collect();
        if chars.len() < 2 {
            continue;
        }
        let (x, y) = (chars[0], chars[1]);
        if x == '?' && y == '?' {
            untracked += 1;
        } else {
            if x != ' ' {
                staged += 1;
            }
            if y != ' ' {
                unstaged += 1;
            }
        }
    }

    let ahead = run_git(&["rev-list", "--count", "@{upstream}..HEAD"], path, GIT_TIMEOUT)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);

    let behind = run_git(&["rev-list", "--count", "HEAD..@{upstream}"], path, GIT_TIMEOUT)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);

    Some(GitStatus {
        branch,
        dirty,
        ahead,
        behind,
        staged,
        unstaged,
        untracked,
    })
}

/// Retrieve recent commit history for the repository at `path`.
///
/// Returns up to `max_count` commits. Returns an empty vec on error
/// (e.g. if `path` is not a git repository or has no commits).
pub fn get_commit_history(path: &Path, max_count: usize) -> Vec<CommitInfo> {
    let max_count_arg = format!("--max-count={}", max_count);
    let output = run_git(
        &["log", &max_count_arg, "--format=%s|%an|%ar|%h"],
        path,
        GIT_TIMEOUT,
    );

    match output {
        Some(out) => out
            .lines()
            .filter_map(|line| {
                let parts: Vec<&str> = line.splitn(4, '|').collect();
                if parts.len() == 4 {
                    Some(CommitInfo {
                        message: parts[0].to_string(),
                        author: parts[1].to_string(),
                        time_ago: parts[2].to_string(),
                        hash: parts[3].to_string(),
                    })
                } else {
                    None
                }
            })
            .collect(),
        None => Vec::new(),
    }
}
