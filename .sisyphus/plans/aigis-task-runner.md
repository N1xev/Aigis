# Aigis — Project Task Runner & Operations Center

## TL;DR

> **Quick Summary**: Transform Aigis from a project *viewer* into a project *controller* — a terminal-based operations center where you browse projects, start/stop/restart dev tasks, watch live logs, and manage your entire development workflow from one interface. This is the "terminal command center" that doesn't exist yet.
>
> **Deliverables**:
> - Task auto-detection from package.json, Cargo.toml, Makefile, Docker, justfile
> - Start/Stop/Restart lifecycle for all project tasks
> - Real-time log capture with live tail overlay + color-coded output
> - Full task history with duration, exit codes, and log replay
> - Auto-restart on crash + health checks (HTTP, port, process)
> - Task dependencies, groups, and orchestration (parallel/sequential)
> - Dashboard mode: ALL running tasks from ALL projects in one view
> - Task templates and configuration export/import
> - Desktop notifications on task events
> - Virtualized project list (10k+ projects, same perf as 50)
> - Async GitHub API + automated tests
> - Granular per-project config + multi-VCS support
>
> **Estimated Effort**: Large (~12 phases, ~50-70 hours)
> **Parallel Execution**: YES — 6 waves
> **Critical Path**: T1 → T2 → T3 → T4 → T5 → T6 → T7 → T8 → T9 → T10 → T11 → T12

---

## Context

### Original Request
The user wants to add a full task runner system to Aigis where:
- Each project has auto-detected tasks (npm scripts, cargo commands, make targets, docker compose)
- Tasks can be started/stopped/restarted from the TUI
- Each run captures full logs with timestamps
- History persisted across sessions
- Projects show running status at a glance
- The system is novel enough to be "hyped as fuck"

### Why This Is Novel

| What Exists | What Aigis Does |
|------------|----------------|
| `pm2` — process manager, CLI, no project browsing | Project browser + task runner in one TUI |
| `lazygit` — git TUI, no task management | Git status + task lifecycle in same view |
| `tmux` — terminals, no project awareness | Auto-detected tasks per project, one-click start |
| `make`/`just` — task runners, CLI only | Visual task management with live logs |
| `supervisor` — system processes, no dev focus | Dev-focused: npm, cargo, docker, make |

**The unique value proposition**: Every developer's workflow is "cd project, run dev server, check logs, switch projects." Aigis eliminates ALL of that context switching. One TUI, all projects, all tasks, all logs.

---

## Work Objectives

### Core Objective
Build a terminal-based project operations center where developers can discover, start, stop, monitor, and review all their project tasks from a single interface.

### Concrete Deliverables
- `src/task/mod.rs` — Task system module (TaskDef, TaskInstance, TaskStatus)
- `src/task/detection.rs` — Auto-detect tasks + extension matching + aigis.toml parser
- `src/task/runner.rs` — Spawn/kill processes, capture I/O, thread management
- `src/task/log.rs` — Log file I/O, persistence, rotation, search
- `src/task/history.rs` — Past runs storage, replay, statistics
- `src/task/health.rs` — Health checks (HTTP, port, process)
- `src/task/merge.rs` — Task merge logic: auto-detect → global → per-project priority
- `src/ui/task_pane.rs` — Task list + Start/Stop/Restart/Logs/History buttons
- `src/ui/log_overlay.rs` — Real-time log tail overlay with search
- `src/ui/history_pane.rs` — Past runs browser with replay
- `src/ui/dashboard.rs` — "All Tasks" dashboard view
- `src/vcs/mod.rs` — VCS abstraction (Git + extensible)
- `~/.local/share/aigis/logs/` — Log storage directory
- `<project-root>/aigis.toml` — Per-project task definitions (in-repo, version-controlled)
- `~/.config/aigis/config.toml` → `[global-tasks]` section with extension-aware matching

### Definition of Done
- [ ] After each phase: `cargo run` starts the app, tasks work correctly
- [ ] After each phase: No dead code, no warnings, `cargo clippy` clean
- [ ] Auto-detection: package.json scripts, Cargo.toml tasks, Makefile targets, Docker Compose, justfile
- [ ] Start/Stop/Restart: spawns processes, kills gracefully, tracks state
- [ ] Logs: real-time capture, live tail overlay, file persistence, history replay
- [ ] Health checks: HTTP endpoint, TCP port, process existence
- [ ] Virtualized list: 10k projects = same perf as 50
- [ ] Tests: core logic tested (detection, runner, log parsing)

