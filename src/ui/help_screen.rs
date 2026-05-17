use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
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
    frame.render_widget(Paragraph::new("").style(Style::new().bg(Color::Indexed(235))), overlay);

    let integrations_avail = !app.no_integrations;

    let mut lines: Vec<Line> = Vec::new();

    // ── Title bar ──────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " Aigis Help ",
        Style::new()
            .bg(theme.accent_color())
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        "  ─────────────────────────────────────────",
        Style::new().fg(theme.muted_color()),
    )));
    lines.push(Line::from(""));

    // ── Navigation ────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " ── Navigation ──",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "\u{2191} / \u{2193}", "Navigate between projects"));
    lines.push(key_line(theme, "/", "Open search / filter"));
    lines.push(key_line(theme, "Tab", "Toggle activity feed"));
    lines.push(key_line(theme, "Esc", "Cancel search / close panel"));
    lines.push(Line::from(""));

    // ── Actions ───────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " ── Actions ──",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "o/Enter", "Open project in editor"));
    lines.push(key_line(theme, "s", "Start selected task"));
    lines.push(key_line(theme, "S", "Stop running task"));
    lines.push(key_line(theme, "r", "Restart running task"));
    lines.push(key_line(theme, "Ctrl+o", "Open shell in project dir"));
    lines.push(key_line(theme, "t", "Run project tests"));
    lines.push(key_line(theme, "l", "Open log dashboard for project"));
    lines.push(key_line(theme, "g", "Open git log overlay"));
    lines.push(key_line(theme, "L", "Open lazygit (external)"));
    lines.push(key_line(theme, "h", "Open task history for project"));
    lines.push(key_line(theme, "F2", "Settings overlay"));
    lines.push(Line::from(""));

    // ── Integrations ──────────────────────────────────────────
    if integrations_avail {
        lines.push(Line::from(Span::styled(
            " ── Integrations ──",
            Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        lines.push(key_line(theme, "Ctrl+d", "Open global dashboard"));
        lines.push(key_line(theme, "Ctrl+t", "Attach / create tmux session"));
        lines.push(key_line(theme, "Ctrl+k", "Kill tmux session"));
        lines.push(Line::from(""));
    }

    // ── General ───────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " ── General ──",
        Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(key_line(theme, "q", "Quit Aigis"));
    lines.push(key_line(theme, "?", "Toggle this help screen"));
    lines.push(key_line(theme, "Ctrl+c", "Force quit"));
    lines.push(Line::from(""));

    // ── Footer ────────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        "  ─────────────────────────────────────────",
        Style::new().fg(theme.muted_color()),
    )));
    lines.push(Line::from(vec![
        Span::styled(
            format!(" Aigis v{version}"),
            Style::new().fg(theme.muted_color()),
        ),
        Span::styled(
            "  │  Esc/q to close",
            Style::new().fg(theme.muted_color()),
        ),
    ]));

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
