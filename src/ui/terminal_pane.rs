use ratatui::{
    layout::Rect, style::Style, text::{Line, Span},
    widgets::{Clear, Paragraph}, Frame,
};
use crate::app::App;

pub fn render_terminal(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let ow = (area.width as f32 * 0.9) as u16;
    let oh = (area.height as f32 * 0.8) as u16;
    let overlay = Rect {
        x: (area.width - ow) / 2, y: (area.height - oh) / 2,
        width: ow, height: oh,
    };
    frame.render_widget(Clear, overlay);
    frame.render_widget(Paragraph::new("").style(Style::new().bg(app.config.theme.bg_color())), overlay);

    if let Some(ref parser_lock) = app.term_parser
        && let Ok(parser) = parser_lock.lock()
    {
        let screen = parser.screen();
        let (rows, cols) = screen.size();
        if rows > 0 && cols > 0 {
            let has_content = screen.cell(0, 0).is_some_and(|c| {
                c.contents() != " " || c.fgcolor() != vt100::Color::Default
            });
            if has_content {
                let mut lines: Vec<Line> = Vec::new();
                for row in 0..rows {
                    let mut spans = Vec::new();
                    for col in 0..cols {
                        if let Some(cell) = screen.cell(row, col) {
                            let mut style = Style::default();
                            let fg = cell.fgcolor();
                            let bg = cell.bgcolor();
                            if fg != vt100::Color::Default {
                                style = style.fg(vt100_color_to_ratatui(fg));
                            }
                            if bg != vt100::Color::Default {
                                style = style.bg(vt100_color_to_ratatui(bg));
                            }
                            if cell.bold() {
                                style = style.add_modifier(ratatui::style::Modifier::BOLD);
                            }
                            spans.push(Span::styled(cell.contents().to_string(), style));
                        } else {
                            spans.push(Span::raw(" "));
                        }
                    }
                    lines.push(Line::from(spans));
                }

                let para = Paragraph::new(lines);
                frame.render_widget(para, overlay);
                return;
            }
        }
    }
    let loading = Paragraph::new(" Starting shell...\n\n Press Esc to return to Aigis")
        .style(Style::new().fg(app.config.theme.muted_color()));
    frame.render_widget(loading, overlay);
}

fn vt100_color_to_ratatui(c: vt100::Color) -> ratatui::style::Color {
    match c {
        vt100::Color::Default => ratatui::style::Color::Reset,
        vt100::Color::Idx(i) => ratatui::style::Color::Indexed(i),
        vt100::Color::Rgb(r, g, b) => ratatui::style::Color::Rgb(r, g, b),
    }
}
