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
    pub mode: AppMode,
    pub projects: Vec<Project>,
    pub selected_index: usize,
    pub search_query: String,
    /// Indices into `projects` that match the current search query.
    /// When no filter is active this contains all indices.
    pub filtered_indices: Vec<usize>,
}

impl App {
    /// Create a new `App` in `Browse` mode.
    pub fn new() -> Self {
        let mut projects = discover_projects();
        for project in &mut projects {
            project.git_status = crate::git::get_git_status(&project.path);
        }
        let project_count = projects.len();
        Self {
            mode: AppMode::Browse,
            selected_index: 0,
            search_query: String::new(),
            filtered_indices: (0..project_count).collect(),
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

        match self.mode {
            AppMode::Search => self.handle_search_key(key),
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
                .filter(|(_, p)| p.name.to_lowercase().contains(&query))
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

    fn handle_browse_key(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Char('q') => EventResult::Quit,
            KeyCode::Char('/') => {
                self.mode = AppMode::Search;
                EventResult::Continue
            }
            KeyCode::Char('o') | KeyCode::Enter => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenEditor)
            }
            KeyCode::Char('s') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenShell)
            }
            KeyCode::Char('t') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::RunTests)
            }
            KeyCode::Char('l') => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                EventResult::Action(Action::OpenGitTool)
            }
            KeyCode::Up => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                if self.selected_index == 0 {
                    self.selected_index = self.filtered_indices.len() - 1;
                } else {
                    self.selected_index -= 1;
                }
                EventResult::Continue
            }
            KeyCode::Down => {
                if self.filtered_indices.is_empty() {
                    return EventResult::Continue;
                }
                self.selected_index = (self.selected_index + 1) % self.filtered_indices.len();
                EventResult::Continue
            }
            _ => EventResult::Continue,
        }
    }
}
