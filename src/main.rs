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
                        let (term_w, term_h) =
                            size().unwrap_or((80, 24));
                        let area_w = term_w;
                        let area_h = term_h;
                        let row = mouse_event.row;
                        let col = mouse_event.column;

                        // ── Help overlay: click closes ────────
                        if matches!(app.mode, app::AppMode::Help) {
                            app.mode = app::AppMode::Browse;
                            continue;
                        }

                        // ── Git log overlay: click closes ─────
                        if matches!(app.mode, app::AppMode::GitLog) {
                            app.mode = app::AppMode::Browse;
                            continue;
                        }

                        // ── Settings overlay: click to select / toggle ─
                        if matches!(app.mode, app::AppMode::Settings) {
                            // Approximate row mapping based on content layout
                            // Row 0=title, 1=blank, 2-4=toggles, 5=blank,
                            // 6=scan_depth, 7=sort_by, 8=theme, 9=blank, 10=footer
                            let overlay_h =
                                (area_h as f32 * 0.6) as u16;
                            let overlay_y =
                                (area_h.saturating_sub(overlay_h)) / 2;
                            let content_row =
                                row.saturating_sub(overlay_y + 1);
                            let item = match content_row {
                                2 => Some(0),
                                3 => Some(1),
                                4 => Some(2),
                                6 => Some(3),
                                7 => Some(4),
                                8 => Some(5),
                                _ => None,
                            };
                            if let Some(item_idx) = item {
                                app.settings_selection = item_idx;
                                // Toggle if on a toggle row
                                if item_idx < 3 {
                                    match item_idx {
                                        0 => {
                                            app.github_enabled =
                                                !app.github_enabled
                                        }
                                        1 => {
                                            app.docker_enabled =
                                                !app.docker_enabled
                                        }
                                        2 => {
                                            app.tmux_enabled =
                                                !app.tmux_enabled
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            continue;
                        }

                        // ── Browse/Search: click project list ─
                        let list_start_y =
                            if matches!(app.mode, app::AppMode::Search)
                            {
                                2
                            } else {
                                1
                            };

                        // Status bar row: click to toggle activity/settings
                        let status_row = area_h.saturating_sub(1);
                        if row == status_row {
                            // Rough char-based click detection
                            if (2..=10).contains(&col) {
                                // "[/]" search already handled by
                                // keyboard
                            } else if col >= area_w.saturating_sub(6)
                                && col <= area_w.saturating_sub(4)
                            {
                                // "[S]" click
                                app.settings_selection = 0;
                                app.mode = app::AppMode::Settings;
                                continue;
                            } else if col >= area_w.saturating_sub(12)
                                && col <= area_w.saturating_sub(10)
                            {
                                // "[?]" click (varies by width)
                                app.mode = app::AppMode::Help;
                                continue;
                            }
                        }

                        let click_index =
                            (row.saturating_sub(list_start_y)) as usize;
                        if click_index
                            < app.filtered_indices.len()
                        {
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
