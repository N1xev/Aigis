use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;

/// Render a centered settings overlay (60% x 60%) with 3-tab navigation.
pub fn render_settings(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let overlay_w = (area.width as f32 * 0.6) as u16;
    let overlay_h = (area.height as f32 * 0.6) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(overlay_w)) / 2,
        y: (area.height.saturating_sub(overlay_h)) / 2,
        width: overlay_w,
        height: overlay_h,
    };

    frame.render_widget(Clear, overlay);
    frame.render_widget(
        Paragraph::new("").style(Style::new().bg(app.config.theme.bg_color())),
        overlay,
    );

    let mut lines: Vec<Line> = Vec::new();
    let theme = &app.config.theme;

    let tab_labels = [" Integrations ", " Config ", " Appearance "];
    let mut tab_spans: Vec<Span> = Vec::new();
    for (i, label) in tab_labels.iter().enumerate() {
        let is_active = i == app.settings_tab;
        tab_spans.push(Span::styled(
            *label,
            if is_active {
                Style::new()
                    .bg(theme.accent_color())
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ));
        if i < tab_labels.len() - 1 {
            tab_spans.push(Span::raw("  "));
        }
    }
    lines.push(Line::from(tab_spans));
    lines.push(Line::from(""));

    match app.settings_tab {
        0 => render_integrations(app, &mut lines, theme),
        1 => render_config(app, &mut lines, theme),
        2 => render_appearance(app, &mut lines, theme),
        _ => {}
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " Tab: next tab   Esc: save & close",
        Style::new().fg(theme.muted_color()),
    )));

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_set(app.config.theme.border_set())
            .title(" Settings ")
            .style(Style::new().fg(app.config.theme.text_color())),
    );
    frame.render_widget(paragraph, overlay);
}

// ── Tab 0: Integrations ──────────────────────────────────────────