### Must Have
- Auto-detection of common tasks per project
- Start/Stop/Restart with proper process lifecycle
- Live log tail with color-coded output
- Task history with duration and exit codes
- Running status indicators (● green / ○ idle / ✗ failed)
- 5 action buttons: Start, Stop, Restart, Logs, History
- Dashboard view of ALL running tasks

### Must NOT Have (Guardrails)
- NO database (SQLite, etc.) — file-based logs only
- NO systemd integration
- NO cloud sync
- NO web UI (terminal-only)
- NO container orchestration (k8s)

---

## Verification Strategy

> **UNIVERSAL RULE: ZERO HUMAN INTERVENTION**
> ALL tasks must be verifiable without human action.
> The executing agent verifies everything programmatically.

### Agent-Executed QA Scenarios

Every task includes scenarios using:
- **Bash** — for `cargo build`, file operations, verifying logs
- **interactive_bash (tmux)** — for TUI interaction

---

## Execution Strategy

### Parallel Execution Waves

```
Wave 1 (Start Immediately):
├── T1: Task Auto-Detection (reads project files, no process mgmt)
└── T8: Virtualized List (pure perf optimization, no new features)

Wave 2 (After T1):
├── T2: Start/Stop Lifecycle (process spawn, kill, status tracking)
├── T9: Task Templates (config format, presets)

Wave 3 (After T2):
├── T3: Log Capture & Live Tail (real-time log overlay)
└── T10: Notifications (complements logging)

Wave 4 (After T3):
├── T4: Log Persistence & History (file storage, replay)
├── T5: Auto-Restart & Health Checks
├── T6: Task Dependencies & Groups
└── T7: Dashboard Mode (all tasks view)

Wave 5 (After T4, T5, T6):
└── T11: Async GitHub + Tests

Wave 6 (After T11):
└── T12: Granular Config + VCS Support
```

### Dependency Matrix

| Task | Depends On | Blocks | Can Parallelize With |
|------|------------|--------|---------------------|
| T1 | None | T2, T3, T4, T5, T6, T7 | T8 |
| T2 | T1 | T3, T4, T5, T6, T7 | T9 |
| T3 | T2 | T4 | T10 |
| T4 | T3 | T11 | T5, T6, T7 |
| T5 | T2 | T11 | T4, T6, T7 |
| T6 | T2 | T11 | T4, T5, T7 |
| T7 | T2 | T11 | T4, T5, T6 |
| T8 | None | None | T1 |
| T9 | T1 | None | T2 |
| T10 | T2 | None | T3 |
| T11 | T4, T5, T6, T7 | T12 | — |
| T12 | T11 | — | — |

---

## The Full System Design

### Task Configuration: Three Sources

Tasks come from THREE sources, merged with clear priority:

```
PRIORITY 3 (Highest): Per-Project Tasks
  └─ <project-root>/aigis.toml → [tasks] section
  └─ Overrides ANY auto-detected or global task with the same name
  └─ Git-committable, team-shareable

PRIORITY 2: Global Tasks with Extension Matching
  └─ ~/.config/aigis/config.toml → [global-tasks] section
  └─ Each task has `extensions` field — only shows for projects
     that have matching files
  └─ Supports: full filenames ("Cargo.toml"), extensions (".rs"), multiple

PRIORITY 1 (Lowest): Auto-Detected Tasks
  └─ Scanned from project files: package.json scripts, Cargo.toml,
     Makefile targets, Docker Compose services, justfile recipes
  └─ Always present, always overridable
```

### Config File Examples

**Global config: `~/.config/aigis/config.toml`**
```toml
[global-tasks.npm-dev]
command = "npm run dev"
extensions = ["package.json"]

[global-tasks.cargo-build]
command = "cargo build"
extensions = ["Cargo.toml"]                          # full filename match

[global-tasks.python-test]
command = "pytest"
extensions = [".py"]                                  # extension match only

[global-tasks.docker-up]
command = "docker compose up"
extensions = ["docker-compose.yml", "compose.yml", "docker-compose.yaml"]  # multiple

[global-tasks.make-build]
command = "make build"
extensions = ["Makefile", "makefile", "GNUmakefile"]  # multiple

[global-tasks.just-run]
command = "just"
extensions = ["justfile"]

[global-tasks.cargo-release]
command = "cargo release"
extensions = ["Cargo.toml"]

[global-tasks.rs-watch]
command = "cargo watch -x run"
extensions = [".rs"]
```

