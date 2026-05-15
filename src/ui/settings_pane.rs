use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
    Frame,
};

use crate::app::App;

/// Render a centered settings overlay (60% x 50%) with toggles and theme cycling.
pub fn render_settings(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let overlay_w = (area.width as f32 * 0.6) as u16;
    let overlay_h = (area.height as f32 * 0.5) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(overlay_w)) / 2,
        y: (area.height.saturating_sub(overlay_h)) / 2,
        width: overlay_w,
        height: overlay_h,
    };

    frame.render_widget(Clear, overlay);

    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(Span::styled(
        " Settings",
        Style::new()
            .fg(app.config.theme.header_color())
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    let toggles = [
        ("GitHub integration", app.github_enabled),
        ("Docker integration", app.docker_enabled),
        ("Tmux integration", app.tmux_enabled),
    ];

    for (i, (label, enabled)) in toggles.iter().enumerate() {
        let selected = app.settings_selection == i;
        let marker = if *enabled { "[x]" } else { "[ ]" };
        let marker_color = if *enabled { Color::Green } else { Color::DarkGray };
        let prefix = if selected { " >" } else { "  " };

        let mut spans = vec![
            Span::styled(
                prefix,
                if selected {
                    Style::new()
                        .fg(app.config.theme.highlight_color())
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::DarkGray)
                },
            ),
            Span::raw(" "),
            Span::styled(marker, Style::new().fg(marker_color).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
            Span::styled(*label, Style::new().fg(Color::White)),
        ];

        if selected {
            spans.push(Span::styled(
                "  <Enter/Space to toggle>",
                Style::new().fg(Color::DarkGray),
            ));
        }

        lines.push(Line::from(spans));
    }

    lines.push(Line::from(""));

    let theme_selected = app.settings_selection == 3;
    let theme_prefix = if theme_selected { " >" } else { "  " };

    let mut theme_spans = vec![
        Span::styled(
            theme_prefix,
            if theme_selected {
                Style::new()
                    .fg(app.config.theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(Color::DarkGray)
            },
        ),
        Span::raw("  Theme: "),
        Span::styled(
            &app.config.settings.theme_preset,
            Style::new()
                .fg(app.config.theme.accent_color())
                .add_modifier(Modifier::BOLD),
        ),
    ];

    if theme_selected {
        theme_spans.push(Span::styled(
            "  <Left/Right to cycle>",
            Style::new().fg(Color::DarkGray),
        ));
    }

    lines.push(Line::from(theme_spans));

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " Esc to save and close",
        Style::new().fg(Color::DarkGray),
    )));

    let paragraph = Paragraph::new(lines).block(
        Block::bordered()
            .title(" Settings ")
            .style(Style::new().fg(Color::White)),
    );
    frame.render_widget(paragraph, overlay);
}
