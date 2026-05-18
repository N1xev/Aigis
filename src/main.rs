use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;

use clap::Parser;
use crossterm::{
    cursor::Show,
    event::{
        DisableMouseCapture, EnableMouseCapture, MouseButton, MouseEventKind,
    },
    terminal::{disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

#[allow(unused_imports)]
use aigis::{actions, activity, app, config, docker, git, github, project, session, task, tmux_mod, ui};

#[derive(Parser)]
#[command(name = "Aigis", version, about = "Terminal Dev Project Hub")]
struct Cli {
    /// Custom project directory (overrides config)
    #[arg(short, long)]
    path: Option<PathBuf>,

    /// Custom config file path
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Disable GitHub, Docker, and tmux integrations
    #[arg(long)]
    no_integrations: bool,

    /// Restore previous session state
    #[arg(long)]
    restore: bool,
}

fn main() -> std::io::Result<()> {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = restore_terminal();
        original_hook(panic);
    }));

    // Parse CLI args and load config
    let cli = Cli::parse();
    let mut cfg = config::load_config(cli.config);

    // Override project dirs if --path was given
    if let Some(path) = cli.path {
        cfg.project_dirs = vec![path.to_string_lossy().to_string()];
    }

    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    stdout().execute(EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    let mut app = app::App::new(cfg, cli.no_integrations);

    if cli.restore {
        let session = session::load_session();
        if !session.filtered_indices.is_empty() {
            app.filtered_indices = session.filtered_indices;
        }
        if session.selected_index < app.filtered_indices.len() {
            app.selected_index = session.selected_index;
        }
        if !session.search_query.is_empty() {
            app.search_query = session.search_query;
            app.update_filter();
        }
        app.task_selected_index = session.task_selected_index;
        app.settings_selection = session.settings_selection;
        if !session.term_input.is_empty() {
            app.term_input = session.term_input;
        }
    }

    let result = run(&mut terminal, &mut app);

    restore_terminal()?;

    if let Err(e) = result {
        eprintln!("Error: {e}");
    }

    Ok(())
}