**Per-project: `<project-root>/aigis.toml`**
```toml
# Overrides auto-detected or global tasks with same name
[tasks.dev]
command = "npm run dev"

# Custom task, not auto-detected anywhere
[tasks.deploy]
command = "rsync -avz ./dist/ server:/var/www/"

[tasks.lint]
command = "cargo clippy -- -D warnings"
```

### Merge Logic

```rust
fn resolve_tasks_for_project(project_path: &Path) -> Vec<TaskDef> {
    let mut tasks: HashMap<String, TaskDef> = HashMap::new();

    // 1. Auto-detected tasks (lowest priority)
    for task in detect_all_tasks(project_path) {
        tasks.insert(task.name.clone(), task);
    }

    // 2. Global tasks with extension matching
    let project_files = list_root_files(project_path);        // filenames + extensions
    for global_task in &config.global_tasks {
        if global_task.matches_any(project_files) {
            tasks.insert(global_task.name.clone(), global_task.to_task_def());
        }
    }

    // 3. Per-project aigis.toml (highest priority — overwrites everything)
    let project_config = load_project_config(project_path);    // reads ./aigis.toml
    if let Some(custom_tasks) = project_config {
        for (name, task_def) in custom_tasks {
            tasks.insert(name, task_def);
        }
    }

    tasks.into_values().collect()
}
```

### Extension Matching

```rust
impl GlobalTaskConfig {
    fn matches_any(&self, project_files: &[String]) -> bool {
        self.extensions.iter().any(|ext| {
            let ext = ext.trim();
            if ext.starts_with('.') {
                // Extension match: ".rs" matches "main.rs"
                project_files.iter().any(|f| f.ends_with(ext))
            } else {
                // Full filename match: "Cargo.toml" matches "Cargo.toml"
                project_files.iter().any(|f| f == ext)
            }
        })
    }
}
```

### Data Model

```rust
// ── Configuration ─────────────────────────────────

/// A task definition from any source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDef {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub source: TaskSource,
    pub group: Option<String>,
    pub depends_on: Vec<String>,
    pub auto_restart: bool,
    pub restart_delay_secs: u64,
    pub health_check: Option<HealthCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskSource {
    AutoDetected(String),   // e.g. "package.json:dev"
    Global { name: String }, // matched by extension
    Custom,                  // from aigis.toml
}

/// A global task config with extension matching.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalTaskConfig {
    pub command: String,
    pub args: Option<Vec<String>>,
    pub extensions: Vec<String>,  // "Cargo.toml", ".rs", etc.
}

/// Per-project task config from aigis.toml.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTasks {
    pub tasks: HashMap<String, ProjectTaskDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTaskDef {
    pub command: String,
    pub args: Option<Vec<String>>,
    pub group: Option<String>,
    pub depends_on: Option<Vec<String>>,
    pub auto_restart: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub kind: HealthCheckKind,
    pub interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthCheckKind {
    Http { url: String, expected_code: u16 },
    Port(u16),
    Process(String),
}

// ── Runtime ───────────────────────────────────

/// A running or stopped instance of a task.
pub struct TaskInstance {
    pub def: Arc<TaskDef>,
    pub pid: Option<u32>,
    pub status: TaskStatus,
    pub started_at: Option<SystemTime>,
    pub stopped_at: Option<SystemTime>,
    pub exit_code: Option<i32>,
    pub log_path: PathBuf,
    pub log_buffer: VecDeque<LogLine>,
    pub port: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Idle,
    Running,
    Stopped,
    Failed(i32),
    Crashing,
}

/// A single log line from a task.
#[derive(Debug, Clone)]
pub struct LogLine {
    pub timestamp: SystemTime,
    pub stream: Stream,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stream { Stdout, Stderr }

// ── History ──────────────────────────────────────

/// A past run of a task with its result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRun {
    pub started_at: SystemTime,
    pub stopped_at: Option<SystemTime>,
    pub exit_code: Option<i32>,
    pub log_path: PathBuf,
    pub status: String,
}
```

### Process Lifecycle

