use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;

pub fn render_dashboard(app: &App, area: Rect, frame: &mut Frame) {
    let theme = &app.config.theme;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(app.config.theme.border_set())
        .title(" Dashboard ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();
    let running_count = app.running_tasks.len();

    if running_count == 0 {
        lines.push(Line::from(Span::styled(" No running tasks", Style::new().fg(theme.muted_color()))));
    } else {
        // Header row
        lines.push(Line::from(vec![
            Span::styled(format!(" {:<20} {:<15} {:<10} {:<10} {:8}", "Project", "Task", "Status", "Uptime", "Port"),
                Style::new().fg(theme.accent_color()).add_modifier(Modifier::BOLD)),
        ]));
        lines.push(Line::from(""));

        let mut entries: Vec<(String, String, String, String, String)> = Vec::new();
        for (task_key, instance) in &app.running_tasks {
            if let Some((proj_path, task_name)) = task_key.split_once(':') {
                let proj_name = std::path::Path::new(proj_path)
                    .file_name().and_then(|n| n.to_str()).unwrap_or(proj_path);
                let status_name = match instance.status {
                    crate::task::TaskStatus::Running => "Running",
                    crate::task::TaskStatus::Failed(_) => "Failed",
                    crate::task::TaskStatus::Stopped => "Stopped",
                    crate::task::TaskStatus::Crashing => "Crashing",
                    crate::task::TaskStatus::Idle => "Idle",
                };
                let uptime = instance.started_at.map(|s| {
                    let secs = s.elapsed().map(|d| d.as_secs()).unwrap_or(0);
                    if secs < 60 { format!("{}s", secs) }
                    else if secs < 3600 { format!("{}m{:02}s", secs/60, secs%60) }
                    else { format!("{}h{:02}m", secs/3600, (secs%3600)/60) }
                }).unwrap_or_else(|| "-".to_string());
                let port = instance.port.map(|p| p.to_string()).unwrap_or_else(|| "-".to_string());
                entries.push((proj_name.to_string(), task_name.to_string(), status_name.to_string(), uptime, port));
            }
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        let zebra_bg = Style::new().bg(theme.bg_color());
        for (idx, (proj, task, status, uptime, port)) in entries.iter().enumerate() {
            let sc = if status == "Running" { Color::Green }
                else if status == "Failed" || status == "Crashing" { Color::Red }
                else if status == "Stopped" { Color::Yellow }
                else { theme.muted_color() };

            let mut row_line = Line::from(vec![
                Span::styled(format!(" {:<20}", proj), Style::new().fg(theme.accent_color())),
                Span::styled(format!(" {:<15}", task), Style::new().fg(theme.text_color())),
                Span::styled(format!(" {:<10}", status), Style::new().fg(sc).add_modifier(Modifier::BOLD)),
                Span::styled(format!(" {:<10}", uptime), Style::new().fg(theme.muted_color())),
                Span::styled(format!(" {:8}", port), Style::new().fg(theme.muted_color())),
            ]);
            // Zebra striping on even rows
            if idx % 2 == 0 {
                row_line = row_line.style(zebra_bg);
            }
            lines.push(row_line);
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!(" {} running  |  [Tab] back  [s]top  [r]estart  [q] quit", running_count),
        Style::new().fg(theme.muted_color()),
    )));
    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(para, inner);
}
