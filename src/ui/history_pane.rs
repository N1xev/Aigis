use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

use crate::app::App;

pub fn render_history(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let ow = (area.width as f32 * 0.7) as u16;
    let oh = (area.height as f32 * 0.6) as u16;
    let overlay = Rect {
        x: (area.width - ow) / 2,
        y: (area.height - oh) / 2,
        width: ow,
        height: oh,
    };
    frame.render_widget(Clear, overlay);

    let mut lines: Vec<Line> = Vec::new();

    if let (Some(proj), Some(task_name)) = (&app.log_viewing_project, &app.log_viewing_task) {
        let runs = crate::task::history::load_history(proj, task_name);

        if runs.is_empty() {
            lines.push(Line::from(Span::styled(
                "No history yet",
                Style::new().fg(app.config.theme.muted_color()),
            )));
        } else {
            // Header
            lines.push(Line::from(vec![
                Span::styled(
                    format!(" {:<3} {:<20} {:<10} {:<5}  Status", "#", "Started", "Duration", "Exit"),
                    Style::new()
                        .fg(app.config.theme.accent_color())
                        .add_modifier(Modifier::BOLD),
                ),
            ]));

            // Apply scroll offset
            let scroll = app.history_scroll;
            let display_runs: Vec<_> = runs.iter().rev().skip(scroll).collect();

            for (i, run) in display_runs.iter().enumerate() {
                let run_num = runs.len() - (scroll + i);
                let started = &run.started_at[..19.min(run.started_at.len())]; // truncate ISO
                let dur = run
                    .duration_secs
                    .map_or("-".to_string(), |s| format!("{}s", s));
                let exit = run
                    .exit_code
                    .map_or("-".to_string(), |c| c.to_string());
                let (status_icon, status_color) = match run.status.as_str() {
                    "completed" => ("✓", Color::Green),
                    "failed" => ("✗", Color::Red),
                    "killed" => ("■", Color::Yellow),
                    _ => ("?", Color::DarkGray),
                };

                lines.push(Line::from(vec![
                    Span::styled(
                        format!(" {:<3}", run_num),
                        Style::new().fg(app.config.theme.text_color()),
                    ),
                    Span::styled(
                        format!(" {:<20}", started),
                        Style::new().fg(app.config.theme.muted_color()),
                    ),
                    Span::styled(
                        format!(" {:<10}", dur),
                        Style::new().fg(app.config.theme.muted_color()),
                    ),
                    Span::styled(
                        format!(" {:<5}", exit),
                        Style::new().fg(app.config.theme.muted_color()),
                    ),
                    Span::styled(
                        format!(" {}", status_icon),
                        Style::new()
                            .fg(status_color)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " Esc/q to close  |  \u{2191}\u{2193} scroll ",
        Style::new().fg(app.config.theme.muted_color()),
    )));

    let para = Paragraph::new(lines)
        .block(
            Block::bordered()
                .title(" Task History ")
                .style(Style::new().fg(app.config.theme.text_color())),
        )
        .wrap(Wrap { trim: false });
    frame.render_widget(para, overlay);
}