```
                   ┌──────────┐
          Start    │          │    Stop/Restart
     ┌───────────→│ Running  │────────────┐
     │            │          │            │
     │            └──────────┘            │
     │               │  │                ▼
┌────────┐    exit 0 │  │ exit non-zero ┌─────────┐
│        │←──────────┘  └──────────────→│         │
│ Idle   │                              │ Failed  │
│        │←─────────────────────────────│         │
└────────┘         Restart              └─────────┘
```

### Log Storage

```
~/.local/share/aigis/logs/
  my-project/
    dev/
      2026-05-16T10-30-00Z.log
      2026-05-15T14-22-00Z.log
    build/
      2026-05-16T09-00-00Z.log
  another-project/
    docker/
      2026-05-16T08-00-00Z.log
```

Log file format (plain text, timestamped):
```
[2026-05-16T10:30:01] [stdout] VITE v6.0.0  ready in 320ms
[2026-05-16T10:30:01] [stdout]  ➜  Local:   http://localhost:5173/
[2026-05-16T10:30:05] [stderr] [hmr] Updated in 42ms
```

### Process Management

```
Spawn:
  1. Command::new(task.command).args(task.args).cwd(task.cwd)
  2. .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
  3. Store pid, start_time
  4. Spawn background thread:
     - Read stdout line by line
     - Read stderr line by line
     - Send lines via mpsc::Sender to main thread's log buffer
     - On process exit: send exit code

Stop:
  1. Send SIGTERM (Unix) / TerminateProcess (Windows)
  2. Wait 3 seconds
  3. If still running: Send SIGKILL
  4. Record stop_time, exit_code
  5. Finalize log file

Auto-Restart:
  1. On non-zero exit, wait restart_delay_secs
  2. Increment restart_count
  3. If restart_count > 5 in 60s → Status = Crashing
  4. Else → Spawn again
```

### UI Layout

```
┌─────────────────────────────────────────────────────────┐
│  Aigis                                       3 running  │
├────────────┬────────────────────────────────────────────┤
│ PROJ LIST  │ DETAIL PANE                                │
│ (30%)      │ ┌─ Project Info ─────────────────────────┐ │
│            │ │ Name: my-app  Path: ~/Projects/my-app  │ │
│ > my-app   │ │ Branch: main  ● clean                  │ │
│   blog     │ └────────────────────────────────────────┘ │
│   cli-tool │ ┌─ Tasks ──────────────────── ● 2 running ┐ │
│            │ │ > dev  ● RUNNING  port:5173             │ │
│            │ │   build ○ idle                          │ │
│            │ │   test  ● RUNNING  cargo test -- ...    │ │
│            │ │   docker ● RUNNING  port:5432           │ │
│            │ │                                         │ │
│            │ │ [▶Start] [■Stop] [↻Restart]             │ │
│            │ │ [📋Logs] [📜History]                     │ │
│            │ └────────────────────────────────────────┘ │
├────────────┴────────────────────────────────────────────┤
│ [/]search [▶]start [■]stop [↻]restart [📋]log [📜]hist │
└─────────────────────────────────────────────────────────┘
```

---

## TODOs

---

- [ ] T1. **Task Auto-Detection + Merge Logic + Config Schema** — Scan projects, match global tasks, parse aigis.toml

  **What to do**:
  - Create `src/task/mod.rs` with TaskDef, TaskSource, TaskStatus, TaskInstance structs
  - Create `src/task/detection.rs` with auto-detection functions:
    - `detect_npm_tasks(path) → Vec<TaskDef>` — reads package.json "scripts"
    - `detect_cargo_tasks(path) → Vec<TaskDef>` — cargo build, test, run, check, clippy
    - `detect_make_tasks(path) → Vec<TaskDef>` — parses Makefile targets
    - `detect_docker_tasks(path) → Vec<TaskDef>` — docker compose up/down, docker build
    - `detect_just_tasks(path) → Vec<TaskDef>` — reads justfile recipes
  - Create `src/task/merge.rs` with merge logic:
    - `fn resolve_tasks(...) → Vec<TaskDef>` — three-tier merge:
      1. Auto-detect → HashMap<name, TaskDef>
      2. Load global tasks from config, match extensions against project root files
      3. Load `<project-root>/aigis.toml`, override any existing tasks
    - Extension matching: `.rs` matches any file ending in `.rs`, `Cargo.toml` matches exact filename
  - Update config schema in `src/config.rs`:
    - Add `GlobalTaskConfig` struct with `command`, `args`, `extensions` fields
    - Add `global_tasks: HashMap<String, GlobalTaskConfig>` to Config
    - Add `ProjectTasks` struct for parsing `aigis.toml`
  - Add task display to detail pane: list resolved tasks with source indicator
  - Tasks are read-only (no start/stop yet — Phase T2)

  **Config examples to include in default config generation**:
  ```toml
  [global-tasks.npm-dev]
  command = "npm run dev"
  extensions = ["package.json"]

  [global-tasks.cargo-build]
  command = "cargo build"
  extensions = ["Cargo.toml"]

  [global-tasks.docker-up]
  command = "docker compose up"
  extensions = ["docker-compose.yml", "compose.yml"]
  ```

  **Must NOT do**:
  - NO process spawning yet (Phase T2)
  - NO log capture yet (Phase T3)

  **Files**: `src/task/mod.rs`, `src/task/detection.rs`, `src/task/merge.rs`, `src/config.rs`, `src/ui/detail_pane.rs`, `src/app.rs`
  **Category**: `unspecified-low`

