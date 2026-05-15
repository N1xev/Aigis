use std::path::Path;
use std::process::Command;

/// Open the project in the configured editor.
pub fn open_in_editor(path: &Path, editor: &str) {
    run(path, editor, &[]);
}

/// Open a shell in the project directory.
pub fn open_shell(path: &Path) {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string());
    run(path, &shell, &[]);
}

/// Detect project type and run the appropriate test command.
pub fn run_tests(path: &Path) {
    if path.join("Cargo.toml").exists() {
        run(path, "cargo", &["test"]);
    } else if path.join("package.json").exists() {
        run(path, "npm", &["test"]);
    } else if path.join("Makefile").exists() {
        run(path, "make", &["test"]);
    } else {
        // fallback: show directory listing
        run(path, "ls", &[]);
    }
}

/// Open lazygit if available.
pub fn open_git_tool(path: &Path) {
    if Command::new("lazygit")
        .arg("--version")
        .output()
        .is_ok()
    {
        run(path, "lazygit", &[]);
    } else {
        run(path, "git", &["log", "--oneline", "-10"]);
    }
}

/// Get git log lines in hash|msg|author|date format for the rich overlay.
pub fn get_git_log_lines(path: &Path, max_count: usize) -> Vec<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path.as_os_str())
        .args([
            "log",
            &format!("--max-count={}", max_count),
            "--format=%h|%s|%an|%ar",
        ])
        .output();

    match output {
        Ok(o) if o.status.success() => String::from_utf8(o.stdout)
            .unwrap_or_default()
            .lines()
            .map(|l| l.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

/// Get the current git branch name for a repo.
pub fn get_git_branch(path: &Path) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path.as_os_str())
        .args(["branch", "--show-current"])
        .output()
        .ok()?;
    if output.status.success() {
        let s = String::from_utf8(output.stdout).ok()?;
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() { None } else { Some(trimmed) }
    } else {
        None
    }
}

/// Get list of staged file paths (git diff --cached --name-only).
pub fn get_staged_files(path: &Path) -> Vec<String> {
    run_git_output(path, &["diff", "--cached", "--name-only"])
}

/// Get list of unstaged file paths (git diff --name-only).
pub fn get_unstaged_files(path: &Path) -> Vec<String> {
    run_git_output(path, &["diff", "--name-only"])
}

/// Get list of untracked file paths (git status --porcelain | grep ^??).
pub fn get_untracked_files(path: &Path) -> Vec<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path.as_os_str())
        .args(["status", "--porcelain"])
        .output();
    match output {
        Ok(o) if o.status.success() => {
            String::from_utf8(o.stdout)
                .unwrap_or_default()
                .lines()
                .filter(|l| l.starts_with("??"))
                .map(|l| l.trim_start_matches("?? ").to_string())
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Helper: run git with args and return stdout lines as Vec<String>.
fn run_git_output(path: &Path, args: &[&str]) -> Vec<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path.as_os_str())
        .args(args)
        .output();
    match output {
        Ok(o) if o.status.success() => String::from_utf8(o.stdout)
            .unwrap_or_default()
            .lines()
            .map(|l| l.to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// Spawn a program in `path` and wait for it to finish.
///
/// Inherits stdin/stdout/stderr so interactive programs work normally.
fn run(path: &Path, program: &str, args: &[&str]) {
    let _ = Command::new(program)
        .args(args)
        .current_dir(path)
        .status();
}
