use std::path::Path;

/// Generic VCS status information.
#[derive(Debug, Clone)]
pub struct VcsStatus {
    pub branch: String,
    pub dirty: bool,
    pub ahead: usize,
    pub behind: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
}

/// Trait for version control system support.
pub trait Vcs: Send + Sync {
    fn name() -> &'static str;
    fn is_repo(path: &Path) -> bool;
    fn get_branch(path: &Path) -> Option<String>;
    fn get_status(path: &Path) -> Option<VcsStatus>;
    fn get_log(path: &Path, max_count: usize) -> Vec<String>;
}

pub struct GitVcs;

impl Vcs for GitVcs {
    fn name() -> &'static str { "git" }
    fn is_repo(path: &Path) -> bool { path.join(".git").exists() }

    fn get_branch(path: &Path) -> Option<String> {
        let o = std::process::Command::new("git").arg("-C").arg(path.as_os_str())
            .args(["branch", "--show-current"]).output().ok()?;
        if !o.status.success() { return None; }
        let s = String::from_utf8(o.stdout).ok()?.trim().to_string();
        if s.is_empty() {
            let o = std::process::Command::new("git").arg("-C").arg(path.as_os_str())
                .args(["rev-parse", "--short", "HEAD"]).output().ok()?;
            String::from_utf8(o.stdout).ok().map(|s| s.trim().to_string())
        } else { Some(s) }
    }

    fn get_status(path: &Path) -> Option<VcsStatus> {
        let o = std::process::Command::new("git").arg("-C").arg(path.as_os_str())
            .args(["status", "--short"]).output().ok()?;
        let stdout = String::from_utf8(o.stdout).ok()?;
        let dirty = !stdout.trim().is_empty();
        let mut staged = 0; let mut unstaged = 0; let mut untracked = 0;
        for line in stdout.lines() {
            let c: Vec<char> = line.chars().collect();
            if c.len() < 2 { continue; }
            if c[0] == '?' && c[1] == '?' { untracked += 1; }
            else {
                if c[0] != ' ' { staged += 1; }
                if c[1] != ' ' { unstaged += 1; }
            }
        }
        let branch = Self::get_branch(path)?;
        let ahead = run_git_count(path, &["rev-list", "--count", "@{upstream}..HEAD"]);
        let behind = run_git_count(path, &["rev-list", "--count", "HEAD..@{upstream}"]);
        Some(VcsStatus { branch, dirty, ahead, behind, staged, unstaged, untracked })
    }

    fn get_log(path: &Path, max_count: usize) -> Vec<String> {
        let o = std::process::Command::new("git").arg("-C").arg(path.as_os_str())
            .args(["log", &format!("--max-count={}", max_count), "--oneline", "--decorate"])
            .output().ok();
        match o {
            Some(o) if o.status.success() =>
                String::from_utf8(o.stdout).unwrap_or_default()
                    .lines().map(|l| l.to_string()).collect(),
            _ => vec!["(no commits)".to_string()]
        }
    }
}

fn run_git_count(path: &Path, args: &[&str]) -> usize {
    std::process::Command::new("git").arg("-C").arg(path.as_os_str()).args(args)
        .output().ok().and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}