---

- [ ] T2. **Start/Stop Lifecycle** — Spawn, track, and kill processes

  **What to do**:
  - Create `src/task/runner.rs`:
    - `fn start_task(def: &TaskDef) -> io::Result<TaskInstance>` — spawns process, returns instance with PID
    - `fn stop_task(instance: &mut TaskInstance) -> io::Result<()>` — SIGTERM, wait, SIGKILL
    - `fn restart_task(instance: &mut TaskInstance, def: &TaskDef) -> io::Result<()>` — stop + start
  - Store `running_tasks: HashMap<String, TaskInstance>` on App (key = project_path + task_name)
  - Background thread per task: reads stdout/stderr, sends via mpsc to main thread
  - [Start] button → spawn, [Stop] → kill, [Restart] → stop+spawn
  - Status indicators: ● green (Running), ○ gray (Idle), ✗ red (Failed)
  - Handle edge cases: process already running, process not found, permission denied

  **Must NOT do**:
  - NO log persistence yet (Phase T4)
  - NO auto-restart yet (Phase T5)

  **Files**: `src/task/runner.rs`, `src/task/mod.rs`, `src/app.rs`, `src/ui/detail_pane.rs`, `src/main.rs`
  **Category**: `unspecified-low`

---

- [ ] T3. **Log Capture & Live Tail** — Real-time log overlay

  **What to do**:
  - Create `src/ui/log_overlay.rs`:
    - Centered overlay (80%×70%) showing real-time log output
    - Follow mode: auto-scroll to bottom when new lines arrive
    - Color: stdout in white, stderr in red
    - Header: `"Logs: {project}/{task} ● Running"`
    - Footer: "Esc/q to close"
  - Store `log_buffer: VecDeque<LogLine>` (last 2000 lines) on TaskInstance
  - Background thread reads stdout/stderr line-by-line, sends via mpsc
  - Main thread drains mpsc and pushes to log_buffer on each frame
  - [Logs] button opens the overlay
  - Press / to search within log buffer (highlight matching lines)

  **Must NOT do**:
  - NO file persistence yet (Phase T4)
  - NO history yet (Phase T4)

  **Files**: `src/ui/log_overlay.rs`, `src/task/runner.rs`, `src/app.rs`, `src/ui/mod.rs`
  **Category**: `visual-engineering`

---

- [ ] T4. **Log Persistence & History** — Save logs, browse past runs

  **What to do**:
  - Create `src/task/log.rs`:
    - `fn log_path(project: &str, task: &str, timestamp: &SystemTime) -> PathBuf`
    - `fn append_log(path: &Path, line: &LogLine) -> io::Result<()>`
    - `fn read_log(path: &Path) -> io::Result<Vec<LogLine>>`
    - `fn list_runs(project: &str, task: &str) -> io::Result<Vec<PathBuf>>`
  - Create `src/task/history.rs`:
    - `TaskRun` struct with start/stop time, exit code, log path
    - `fn save_run(run: &TaskRun) → io::Result<()>` — saves to `~/.local/share/aigis/history/`
    - `fn load_history(project: &str, task: &str) → Vec<TaskRun>`
  - Create `src/ui/history_pane.rs`:
    - Overlay with table of past runs: #, date, duration, exit code, status
    - [Enter] on a run → opens log viewer for that run
    - [History] button in detail pane opens it
  - Update runner: on process exit, finalize log file and save history entry

  **Files**: `src/task/log.rs`, `src/task/history.rs`, `src/ui/history_pane.rs`, `src/task/runner.rs`
  **Category**: `unspecified-low`

