use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Write;
use std::sync::mpsc;
use std::time::SystemTime;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use portable_pty::CommandBuilder;

use crate::activity::CommitEvent;
use crate::config::Config;
use crate::docker::ContainerInfo;
use crate::github::GitHubInfo;
use crate::tmux_mod::TmuxSession;
use crate::project::{discover_projects, Project};
use crate::task::log;
use crate::task::{TaskDef, TaskInstance, TaskSource, TaskStatus};

#[derive(Debug, PartialEq)]
pub enum AppMode {
    Browse,
    Search,
    #[allow(dead_code)]
    Detail,
    Help,
    Activity,
    GitLog,
    Settings,
    LogView,
    History,
    Dashboard,
    LogDashboard,
    Explore,
    Terminal,
}

pub enum EventResult {
    Quit,
    Continue,
    Action(Action),
    Actions(Vec<Action>),
}

#[derive(Clone)]
pub enum Action {
    OpenEditor,
    OpenShell,
    OpenGitTool,
    OpenFile(std::path::PathBuf),
    DockerLogs,
    DockerRestart,
    DockerStop,
    TmuxAttach,
    TmuxKill,
    StartTask(String),
    StopTask(String),
    RestartTask(String),
    ActionsForSelected(Box<Action>),
}

impl Action {
    /// Returns true if this action can run WITHOUT suspending the TUI.
    pub fn is_background(&self) -> bool {
        match self {
            Action::ActionsForSelected(inner) => inner.is_background(),
            _ => matches!(self, Action::OpenEditor | Action::OpenShell | Action::OpenGitTool
                | Action::StartTask(_) | Action::StopTask(_) | Action::RestartTask(_)
                | Action::DockerLogs | Action::DockerRestart | Action::DockerStop
                | Action::TmuxAttach | Action::TmuxKill),
        }
    }
}

pub struct App {
    pub mode: AppMode,
    pub config: Config,
    pub no_integrations: bool,
    pub projects: Vec<Project>,
    pub selected_index: usize,
    pub search_query: String,
    pub filtered_indices: Vec<usize>,
    pub github_rx: mpsc::Receiver<(usize, Option<GitHubInfo>)>,
    pub github_completed: Vec<bool>,
    pub github_pending: usize,
    pub activity_events: Vec<CommitEvent>,
    pub containers: Vec<ContainerInfo>,
    pub tmux_sessions: Vec<TmuxSession>,
    pub git_log_lines: Vec<String>,
    pub git_log_scroll: usize,
    pub git_branch: Option<String>,
    pub git_staged: Vec<String>,
    pub git_unstaged: Vec<String>,
    pub git_untracked: Vec<String>,
    pub settings_selection: usize,
    pub settings_tab: usize,
    pub task_selected_index: usize,
    pub help_tab: usize,
    pub github_enabled: bool,
    pub docker_enabled: bool,
    pub tmux_enabled: bool,
    pub selection_mode: bool,
    pub selected_projects: HashSet<usize>,
    pub project_tasks: HashMap<String, Vec<TaskDef>>,
    pub running_tasks: HashMap<String, TaskInstance>,
    pub task_log_rx: Option<mpsc::Receiver<(String, u8, String)>>,
    pub task_log_tx: Option<mpsc::Sender<(String, u8, String)>>,
    pub port_rx: Option<mpsc::Receiver<(String, u16)>>,
    pub port_tx: Option<mpsc::Sender<(String, u16)>>,
    pub exit_code_rx: Option<mpsc::Receiver<(String, Option<i32>)>>,
    pub exit_code_tx: Option<mpsc::Sender<(String, Option<i32>)>>,
    pub log_viewing_task: Option<String>,
    pub log_viewing_project: Option<String>,
    pub log_scroll: usize,
    pub log_follow: bool,
    pub history_selected_index: usize,
    pub history_log_scroll: usize,
    pub log_dashboard_tab: usize,
    pub history_dashboard_tab: usize,
    pub explorer_state: Option<crate::ui::file_explorer::ExploreState>,
    pub term_output: VecDeque<(u8, String)>,
    pub term_cwd: Option<std::path::PathBuf>,
    pub term_scroll: usize,
    pub term_tx: std::sync::mpsc::Sender<(u8, String)>,
    pub term_rx: std::sync::mpsc::Receiver<(u8, String)>,
    pub term_stdin: Option<Box<dyn std::io::Write + Send>>,
    pub term_child: Option<Box<dyn portable_pty::Child + Send + Sync>>,
}

