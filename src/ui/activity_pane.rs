use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::app::App;

/// Render the activity feed showing recent commits grouped by date.
pub fn render_activity(app: &App, area: Rect, frame: &mut Frame) {
    let theme = &app.config.theme;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(app.config.theme.border_set())
        .title("Activity");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.activity_events.is_empty() {
        let msg = Paragraph::new("No activity in the last 7 days")
            .style(Style::new().fg(theme.muted_color()));
        frame.render_widget(msg, inner);
        return;
    }

    let mut lines: Vec<Line> = Vec::new();
    let mut current_date: Option<&str> = None;

    for event in &app.activity_events {
        // Date group header — bold accent color with separator line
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
                    .fg(theme.accent_color())
                    .add_modifier(Modifier::BOLD),
            )));
            current_date = Some(&event.date_label);
        }

        // Commit line: project name | message | time
        let name_style = Style::new()
            .fg(theme.accent_color())
            .add_modifier(Modifier::BOLD);
        let msg_style = Style::new().fg(theme.text_color());
        let time_style = Style::new().fg(theme.muted_color());

        lines.push(Line::from(vec![
            Span::styled(format!("{:<12}", event.project_name), name_style),
            Span::raw(" "),
            Span::styled(&event.message, msg_style),
            Span::styled(format!("  {}", event.time_ago), time_style),
        ]));
    }

    // Scroll hint if content exceeds visible area
    let visible_height = inner.height.saturating_sub(1) as usize;
    if lines.len() > visible_height {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!(" {} more entries — scroll with ↑/↓", lines.len().saturating_sub(visible_height)),
            Style::new().fg(theme.muted_color()),
        )));
    }

    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(paragraph, inner);
}