---

- [ ] T5. **Auto-Restart & Health Checks** — Resilient task management

  **What to do**:
  - Create `src/task/health.rs`:
    - `fn check_http(url: &str, expected: u16) -> bool` — HTTP request
    - `fn check_port(port: u16) -> bool` — TCP connect
    - `fn check_process(name: &str) -> bool` — pgrep
  - Add auto-restart logic to runner:
    - On exit non-zero, wait `restart_delay_secs`, re-spawn
    - Track restart count: if >5 in 60s → Crashing status
    - Limit: max 10 restarts, then stop trying
  - Add port detection: scan stdout for "port 3000", "localhost:5173" patterns
  - Show detected port in task list
  - Health check runs every N seconds in the event loop

  **Files**: `src/task/health.rs`, `src/task/runner.rs`, `src/task/mod.rs`
  **Category**: `unspecified-low`

---

- [ ] T6. **Task Dependencies & Groups** — Orchestrate multiple tasks

  **What to do**:
  - Task groups: related tasks that can be started/stopped together
  - Add group display in detail pane:
    ```
    ── Frontend ──
      dev  ● RUNNING
      storybook  ● RUNNING
    ── Backend ──
      api  ● RUNNING
      db   ● RUNNING
    ```
  - [▶Start All] [■Stop All] buttons per group
  - Dependencies: `depends_on: Vec<String>` on TaskDef
  - Before starting a task, start its dependencies first (recursive)
  - Visualization: indent dependent tasks, show dependency arrows
  - Store group/dep info in task config

  **Files**: `src/task/mod.rs`, `src/ui/detail_pane.rs`, `src/task/runner.rs`
  **Category**: `unspecified-low`

---

- [ ] T7. **Dashboard Mode** — All running tasks in one view

  **What to do**:
  - New `AppMode::Dashboard` variant
  - Create dashboard view showing ALL running tasks across ALL projects:
    ```
    ┌─ Running Tasks (5) ──────────────────────────┐
    │ Project  │ Task  │ Status │ Uptime │ Port    │
    │ my-app   │ dev   │ ●      │ 2m 34s │ 5173   │
    │ my-app   │ api   │ ●      │ 2m 34s │ 3001   │
    │ blog     │ build │ ◌      │ 12m 40s│        │
    │ cli-tool │ test  │ ✗      │ 31s    │        │
    └──────────────────────────────────────────────┘
    ```
  - Sort by: project name, task name, status, uptime
  - [Enter] on task → jump to that project's detail
  - [s] stop, [r] restart from dashboard
  - Access via Tab (cycle: projects → activity → dashboard)
  - Status bar shows running count: "5 running"

  **Files**: `src/ui/dashboard.rs`, `src/app.rs`, `src/ui/mod.rs`, `src/main.rs`
  **Category**: `visual-engineering`

---