impl App {
    pub fn new(mut config: Config, no_integrations: bool) -> Self {
        if !config.settings.theme_preset.is_empty() {
            config.theme = crate::config::Theme::preset(&config.settings.theme_preset);
        }

        let max_depth = if config.settings.scan_depth > 0 {
            config.settings.scan_depth
        } else {
            3
        };
        let mut projects = discover_projects(&config.project_dirs, max_depth);
        for project in &mut projects {
            project.git_status = crate::git::get_git_status(&project.path);
        }

        let project_count = projects.len();
        let (github_tx, github_rx) = mpsc::channel();

        if !no_integrations {
            for (i, project) in projects.iter().enumerate() {
                let tx = github_tx.clone();
                let path = project.path.clone();
                std::thread::spawn(move || {
                    let info = crate::github::fetch_github_info(&path);
                    let _ = tx.send((i, info));
                });
            }
        }

        let activity_events = crate::activity::get_recent_commits(&projects, 10);
        let containers = if !no_integrations {
            crate::docker::get_containers()
        } else {
            Vec::new()
        };
        let tmux_sessions = if !no_integrations {
            crate::tmux_mod::list_sessions()
        } else {
            Vec::new()
        };

        let gi = !no_integrations && config.settings.github_enabled;
        let di = !no_integrations && config.settings.docker_enabled;
        let ti = !no_integrations && config.settings.tmux_enabled;

        let project_tasks = {
            let global_tasks = &config.global_tasks;
            let mut map = HashMap::new();
            for project in &projects {
                let tasks =
                    crate::task::merge::resolve_tasks(&project.path, global_tasks);
                map.insert(project.path.to_string_lossy().to_string(), tasks);
            }
            map
        };

        let (task_log_tx, task_log_rx) = mpsc::channel();
        let (port_tx, port_rx) = mpsc::channel();
        let (exit_code_tx, exit_code_rx) = mpsc::channel();
        let (term_tx, term_rx) = std::sync::mpsc::channel();

        // Restore previously running tasks from state file
        let saved_tasks = crate::task::runner::load_active_tasks();
        let mut running_tasks: HashMap<String, TaskInstance> = HashMap::new();
        for (task_key, saved) in &saved_tasks {
            if crate::task::runner::pid_is_alive(saved.pid) {
                let def = TaskDef::new(&saved.task_name, &saved.command, TaskSource::Global);
                let mut instance = TaskInstance::idle(def);
                instance.pid = Some(saved.pid);
                instance.status = TaskStatus::Running;
                instance.started_at = Some(SystemTime::now()); // approximate
                instance.log_follow = true;
                instance.log_scroll = 0;
                running_tasks.insert(task_key.clone(), instance);
            }
        }

        // Restore log buffers from saved log files
        for (task_key, instance) in &mut running_tasks {
            if let Some((proj, task_name)) = task_key.split_once(':') {
                let runs = log::list_runs(proj, task_name);
                if let Some(latest_log) = runs.first() {
                    let log_lines = log::read_log(latest_log);
                    for (_time, stream, text) in log_lines {
                        instance.log_buffer.push_back((std::time::SystemTime::now(),
                            if stream == "stderr" { 1u8 } else { 0u8 }, text));
                    }
                }
            }
        }

        Self {
            mode: AppMode::Browse,
            config,
            no_integrations,
            selected_index: 0,
            search_query: String::new(),
            filtered_indices: (0..project_count).collect(),
            projects,
            github_rx,
            github_completed: if no_integrations { vec![true; project_count] } else { vec![false; project_count] },
            github_pending: if no_integrations { 0 } else { project_count },
            activity_events,
            containers,
            tmux_sessions,
            git_log_lines: Vec::new(),
            git_log_scroll: 0,
            git_branch: None,
            git_staged: Vec::new(),
            git_unstaged: Vec::new(),
            git_untracked: Vec::new(),
            settings_selection: 0,
            settings_tab: 0,
            task_selected_index: 0,
            help_tab: 0,
            github_enabled: gi,
            docker_enabled: di,
            tmux_enabled: ti,
            selection_mode: false,
            selected_projects: HashSet::new(),
            project_tasks,
            running_tasks,
            task_log_rx: Some(task_log_rx),
            task_log_tx: Some(task_log_tx),
            port_rx: Some(port_rx),
            port_tx: Some(port_tx),
            exit_code_rx: Some(exit_code_rx),
            exit_code_tx: Some(exit_code_tx),
            log_viewing_task: None,
            log_viewing_project: None,
            log_scroll: 0,
            log_follow: true,
            history_selected_index: 0,
            history_log_scroll: 0,
            log_dashboard_tab: 0,
            history_dashboard_tab: 0,
            explorer_state: None,
            term_output: VecDeque::new(),
            term_cwd: None,
            term_scroll: 0,
            term_tx,
            term_rx,
            term_stdin: None,
            term_child: None,
        }
    }

    pub fn poll_github(&mut self) {
        if self.no_integrations {
            return;
        }
        while let Ok((index, info)) = self.github_rx.try_recv() {
            self.projects[index].github_info = info;
            self.github_completed[index] = true;
            self.github_pending = self.github_pending.saturating_sub(1);
        }
    }

    /// Detect naturally-exited children and update their task status.
    pub fn poll_exit_codes(&mut self) {
        for instance in self.running_tasks.values_mut() {
            if let Some(ref mut child) = instance.child
                && let Ok(Some(status)) = child.try_wait()
            {
                let code = status.code();
                instance.exit_code = code;
                instance.status = match code {
                    Some(0) => crate::task::TaskStatus::Stopped,
                    Some(c) => crate::task::TaskStatus::Failed(c),
                    None => crate::task::TaskStatus::Stopped,
                };
                instance.stopped_at = Some(std::time::SystemTime::now());
                instance.pid = None;
                instance.child = None;
            }
        }

        // Also drain exit code channel (legacy path)
        if let Some(ref rx) = self.exit_code_rx {
            while let Ok((task_key, code)) = rx.try_recv() {
                if let Some(instance) = self.running_tasks.get_mut(&task_key) {
                    instance.exit_code = code;
                    if let Some(c) = code {
                        instance.status = if c == 0 {
                            crate::task::TaskStatus::Stopped
                        } else {
                            crate::task::TaskStatus::Failed(c)
                        };
                    }
                    instance.stopped_at = Some(std::time::SystemTime::now());
                }
            }
        }
    }

