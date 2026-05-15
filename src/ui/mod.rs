use ratatui::{
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, List, ListItem, Paragraph},
    Frame,
};

use crate::app::App;

/// Render the application UI into the given frame.
pub fn render(app: &App, frame: &mut Frame) {
    let [header_area, main_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(frame.area());

    // ── Header bar ──────────────────────────────────────────────
    let [header_left, header_right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(header_area);

    let title = Paragraph::new("Aigis")
        .style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD));
    frame.render_widget(title, header_left);

    let count_label = Paragraph::new(format!("{} projects", app.projects.len()))
        .style(Style::new().fg(Color::DarkGray))
        .alignment(Alignment::Right);
    frame.render_widget(count_label, header_right);

    // ── Main content ────────────────────────────────────────────
    if app.projects.is_empty() {
        let empty_msg = Paragraph::new("No projects found. Add projects to ~/Projects")
            .style(Style::new().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(empty_msg, main_area);
    } else {
        let items: Vec<ListItem> = app
            .projects
            .iter()
            .map(|p| ListItem::new(p.name.as_str()))
            .collect();

        let list = Block::bordered()
            .title("Projects")
            .style(Style::new().fg(Color::White));

        let list_widget = List::new(items)
            .block(list)
            .highlight_style(
                Style::new()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("> ");

        let mut list_state = ratatui::widgets::ListState::default();
        list_state.select(Some(app.selected_index));
        frame.render_stateful_widget(list_widget, main_area, &mut list_state);
    }
}