- [ ] T8. **Virtualized List** — Handle 10k+ projects

  **What to do**:
  - In `render_project_list()`, only create `ListItem` widgets for visible rows:
    ```rust
    let scroll_offset = app.selected_index.saturating_sub(visible_rows / 2);
    let visible_projects = app.filtered_indices
        .iter()
        .skip(scroll_offset)
        .take(visible_rows)
        .collect::<Vec<_>>();
    
    let items: Vec<ListItem> = visible_projects.iter().map(|&i| { ... }).collect();
    
    let mut list_state = ListState::default();
    list_state.select(Some(app.selected_index.saturating_sub(scroll_offset)));
    ```
  - Add Scrollbar widget (ratatui's built-in Scrollbar or custom)
  - The existing List widget handles highlight offset internally
  - Test with 10k fake projects to verify perf
  - Measure: time to render, memory usage

  **Files**: `src/ui/mod.rs`
  **Category**: `quick`
  **Can Parallelize With**: T1

---

- [ ] T9. **Task Templates & Scaffolding** — Generate aigis.toml presets

  **What to do**:
  - Create `src/task/templates.rs`:
    - Template presets: "react-dev", "rust-watch", "docker-compose", "nextjs", "express", "python-flask"
    - Each template is a pre-built `aigis.toml` content
    - `fn scaffold_aigis_toml(path: &Path, template: &str) -> io::Result<()>` — writes aigis.toml
    - `fn suggest_template(project_path: &Path) -> Option<&str>` — detects project type and suggests template
  - Export tasks from auto-detect/global → write them to aigis.toml for customization
  - "Import" = read existing aigis.toml and merge with auto-detect
  - Scaffolding UI option in settings: "Generate aigis.toml for this project"

  **Files**: `src/task/templates.rs`, `src/app.rs`, `src/ui/task_pane.rs`
  **Category**: `quick`

---

- [ ] T10. **Notifications & Alerts** — Desktop notifications on task events

  **What to do**:
  - Add `notify-rust` crate for desktop notifications
  - Notify on:
    - Task started (brief)
    - Task completed successfully (brief)
    - Task failed (prominent, with exit code)
    - Task crashing (alert)
  - Status bar shows: "3 running  1 failed"
  - Configurable: enable/disable notifications per task
  - Fallback: if notify-rust unavailable, just update status bar

  **Files**: `src/app.rs`, `src/task/runner.rs`, Cargo.toml
  **Category**: `unspecified-low`
  **Can Parallelize With**: T3

---

- [ ] T11. **Async GitHub + Tests** — Production hardening

  **What to do**:
  - Replace GitHub thread pool with proper async:
    - Use `reqwest`'s async client with small tokio runtime
    - Spawn a single background thread with tokio runtime
    - Send requests via that runtime, collect results via mpsc
  - Write unit tests:
    - `tests/detection_test.rs`: test auto-detection on mock project dirs
    - `tests/runner_test.rs`: test process lifecycle with echo/cat
    - `tests/log_test.rs`: test log parsing, file I/O
    - `tests/filter_test.rs`: test search filtering
  - Run tests: `cargo test`

  **Files**: `src/github.rs`, `tests/` directory, Cargo.toml
  **Category**: `unspecified-high`

---

- [ ] T12. **Granular Config + VCS Support** — Polish and extensibility

  **What to do**:
  - Per-integration enable/disable in config:
    ```toml
    [integrations]
    github = true
    docker = true
    tmux = true
    vcs = "git"  # or "auto"
    ```
  - Create `src/vcs/mod.rs` with Vcs trait:
    ```rust
    pub trait Vcs {
        fn detect(path: &Path) -> bool where Self: Sized;
        fn get_branch(path: &Path) -> Option<String>;
        fn is_dirty(path: &Path) -> bool;
        fn get_status(path: &Path) -> Option<VcsStatus>;
    }
    
    pub struct GitVcs;
    impl Vcs for GitVcs { ... }
    
    // Future: MercurialVcs, SvnVcs
    ```
  - Refactor `src/git.rs` to use Vcs trait
  - Config UI in settings overlay for integrations

  **Files**: `src/config.rs`, `src/vcs/mod.rs`, `src/git.rs`, `src/ui/settings_pane.rs`
  **Category**: `visual-engineering`

---

## Commit Strategy

| After Task | Message | Pre-commit |
|------------|---------|------------|
| T1 | `feat(task): add task auto-detection from project files` | `cargo build` |
| T2 | `feat(task): add process lifecycle (start/stop/restart)` | `cargo build` |
| T3 | `feat(task): add live log capture with real-time overlay` | `cargo build` |
| T4 | `feat(task): add log persistence and run history` | `cargo build` |
| T5 | `feat(task): add auto-restart and health checks` | `cargo build` |
| T6 | `feat(task): add task groups and dependency orchestration` | `cargo build` |
| T7 | `feat(task): add dashboard view for all running tasks` | `cargo build` |
| T8 | `perf: virtualize project list for 10k+ projects` | `cargo build` |
| T9 | `feat(task): add task templates and export/import` | `cargo build` |
| T10 | `feat(task): add desktop notifications on task events` | `cargo build` |
| T11 | `refactor: async GitHub, add automated tests` | `cargo test` |
| T12 | `feat: granular config, VCS abstraction trait, refactor git` | `cargo build && cargo test` |

---

## Success Criteria

### Verification Commands
```bash
cd /home/samouly/Projects/Rust/Aigis

# After each phase
cargo build
# Expected: exit code 0, no errors

# Phase T11+
cargo test
# Expected: all tests pass

# Integration test - Phase T2+
cargo run
# Start a task → verify status changes to Running
# Stop a task → verify status changes to Stopped

# Log test - Phase T3+
# Start a task with output → open log overlay → verify lines appear

# Performance - Phase T8
# Create 10000 test projects → verify smooth scrolling
```