    /// Drain port discoveries from background task stdout threads
    /// into the corresponding task instance port fields.
    pub fn poll_ports(&mut self) {
        if let Some(ref rx) = self.port_rx {
            while let Ok((task_key, port)) = rx.try_recv() {
                if let Some(instance) = self.running_tasks.get_mut(&task_key) {
                    instance.port = Some(port);
                }
            }
        }
    }

    /// Drain streaming terminal output from background command threads.
    pub fn poll_term_output(&mut self) {
        while let Ok((stream, line)) = self.term_rx.try_recv() {
            self.term_output.push_back((stream, line));
            while self.term_output.len() > 1000 {
                self.term_output.pop_front();
            }
        }
    }

    /// Drain log lines from background task threads into the corresponding
    /// task instance log buffers. Should be called each frame.
    pub fn poll_task_logs(&mut self) {
        if let Some(ref rx) = self.task_log_rx {
            while let Ok((task_key, stream, text)) = rx.try_recv() {
                if let Some(instance) = self.running_tasks.get_mut(&task_key) {
                    instance.log_buffer.push_back((SystemTime::now(), stream, text));
                    if instance.log_buffer.len() > 2000 {
                        instance.log_buffer.pop_front();
                    }
                }
            }
        }
    }

    /// Get the selected project's path as a string key.
    pub fn selected_project_key(&self) -> Option<String> {
        if self.filtered_indices.is_empty() {
            return None;
        }
        let real_idx = self.filtered_indices[self.selected_index];
        Some(self.projects[real_idx].path.to_string_lossy().to_string())
    }

    pub fn settings_tab_items(&self, tab: usize) -> usize {
        match tab {
            0 => 3,
            1 => 2,
            2 => 3,
            _ => 0,
        }
    }

    /// Get tasks for the selected project.
    #[allow(dead_code)]
    pub fn selected_tasks(&self) -> Vec<TaskDef> {
        if let Some(key) = self.selected_project_key() {
            self.project_tasks.get(&key).cloned().unwrap_or_default()
        } else {
            vec![]
        }
    }

