use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::app::App;

pub fn render_history(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let ow = (area.width as f32 * 0.8) as u16;
    let oh = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width - ow) / 2,
        y: (area.height - oh) / 2,
        width: ow,
        height: oh,
    };
    let theme = &app.config.theme;

    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(theme.bg_color())), overlay);

    // Collect all tasks with history for the current project
    let proj_key = app.log_viewing_project.as_deref().unwrap_or("");
    let tasks_with_history: Vec<String> = app.project_tasks.get(proj_key)
        .map(|tasks| {
            tasks.iter()
                .filter(|t| !crate::task::history::load_history(proj_key, &t.name).is_empty())
                .map(|t| t.name.clone())
                .collect()
        })
        .unwrap_or_default();

    if tasks_with_history.is_empty() || app.log_viewing_task.is_none() {
        let msg = if app.log_viewing_project.is_some() {
            " No history found for this project"
        } else {
            " No project selected"
        };
        let lines = vec![
            Line::from(Span::styled(
                " History ",
                Style::new()
                    .bg(theme.accent_color())
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(msg, Style::new().fg(theme.muted_color()))),
        ];
        let para = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(theme.border_set())
                    .style(Style::new().fg(theme.text_color())),
            );
        frame.render_widget(para, overlay);
        return;
    }

    let active_tab = app.history_dashboard_tab.min(tasks_with_history.len() - 1);
    let viewing_task_name = &tasks_with_history[active_tab];

    // Layout: title + tab bar + 2-pane content + footer
    let [title_area, tab_area, content_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(overlay);

    // Title bar
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            " History ",
            Style::new()
                .bg(theme.accent_color())
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ))),
        title_area,
    );

    // Tab bar
    let mut tab_spans: Vec<Span> = Vec::new();
    tab_spans.push(Span::raw(" "));
    for (i, name) in tasks_with_history.iter().enumerate() {
        if i > 0 {
            tab_spans.push(Span::styled(
                " │ ",
                Style::new().fg(theme.muted_color()),
            ));
        }
        if i == active_tab {
            tab_spans.push(Span::styled(
                format!(" {} ", name),
                Style::new()
                    .fg(Color::White)
                    .bg(theme.accent_color())
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            tab_spans.push(Span::styled(
                format!(" {} ", name),
                Style::new()
                    .fg(theme.text_color()),
            ));
        }
    }
    frame.render_widget(Paragraph::new(Line::from(tab_spans)), tab_area);

    // 2-pane history
    let content_inner = Rect {
        x: content_area.x + 1,
        y: content_area.y,
        width: content_area.width.saturating_sub(2),
        height: content_area.height,
    };
    let [left_area, right_area] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
            .areas(content_inner);

    let runs = crate::task::history::load_history(
        app.log_viewing_project.as_deref().unwrap_or(""),
        viewing_task_name,
    );

    // Left pane: runs list
    let mut left_lines: Vec<Line> = Vec::new();
    left_lines.push(Line::from(vec![Span::styled(
        format!(" {:>3} {:<12} {:<5} {:<4}  Status", "#", "Started", "Dur", "Exit"),
        Style::new()
            .fg(theme.accent_color())
            .add_modifier(Modifier::BOLD),
    )]));

    if runs.is_empty() {
        left_lines.push(Line::from(Span::styled(
            " No history yet",
            Style::new().fg(theme.muted_color()),
        )));
    } else {
        for (i, run) in runs.iter().enumerate().rev() {
            let run_num = runs.len() - i;
            let is_selected = i == runs.len() - 1 - app.history_selected_index;
            let started = &run.started_at[..12.min(run.started_at.len())];
            let dur = run
                .duration_secs
                .map_or("-".to_string(), |s| format!("{}s", s));
            let exit = run
                .exit_code
                .map_or("-".to_string(), |c| c.to_string());
            let (icon, color) = match run.status.as_str() {
                "completed" => ("✓", Color::Green),
                "failed" => ("✗", Color::Red),
                "killed" => ("■", Color::Yellow),
                _ => ("?", theme.muted_color()),
            };

            let prefix = if is_selected { " ▸" } else { "  " };
            let line_style = if is_selected {
                Style::new()
                    .fg(theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme.text_color())
            };

            left_lines.push(Line::from(vec![
                Span::styled(prefix, line_style),
                Span::styled(format!("{:<3}", run_num), line_style),
                Span::styled(
                    format!(" {:<12}", started),
                    Style::new().fg(theme.muted_color()),
                ),
                Span::styled(
                    format!(" {:<5}", dur),
                    Style::new().fg(theme.muted_color()),
                ),
                Span::styled(
                    format!(" {:<4}", exit),
                    Style::new().fg(theme.muted_color()),
                ),
                Span::styled(
                    format!(" {}", icon),
                    Style::new().fg(color).add_modifier(Modifier::BOLD),
                ),
            ]));
        }
    }

    let left_para = Paragraph::new(left_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(theme.border_set())
                .title(" Runs "),
        )
        .wrap(Wrap { trim: false });
    frame.render_widget(left_para, left_area);

    // Right pane: log viewer
    let selected_run_idx = runs
        .len()
        .saturating_sub(1)
        .saturating_sub(app.history_selected_index);
    if let Some(run) = runs.get(selected_run_idx) {
        let log_path = std::path::PathBuf::from(&run.log_path);
        let log_lines = crate::task::log::read_log(&log_path);

        let mut right_lines: Vec<Line> = Vec::new();
        let inner_h = right_area.height.saturating_sub(2) as usize;

        if log_lines.is_empty() {
            right_lines.push(Line::from(Span::styled(
                " (empty log)",
                Style::new().fg(theme.muted_color()),
            )));
        } else {
            for (time, stream, text) in
                log_lines.iter().skip(app.history_log_scroll).take(inner_h)
            {
                let color = match stream.as_str() {
                    "stderr" => Color::Red,
                    _ => theme.text_color(),
                };
                right_lines.push(Line::from(vec![
                    Span::styled(format!("[{}]", time), Style::new().fg(theme.muted_color())),
                    Span::styled(format!(" {}", text), Style::new().fg(color)),
                ]));
            }

            if right_lines.is_empty() {
                right_lines.push(Line::from(Span::styled(
                    " (empty log)",
                    Style::new().fg(theme.muted_color()),
                )));
            }
        }

        let right_para = Paragraph::new(right_lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(theme.border_set())
                    .title(" Log "),
            )
            .wrap(Wrap { trim: false });
        frame.render_widget(right_para, right_area);
    } else {
        let right_para = Paragraph::new("Select a run to view logs")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(theme.border_set())
                    .title(" Log "),
            )
            .wrap(Wrap { trim: false });
        frame.render_widget(right_para, right_area);
    }

    // Footer
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            " Esc/q close  ←→ tabs  ↑↓ scroll  ^U/^D page",
            Style::new().fg(theme.muted_color()),
        ))),
        footer_area,
    );
}
