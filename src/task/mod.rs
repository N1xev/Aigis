// Forward-looking fields/variants for Phases T3-T5 (process exit code,
// log capture/persistence, auto-restart cycle).
#![allow(dead_code)]

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

pub mod detection;
pub mod history;
pub mod log;
pub mod merge;
pub mod health;
pub mod runner;
pub mod templates;

/// Source of a task definition (for display/debugging).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskSource {
    AutoDetected(String), // e.g. "package.json:dev"
    Global,               // from config global-tasks with extension match
    Custom,               // from per-project aigis.toml
}

/// A task that can be run for a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDef {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub source: TaskSource,
    pub group: Option<String>,
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub auto_restart: bool,
    #[serde(default)]
    pub restart_delay_secs: u64,
}

impl TaskDef {
    pub fn new(name: &str, command: &str, source: TaskSource) -> Self {
        Self {
            name: name.to_string(),
            command: command.to_string(),
            args: vec![],
            source,
            group: None,
            depends_on: vec![],
            auto_restart: false,
            restart_delay_secs: 0,
        }
    }
}

/// Current status of a task instance.
#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Idle,
    Running,
    Stopped,
    Failed(i32),
    Crashing,
}

/// A running or stopped instance of a task.
#[derive(Debug)]
pub struct TaskInstance {
    pub def: Arc<TaskDef>,
    pub pid: Option<u32>,
    pub child: Option<std::process::Child>,
    pub status: TaskStatus,
    pub started_at: Option<SystemTime>,
    pub stopped_at: Option<SystemTime>,
    pub exit_code: Option<i32>,
    pub log_path: PathBuf,
    pub log_buffer: VecDeque<(SystemTime, u8, String)>, // (ts, stream, line)
    pub port: Option<u16>,
    pub restart_count: u32,
    pub last_restart_at: Option<SystemTime>,
    pub log_follow: bool,
    pub log_scroll: usize,
}

impl TaskInstance {
    pub fn idle(def: TaskDef) -> Self {
        Self {
            def: Arc::new(def),
            pid: None,
            child: None,
            status: TaskStatus::Idle,
            started_at: None,
            stopped_at: None,
            exit_code: None,
            log_path: PathBuf::new(),
            log_buffer: VecDeque::new(),
            port: None,
            restart_count: 0,
            last_restart_at: None,
            log_follow: true,
            log_scroll: 0,
        }
    }
}