    fn tasks_with_history(&self, project_key: &str) -> Vec<String> {
        self.project_tasks.get(project_key)
            .map(|tasks| {
                tasks.iter()
                    .filter(|t| !crate::task::history::load_history(project_key, &t.name).is_empty())
                    .map(|t| t.name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn handle_event(&mut self, key: KeyEvent) -> EventResult {
        if key.kind != KeyEventKind::Press {
            return EventResult::Continue;
        }

        // Ctrl+C quits — but NOT in terminal mode (forwarded to shell)
        if self.mode != AppMode::Terminal
            && key.code == KeyCode::Char('c')
            && key.modifiers.contains(KeyModifiers::CONTROL)
        {
            return EventResult::Quit;
        }

        match self.mode {
            AppMode::Help => self.handle_help_key(key),
            AppMode::Search => self.handle_search_key(key),
            AppMode::Activity => self.handle_activity_key(key),
            AppMode::GitLog => self.handle_git_log_key(key),
            AppMode::Settings => self.handle_settings_key(key),
            AppMode::LogView => self.handle_log_view_key(key),
            AppMode::History => self.handle_history_key(key),
            AppMode::Dashboard => self.handle_dashboard_key(key),
            AppMode::LogDashboard => self.handle_log_dashboard_key(key),
            AppMode::Terminal => self.handle_terminal_key(key),
            AppMode::Explore => self.handle_explore_key(key),
            _ => self.handle_browse_key(key),
        }
    }

    /// Rebuild `filtered_indices` from `search_query` using case-insensitive
    /// substring matching on project names. Also clamps `selected_index`.
    pub fn update_filter(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_indices = (0..self.projects.len()).collect();
        } else {
            let query = self.search_query.to_lowercase();
            self.filtered_indices = self
                .projects
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.name.to_lowercase().contains(&query)
                        || p.display_path.to_lowercase().contains(&query)
                })
                .map(|(i, _)| i)
                .collect();
        }

        // Clamp selected_index to stay within the filtered list
        if self.filtered_indices.is_empty() {
            self.selected_index = 0;
        } else if self.selected_index >= self.filtered_indices.len() {
            self.selected_index = self.filtered_indices.len() - 1;
        }
    }

    // ── Private helpers ──────────────────────────────────────────

    fn handle_help_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => {
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            KeyCode::Right | KeyCode::Tab => {
                let max_tab = if self.no_integrations { 3 } else { 4 };
                self.help_tab = (self.help_tab + 1) % (max_tab + 1);
                EventResult::Continue
            }
            KeyCode::Left => {
                let max_tab = if self.no_integrations { 3 } else { 4 };
                self.help_tab = if self.help_tab == 0 { max_tab } else { self.help_tab - 1 };
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_search_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Esc => {
                self.search_query.clear();
                self.update_filter();
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            KeyCode::Enter => {
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.update_filter();
                EventResult::Continue
            }
            KeyCode::Char(c) => {
                self.search_query.push(c);
                self.update_filter();
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_activity_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Tab | KeyCode::Esc => {
                self.mode = if key.code == KeyCode::Tab {
                    AppMode::Dashboard
                } else {
                    AppMode::Browse
                };
                EventResult::Continue
            }
            KeyCode::Char('q') => EventResult::Quit,
            _ => EventResult::Continue,
        }
    }

    fn handle_git_log_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Up => {
                self.git_log_scroll = self.git_log_scroll.saturating_sub(1);
                EventResult::Continue
            }
            KeyCode::Down => {
                self.git_log_scroll = self.git_log_scroll.saturating_add(1);
                EventResult::Continue
            }
            KeyCode::Esc | KeyCode::Char('q') => {
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_settings_key(&mut self, key: KeyEvent) -> EventResult {
        const SORT_OPTIONS: &[&str] = &["modified", "name", "branch"];

        match key.code {
            KeyCode::Up => {
                let count = self.settings_tab_items(self.settings_tab);
                self.settings_selection = if count == 0 {
                    0
                } else if self.settings_selection == 0 {
                    count.saturating_sub(1)
                } else {
                    self.settings_selection - 1
                };
                EventResult::Continue
            }
            KeyCode::Down => {
                let count = self.settings_tab_items(self.settings_tab);
                self.settings_selection = if count == 0 {
                    0
                } else {
                    (self.settings_selection + 1) % count
                };
                EventResult::Continue
            }
            KeyCode::Tab => {
                self.settings_tab = (self.settings_tab + 1) % 3;
                self.settings_selection = 0;
                EventResult::Continue
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if self.settings_tab == 0 {
                    match self.settings_selection {
                        0 => self.github_enabled = !self.github_enabled,
                        1 => self.docker_enabled = !self.docker_enabled,
                        2 => self.tmux_enabled = !self.tmux_enabled,
                        _ => {}
                    }
                }
                EventResult::Continue
            }
            KeyCode::Right => {
                if self.settings_tab == 0 {
                    self.settings_tab = (self.settings_tab + 1) % 3;
                    self.settings_selection = 0;
                } else {
                    match self.settings_tab {
                        1 => match self.settings_selection {
                            0 => {
                                let current = self.config.settings.scan_depth.clamp(1, 5);
                                self.config.settings.scan_depth = if current >= 5 { 1 } else { current + 1 };
                            }
                            1 => {
                                let current = self.config.settings.sort_by.as_str();
                                let pos = SORT_OPTIONS.iter().position(|&s| s == current).unwrap_or(0);
                                self.config.settings.sort_by = SORT_OPTIONS[(pos + 1) % SORT_OPTIONS.len()].to_string();
                            }
                            _ => {}
                        },
                        2 => match self.settings_selection {
                            0 => {
                                let current = self.config.settings.theme_preset.as_str();
                                let pos = crate::config::THEME_PRESETS
                                    .iter()
                                    .position(|&s| s == current)
                                    .unwrap_or(0);
                                let next = crate::config::THEME_PRESETS
                                    [(pos + 1) % crate::config::THEME_PRESETS.len()];
                                self.config.settings.theme_preset = next.to_string();
                                self.config.theme = crate::config::Theme::preset(next);
                            }
                            1 => {
                                const BORDER_OPTIONS: &[&str] = &["rounded", "single", "double", "dots", "dashes"];
                                let current = self.config.theme.border_style.as_str();
                                let pos = BORDER_OPTIONS.iter().position(|&s| s == current).unwrap_or(0);
                                self.config.theme.border_style = BORDER_OPTIONS[(pos + 1) % BORDER_OPTIONS.len()].to_string();
                            }
                            2 => {
                                const CORNER_OPTIONS: &[&str] = &["rounded", "sharp", "plus"];
                                let current = self.config.theme.corner_style.as_str();
                                let pos = CORNER_OPTIONS.iter().position(|&s| s == current).unwrap_or(0);
                                self.config.theme.corner_style = CORNER_OPTIONS[(pos + 1) % CORNER_OPTIONS.len()].to_string();
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
                EventResult::Continue
            }
            KeyCode::Left => {
                if self.settings_tab == 0 {
                    self.settings_tab = 2;
                    self.settings_selection = 0;
                } else {
                    match self.settings_tab {
                        1 => match self.settings_selection {
                            0 => {
                                let current = self.config.settings.scan_depth.clamp(1, 5);
                                self.config.settings.scan_depth = if current <= 1 { 5 } else { current - 1 };
                            }
                            1 => {
                                let current = self.config.settings.sort_by.as_str();
                                let pos = SORT_OPTIONS.iter().position(|&s| s == current).unwrap_or(0);
                                let prev = if pos == 0 { SORT_OPTIONS.len() - 1 } else { pos - 1 };
                                self.config.settings.sort_by = SORT_OPTIONS[prev].to_string();
                            }
                            _ => {}
                        },
                        2 => match self.settings_selection {
                            0 => {
                                let current = self.config.settings.theme_preset.as_str();
                                let pos = crate::config::THEME_PRESETS
                                    .iter()
                                    .position(|&s| s == current)
                                    .unwrap_or(0);
                                let len = crate::config::THEME_PRESETS.len();
                                let prev = if pos == 0 { len - 1 } else { pos - 1 };
                                let prev_name = crate::config::THEME_PRESETS[prev];
                                self.config.settings.theme_preset = prev_name.to_string();
                                self.config.theme = crate::config::Theme::preset(prev_name);
                            }
                            1 => {
                                const BORDER_OPTIONS: &[&str] = &["rounded", "single", "double", "dots", "dashes"];
                                let current = self.config.theme.border_style.as_str();
                                let pos = BORDER_OPTIONS.iter().position(|&s| s == current).unwrap_or(0);
                                let len = BORDER_OPTIONS.len();
                                let prev = if pos == 0 { len - 1 } else { pos - 1 };
                                self.config.theme.border_style = BORDER_OPTIONS[prev].to_string();
                            }
                            2 => {
                                const CORNER_OPTIONS: &[&str] = &["rounded", "sharp", "plus"];
                                let current = self.config.theme.corner_style.as_str();
                                let pos = CORNER_OPTIONS.iter().position(|&s| s == current).unwrap_or(0);
                                let len = CORNER_OPTIONS.len();
                                let prev = if pos == 0 { len - 1 } else { pos - 1 };
                                self.config.theme.corner_style = CORNER_OPTIONS[prev].to_string();
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
                EventResult::Continue
            }
            KeyCode::Esc => {
                let _ = crate::config::save_config(&self.config);
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_history_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.mode = AppMode::Browse;
                self.log_viewing_task = None;
                self.log_viewing_project = None;
                self.history_selected_index = 0;
                self.history_log_scroll = 0;
                EventResult::Continue
            }
            KeyCode::Right | KeyCode::Tab => {
                if let Some(proj) = &self.log_viewing_project.clone() {
                    let tasks_with_history = self.tasks_with_history(proj);
                    if !tasks_with_history.is_empty() {
                        let current_idx = tasks_with_history.iter()
                            .position(|t| Some(t) == self.log_viewing_task.as_ref())
                            .unwrap_or(0);
                        let next_idx = (current_idx + 1) % tasks_with_history.len();
                        self.log_viewing_task = Some(tasks_with_history[next_idx].clone());
                        self.history_dashboard_tab = next_idx;
                        self.history_selected_index = 0;
                        self.history_log_scroll = 0;
                    }
                }
                EventResult::Continue
            }
            KeyCode::Left => {
                if let Some(proj) = &self.log_viewing_project.clone() {
                    let tasks_with_history = self.tasks_with_history(proj);
                    if !tasks_with_history.is_empty() {
                        let current_idx = tasks_with_history.iter()
                            .position(|t| Some(t) == self.log_viewing_task.as_ref())
                            .unwrap_or(0);
                        let prev_idx = if current_idx == 0 {
                            tasks_with_history.len() - 1
                        } else {
                            current_idx - 1
                        };
                        self.log_viewing_task = Some(tasks_with_history[prev_idx].clone());
                        self.history_dashboard_tab = prev_idx;
                        self.history_selected_index = 0;
                        self.history_log_scroll = 0;
                    }
                }
                EventResult::Continue
            }
            KeyCode::Up => {
                self.history_selected_index = self.history_selected_index.saturating_sub(1);
                self.history_log_scroll = 0;
                EventResult::Continue
            }
            KeyCode::Down => {
                if let (Some(proj), Some(task_name)) =
                    (&self.log_viewing_project.clone(), &self.log_viewing_task.clone())
                {
                    let runs = crate::task::history::load_history(proj, task_name);
                    if !runs.is_empty() {
                        self.history_selected_index =
                            (self.history_selected_index + 1).min(runs.len() - 1);
                    }
                }
                self.history_log_scroll = 0;
                EventResult::Continue
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.history_log_scroll = self.history_log_scroll.saturating_sub(5);
                EventResult::Continue
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.history_log_scroll += 5;
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_log_view_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.mode = AppMode::Browse;
                self.log_viewing_task = None;
                self.log_viewing_project = None;
                EventResult::Continue
            }
            KeyCode::Up => {
                self.log_follow = false;
                self.log_scroll = self.log_scroll.saturating_add(1);
                EventResult::Continue
            }
            KeyCode::Down => {
                self.log_follow = false;
                self.log_scroll = self.log_scroll.saturating_sub(1);
                EventResult::Continue
            }
            KeyCode::Char('f') => {
                self.log_follow = !self.log_follow;
                if self.log_follow {
                    self.log_scroll = 0;
                }
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_dashboard_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Tab | KeyCode::Esc => { self.mode = AppMode::Browse; EventResult::Continue }
            KeyCode::Char('q') => EventResult::Quit,
            KeyCode::Char('s') => {
                if let Some(task_key) = self.running_tasks.keys().next().cloned() {
                    let _ = task_key;
                }
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn handle_log_dashboard_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.log_viewing_project = None;
                self.log_viewing_task = None;
                self.log_scroll = 0;
                self.log_follow = true;
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            KeyCode::Right | KeyCode::Tab => {
                if let Some(proj) = &self.log_viewing_project {
                    let running: Vec<&String> = self.running_tasks.keys()
                        .filter(|k| k.starts_with(&format!("{}:", proj)))
                        .collect();
                    if !running.is_empty() {
                        self.log_dashboard_tab = (self.log_dashboard_tab + 1) % running.len();
                        self.log_scroll = 0;
                    }
                }
                EventResult::Continue
            }
            KeyCode::Left => {
                if let Some(proj) = &self.log_viewing_project {
                    let running: Vec<&String> = self.running_tasks.keys()
                        .filter(|k| k.starts_with(&format!("{}:", proj)))
                        .collect();
                    if !running.is_empty() {
                        self.log_dashboard_tab = if self.log_dashboard_tab == 0 {
                            running.len() - 1
                        } else {
                            self.log_dashboard_tab - 1
                        };
                        self.log_scroll = 0;
                    }
                }
                EventResult::Continue
            }
            KeyCode::Up => { self.log_scroll = self.log_scroll.saturating_sub(1); EventResult::Continue }
            KeyCode::Down => { self.log_scroll = self.log_scroll.saturating_add(1); EventResult::Continue }
            KeyCode::Char('f') => { EventResult::Continue }
            _ => EventResult::Continue,
        }
    }

    fn handle_terminal_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            // Esc/q exits terminal mode and closes the PTY (kills the shell)
            KeyCode::Esc | KeyCode::Char('q') => {
                self.term_stdin.take();
                if let Some(mut child) = self.term_child.take() {
                    let _ = child.kill();
                }
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            // Forward Enter → newline
            KeyCode::Enter => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = writeln!(stdin);
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Forward Backspace → DEL (0x7f)
            KeyCode::Backspace => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x7f");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Forward Tab
            KeyCode::Tab => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\t");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Ctrl+C → SIGINT (0x03)
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x03");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Ctrl+D → EOF (0x04)
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x04");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Ctrl+Z → suspend (0x1a)
            KeyCode::Char('z') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1a");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Other Ctrl+letter → control character
            KeyCode::Char(c) if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let code = (c as u8) & 0x1f;
                    let _ = write!(stdin, "{}", code as char);
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Regular character → write to PTY
            KeyCode::Char(c) => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "{}", c);
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Arrow keys → escape sequences
            KeyCode::Up => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[A");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::Down => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[B");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::Right => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[C");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::Left => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[D");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::Home => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[H");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::End => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[F");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::PageUp => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[5~");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::PageDown => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[6~");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            KeyCode::Delete => {
                if let Some(ref mut stdin) = self.term_stdin {
                    let _ = write!(stdin, "\x1b[3~");
                    let _ = stdin.flush();
                }
                EventResult::Continue
            }
            // Ignore other keys
            _ => EventResult::Continue,
        }
    }

    fn handle_explore_key(&mut self, key: KeyEvent) -> EventResult {
        // If in search mode within explorer, handle search input first
        if let Some(ref mut state) = self.explorer_state
            && state.searching {
                match key.code {
                    KeyCode::Esc => {
                        state.searching = false;
                        state.search_query.clear();
                        state.update_filter();
                        return EventResult::Continue;
                    }
                    KeyCode::Enter => {
                        state.searching = false;
                        return EventResult::Continue;
                    }
                    KeyCode::Backspace => {
                        state.search_query.pop();
                        state.update_filter();
                        return EventResult::Continue;
                    }
                    KeyCode::Char(c) => {
                        state.search_query.push(c);
                        state.update_filter();
                        return EventResult::Continue;
                    }
                    _ => return EventResult::Continue,
                }
            }

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.explorer_state = None;
                self.mode = AppMode::Browse;
                EventResult::Continue
            }
            KeyCode::Up => {
                if let Some(ref mut state) = self.explorer_state {
                    state.selected = state.selected.saturating_sub(1);
                }
                EventResult::Continue
            }
            KeyCode::Down => {
                if let Some(ref mut state) = self.explorer_state {
                    let count = state.filtered_entries.len();
                    if count > 0 {
                        state.selected = (state.selected + 1).min(count - 1);
                    }
                }
                EventResult::Continue
            }
            KeyCode::Enter => {
                if let Some(ref mut state) = self.explorer_state
                    && let Some(&entry_idx) = state.filtered_entries.get(state.selected)
                    && let Some(entry) = state.entries.get(entry_idx)
                {
                    if entry.is_dir {
                        let dir_path = entry.path.clone();
                        let dir_depth = entry.depth;
                        if state.open_dirs.contains(&dir_path) {
                            state.collapse_dir(&dir_path, dir_depth);
                        } else {
                            let depth = dir_depth + 1;
                            state.load_children(Some(&dir_path), depth);
                            state.open_dirs.insert(dir_path);
                            state.update_filter();
                        }
                    } else {
                        let file = std::fs::File::open(&entry.path).ok();
                        let reader = file.map(std::io::BufReader::new);
                        state.preview_lines = reader.map(|r| {
                            std::io::BufRead::lines(r).map_while(Result::ok).take(200).collect()
                        }).unwrap_or_default();
                    }
                }
                EventResult::Continue
            }
            KeyCode::Char('o') => {
                if let Some(ref state) = self.explorer_state
                    && let Some(&entry_idx) = state.filtered_entries.get(state.selected)
                        && let Some(entry) = state.entries.get(entry_idx)
                            && !entry.is_dir {
                                let path = entry.path.clone();
                                return EventResult::Action(Action::OpenFile(path));
                            }
                EventResult::Continue
            }
            KeyCode::Char('/') => {
                if let Some(ref mut state) = self.explorer_state {
                    state.searching = true;
                    state.search_query.clear();
                }
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }

    fn start_task_with_deps(&self, task_name: &str, depth: usize) -> Vec<Action> {
        if depth > 5 { return vec![]; }
        if let Some(key) = self.selected_project_key()
            && let Some(tasks) = self.project_tasks.get(&key)
            && let Some(task) = tasks.iter().find(|t| t.name == task_name)
        {
            let mut actions = vec![];
            for dep in &task.depends_on {
                actions.extend(self.start_task_with_deps(dep, depth + 1));
            }
            actions.push(Action::StartTask(task_name.to_string()));
            return actions;
        }
        vec![]
    }

    fn handle_browse_key(&mut self, key: KeyEvent) -> EventResult {
        // ── Toggle selection mode with v ────────────────────
        if key.code == KeyCode::Char('v') && !self.selection_mode {
            self.selection_mode = true;
            return EventResult::Continue;
        }

        // ── Selection mode (visual mode) ────────────────────────
        if self.selection_mode {
            match key.code {
                KeyCode::Char('v') | KeyCode::Esc => {
                    self.selection_mode = false;
                    self.selected_projects.clear();
                    return EventResult::Continue;
                }
                KeyCode::Char(' ') => {
                    if self.selected_index < self.filtered_indices.len() {
                        let real_idx = self.filtered_indices[self.selected_index];
                        if self.selected_projects.contains(&real_idx) {
                            self.selected_projects.remove(&real_idx);
                        } else {
                            self.selected_projects.insert(real_idx);
                        }
                    }
                    return EventResult::Continue;
                }
                // ── Bulk actions across all selected projects ──
                KeyCode::Char('o') | KeyCode::Enter if !self.selected_projects.is_empty() => {
                    self.selection_mode = false;
                    return EventResult::Action(Action::ActionsForSelected(Box::new(Action::OpenEditor)));
                }
                KeyCode::Char('s') if !self.selected_projects.is_empty() => {
                    self.selection_mode = false;
                    let mut actions = vec![];
                    for &real_idx in &self.selected_projects {
                        let key = self.projects[real_idx].path.to_string_lossy().to_string();
                        if let Some(tasks) = self.project_tasks.get(&key)
                            && let Some(task) = tasks.get(self.task_selected_index.min(tasks.len().saturating_sub(1)))
                        {
                            actions.extend(self.start_task_with_deps(&task.name, 0));
                        }
                    }
                    return EventResult::Actions(actions);
                }
                KeyCode::Char('S') if !self.selected_projects.is_empty() => {
                    self.selection_mode = false;
                    let mut actions = vec![];
                    for &real_idx in &self.selected_projects {
                        let key = self.projects[real_idx].path.to_string_lossy().to_string();
                        if let Some(tasks) = self.project_tasks.get(&key)
                            && let Some(task) = tasks.get(self.task_selected_index.min(tasks.len().saturating_sub(1)))
                        {
                            actions.push(Action::StopTask(task.name.clone()));
                        }
                    }
                    return EventResult::Actions(actions);
                }
                KeyCode::Char('r') if !self.selected_projects.is_empty() => {
                    self.selection_mode = false;
                    let mut actions = vec![];
                    for &real_idx in &self.selected_projects {
                        let key = self.projects[real_idx].path.to_string_lossy().to_string();
                        if let Some(tasks) = self.project_tasks.get(&key)
                            && let Some(task) = tasks.get(self.task_selected_index.min(tasks.len().saturating_sub(1)))
                        {
                            actions.push(Action::RestartTask(task.name.clone()));
                        }
                    }
                    return EventResult::Actions(actions);
                }
                _ => {
                    self.selection_mode = false;
                    self.selected_projects.clear();
                }
            }
        }

        match key.code {
            KeyCode::Tab => {
                self.mode = AppMode::Activity;
                EventResult::Continue
            }
            KeyCode::Char('q') => EventResult::Quit,
            KeyCode::Char('?') => {
                self.mode = AppMode::Help;
                EventResult::Continue
            }
            KeyCode::Char('/') => {
                self.mode = AppMode::Search;
                EventResult::Continue
            }
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.mode = AppMode::Dashboard;
                EventResult::Continue
            }
            KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::TmuxAttach)
            }
            KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::TmuxKill)
            }
            KeyCode::Char('o') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenShell)
            }
            KeyCode::Char('o') | KeyCode::Enter => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenEditor)
            }
            KeyCode::Char('s') => {
                if self.filtered_indices.is_empty() { return EventResult::Continue; }
                let task_name = {
                    if let Some(key) = self.selected_project_key()
                        && let Some(tasks) = self.project_tasks.get(&key)
                        && self.task_selected_index < tasks.len()
                    {
                        tasks[self.task_selected_index].name.clone()
                    } else { return EventResult::Continue; }
                };
                EventResult::Actions(self.start_task_with_deps(&task_name, 0))
            }
            KeyCode::Char('S') => {
                if self.filtered_indices.is_empty() { return EventResult::Continue; }
                if let Some(key) = self.selected_project_key()
                    && let Some(tasks) = self.project_tasks.get(&key)
                    && self.task_selected_index < tasks.len()
                {
                    return EventResult::Action(Action::StopTask(tasks[self.task_selected_index].name.clone()));
                }
                EventResult::Continue
            }
            KeyCode::Char('r') => {
                if self.filtered_indices.is_empty() { return EventResult::Continue; }
                if let Some(key) = self.selected_project_key()
                    && let Some(tasks) = self.project_tasks.get(&key)
                    && self.task_selected_index < tasks.len()
                {
                    return EventResult::Action(Action::RestartTask(tasks[self.task_selected_index].name.clone()));
                }
                EventResult::Continue
            }
            KeyCode::Char('L') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenGitTool)
            }
            KeyCode::Char('l') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                if let Some(proj_key) = self.selected_project_key() {
                    self.log_viewing_project = Some(proj_key);
                    self.log_viewing_task = None;
                    self.log_dashboard_tab = 0;
                    self.log_scroll = 0;
                    self.log_follow = true;
                    self.mode = AppMode::LogDashboard;
                }
                EventResult::Continue
            }
            KeyCode::Char('g') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                let real_index = self.filtered_indices[self.selected_index];
                let project = &self.projects[real_index];
                let path = &project.path;
                self.git_branch = crate::actions::get_git_branch(path);
                self.git_staged = crate::actions::get_staged_files(path);
                self.git_unstaged = crate::actions::get_unstaged_files(path);
                self.git_untracked = crate::actions::get_untracked_files(path);
                self.git_log_lines = crate::actions::get_git_log_lines(path, 30);
                self.git_log_scroll = 0;
                self.mode = AppMode::GitLog;
                EventResult::Continue
            }
            KeyCode::Char('`') => {
                self.term_output.clear();
                self.term_cwd = self.selected_project_key().map(|key| key.into());
                let shell = std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string());
                let cwd = self.term_cwd.clone().unwrap_or_else(|| std::path::PathBuf::from("."));

                let pty_system = portable_pty::native_pty_system();
                match pty_system.openpty(portable_pty::PtySize {
                    rows: 24,
                    cols: 80,
                    pixel_width: 0,
                    pixel_height: 0,
                }) {
                    Ok(pair) => {
                        let mut cmd = CommandBuilder::new(&shell);
                        cmd.cwd(cwd.as_os_str());
                        match pair.slave.spawn_command(cmd) {
                            Ok(child) => {
                                self.term_child = Some(child);
                            }
                            Err(e) => {
                                let _ = self.term_tx.send((1, format!("PTY spawn error: {}", e)));
                            }
                        }

                        match pair.master.take_writer() {
                            Ok(writer) => {
                                self.term_stdin = Some(writer);
                            }
                            Err(e) => {
                                let _ = self.term_tx.send((1, format!("PTY writer error: {}", e)));
                            }
                        }

                        if let Ok(reader) = pair.master.try_clone_reader() {
                            let tx = self.term_tx.clone();
                            std::thread::spawn(move || {
                                use std::io::Read;
                                let mut buf = [0u8; 4096];
                                let mut r: Box<dyn std::io::Read + Send> = reader;
                                while let Ok(n) = r.read(&mut buf) {
                                    if n == 0 { break; }
                                    // Strip ANSI escape sequences for clean display
                                    let cleaned = strip_ansi_escapes::strip(&buf[..n]);
                                    let text = String::from_utf8_lossy(&cleaned).to_string();
                                    for line in text.split('\n') {
                                        if tx.send((0, line.to_string())).is_err() { return; }
                                    }
                                }
                            });
                        }
                    }
                    Err(e) => {
                        let _ = self.term_tx.send((1, format!("PTY error: {}", e)));
                    }
                }

                self.mode = AppMode::Terminal;
                EventResult::Continue
            }
            KeyCode::Char('h') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                if let Some(key) = self.selected_project_key() {
                    self.log_viewing_project = Some(key.clone());
                    let tasks_with_history = self.tasks_with_history(&key);
                    if !tasks_with_history.is_empty() {
                        self.log_viewing_task = Some(tasks_with_history[0].clone());
                    } else {
                        self.log_viewing_task = None;
                    }
                    self.history_dashboard_tab = 0;
                    self.history_selected_index = 0;
                    self.history_log_scroll = 0;
                    self.mode = AppMode::History;
                }
                EventResult::Continue
            }
            KeyCode::F(2) => {
                self.settings_selection = 0;
                self.settings_tab = 0;
                self.mode = AppMode::Settings;
                EventResult::Continue
            }
            KeyCode::Right => {
                if let Some(key) = self.selected_project_key()
                    && let Some(tasks) = self.project_tasks.get(&key)
                    && !tasks.is_empty()
                {
                    self.task_selected_index = (self.task_selected_index + 1) % tasks.len();
                }
                EventResult::Continue
            }
            KeyCode::Left => {
                if let Some(key) = self.selected_project_key()
                    && let Some(tasks) = self.project_tasks.get(&key)
                    && !tasks.is_empty()
                {
                    self.task_selected_index = self.task_selected_index.saturating_sub(1);
                }
                EventResult::Continue
            }
            KeyCode::Up => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                if self.selected_index == 0 {
                    self.selected_index = self.filtered_indices.len() - 1;
                } else {
                    self.selected_index = self.selected_index.saturating_sub(1);
                }
                self.task_selected_index = 0;
                EventResult::Continue
            }
            KeyCode::Down => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                self.selected_index = (self.selected_index + 1) % self.filtered_indices.len();
                self.task_selected_index = 0;
                EventResult::Continue
            }
            KeyCode::Char('e') => {
                if self.filtered_indices.is_empty() { return EventResult::Continue; }
                if let Some(key) = self.selected_project_key() {
                    let path: std::path::PathBuf = key.into();
                    self.explorer_state = Some(crate::ui::file_explorer::ExploreState::new(path));
                    self.mode = AppMode::Explore;
                }
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }
}
