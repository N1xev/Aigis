use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

use crate::app::App;

/// Render the activity feed showing recent commits grouped by date.
pub fn render_activity(app: &App, area: Rect, frame: &mut Frame) {
    let block = Block::bordered().title("Activity");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.activity_events.is_empty() {
        let msg = Paragraph::new("No activity in the last 7 days")
            .style(Style::new().fg(app.config.theme.muted_color()));
        frame.render_widget(msg, inner);
        return;
    }

    let mut lines: Vec<Line> = Vec::new();
    let mut current_date: Option<&str> = None;

    for event in &app.activity_events {
        // Date group header
        if current_date != Some(&event.date_label) {
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            let label_len = event.date_label.len() as u16;
            let sep_len = inner.width.saturating_sub(label_len + 5);
            let sep = format!(
                "\u{2500}\u{2500} {} \u{2500}{}",
                event.date_label,
                "\u{2500}".repeat(sep_len as usize)
            );
            lines.push(Line::from(Span::styled(
                sep,
                Style::new()
                    .fg(app.config.theme.accent_color())
                    .add_modifier(Modifier::BOLD),
            )));
            current_date = Some(&event.date_label);
        }

        // Commit line: project name | message | time
        let name_style = Style::new()
            .fg(app.config.theme.accent_color())
            .add_modifier(Modifier::BOLD);
        let msg_style = Style::new().fg(app.config.theme.text_color());
        let time_style = Style::new().fg(app.config.theme.muted_color());

        lines.push(Line::from(vec![
            Span::styled(format!("{:<12}", event.project_name), name_style),
            Span::raw(" "),
            Span::styled(&event.message, msg_style),
            Span::styled(format!("  {}", event.time_ago), time_style),
        ]));
    }

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}
