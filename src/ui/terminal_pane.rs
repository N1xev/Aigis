use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};
use crate::app::App;

/// Render the embedded terminal overlay.
pub fn render_terminal(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let ow = (area.width as f32 * 0.85) as u16;
    let oh = (area.height as f32 * 0.7) as u16;
    let overlay = Rect {
        x: (area.width - ow) / 2, y: (area.height - oh) / 2,
        width: ow, height: oh,
    };
    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(Color::Indexed(235))), overlay);

    // Split: output (top 80%) + input (bottom 20%)
    let [output_area, input_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
    ]).areas(overlay);

    // Output area
    let mut out_lines: Vec<Line> = Vec::new();
    for (stream, text) in &app.term_output {
        let color = match stream {
            1 => Color::Red,
            _ => app.config.theme.text_color(),
        };
        out_lines.push(Line::from(Span::styled(text, Style::new().fg(color))));
    }
    if out_lines.is_empty() {
        out_lines.push(Line::from(Span::styled(" Type a command and press Enter", Style::new().fg(app.config.theme.muted_color()))));
    }
    let out_para = Paragraph::new(out_lines)
        .block(Block::default().borders(Borders::ALL).border_set(app.config.theme.border_set()).title(" Terminal "));
    frame.render_widget(out_para, output_area);

    // Input area
    let prompt = format!(" $ {}", app.term_input);
    let input_para = Paragraph::new(format!("{} ", prompt))
        .style(Style::new().fg(app.config.theme.accent_color()));
    frame.render_widget(input_para, input_area);
}