fn run(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    app: &mut app::App,
) -> std::io::Result<()> {
    loop {
        app.poll_github();
        app.poll_task_logs();
        app.poll_ports();
        app.poll_term_output();
        app.poll_exit_codes();
        terminal.draw(|f| ui::render(app, f))?;

        if crossterm::event::poll(Duration::from_millis(250))? {
            let event = crossterm::event::read()?;
            match event {
                crossterm::event::Event::Key(key) => {
                    match app.handle_event(key) {
                        app::EventResult::Quit => {
                            // Save session before quit
                            let term_input_truncated = {
                                let mut s = app.term_input.clone();
                                s.truncate(100);
                                s
                            };
                            let session_state = session::SessionState {
                                selected_index: app.selected_index,
                                filtered_indices: app.filtered_indices.clone(),
                                mode: format!("{:?}", app.mode),
                                search_query: app.search_query.clone(),
                                task_selected_index: app.task_selected_index,
                                history_selected_index: app.history_selected_index,
                                history_log_scroll: app.history_log_scroll,
                                log_dashboard_tab: app.log_dashboard_tab,
                                log_scroll: app.log_scroll,
                                settings_selection: app.settings_selection,
                                term_input: term_input_truncated,
                            };
                            session::save_session(&session_state);
                            break Ok(());
                        }
                        app::EventResult::Continue => {}
                        app::EventResult::Action(action) => {
                            match &action {
                                app::Action::ActionsForSelected(inner) => {
                                    let selected: Vec<usize> = app.selected_projects.iter().copied().collect();
                                    let needs_terminal = !inner.is_background();
                                    if needs_terminal {
                                        restore_terminal()?;
                                    }
                                    for &real_idx in &selected {
                                        if let Some(pos) = app.filtered_indices.iter().position(|&i| i == real_idx) {
                                            let prev = app.selected_index;
                                            app.selected_index = pos;
                                            dispatch_action(inner, app);
                                            app.selected_index = prev;
                                        }
                                    }
                                    if needs_terminal {
                                        reinit_terminal(terminal)?;
                                    }
                                    app.selected_projects.clear();
                                }
                                _ => {
                                    if action.is_background() {
                                        dispatch_action(&action, app);
                                    } else {
                                        restore_terminal()?;
                                        dispatch_action(&action, app);
                                        reinit_terminal(terminal)?;
                                    }
                                }
                            }
                        }
                        app::EventResult::Actions(actions) => {
                            if !app.selected_projects.is_empty() {
                                let selected: Vec<usize> = app.selected_projects.iter().copied().collect();
                                app.selected_projects.clear();
                                let needs_terminal = actions.iter().any(|a| !a.is_background());
                                if needs_terminal { restore_terminal()?; }
                                for &real_idx in &selected {
                                    if let Some(pos) = app.filtered_indices.iter().position(|&i| i == real_idx) {
                                        let prev = app.selected_index;
                                        app.selected_index = pos;
                                        for action in &actions {
                                            dispatch_action(action, app);
                                        }
                                        app.selected_index = prev;
                                    }
                                }
                                if needs_terminal { reinit_terminal(terminal)?; }
                            } else {
                                let needs_terminal = actions.iter().any(|a| !a.is_background());
                                if needs_terminal { restore_terminal()?; }
                                for action in &actions { dispatch_action(action, app); }
                                if needs_terminal { reinit_terminal(terminal)?; }
                            }
                        }
                    }
                }
                crossterm::event::Event::Mouse(mouse_event) => {
                    if mouse_event.kind
                        == MouseEventKind::Down(MouseButton::Left)
                    {
                        let row = mouse_event.row;
                        let col = mouse_event.column;

                        // ── Status bar clicks ────────────────────────
                        let (_, term_height) =
                            size().unwrap_or((80, 24));
                            if row == term_height.saturating_sub(1) {
                                if col < 12 {
                                    app.mode = app::AppMode::Search;
                                    app.search_query.clear();
                                    app.update_filter();
                                } else if col < 22
                                    && !app.filtered_indices.is_empty()
                                {
                                    let real_idx = app.filtered_indices
                                        [app.selected_index];
                                    let path =
                                        app.projects[real_idx].path.clone();
                                    restore_terminal()?;
                                    actions::open_in_editor(
                                        &path,
                                        &app.config.editor,
                                    );
                                    reinit_terminal(terminal)?;
                                } else if col < 32
                                    && !app.filtered_indices.is_empty()
                                {
                                    // [s] start — dispatch StartTask for first idle task
                                    let key = app.selected_project_key();
                                    let _ = key.and_then(|k| {
                                        app.project_tasks.get(&k).and_then(|tasks| {
                                            for task in tasks {
                                                let task_key = format!("{}:{}", k, task.name);
                                                if !app.running_tasks.contains_key(&task_key) {
                                                    let proj_path = app.projects[app.filtered_indices[app.selected_index]].path.clone();
                                                    restore_terminal().ok()?;
                                                    let tx = app.task_log_tx.clone().expect("task_log_tx initialized");
                                                    let pt = app.port_tx.clone().expect("port_tx initialized");
                                                    let et = app.exit_code_tx.clone().expect("exit_code_tx initialized");
                                                    if let Ok(instance) = task::runner::start_task(
                                                         task, &proj_path, &task_key, tx, pt, et,
                                                     ) {
                                                         app.running_tasks.insert(task_key, instance);
                                                         task::runner::sync_running_tasks_state(&app.running_tasks);
                                                     }
                                                    reinit_terminal(terminal).ok()?;
                                                    return Some(());
                                                }
                                            }
                                            None
                                        })
                                    });
                                } else if col < 42
                                    && !app.filtered_indices.is_empty()
                                {
                                    // [x] stop — stop first running task
                                    let key = app.selected_project_key();
                                    let _ = key.and_then(|k| {
                                        app.project_tasks.get(&k).and_then(|tasks| {
                                            for task in tasks {
                                                let task_key = format!("{}:{}", k, task.name);
                                                if app.running_tasks.contains_key(&task_key) {
                                                     restore_terminal().ok()?;
                                                     if let Some(mut inst) = app.running_tasks.remove(&task_key) {
                                                         let _ = task::runner::stop_task(&mut inst);
                                                     }
                                                     task::runner::sync_running_tasks_state(&app.running_tasks);
                                                     reinit_terminal(terminal).ok()?;
                                                     return Some(());
                                                 }
                                            }
                                            None
                                        })
                                    });
                                } else if col < 54
                                    && !app.filtered_indices.is_empty()
                                {
                                    // [r] restart — restart first running task
                                    let key = app.selected_project_key();
                                    let _ = key.and_then(|k| {
                                        app.project_tasks.get(&k).and_then(|tasks| {
                                            for task in tasks {
                                                let task_key = format!("{}:{}", k, task.name);
                                                if app.running_tasks.contains_key(&task_key) {
                                                    let proj_path = app.projects[app.filtered_indices[app.selected_index]].path.clone();
                                                    let task_name = task.name.clone();
                                                    let tdef = &app.project_tasks[&k].iter().find(|t| t.name == *task_name).cloned();
                                                    restore_terminal().ok()?;
                                                    if let Some(def) = tdef {
                                                        let mut instance = app.running_tasks.remove(&task_key)
                                                            .unwrap_or_else(|| task::TaskInstance::idle(def.clone()));
                                                        let tx = app.task_log_tx.clone().expect("task_log_tx initialized");
                                                        let pt = app.port_tx.clone().expect("port_tx initialized");
                                                        let et = app.exit_code_tx.clone().expect("exit_code_tx initialized");
                                                    if task::runner::restart_task(&mut instance, def, &proj_path, &task_key, tx, pt, et).is_ok() {
                                                             app.running_tasks.insert(task_key, instance);
                                                         }
                                                         task::runner::sync_running_tasks_state(&app.running_tasks);
                                                     }
                                                     reinit_terminal(terminal).ok()?;
                                                    return Some(());
                                                }
                                            }
                                            None
                                        })
                                    });
                                } else if col < 64
                                    && !app.filtered_indices.is_empty()
                                {
                                    let real_idx = app.filtered_indices
                                        [app.selected_index];
                                    let path =
                                        app.projects[real_idx].path.clone();
                                    restore_terminal()?;
                                    actions::open_shell(&path);
                                    reinit_terminal(terminal)?;
                                } else if col < 74
                                    && !app.filtered_indices.is_empty()
                                {
                                    let real_idx = app.filtered_indices
                                        [app.selected_index];
                                    let path =
                                        app.projects[real_idx].path.clone();
                                    restore_terminal()?;
                                    actions::run_tests(&path);
                                    reinit_terminal(terminal)?;
                                } else if col < 86
                                    && !app.filtered_indices.is_empty()
                                {
                                    let real_idx = app.filtered_indices
                                        [app.selected_index];
                                    let path =
                                        app.projects[real_idx].path.clone();
                                    app.git_branch =
                                        actions::get_git_branch(&path);
                                    app.git_staged =
                                        actions::get_staged_files(&path);
                                    app.git_unstaged =
                                        actions::get_unstaged_files(&path);
                                    app.git_untracked =
                                        actions::get_untracked_files(&path);
                                    app.git_log_lines =
                                        actions::get_git_log_lines(
                                            &path, 30,
                                        );
                                    app.git_log_scroll = 0;
                                    app.mode = app::AppMode::GitLog;
                                } else if col < 98
                                    && !app.filtered_indices.is_empty()
                                {
                                    let real_idx = app.filtered_indices
                                        [app.selected_index];
                                    let path =
                                        app.projects[real_idx].path.clone();
                                    restore_terminal()?;
                                    actions::open_git_tool(&path);
                                    reinit_terminal(terminal)?;
                                } else if col < 112 {
                                    app.settings_selection = 0;
                                    app.mode = app::AppMode::Settings;
                                } else if col < 122 {
                                    app.mode = app::AppMode::Help;
                                } else if col < 138 {
                                    app.mode = if matches!(app.mode, app::AppMode::Activity) {
                                        app::AppMode::Browse
                                    } else {
                                        app::AppMode::Activity
                                    };
                                } else {
                                    continue;
                                }
                            continue;
                        }

                        // ── Overlay clicks ────────────────────────────
                        if matches!(app.mode, app::AppMode::Help)
                            || matches!(app.mode, app::AppMode::GitLog)
                        {
                            app.mode = app::AppMode::Browse;
                            continue;
                        }

                        // ── Project list clicks ──────────────────────
                        let header_lines: u16 =
                            if matches!(app.mode, app::AppMode::Search) {
                                2
                            } else {
                                1
                            };
                        let block_border: u16 = 1;
                        let list_start_y = header_lines + block_border;
                        let click_index =
                            (row.saturating_sub(list_start_y)) as usize;
                        if click_index < app.filtered_indices.len() {
                            app.selected_index = click_index;
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// Dispatch a single action, performing terminal I/O while the TUI is suspended.
fn dispatch_action(
    action: &app::Action,
    app: &mut app::App,
) {
    let real_index = app.filtered_indices[app.selected_index];
    let path = app.projects[real_index].path.clone();
    let project_name = app.projects[real_index].name.clone();
    match action {
        app::Action::OpenEditor => {
            actions::open_in_editor(&path, &app.config.editor)
        }
        app::Action::OpenShell => {
            actions::open_shell(&path)
        }
        app::Action::OpenGitTool => {
            actions::open_git_tool(&path)
        }
        app::Action::OpenFile(path) => {
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nvim".to_string());
            let _ = std::process::Command::new(&editor)
                .arg(path)
                .status();
        }
        app::Action::DockerLogs => {
            let containers = docker::get_containers_for_project(&path, &app.containers);
            if let Some(c) = containers.first() {
                docker::view_container_logs(&c.name);
            }
        }
        app::Action::DockerRestart => {
            let containers = docker::get_containers_for_project(&path, &app.containers);
            if let Some(c) = containers.first() {
                docker::restart_container(&c.name);
            }
        }
        app::Action::DockerStop => {
            let containers = docker::get_containers_for_project(&path, &app.containers);
            if let Some(c) = containers.first() {
                docker::stop_container(&c.name);
            }
        }
        app::Action::TmuxAttach => {
            let session = tmux_mod::find_session_for_project(&project_name, &app.tmux_sessions);
            match session {
                Some(s) => tmux_mod::attach_session(&s.name),
                None => tmux_mod::create_session(&project_name, &path),
            }
            app.tmux_sessions = tmux_mod::list_sessions();
        }
        app::Action::TmuxKill => {
            if let Some(s) = tmux_mod::find_session_for_project(&project_name, &app.tmux_sessions) {
                tmux_mod::kill_session(&s.name);
            }
            app.tmux_sessions = tmux_mod::list_sessions();
        }
        app::Action::StartTask(task_name) => {
            let real_idx = app.filtered_indices[app.selected_index];
            let proj_path = &app.projects[real_idx].path;
            let key = proj_path.to_string_lossy().to_string();
            let task_key = format!("{}:{}", key, task_name);

            if let Some(tasks) = app.project_tasks.get(&key)
                && let Some(task) = tasks.iter().find(|t| t.name == *task_name)
            {
                let tx = app.task_log_tx.clone().expect("task_log_tx initialized");
                let pt = app.port_tx.clone().expect("port_tx initialized");
                let et = app.exit_code_tx.clone().expect("exit_code_tx initialized");
                match task::runner::start_task(task, proj_path, &task_key, tx, pt, et) {
                    Ok(instance) => {
                        app.running_tasks.insert(task_key, instance);
                        task::runner::sync_running_tasks_state(&app.running_tasks);
                    }
                    Err(e) => {
                        eprintln!("Failed to start task: {e}");
                    }
                }
            }
        }
        app::Action::StopTask(task_name) => {
            let key = app.selected_project_key().unwrap_or_default();
            let task_key = format!("{}:{}", key, task_name);
            if let Some(mut inst) = app.running_tasks.remove(&task_key) {
                let _ = task::runner::stop_task(&mut inst);
                if let Some(started) = inst.started_at {
                    let log_path = task::log::log_path(&key, task_name, &started);
                    for (_ts, stream, text) in &inst.log_buffer {
                        let _ = task::log::append_log(&log_path, *stream, text);
                    }
                    let started_str = chrono::DateTime::<chrono::Utc>::from(started)
                        .format("%Y-%m-%dT%H:%M:%S")
                        .to_string();
                    let stopped_str = inst.stopped_at.map(|t| {
                        chrono::DateTime::<chrono::Utc>::from(t)
                            .format("%Y-%m-%dT%H:%M:%S")
                            .to_string()
                    });
                    let dur = match (inst.started_at, inst.stopped_at) {
                        (Some(start), Some(stop)) => {
                            stop.duration_since(start).ok().map(|d| d.as_secs())
                        }
                        _ => None,
                    };
                    let run = task::history::TaskRun {
                        project_key: key.clone(),
                        task_name: task_name.clone(),
                        started_at: started_str,
                        stopped_at: stopped_str,
                        duration_secs: dur,
                        exit_code: inst.exit_code,
                        status: if inst.exit_code == Some(0) { "completed".into() } else { "killed".into() },
                        log_path: log_path.to_string_lossy().to_string(),
                    };
                    let _ = task::history::save_run(&run);
                }
                task::runner::sync_running_tasks_state(&app.running_tasks);
            }
        }
        app::Action::RestartTask(task_name) => {
            let real_idx = app.filtered_indices[app.selected_index];
            let proj_path = &app.projects[real_idx].path;
            let key = proj_path.to_string_lossy().to_string();
            let task_key = format!("{}:{}", key, task_name);

            if let Some(tasks) = app.project_tasks.get(&key)
                && let Some(task) = tasks.iter().find(|t| t.name == *task_name)
            {
                let mut instance = app.running_tasks.remove(&task_key)
                    .unwrap_or_else(|| task::TaskInstance::idle(task.clone()));
                let tx = app.task_log_tx.clone().expect("task_log_tx initialized");
                let pt = app.port_tx.clone().expect("port_tx initialized");
                let et = app.exit_code_tx.clone().expect("exit_code_tx initialized");
                match task::runner::restart_task(&mut instance, task, proj_path, &task_key, tx, pt, et) {
                    Ok(()) => {
                        app.running_tasks.insert(task_key, instance);
                    }
                    Err(e) => {
                        eprintln!("Failed to restart task: {e}");
                    }
                }
            }
        }
        app::Action::ActionsForSelected(inner) => {
            dispatch_action(inner, app);
        }
    }
}

/// Restore the terminal to normal (non-TUI) mode.
fn restore_terminal() -> std::io::Result<()> {
    stdout().execute(Show)?;
    stdout().execute(DisableMouseCapture)?;
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

/// Re-initialise the terminal after an external program has exited.
fn reinit_terminal(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
) -> std::io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    stdout().execute(EnableMouseCapture)?;
    terminal.clear()?;
    terminal.hide_cursor()?;
    Ok(())
}