fn render_integrations<'a>(
    app: &'a App,
    lines: &mut Vec<Line<'a>>,
    theme: &crate::config::Theme,
) {
    let toggles = [
        ("GitHub integration", app.github_enabled),
        ("Docker integration", app.docker_enabled),
        ("Tmux integration", app.tmux_enabled),
    ];

    for (i, (label, enabled)) in toggles.iter().enumerate() {
        let selected = app.settings_selection == i;
        let marker = if *enabled { "[x]" } else { "[ ]" };
        let marker_color = if *enabled {
            theme.accent_color()
        } else {
            theme.muted_color()
        };
        let prefix = if selected { " \u{25b8}" } else { "  " };

        let mut spans = vec![
            Span::styled(
                prefix,
                if selected {
                    Style::new()
                        .fg(theme.highlight_color())
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(theme.muted_color())
                },
            ),
            Span::raw(" "),
            Span::styled(
                marker,
                Style::new()
                    .fg(marker_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(*label, Style::new().fg(theme.text_color())),
        ];

        if selected {
            spans.push(Span::styled(
                "  <Enter/Space to toggle>",
                Style::new().fg(theme.muted_color()),
            ));
        }

        lines.push(Line::from(spans));
    }
}

// ── Tab 1: Config ────────────────────────────────────────────────

fn render_config<'a>(
    app: &'a App,
    lines: &mut Vec<Line<'a>>,
    theme: &crate::config::Theme,
) {
    let sd_selected = app.settings_selection == 0;
    let sd_prefix = if sd_selected { " \u{25b8}" } else { "  " };

    let mut sd_spans = vec![
        Span::styled(
            sd_prefix,
            if sd_selected {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ),
        Span::raw("  Scan depth: "),
    ];

    let current_sd = app.config.settings.scan_depth.clamp(1, 5) as usize;
    for d in 1..=5 {
        let is_current = d == current_sd;
        sd_spans.push(Span::styled(
            if is_current {
                format!(" \u{25cf}{} ", d)
            } else {
                format!(" \u{25cb}{} ", d)
            },
            if is_current {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ));
    }

    if sd_selected {
        sd_spans.push(Span::styled(
            "  <Left/Right>",
            Style::new().fg(theme.muted_color()),
        ));
    }
    lines.push(Line::from(sd_spans));

    let sort_selected = app.settings_selection == 1;
    let sort_prefix = if sort_selected { " \u{25b8}" } else { "  " };

    let mut sort_spans = vec![
        Span::styled(
            sort_prefix,
            if sort_selected {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ),
        Span::raw("  Sort by:     "),
    ];

    let sort_options = ["modified", "name", "branch"];
    for opt in &sort_options {
        let is_current = *opt == app.config.settings.sort_by;
        sort_spans.push(Span::styled(
            if is_current {
                format!(" \u{25cf}{} ", opt)
            } else {
                format!(" \u{25cb}{} ", opt)
            },
            if is_current {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ));
    }

    if sort_selected {
        sort_spans.push(Span::styled(
            "  <Left/Right>",
            Style::new().fg(theme.muted_color()),
        ));
    }
    lines.push(Line::from(sort_spans));
}

// ── Tab 2: Appearance ────────────────────────────────────────────

fn render_appearance<'a>(
    app: &'a App,
    lines: &mut Vec<Line<'a>>,
    theme: &crate::config::Theme,
) {
    let theme_sel = app.settings_selection == 0;
    let theme_prefix = if theme_sel { " \u{25b8}" } else { "  " };

    let mut theme_spans = vec![
        Span::styled(
            theme_prefix,
            if theme_sel {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ),
        Span::raw("  Theme:       "),
        Span::styled(" \u{25a0}\u{25a0} ", Style::new().fg(theme.accent_color())),
        Span::styled(
            &app.config.settings.theme_preset,
            Style::new()
                .fg(theme.accent_color())
                .add_modifier(Modifier::BOLD),
        ),
    ];

    if theme_sel {
        theme_spans.push(Span::styled(
            "  <Left/Right>",
            Style::new().fg(theme.muted_color()),
        ));
    }
    lines.push(Line::from(theme_spans));

    // Border style
    let border_sel = app.settings_selection == 1;
    let border_prefix = if border_sel { " \u{25b8}" } else { "  " };

    let mut border_spans = vec![
        Span::styled(
            border_prefix,
            if border_sel {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ),
        Span::raw("  Border:      "),
    ];

    let border_options = ["rounded", "single", "double", "dots", "dashes"];
    for opt in &border_options {
        let is_current = *opt == app.config.theme.border_style;
        border_spans.push(Span::styled(
            if is_current {
                format!(" \u{25cf}{} ", opt)
            } else {
                format!(" \u{25cb}{} ", opt)
            },
            if is_current {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ));
    }

    if border_sel {
        border_spans.push(Span::styled(
            "  <Left/Right>",
            Style::new().fg(theme.muted_color()),
        ));
    }
    lines.push(Line::from(border_spans));

    // Corner style
    let corner_sel = app.settings_selection == 2;
    let corner_prefix = if corner_sel { " \u{25b8}" } else { "  " };

    let mut corner_spans = vec![
        Span::styled(
            corner_prefix,
            if corner_sel {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ),
        Span::raw("  Corner:      "),
    ];

    let corner_options = ["rounded", "sharp", "plus"];
    for opt in &corner_options {
        let is_current = *opt == app.config.theme.corner_style;
        corner_spans.push(Span::styled(
            if is_current {
                format!(" \u{25cf}{} ", opt)
            } else {
                format!(" \u{25cb}{} ", opt)
            },
            if is_current {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.muted_color())
            },
        ));
    }

    if corner_sel {
        corner_spans.push(Span::styled(
            "  <Left/Right>",
            Style::new().fg(theme.muted_color()),
        ));
    }
    lines.push(Line::from(corner_spans));
}
