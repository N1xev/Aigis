use std::collections::VecDeque;
use std::path::Path;
use std::time::SystemTime;

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Borders},
    Frame,
};

use crate::app::App;

/// Render a real-time log tail overlay for the selected running task.
/// Shows stdout/stderr with color coding and auto-scrolls to newest lines.
pub fn render_log_overlay(app: &App, frame: &mut Frame, scroll: usize, follow: bool) {
    let area = frame.area();
    let theme = &app.config.theme;
    let ow = (area.width as f32 * 0.8) as u16;
    let oh = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(ow)) / 2,
        y: (area.height.saturating_sub(oh)) / 2,
        width: ow,
        height: oh,
    };
    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(theme.bg_color())), overlay);

    // Build title bar text: task name + status + uptime
    let title_bar_text = if let Some(ref proj_name) = app.log_viewing_project {
        if let Some(ref task_name) = app.log_viewing_task {
            let task_key = format!("{}:{}", proj_name, task_name);
            if let Some(instance) = app.running_tasks.get(&task_key) {
                let status_str = format!("{:?}", instance.status);
                let uptime = instance.started_at.map(|t| {
                    let elapsed = SystemTime::now()
                        .duration_since(t)
                        .unwrap_or_default();
                    let secs = elapsed.as_secs();
                    format!("{}m{:02}s", secs / 60, secs % 60)
                }).unwrap_or_else(|| "--".to_string());
                format!(" {}  [{}]  uptime: {} ", task_name, status_str, uptime)
            } else {
                format!(" {} (stopped) ", task_name)
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let line_count = if let Some(ref proj_name) = app.log_viewing_project {
        if let Some(ref task_name) = app.log_viewing_task {
            let task_key = format!("{}:{}", proj_name, task_name);
            app.running_tasks.get(&task_key).map_or(0, |inst| inst.log_buffer.len())
        } else { 0 }
    } else { 0 };

    let title = format!(
        " Logs: {}/{}  [{} lines] ",
        app.log_viewing_project.as_deref().unwrap_or("?"),
        app.log_viewing_task.as_deref().unwrap_or("?"),
        line_count,
    );

    let mut lines: Vec<Line> = Vec::new();

    // ── Title bar ──────────────────────────────────────────────
    if !title_bar_text.is_empty() {
        lines.push(Line::from(Span::styled(
            &title_bar_text,
            Style::new()
                .bg(theme.accent_color())
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(Span::styled(
            "  ─────────────────────────────────────────",
            Style::new().fg(theme.muted_color()),
        )));
    }

    // ── Log content with line numbers ──────────────────────────
    if let Some(ref proj_name) = app.log_viewing_project {
        if let Some(ref task_name) = app.log_viewing_task {
            let task_key = format!("{}:{}", proj_name, task_name);
            if let Some(instance) = app.running_tasks.get(&task_key) {
                let buffer: &VecDeque<(SystemTime, u8, String)> = &instance.log_buffer;
                let inner_h = (oh.saturating_sub(3)) as usize;
                let total = buffer.len();

                let (range_start, range_end) = if follow || total <= inner_h {
                    let s = total.saturating_sub(inner_h);
                    (s, total)
                } else {
                    let end_pos = total.saturating_sub(scroll);
                    let start_pos = end_pos.saturating_sub(inner_h);
                    (start_pos, end_pos)
                };

                let digit_w = total.max(100).to_string().len().min(6);
                for (j, (_, stream, text)) in buffer.range(range_start..range_end).enumerate() {
                    let line_num = range_start + j + 1;
                    let color = match stream {
                        0 => theme.text_color(),
                        1 => Color::Red,
                        _ => theme.text_color(),
                    };
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("{:>width$} \u{2502} ", line_num, width = digit_w),
                            Style::new().fg(theme.muted_color()),
                        ),
                        Span::styled(text, Style::new().fg(color)),
                    ]));
                }

                if lines.is_empty() && title_bar_text.is_empty() {
                    lines.push(Line::from(Span::styled(
                        " (empty log)",
                        Style::new().fg(theme.muted_color()),
                    )));
                }
            } else {
                lines.push(Line::from(Span::styled(
                    " Task no longer running",
                    Style::new().fg(theme.muted_color()),
                )));
            }
        } else {
            lines.push(Line::from(Span::styled(
                " No task selected",
                Style::new().fg(theme.muted_color()),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            " No project selected",
            Style::new().fg(theme.muted_color()),
        )));
    }

    // ── Footer ─────────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        "  ─────────────────────────────────────────",
        Style::new().fg(theme.muted_color()),
    )));
    let footer_text = if follow {
        " Esc/q close  f:unfollow  \u{2191}/\u{2193} scroll "
    } else {
        " Esc/q close  f:follow  \u{2191}/\u{2193} scroll "
    };
    lines.push(Line::from(Span::styled(
        footer_text,
        Style::new().fg(theme.muted_color()),
    )));

    let para = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(theme.border_set())
                .title(title)
                .title_alignment(ratatui::layout::Alignment::Left)
                .style(Style::new().fg(theme.text_color())),
        );
    frame.render_widget(para, overlay);
}

