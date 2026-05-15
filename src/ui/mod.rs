use ratatui::{
    layout::{Alignment, Constraint, Layout},
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

/// Render the application UI into the given frame.
pub fn render(_app: &App, frame: &mut Frame) {
    // Split vertically: top padding, content row, bottom padding
    let [_, content, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(frame.area());

    let title = Paragraph::new("Aigis — Dev Project Hub v0.1.0")
        .alignment(Alignment::Center);

    frame.render_widget(title, content);
}
