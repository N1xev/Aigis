use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::project::{discover_projects, Project};

/// The operational mode of the application.
#[allow(dead_code)]
pub enum AppMode {
    Browse,
    Search,
    Detail,
    Help,
}

/// Result of handling a key event.
pub enum EventResult {
    Quit,
    Continue,
    Action(Action),
}

/// An action to perform on the selected project.
pub enum Action {
    OpenEditor,
    OpenShell,
    RunTests,
    OpenGitTool,
}

/// The main application state.
pub struct App {
    #[allow(dead_code)]
    mode: AppMode,
    pub projects: Vec<Project>,
    pub selected_index: usize,
}

impl App {
    /// Create a new `App` in `Browse` mode.
    pub fn new() -> Self {
        let mut projects = discover_projects();
        for project in &mut projects {
            project.git_status = crate::git::get_git_status(&project.path);
        }
        Self {
            mode: AppMode::Browse,
            selected_index: 0,
            projects,
        }
    }

    /// Handle a key event.
    ///
    /// Returns an `EventResult` indicating what should happen next.
    pub fn handle_event(&mut self, key: KeyEvent) -> EventResult {
        if key.kind != KeyEventKind::Press {
            return EventResult::Continue;
        }

        match key.code {
            KeyCode::Char('q') => EventResult::Quit,
            KeyCode::Char('o') | KeyCode::Enter => {
                if self.projects.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenEditor)
            }
            KeyCode::Char('s') => {
                if self.projects.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenShell)
            }
            KeyCode::Char('t') => {
                if self.projects.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::RunTests)
            }
            KeyCode::Char('l') => {
                if self.projects.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenGitTool)
            }
            KeyCode::Up => {
                if self.projects.is_empty() {
                    return EventResult::Continue;
                }
                if self.selected_index == 0 {
                    self.selected_index = self.projects.len() - 1;
                } else {
                    self.selected_index -= 1;
                }
                EventResult::Continue
            }
            KeyCode::Down => {
                if self.projects.is_empty() {
                    return EventResult::Continue;
                }
                self.selected_index = (self.selected_index + 1) % self.projects.len();
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }
}
