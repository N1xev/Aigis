use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use super::{TaskDef, TaskInstance, TaskStatus};

/// Start a task and return a running instance.
/// `task_key` is used to tag log lines so they can be routed to the correct buffer.
pub fn start_task(
    def: &TaskDef,
    project_path: &Path,
    task_key: &str,
    log_tx: mpsc::Sender<(String, u8, String)>,
) -> std::io::Result<TaskInstance> {
    let parts: Vec<&str> = def.command.split_whitespace().collect();
    let program = parts.first().copied().unwrap_or(&def.command);
    let cmd_args: Vec<&str> = parts[1..].to_vec();

    let mut cmd = Command::new(program);
    let all_args: Vec<&str> = cmd_args.iter().copied().chain(def.args.iter().map(|s| s.as_str())).collect();
    cmd.args(&all_args)
        .current_dir(project_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn()?;
    let pid = child.id();
    let started_at = SystemTime::now();
    let key = task_key.to_string();

    // Spawn stdout reader thread
    if let Some(stdout) = child.stdout.take() {
        let tx = log_tx.clone();
        let k = key.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if tx.send((k.clone(), 0, line)).is_err() {
                    break;
                }
            }
        });
    }

    // Spawn stderr reader thread
    if let Some(stderr) = child.stderr.take() {
        let tx = log_tx.clone();
        let k = key.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                if tx.send((k.clone(), 1, line)).is_err() {
                    break;
                }
            }
        });
    }

    Ok(TaskInstance {
        def: std::sync::Arc::new(def.clone()),
        pid: Some(pid),
        status: TaskStatus::Running,
        started_at: Some(started_at),
        stopped_at: None,
        exit_code: None,
        log_path: std::path::PathBuf::new(),
        log_buffer: VecDeque::new(),
        port: None,
    })
}

/// Stop a running task gracefully (SIGTERM → wait → SIGKILL).
pub fn stop_task(instance: &mut TaskInstance) -> std::io::Result<()> {
    if let Some(pid) = instance.pid {
        // Send SIGTERM on Unix
        #[cfg(unix)]
        {
            let _ = Command::new("kill")
                .arg(pid.to_string())
                .status();
        }
        #[cfg(windows)]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string()])
                .status();
        }

        // Wait for graceful shutdown
        std::thread::sleep(Duration::from_secs(2));

        // Force kill if still running
        #[cfg(unix)]
        {
            let _ = Command::new("kill")
                .args(["-9", &pid.to_string()])
                .status();
        }
    }

    instance.status = TaskStatus::Stopped;
    instance.stopped_at = Some(SystemTime::now());
    instance.pid = None;
    Ok(())
}

/// Restart a task.
pub fn restart_task(
    instance: &mut TaskInstance,
    def: &TaskDef,
    project_path: &Path,
    task_key: &str,
    log_tx: mpsc::Sender<(String, u8, String)>,
) -> std::io::Result<()> {
    if instance.pid.is_some() {
        stop_task(instance)?;
    }
    *instance = start_task(def, project_path, task_key, log_tx)?;
    Ok(())
}
