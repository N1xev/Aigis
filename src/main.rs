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

mod actions;
mod activity;
mod app;
mod config;
mod docker;
mod git;
mod github;
mod project;
mod task;
mod tmux_mod;
mod ui;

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
        terminal.draw(|f| ui::render(app, f))?;

        if crossterm::event::poll(Duration::from_millis(250))? {
            let event = crossterm::event::read()?;
            match event {
                crossterm::event::Event::Key(key) => {
                    match app.handle_event(key) {
                        app::EventResult::Quit => break Ok(()),
                        app::EventResult::Continue => {}
                        app::EventResult::Action(action) => {
                            let real_index =
                                app.filtered_indices[app.selected_index];
                            let path =
                                app.projects[real_index].path.clone();
                            let project_name =
                                app.projects[real_index].name.clone();
                            // Leave TUI mode so the external program can
                            // use the terminal normally.
                            restore_terminal()?;
                            match action {
                                app::Action::OpenEditor => {
                                    actions::open_in_editor(
                                        &path,
                                        &app.config.editor,
                                    )
                                }
                                app::Action::OpenShell => {
                                    actions::open_shell(&path)
                                }
                                app::Action::RunTests => {
                                    actions::run_tests(&path)
                                }
                                app::Action::OpenGitTool => {
                                    actions::open_git_tool(&path)
                                }
                                app::Action::DockerLogs => {
                                    let containers =
                                        docker::get_containers_for_project(
                                            &path,
                                            &app.containers,
                                        );
                                    if let Some(c) = containers.first()
                                    {
                                        docker::view_container_logs(
                                            &c.name,
                                        );
                                    }
                                }
                                app::Action::DockerRestart => {
                                    let containers =
                                        docker::get_containers_for_project(
                                            &path,
                                            &app.containers,
                                        );
                                    if let Some(c) = containers.first()
                                    {
                                        docker::restart_container(
                                            &c.name,
                                        );
                                    }
                                }
                                app::Action::DockerStop => {
                                    let containers =
                                        docker::get_containers_for_project(
                                            &path,
                                            &app.containers,
                                        );
                                    if let Some(c) = containers.first()
                                    {
                                        docker::stop_container(&c.name);
                                    }
                                }
                                app::Action::TmuxAttach => {
                                    let session =
                                        tmux_mod::find_session_for_project(
                                            &project_name,
                                            &app.tmux_sessions,
                                        );
                                    match session {
                                        Some(s) => {
                                            tmux_mod::attach_session(
                                                &s.name,
                                            )
                                        }
                                        None => {
                                            tmux_mod::create_session(
                                                &project_name,
                                                &path,
                                            )
                                        }
                                    }
                                    app.tmux_sessions =
                                        tmux_mod::list_sessions();
                                }
                                app::Action::TmuxKill => {
                                    if let Some(s) =
                                        tmux_mod::find_session_for_project(
                                            &project_name,
                                            &app.tmux_sessions,
                                        )
                                    {
                                        tmux_mod::kill_session(
                                            &s.name,
                                        );
                                    }
                                    app.tmux_sessions =
                                        tmux_mod::list_sessions();
                                }
                            }
                            reinit_terminal(terminal)?;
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
                            } else if col < 33
                                && !app.filtered_indices.is_empty()
                            {
                                let real_idx = app.filtered_indices
                                    [app.selected_index];
                                let path =
                                    app.projects[real_idx].path.clone();
                                restore_terminal()?;
                                actions::open_shell(&path);
                                reinit_terminal(terminal)?;
                            } else if col < 44
                                && !app.filtered_indices.is_empty()
                            {
                                let real_idx = app.filtered_indices
                                    [app.selected_index];
                                let path =
                                    app.projects[real_idx].path.clone();
                                restore_terminal()?;
                                actions::run_tests(&path);
                                reinit_terminal(terminal)?;
                            } else if col < 58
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
                            } else if col < 73
                                && !app.filtered_indices.is_empty()
                            {
                                let real_idx = app.filtered_indices
                                    [app.selected_index];
                                let path =
                                    app.projects[real_idx].path.clone();
                                restore_terminal()?;
                                actions::open_git_tool(&path);
                                reinit_terminal(terminal)?;
                            } else if col < 87 {
                                app.settings_selection = 0;
                                app.mode = app::AppMode::Settings;
                            } else if col < 97 {
                                app.mode = app::AppMode::Help;
                            } else if col < 113 {
                                app.mode = if matches!(app.mode, app::AppMode::Activity) {
                                    app::AppMode::Browse
                                } else {
                                    app::AppMode::Activity
                                };
                            } else {
                                return Ok(());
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
