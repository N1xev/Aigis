use std::collections::VecDeque;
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
    let ow = (area.width as f32 * 0.8) as u16;
    let oh = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width.saturating_sub(ow)) / 2,
        y: (area.height.saturating_sub(oh)) / 2,
        width: ow,
        height: oh,
    };
    frame.render_widget(Clear, overlay);

    // Build header info: task name + status + uptime
    let header_line = if let Some(ref proj_name) = app.log_viewing_project {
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
                format!(" {} [{}] uptime: {} ", task_name, status_str, uptime)
            } else {
                format!(" {} (stopped) ", task_name)
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    // Collect visible log lines
    let task_lines: Vec<Line> = if let Some(ref proj_name) = app.log_viewing_project {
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

                buffer
                    .range(range_start..range_end)
                    .map(|(_, stream, text)| {
                        let color = match stream {
                            0 => app.config.theme.text_color(),
                            1 => Color::Red,
                            _ => app.config.theme.text_color(),
                        };
                        Line::from(Span::styled(text, Style::new().fg(color)))
                    })
                    .collect()
            } else {
                vec![Line::from(
                    Span::styled("Task no longer running", Style::new().fg(app.config.theme.muted_color())),
                )]
            }
        } else {
            vec![Line::from(
                Span::styled("No task selected", Style::new().fg(app.config.theme.muted_color())),
            )]
        }
    } else {
        vec![Line::from(
            Span::styled("No project selected", Style::new().fg(app.config.theme.muted_color())),
        )]
    };

    let title = format!(
        " Logs: {}/{} ",
        app.log_viewing_project.as_deref().unwrap_or("?"),
        app.log_viewing_task.as_deref().unwrap_or("?")
    );

    let footer_text = if follow {
        " Esc/q to close | f: unfollow | Up/Down scroll "
    } else {
        " Esc/q to close | f: follow | Up/Down scroll "
    };

    let mut lines = Vec::new();
    // Header line with task info
    lines.push(Line::from(Span::styled(
        header_line,
        Style::new()
            .fg(app.config.theme.accent_color())
            .add_modifier(Modifier::BOLD),
    )));
    lines.extend(task_lines);
    lines.push(Line::from(Span::styled(
        footer_text,
        Style::new().fg(app.config.theme.muted_color()),
    )));

    let para = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .title_alignment(ratatui::layout::Alignment::Left)
                .style(Style::new().fg(app.config.theme.text_color())),
        );
    frame.render_widget(para, overlay);
}
