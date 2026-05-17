use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use super::{TaskDef, TaskInstance, TaskStatus};

pub type PortTx = mpsc::Sender<(String, u16)>;

pub fn start_task(
    def: &TaskDef,
    project_path: &Path,
    task_key: &str,
    log_tx: mpsc::Sender<(String, u8, String)>,
    port_tx: PortTx,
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

    // Exit code capture thread
    let task_name = def.name.clone();
    std::thread::spawn(move || {
        if let Ok(status) = child.wait() {
            if let Some(code) = status.code() {
                if code != 0 {
                    notify_task_event(&task_name, &format!("Failed (exit code: {})", code));
                } else {
                    notify_task_event(&task_name, "Completed successfully");
                }
            }
        }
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
) -> std::io::Result<()> {
    if instance.pid.is_some() {
        stop_task(instance)?;
    }
    *instance = start_task(def, project_path, task_key, log_tx, port_tx)?;
    Ok(())
}

/// Non-blocking check: return a list of (task_key, TaskDef) pairs that need restarting.
/// The caller should start them via start_task and replace the old instance.
pub fn check_auto_restarts(
    running_tasks: &HashMap<String, TaskInstance>,
) -> Vec<(String, TaskDef)> {
    let to_restart = Vec::new();
    let now = SystemTime::now();
    let Ok(now_secs) = now.duration_since(SystemTime::UNIX_EPOCH) else {
        return to_restart;
    };
    let _now_secs = now_secs.as_secs();

    for instance in running_tasks.values() {
        if instance.status == TaskStatus::Crashing {
            continue;
        }
        if !instance.def.auto_restart {
            continue;
        }
    }

    to_restart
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
