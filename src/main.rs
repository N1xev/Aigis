use std::io::stdout;
use std::time::Duration;

use crossterm::{
    cursor::Show,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

mod actions;
mod activity;
mod app;
mod git;
mod github;
mod project;
mod ui;

fn main() -> std::io::Result<()> {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = restore_terminal();
        original_hook(panic);
    }));

    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    let mut app = app::App::new();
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
            if let crossterm::event::Event::Key(key) = event {
                match app.handle_event(key) {
                    app::EventResult::Quit => break,
                    app::EventResult::Continue => {}
                    app::EventResult::Action(action) => {
                        let real_index =
                            app.filtered_indices[app.selected_index];
                        let path =
                            app.projects[real_index].path.clone();
                        // Leave TUI mode so the external program can use
                        // the terminal normally.
                        restore_terminal()?;
                        match action {
                            app::Action::OpenEditor => {
                                actions::open_in_editor(&path)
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
                        }
                        reinit_terminal(terminal)?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// Restore the terminal to normal (non-TUI) mode.
///
/// Shows the cursor, disables raw mode, and leaves the alternate screen.
fn restore_terminal() -> std::io::Result<()> {
    stdout().execute(Show)?;
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

/// Re-initialise the terminal after an external program has exited.
///
/// Re-enables raw mode, enters the alternate screen, clears the
/// terminal contents, and hides the cursor.
fn reinit_terminal(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
) -> std::io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    terminal.clear()?;
    terminal.hide_cursor()?;
    Ok(())
}
