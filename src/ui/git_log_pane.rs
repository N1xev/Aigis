use crate::app::App;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
    Frame,
};

/// Render a centered git-log overlay (80% x 70%) with rich git info.
#[allow(clippy::too_many_arguments)]
pub fn render_git_log(
    app: &App,
    branch: Option<&str>,
    staged: &[String],
    unstaged: &[String],
    untracked: &[String],
    log_lines: &[String],
    scroll: usize,
    frame: &mut Frame,
) {
    let area = frame.area();

    let overlay_w = (area.width as f32 * 0.8) as u16;
    let overlay_h = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(overlay_w)) / 2,
        y: (area.height.saturating_sub(overlay_h)) / 2,
        width: overlay_w,
        height: overlay_h,
    };

    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(Color::Indexed(235))), overlay);

    let inner_h = (overlay_h.saturating_sub(2)) as usize;

    let mut lines: Vec<Line> = Vec::new();

    // Section 1: Branch info
    if let Some(b) = branch {
        lines.push(Line::from(Span::styled(
            format!(" Branch: {b}"),
            Style::new()
                .fg(app.config.theme.accent_color())
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
    }

    // Section 2: Staged files (green)
    if !staged.is_empty() {
        lines.push(Line::from(Span::styled(
            format!(" Staged ({}):", staged.len()),
            Style::new()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )));
        for f in staged.iter().take(10) {
            lines.push(Line::from(Span::styled(
                format!("   {f}"),
                Style::new().fg(Color::Green),
            )));
        }
        if staged.len() > 10 {
            lines.push(Line::from(Span::styled(
                format!("   ... and {} more", staged.len() - 10),
                Style::new().fg(app.config.theme.muted_color()),
            )));
        }
        lines.push(Line::from(""));
    }

    // Section 3: Unstaged files (yellow)
    if !unstaged.is_empty() {
        lines.push(Line::from(Span::styled(
            format!(" Unstaged ({}):", unstaged.len()),
            Style::new()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));
        for f in unstaged.iter().take(10) {
            lines.push(Line::from(Span::styled(
                format!("   {f}"),
                Style::new().fg(Color::Yellow),
            )));
        }
        if unstaged.len() > 10 {
            lines.push(Line::from(Span::styled(
                format!("   ... and {} more", unstaged.len() - 10),
                Style::new().fg(app.config.theme.muted_color()),
            )));
        }
        lines.push(Line::from(""));
    }

    // Section 4: Untracked files (red)
    if !untracked.is_empty() {
        lines.push(Line::from(Span::styled(
            format!(" Untracked ({}):", untracked.len()),
            Style::new()
                .fg(Color::Red)
                .add_modifier(Modifier::BOLD),
        )));
        for f in untracked.iter().take(10) {
            lines.push(Line::from(Span::styled(
                format!("   {f}"),
                Style::new().fg(Color::Red),
            )));
        }
        if untracked.len() > 10 {
            lines.push(Line::from(Span::styled(
                format!("   ... and {} more", untracked.len() - 10),
                Style::new().fg(app.config.theme.muted_color()),
            )));
        }
        lines.push(Line::from(""));
    }

    // Section 5: Commit log
    lines.push(Line::from(Span::styled(
        " Commits:",
        Style::new()
            .fg(app.config.theme.text_color())
            .add_modifier(Modifier::BOLD),
    )));

    // How many lines remain for commits
    let header_lines = lines.len();
    let commit_avail = inner_h.saturating_sub(header_lines).saturating_sub(2);
    let visible: Vec<&String> = log_lines
        .iter()
        .skip(scroll)
        .take(commit_avail)
        .collect();

    for line_str in &visible {
        if let Some((hash, rest)) = line_str.split_once('|') {
            lines.push(Line::from(vec![
                Span::styled(
                    format!(" {} ", hash),
                    Style::new().fg(Color::Yellow),
                ),
                Span::styled(rest.to_string(), Style::new().fg(app.config.theme.text_color())),
            ]));
        } else {
            lines.push(Line::from(Span::raw(format!("  {line_str}"))));
        }
    }

    // Scroll indicator
    if log_lines.len() > commit_avail {
        let pct = if log_lines.len() > 1 {
            (scroll as f64
                / (log_lines.len().saturating_sub(commit_avail)) as f64
                * 100.0) as usize
        } else {
            0
        };
        lines.push(Line::from(Span::styled(
            format!(
                "  Lines {}-{} of {} ({}%)",
                scroll + 1,
                (scroll + commit_avail).min(log_lines.len()),
                log_lines.len(),
                pct.min(100),
            ),
            Style::new().fg(app.config.theme.muted_color()),
        )));
    }

    // Footer hint
    lines.push(Line::from(Span::styled(
        " Esc/q to close",
        Style::new().fg(app.config.theme.muted_color()),
    )));

    let paragraph = Paragraph::new(lines).block(
        Block::bordered()
            .title(" Git Status ")
            .style(Style::new().fg(app.config.theme.text_color())),
    );
    frame.render_widget(paragraph, overlay);
}
