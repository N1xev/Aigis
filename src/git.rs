use std::path::Path;
use std::time::Duration;

/// Git status information for a repository.
#[derive(Debug, Clone)]
pub struct GitStatus {
    pub branch: String,
    pub dirty: bool,
    #[allow(dead_code)]
    pub ahead: usize,
    #[allow(dead_code)]
    pub behind: usize,
    #[allow(dead_code)]
    pub staged: usize,
    #[allow(dead_code)]
    pub unstaged: usize,
    pub untracked: usize,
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
