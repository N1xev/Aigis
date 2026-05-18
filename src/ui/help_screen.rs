use ratatui::{
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;
use crate::config::Theme;

/// Render a centered help overlay (80% x 80%) on top of the normal UI.
pub fn render_help(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let theme = &app.config.theme;
    let version = env!("CARGO_PKG_VERSION");

    let overlay_w = (area.width as f32 * 0.8) as u16;
    let overlay_h = (area.height as f32 * 0.8) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(overlay_w)) / 2,
        y: (area.height.saturating_sub(overlay_h)) / 2,
        width: overlay_w,
        height: overlay_h,
    };

    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(theme.bg_color())), overlay);

    let tab_names: &[&str] = if app.no_integrations {
        &["Nav & Projects", "Tasks", "Features", "General"]
    } else {
        &[
            "Nav & Projects",
            "Tasks",
            "Features",
            "Integrations",
            "General",
        ]
    };

    let mut lines: Vec<Line> = Vec::new();

    // ── Tab bar ──────────────────────────────────────────────
    let mut tab_spans: Vec<Span> = Vec::new();
    for (i, name) in tab_names.iter().enumerate() {
        if i > 0 {
            tab_spans.push(Span::raw("  "));
        }
        if i == app.help_tab {
            tab_spans.push(Span::styled(
                format!("[{name}]"),
                Style::new()
                    .fg(theme.accent_color())
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            tab_spans.push(Span::styled(
                name.to_string(),
                Style::new().fg(theme.muted_color()),
            ));
        }
    }
    lines.push(Line::from(tab_spans));
    lines.push(Line::from(""));

    // ── Tab content ──────────────────────────────────────────
    match app.help_tab {
        0 => nav_tab_content(theme, &mut lines),
        1 => tasks_tab_content(theme, &mut lines),
        2 => features_tab_content(theme, &mut lines),
        3 => {
            if app.no_integrations {
                general_tab_content(theme, &mut lines);
            } else {
                integrations_tab_content(theme, &mut lines);
            }
        }
        4 => general_tab_content(theme, &mut lines),
        _ => {}
    }

    // ── Footer ───────────────────────────────────────────────
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(
            " Aigis v{version}  |  \u{2190}/\u{2192} navigate tabs  |  Esc/q to close"
        ),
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

// ── Per-tab content builders ──────────────────────────────────

fn nav_tab_content(theme: &Theme, lines: &mut Vec<Line>) {
    lines.push(key_line(theme, "\u{2191}/\u{2193}", "Navigate projects"));
    lines.push(key_line(theme, "\u{2190}/\u{2192}", "Navigate tasks"));
    lines.push(key_line(theme, "Tab", "Cycle views"));
    lines.push(key_line(theme, "o/Enter", "Open in editor"));
    lines.push(key_line(theme, "Ctrl+o", "Open shell"));
    lines.push(key_line(theme, "g", "Git log overlay"));
    lines.push(key_line(theme, "L", "Open lazygit"));
}

fn tasks_tab_content(theme: &Theme, lines: &mut Vec<Line>) {
    lines.push(key_line(theme, "s", "Start selected task"));
    lines.push(key_line(theme, "S", "Stop selected task"));
    lines.push(key_line(theme, "r", "Restart selected task"));
    lines.push(key_line(theme, "l", "Log dashboard (project)"));
    lines.push(key_line(theme, "h", "Run history (project)"));
    lines.push(key_line(theme, "Ctrl+d", "Global dashboard"));
}

fn features_tab_content(theme: &Theme, lines: &mut Vec<Line>) {
    lines.push(key_line(theme, "e", "File explorer"));
    lines.push(key_line(theme, "`", "Embedded terminal"));
    lines.push(key_line(theme, "v", "Selection mode"));
    lines.push(key_line(theme, "Space", "Toggle selection"));
    lines.push(key_line(theme, "/", "Search projects"));
}

fn integrations_tab_content(theme: &Theme, lines: &mut Vec<Line>) {
    lines.push(key_line(theme, "Ctrl+t", "tmux attach/create"));
    lines.push(key_line(theme, "Ctrl+k", "tmux kill session"));
}

fn general_tab_content(theme: &Theme, lines: &mut Vec<Line>) {
    lines.push(key_line(theme, "?", "Help"));
    lines.push(key_line(theme, "S", "Settings"));
    lines.push(key_line(theme, "q", "Quit"));
    lines.push(key_line(theme, "Ctrl+c", "Force quit"));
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
