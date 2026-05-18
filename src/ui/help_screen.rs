use ratatui::{
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;
use crate::config::Theme;

/// Render a centered help overlay (70% x 70%) on top of the normal UI.
#[allow(clippy::vec_init_then_push)]
pub fn render_help(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let theme = &app.config.theme;
    let version = env!("CARGO_PKG_VERSION");

    let overlay_w = (area.width as f32 * 0.7) as u16;
    let overlay_h = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(overlay_w)) / 2,
        y: (area.height.saturating_sub(overlay_h)) / 2,
        width: overlay_w,
        height: overlay_h,
    };

    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(theme.bg_color())), overlay);

    let integrations_avail = !app.no_integrations;

    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(Span::styled(
        " Aigis Help ",
        Style::new()
            .fg(theme.header_color())
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        " Navigation ",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "\u{2191} / \u{2193}", "Navigate projects"));
    lines.push(key_line(theme, "\u{2190} / \u{2192}", "Navigate tasks"));
    lines.push(key_line(theme, "Tab", "Cycle views: Browse \u{2192} Activity \u{2192} Dashboard"));
    lines.push(key_line(theme, "Esc", "Cancel search / close overlay"));
    lines.push(key_line(theme, "/", "Search / filter projects"));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        " Project Actions ",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "o / Enter", "Open in editor"));
    lines.push(key_line(theme, "Ctrl+o", "Open shell in project directory"));
    lines.push(key_line(theme, "g", "Git log overlay"));
    lines.push(key_line(theme, "L", "Open lazygit"));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        " Task Actions ",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "s", "Start selected task"));
    lines.push(key_line(theme, "S", "Stop selected task"));
    lines.push(key_line(theme, "r", "Restart selected task"));
    lines.push(key_line(theme, "l", "Open log dashboard (all tasks as tabs)"));
    lines.push(key_line(theme, "h", "Open run history (all tasks as tabs)"));
    lines.push(key_line(theme, "Ctrl+d", "Global dashboard (all running tasks)"));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        " Features ",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "e", "File explorer"));
    lines.push(key_line(theme, "`", "Embedded terminal"));
    lines.push(key_line(theme, "v", "Selection mode (multi-select)"));
    lines.push(key_line(theme, "Space", "Toggle selection (in visual mode)"));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        " Overlays ",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "?", "Help"));
    lines.push(key_line(theme, "F2", "Settings"));
    lines.push(Line::from(""));

    if integrations_avail {
        lines.push(Line::from(Span::styled(
            " Integrations ",
            Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        lines.push(key_line(theme, "Ctrl+t", "tmux attach / create"));
        lines.push(key_line(theme, "Ctrl+k", "tmux kill"));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        " General ",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "q", "Quit"));
    lines.push(key_line(theme, "Ctrl+c", "Force quit"));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        format!(" Aigis v{version}  |  Esc/q to close"),
        Style::new().fg(theme.muted_color()),
    )));

    let paragraph = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(theme.border_set())
                .title(" Help ")
                .style(Style::new().fg(theme.text_color())),
        )
        .alignment(Alignment::Left);
    frame.render_widget(paragraph, overlay);
}

fn key_line(theme: &Theme, key: &str, desc: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("  {key:<20}"),
            Style::new()
                .fg(theme.accent_color())
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(desc, Style::new().fg(theme.text_color())),
    ])
}
