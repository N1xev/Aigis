use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
    Frame,
};

/// Render a centered git-log overlay (80% x 60%) with scroll support.
pub fn render_git_log(lines: &[String], scroll: usize, frame: &mut Frame) {
    let area = frame.area();

    let overlay_w = (area.width as f32 * 0.8) as u16;
    let overlay_h = (area.height as f32 * 0.6) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(overlay_w)) / 2,
        y: (area.height.saturating_sub(overlay_h)) / 2,
        width: overlay_w,
        height: overlay_h,
    };

    frame.render_widget(Clear, overlay);

    let inner_height = (overlay_h.saturating_sub(2)) as usize;
    let visible: Vec<&String> = lines.iter().skip(scroll).take(inner_height).collect();

    let mut text_lines: Vec<Line> = Vec::new();
    for s in &visible {
        if let Some((hash, rest)) = s.split_once(' ') {
            text_lines.push(Line::from(vec![
                Span::styled(format!("{} ", hash), Style::new().fg(Color::Yellow)),
                Span::styled(rest.to_string(), Style::new().fg(Color::White)),
            ]));
        } else {
            text_lines.push(Line::from(Span::raw(*s)));
        }
    }

    if lines.len() > inner_height {
        let pct = if lines.len() > 1 {
            (scroll as f64 / (lines.len().saturating_sub(inner_height)) as f64 * 100.0) as usize
        } else {
            0
        };
        text_lines.push(Line::from(Span::styled(
            format!(
                "  Lines {}-{} of {} ({}%)",
                scroll + 1,
                (scroll + inner_height).min(lines.len()),
                lines.len(),
                pct.min(100),
            ),
            Style::new().fg(Color::DarkGray),
        )));
    }

    let paragraph = Paragraph::new(text_lines).block(
        Block::bordered()
            .title(" Git Log ")
            .style(Style::new().fg(Color::White)),
    );
    frame.render_widget(paragraph, overlay);
}