/// Render a multi-tab log dashboard overlay showing all running tasks
/// for the current project. Tabs at the top, log content below.
pub fn render_log_dashboard(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let theme = &app.config.theme;
    let ow = (area.width as f32 * 0.9) as u16;
    let oh = (area.height as f32 * 0.8) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(ow)) / 2,
        y: (area.height.saturating_sub(oh)) / 2,
        width: ow,
        height: oh,
    };
    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(theme.bg_color())), overlay);

    // Collect running task keys for the current project
    let mut running_keys: Vec<String> = Vec::new();
    if let Some(ref proj) = app.log_viewing_project {
        for key in app.running_tasks.keys() {
            if key.starts_with(&format!("{}:", proj)) {
                running_keys.push(key.clone());
            }
        }
        running_keys.sort();
    }

    let tab_count = running_keys.len();
    let active_tab = if tab_count == 0 {
        0
    } else {
        app.log_dashboard_tab.min(tab_count - 1)
    };

    // Determine the task being viewed
    let viewing_task_key = running_keys.get(active_tab);
    let viewing_task_name = viewing_task_key.and_then(|k| k.split(':').next_back().map(String::from));

    let line_count = viewing_task_key
        .and_then(|k| app.running_tasks.get(k))
        .map_or(0, |inst| inst.log_buffer.len());

    let project_name = app
        .log_viewing_project
        .as_deref()
        .and_then(|p| Path::new(p).file_name().and_then(|n| n.to_str()))
        .unwrap_or("?");

    let mut lines: Vec<Line> = Vec::new();

    // ── Title bar ──────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        format!(" Log Dashboard: {}  [{} lines] ", project_name, line_count),
        Style::new()
            .bg(theme.accent_color())
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        "  ─────────────────────────────────────────",
        Style::new().fg(theme.muted_color()),
    )));

    // ── Tab bar ────────────────────────────────────────────────
    let mut tab_spans: Vec<Span> = Vec::new();
    tab_spans.push(Span::raw(" "));
    for (i, key) in running_keys.iter().enumerate() {
        let name = key.split(':').next_back().unwrap_or(key);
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
                Style::new().fg(theme.text_color()),
            ));
        }
    }
    lines.push(Line::from(tab_spans));
    lines.push(Line::from(Span::raw("")));

    // ── Log content with line numbers ──────────────────────────
    if let (Some(proj), Some(task_name)) = (&app.log_viewing_project, &viewing_task_name) {
        let task_key = format!("{}:{}", proj, task_name);
        if let Some(instance) = app.running_tasks.get(&task_key) {
            let buffer = &instance.log_buffer;
            let inner_h = (oh.saturating_sub(6)) as usize;
            let total = buffer.len();

            let (range_start, range_end) = if total <= inner_h {
                (0, total)
            } else {
                let end_pos = total.saturating_sub(app.log_scroll.min(total));
                let start_pos = end_pos.saturating_sub(inner_h);
                (start_pos, end_pos)
            };

            let digit_w = total.max(100).to_string().len().min(6);
            for (j, (_, stream, text)) in buffer.range(range_start..range_end).enumerate() {
                let line_num = range_start + j + 1;
                let color = match stream {
                    0 => theme.text_color(),
                    1 => Color::Red,
                    _ => theme.text_color(),
                };
                lines.push(Line::from(vec![
                        Span::styled(
                            format!("{:>width$} \u{2502} ", line_num, width = digit_w),
                            Style::new().fg(theme.muted_color()),
                        ),
                        Span::styled(text, Style::new().fg(color)),
                    ]));
                }
            } else {
                lines.push(Line::from(Span::styled(
                    " Task no longer running",
                Style::new().fg(theme.muted_color()),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            " No running tasks for this project",
            Style::new().fg(theme.muted_color()),
        )));
    }

    // ── Footer ─────────────────────────────────────────────────
    lines.push(Line::from(Span::styled(
        "  ─────────────────────────────────────────",
        Style::new().fg(theme.muted_color()),
    )));
    lines.push(Line::from(Span::styled(
        " Esc/q close  \u{2190}/\u{2192}/Tab switch  \u{2191}/\u{2193} scroll  f follow",
        Style::new().fg(theme.muted_color()),
    )));

    let para = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(theme.border_set())
                .style(Style::new().fg(theme.text_color())),
        );
    frame.render_widget(para, overlay);
}

