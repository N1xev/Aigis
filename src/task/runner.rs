use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use super::{TaskDef, TaskInstance, TaskStatus};

pub type PortTx = mpsc::Sender<(String, u16)>;

pub fn start_task(
    def: &TaskDef,
    project_path: &Path,
    task_key: &str,
    log_tx: mpsc::Sender<(String, u8, String)>,
    port_tx: PortTx,
    exit_tx: mpsc::Sender<(String, Option<i32>)>,
) -> std::io::Result<TaskInstance> {
    let parts: Vec<&str> = def.command.split_whitespace().collect();
    let program = parts.first().copied().unwrap_or(&def.command);
    let cmd_args: Vec<&str> = parts[1..].to_vec();

    let mut cmd = Command::new(program);
    let all_args: Vec<&str> = cmd_args
        .iter()
        .copied()
        .chain(def.args.iter().map(|s| s.as_str()))
        .collect();
    cmd.args(&all_args)
        .current_dir(project_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn()?;
    notify_task_event(&def.name, "Started");
    let pid = child.id();
    let started_at = SystemTime::now();
    let key = task_key.to_string();

    // Stdout thread with port detection
    if let Some(stdout) = child.stdout.take() {
        let tx = log_tx.clone();
        let k = key.clone();
        let pt = port_tx;
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                // Detect port numbers in stdout lines
                if line.contains("localhost:") || line.contains("port:") || line.contains("port ")
                {
                    let patterns = ["localhost:", "port:", "port "];
                    for pat in &patterns {
                        if let Some(after) = line.split(pat).nth(1) {
                            let num: String =
                                after.chars().take_while(|c| c.is_ascii_digit()).collect();
                            if let Ok(port) = num.parse::<u16>() {
                                let _ = pt.send((k.clone(), port));
                            }
                        }
                    }
                }
                if tx.send((k.clone(), 0, line)).is_err() {
                    break;
                }
            }
        });
    }

    // Stderr thread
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

    // Exit code capture thread — sends exit code back via channel
    let task_name = def.name.clone();
    let ek = key.clone();
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code());
        if let Some(c) = code {
            if c != 0 {
                notify_task_event(&task_name, &format!("Failed (exit code: {})", c));
            } else {
                notify_task_event(&task_name, "Completed successfully");
            }
        }
        let _ = exit_tx.send((ek, code));
    });

    Ok(TaskInstance {
        def: std::sync::Arc::new(def.clone()),
        pid: Some(pid),
        status: TaskStatus::Running,
        started_at: Some(started_at),
        stopped_at: None,
        exit_code: None,
        log_path: std::path::PathBuf::new(),
        log_buffer: std::collections::VecDeque::new(),
        port: None,
        restart_count: 0,
        last_restart_at: None,
        log_follow: true,
        log_scroll: 0,
    })
}

pub fn stop_task(instance: &mut TaskInstance) -> std::io::Result<()> {
    if let Some(pid) = instance.pid {
        #[cfg(unix)]
        {
            let _ = Command::new("kill").arg(pid.to_string()).status();
        }
        #[cfg(windows)]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string()])
                .status();
        }

        std::thread::sleep(Duration::from_secs(2));

        #[cfg(unix)]
        {
            let _ = Command::new("kill")
                .args(["-9", &pid.to_string()])
                .status();
        }
    }

    instance.status = TaskStatus::Stopped;
    notify_task_event(&instance.def.name, "Stopped");
    instance.stopped_at = Some(SystemTime::now());
    instance.pid = None;
    Ok(())
}

pub fn restart_task(
    instance: &mut TaskInstance,
    def: &TaskDef,
    project_path: &Path,
    task_key: &str,
    log_tx: mpsc::Sender<(String, u8, String)>,
    port_tx: PortTx,
    exit_tx: mpsc::Sender<(String, Option<i32>)>,
) -> std::io::Result<()> {
    if instance.pid.is_some() {
        stop_task(instance)?;
    }
    *instance = start_task(def, project_path, task_key, log_tx, port_tx, exit_tx)?;
    Ok(())
}

/// Non-blocking check: return a list of (task_key, TaskDef) pairs that need restarting.
/// The caller should start them via start_task and replace the old instance.
pub fn check_auto_restarts(
    running_tasks: &HashMap<String, TaskInstance>,
) -> Vec<(String, TaskDef)> {
    let mut to_restart = Vec::new();
    let now = SystemTime::now();

    for (task_key, instance) in running_tasks {
        if !instance.def.auto_restart {
            continue;
        }
        match instance.status {
            TaskStatus::Failed(_) | TaskStatus::Stopped | TaskStatus::Crashing => {
                if let Some(stopped_at) = instance.stopped_at {
                    if let Ok(elapsed) = now.duration_since(stopped_at) {
                        let delay = std::time::Duration::from_secs(instance.def.restart_delay_secs);
                        if elapsed >= delay {
                            to_restart.push((task_key.clone(), (*instance.def).clone()));
                        }
                    }
                } else {
                    to_restart.push((task_key.clone(), (*instance.def).clone()));
                }
            }
            _ => {}
        }
    }

    to_restart
}

// ── Task state persistence ──────────────────────────────────────

/// A task that was running when the state file was written.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTask {
    pub pid: u32,
    pub project_key: String,
    pub task_name: String,
    pub started_at: String,
    pub command: String,
}

/// Path to the active tasks state file (~/.local/share/aigis/active-tasks.json).
pub fn state_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("aigis/active-tasks.json")
}

/// Save a map of task_key → SavedTask to the state file.
pub fn save_active_tasks(tasks: &HashMap<String, SavedTask>) {
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(tasks) {
        let _ = std::fs::write(&path, json);
    }
}

/// Load saved tasks from the state file.
pub fn load_active_tasks() -> HashMap<String, SavedTask> {
    let path = state_path();
    if !path.exists() {
        return HashMap::new();
    }
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        _ => return HashMap::new(),
    };
    serde_json::from_str(&content).unwrap_or_default()
}

/// Check if a process with the given PID is still running (Unix: kill -0).
pub fn pid_is_alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Convert the running_tasks map into a SavedTask map and write to disk.
///
/// Extracts project_key and task_name from the task_key (`project_path:task_name`).
/// Skips instances that have no PID (idle/stopped).
pub fn sync_running_tasks_state(tasks: &HashMap<String, TaskInstance>) {
    let mut saved = HashMap::new();
    for (task_key, instance) in tasks {
        let pid = match instance.pid {
            Some(p) => p,
            None => continue,
        };
        let (project_key, task_name) = match task_key.rsplit_once(':') {
            Some((proj, tname)) => (proj.to_string(), tname.to_string()),
            None => continue,
        };
        let started_at = match instance.started_at {
            Some(t) => format!("{:?}", t),
            None => String::new(),
        };
        saved.insert(
            task_key.clone(),
            SavedTask {
                pid,
                project_key,
                task_name,
                started_at,
                command: instance.def.command.clone(),
            },
        );
    }
    save_active_tasks(&saved);
}

/// Send a desktop notification about a task event using system CLI.
pub fn notify_task_event(task_name: &str, event: &str) {
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("notify-send")
            .args([&format!("Aigis: {}", task_name), event])
            .status();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("osascript")
            .args(["-e", &format!("display notification \"{}\" with title \"Aigis: {}\"", event, task_name)])
            .status();
    }
}
