use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};
use crate::app::App;

/// Render the embedded terminal overlay with streaming output and a real prompt.
pub fn render_terminal(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let ow = (area.width as f32 * 0.85) as u16;
    let oh = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width - ow) / 2, y: (area.height - oh) / 2,
        width: ow, height: oh,
    };
    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(app.config.theme.bg_color())), overlay);

    // Split: output (top ~75%) + cwd line + input (bottom)
    let [output_area, cwd_area, input_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(3),
    ]).areas(overlay);

    // ── Output area with scroll ──────────────────────────────────
    let inner_h = (output_area.height as usize).saturating_sub(3); // -2 borders, -1 footer
    let max_scroll = app.term_output.len().saturating_sub(inner_h);
    let scroll = app.term_scroll.min(max_scroll);

    let mut out_lines: Vec<Line> = Vec::new();
    for (stream, text) in app.term_output.iter().skip(scroll).take(inner_h) {
        let color = match stream {
            1 => Color::Red,
            _ => app.config.theme.text_color(),
        };
        out_lines.push(Line::from(Span::styled(text, Style::new().fg(color))));
    }

    // Footer with scroll position
    let total = app.term_output.len();
    let visible = out_lines.len();
    let footer_line = if total > 0 {
        let end = scroll + visible;
        format!(" Lines {}-{} of {} | Esc/q close ", scroll + 1, end, total)
    } else {
        " No output | Esc/q close ".to_string()
    };
    out_lines.push(Line::from(Span::styled(
        footer_line,
        Style::new().fg(app.config.theme.muted_color()),
    )));

    let out_para = Paragraph::new(out_lines)
        .block(Block::default().borders(Borders::ALL).border_set(app.config.theme.border_set()).title(" Terminal "));
    frame.render_widget(out_para, output_area);

    // ── CWD label ────────────────────────────────────────────────
    let cwd_text = match &app.term_cwd {
        Some(p) => format!(" CWD: {} ", p.display()),
        None => " CWD: ~ ".to_string(),
    };
    let cwd_span = Span::styled(cwd_text, Style::new().fg(app.config.theme.muted_color()));
    frame.render_widget(Paragraph::new(Line::from(cwd_span)), cwd_area);

    // ── Input area with real prompt ──────────────────────────────
    let user = std::env::var("USER").unwrap_or_else(|_| "user".into());
    let hostname = std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("HOST"))
        .unwrap_or_else(|_| {
            // fallback: try reading /etc/hostname
            std::fs::read_to_string("/etc/hostname")
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|_| "host".into())
        });
    let cwd_display = match &app.term_cwd {
        Some(p) => p.to_string_lossy().to_string(),
        None => "~".to_string(),
    };

    let prompt = format!("{}@{}:{} $ {}", user, hostname, cwd_display, app.term_input);
    let input_para = Paragraph::new(prompt)
        .style(Style::new().fg(app.config.theme.accent_color()));
    frame.render_widget(input_para, input_area);
}
