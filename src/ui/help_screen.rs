use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;

/// Render a centered help overlay (70% x 70%) on top of the normal UI.
#[allow(clippy::vec_init_then_push)]
pub fn render_help(app: &App, frame: &mut Frame) {
    let area = frame.area();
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

    let integrations_avail = !app.no_integrations;

    let mut lines: Vec<Line> = Vec::new();

    // ── Title ─────────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " Aigis Help",
        Style::new()
            .fg(app.config.theme.header_color())
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    // ── Navigation ────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " Navigation",
        Style::new().fg(Color::DarkGray),
    )));
    lines.push(key_line("\u{2191} / \u{2193}", "Navigate between projects"));
    lines.push(key_line("/", "Open search / filter"));
    lines.push(key_line("Tab", "Toggle activity feed"));
    lines.push(key_line("Esc", "Cancel search / close panel"));
    lines.push(Line::from(""));

    // ── Actions ───────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " Actions",
        Style::new().fg(Color::DarkGray),
    )));
    lines.push(key_line("o", "Open project in editor"));
    lines.push(key_line("s", "Open shell in project dir"));
    lines.push(key_line("t", "Run project tests"));
    lines.push(key_line("l", "Git log overlay"));
    lines.push(key_line("L", "Open lazygit (external)"));
    lines.push(key_line("S", "Settings overlay"));
    lines.push(key_line("Enter", "Open project in editor"));
    lines.push(Line::from(""));

    // ── Integrations ──────────────────────────────────────────
    if integrations_avail {
        lines.push(Line::from(Span::styled(
            " Integrations",
            Style::new().fg(Color::DarkGray),
        )));
        lines.push(key_line("Ctrl+l", "View Docker container logs"));
        lines.push(key_line("Ctrl+r", "Restart Docker container"));
        lines.push(key_line("Ctrl+s", "Stop Docker container"));
        lines.push(key_line("Ctrl+t", "Attach / create tmux session"));
        lines.push(key_line("Ctrl+k", "Kill tmux session"));
        lines.push(Line::from(""));
    }

    // ── General ───────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        " General",
        Style::new().fg(Color::DarkGray),
    )));
    lines.push(key_line("q", "Quit Aigis"));
    lines.push(key_line("?", "Toggle this help screen"));
    lines.push(key_line("Ctrl+c", "Force quit"));
    lines.push(Line::from(""));

    // ── Version & close hint ──────────────────────────────────
    lines.push(Line::from(""));
    let version_text = format!(" Aigis v{version}");
    lines.push(Line::from(Span::styled(
        version_text,
        Style::new().fg(Color::DarkGray),
    )));
    lines.push(Line::from(Span::styled(
        " Press Esc or q to close",
        Style::new()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )));

    let paragraph = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Help ")
                .style(Style::new().bg(Color::Black).fg(Color::White)),
        )
        .alignment(Alignment::Left);
    frame.render_widget(paragraph, overlay);
}

fn key_line(key: &str, desc: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("  {key:<12}"),
            Style::new()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(desc, Style::new().fg(Color::White)),
    ])
}
