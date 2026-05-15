use std::path::Path;
use std::process::Command;

/// Open the project in `$EDITOR` (defaults to `nvim`).
pub fn open_in_editor(path: &Path) {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nvim".to_string());
    run(path, &editor, &[]);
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

/// Open lazygit if available, otherwise show `git log --oneline -10`.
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

/// Spawn a program in `path` and wait for it to finish.
///
/// Inherits stdin/stdout/stderr so interactive programs work normally.
fn run(path: &Path, program: &str, args: &[&str]) {
    let _ = Command::new(program)
        .args(args)
        .current_dir(path)
        .status();
}
