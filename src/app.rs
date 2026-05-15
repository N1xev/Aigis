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
    /// Returns `true` if the application should quit.
    pub fn handle_event(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Press {
            match key.code {
                KeyCode::Char('q') => return true,
                KeyCode::Up => {
                    if self.projects.is_empty() {
                        return false;
                    }
                    if self.selected_index == 0 {
                        self.selected_index = self.projects.len() - 1;
                    } else {
                        self.selected_index -= 1;
                    }
                }
                KeyCode::Down => {
                    if self.projects.is_empty() {
                        return false;
                    }
                    self.selected_index = (self.selected_index + 1) % self.projects.len();
                }
                _ => {}
            }
        }
        false
    }
}
