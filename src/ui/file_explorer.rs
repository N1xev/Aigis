use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use std::path::Path;
use crate::app::App;

pub fn render_file_explorer(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let ow = (area.width as f32 * 0.85) as u16;
    let oh = (area.height as f32 * 0.8) as u16;
    let overlay = Rect {
        x: (area.width - ow) / 2,
        y: (area.height - oh) / 2,
        width: ow,
        height: oh,
    };
    frame.render_widget(Clear, overlay);
    frame.render_widget(
        Paragraph::new("").style(Style::new().bg(Color::Indexed(235))),
        overlay,
    );

    let [tree_area, preview_area] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
            .areas(overlay);

    if let Some(ref state) = app.explorer_state {
        let mut tree_lines: Vec<Line> = Vec::new();
        let indent = |depth: usize| "  ".repeat(depth);
        let project_path = &state.root;

        tree_lines.push(Line::from(vec![Span::styled(
            format!(
                " {} ",
                project_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("?")
            ),
            Style::new()
                .fg(app.config.theme.accent_color())
                .add_modifier(Modifier::BOLD),
        )]));
        tree_lines.push(Line::from(""));

        for (i, entry) in state.entries.iter().enumerate() {
            let is_selected = i == state.selected;
            let prefix = if is_selected { ">" } else { " " };
            let style = if is_selected {
                Style::new()
                    .fg(app.config.theme.highlight_color())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(app.config.theme.text_color())
            };
            let icon = if entry.is_dir {
                if state.open_dirs.contains(&entry.path) {
                    "v "
                } else {
                    "> "
                }
            } else {
                "  "
            };

            tree_lines.push(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(
                    format!("{}{}{}", indent(entry.depth), icon, entry.name),
                    style,
                ),
            ]));
        }

        let tree_para = Paragraph::new(tree_lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(app.config.theme.border_set())
                    .title(" Files "),
            );
        frame.render_widget(tree_para, tree_area);

        if let Some(entry) = state.entries.get(state.selected) {
            if !entry.is_dir {
                let preview_content = if state.preview_lines.is_empty() {
                    vec![Line::from(Span::styled(
                        "(empty or binary)",
                        Style::new().fg(app.config.theme.muted_color()),
                    ))]
                } else {
                    state
                        .preview_lines
                        .iter()
                        .map(|l| {
                            Line::from(Span::styled(
                                l,
                                Style::new().fg(app.config.theme.text_color()),
                            ))
                        })
                        .collect()
                };
                let preview_para = Paragraph::new(preview_content)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_set(app.config.theme.border_set())
                            .title(" Preview "),
                    )
                    .wrap(Wrap { trim: false });
                frame.render_widget(preview_para, preview_area);
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileNode {
    pub name: String,
    pub path: std::path::PathBuf,
    pub is_dir: bool,
    pub depth: usize,
}

#[derive(Debug, Clone)]
pub struct ExploreState {
    pub root: std::path::PathBuf,
    pub entries: Vec<FileNode>,
    pub open_dirs: std::collections::HashSet<std::path::PathBuf>,
    pub selected: usize,
    pub preview_lines: Vec<String>,
    pub preview_scroll: usize,
}

impl ExploreState {
    pub fn new(root: std::path::PathBuf) -> Self {
        let mut state = Self {
            root,
            entries: vec![],
            open_dirs: std::collections::HashSet::new(),
            selected: 0,
            preview_lines: vec![],
            preview_scroll: 0,
        };
        state.load_children(None, 0);
        state
    }

    pub fn load_children(&mut self, dir: Option<&Path>, depth: usize) {
        let target = dir.unwrap_or(&self.root);
        if !target.is_dir() {
            return;
        }

        let mut new_entries: Vec<FileNode> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(target) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    continue;
                }
                new_entries.push(FileNode {
                    name,
                    path: path.clone(),
                    is_dir: path.is_dir(),
                    depth,
                });
            }
        }
        new_entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));

        if dir.is_none() {
            self.entries = new_entries;
        } else {
            self.entries.extend(new_entries);
        }
    }
}
