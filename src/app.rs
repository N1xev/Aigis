use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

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
}

impl App {
    /// Create a new `App` in `Browse` mode.
    pub fn new() -> Self {
        Self {
            mode: AppMode::Browse,
        }
    }

    /// Handle a key event.
    ///
    /// Returns `true` if the application should quit.
    pub fn handle_event(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
            return true;
        }
        false
    }
}
