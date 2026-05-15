use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use crate::app::App;

/// Render the detail pane for the selected project.
pub fn render_detail(app: &App, area: Rect, frame: &mut Frame) {
    if app.filtered_indices.is_empty() {
        return;
    }

    let real_index = app.filtered_indices[app.selected_index];
    let project = &app.projects[real_index];
    let git_status = &project.git_status;

    // ── Outer block ──────────────────────────────────────────────
    let block = Block::bordered().title("Details");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // ── Split inner area into rows ───────────────────────────────
    let rows = Layout::vertical([
        Constraint::Length(3), // Name + path
        Constraint::Length(3), // Branch info
        Constraint::Length(2), // File counts
        Constraint::Fill(1),   // Recent commits
    ])
    .areas::<4>(inner);

    // ── Row 1: Project name and path ─────────────────────────────
    let name_line = Line::from(vec![
        Span::styled("Name: ", Style::new().fg(Color::DarkGray)),
        Span::styled(
            &project.name,
            Style::new()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]);
    let path_line = Line::from(vec![
        Span::styled("Path: ", Style::new().fg(Color::DarkGray)),
        Span::styled(
            project.path.to_string_lossy(),
            Style::new().fg(Color::DarkGray),
        ),
    ]);
    let row1 = Paragraph::new(vec![name_line, path_line, Line::from("")]).wrap(Wrap { trim: false });
    frame.render_widget(row1, rows[0]);

    // ── Row 2: Branch info ──────────────────────────────────────
    let (branch_name, branch_color, ahead, behind) = match git_status {
        Some(gs) => {
            let color = if gs.untracked > 0 {
                Color::Red
            } else if gs.dirty {
                Color::Yellow
            } else {
                Color::Green
            };
            (gs.branch.clone(), color, gs.ahead, gs.behind)
        }
        None => ("?".to_string(), Color::DarkGray, 0, 0),
    };

    let branch_line = Line::from(vec![
        Span::styled("Branch: ", Style::new().fg(Color::DarkGray)),
        Span::styled(branch_name, Style::new().fg(branch_color)),
    ]);
    let ahead_behind_line = Line::from(vec![
        Span::styled(
            format!("Ahead: {}  Behind: {}", ahead, behind),
            Style::new().fg(Color::DarkGray),
        ),
    ]);
    let row2 = Paragraph::new(vec![
        Line::from(""),
        branch_line,
        ahead_behind_line,
    ]);
    frame.render_widget(row2, rows[1]);

    // ── Row 3: File counts ───────────────────────────────────────
    let (staged, unstaged, untracked) = match git_status {
        Some(gs) => (gs.staged, gs.unstaged, gs.untracked),
        None => (0, 0, 0),
    };

    let staged_color = if staged == 0 { Color::Green } else { Color::Yellow };
    let unstaged_color = if unstaged == 0 { Color::Green } else { Color::Yellow };
    let untracked_color = if untracked == 0 { Color::White } else { Color::Red };

    let file_counts_line = Line::from(vec![
        Span::styled("Staged: ", Style::new().fg(Color::DarkGray)),
        Span::styled(staged.to_string(), Style::new().fg(staged_color)),
        Span::styled("  Unstaged: ", Style::new().fg(Color::DarkGray)),
        Span::styled(unstaged.to_string(), Style::new().fg(unstaged_color)),
        Span::styled("  Untracked: ", Style::new().fg(Color::DarkGray)),
        Span::styled(untracked.to_string(), Style::new().fg(untracked_color)),
    ]);
    let row3 = Paragraph::new(vec![file_counts_line, Line::from("")]);
    frame.render_widget(row3, rows[2]);

    // ── Row 4: Recent commits ───────────────────────────────────
    let commits = crate::git::get_commit_history(&project.path, 5);
    let mut commit_lines: Vec<Line> = vec![Line::from(Span::styled(
        "Recent Commits:",
        Style::new()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    ))];

    if commits.is_empty() {
        commit_lines.push(Line::from(Span::styled(
            "  (no commits found)",
            Style::new().fg(Color::DarkGray),
        )));
    } else {
        for commit in &commits {
            commit_lines.push(Line::from(vec![
                Span::styled(
                    format!("{} ", commit.hash),
                    Style::new().fg(Color::DarkGray),
                ),
                Span::styled(&commit.message, Style::new().fg(Color::White)),
                Span::styled(
                    format!("  ({}, {})", commit.author, commit.time_ago),
                    Style::new().fg(Color::DarkGray),
                ),
            ]));
        }
    }

    let row4 = Paragraph::new(commit_lines).wrap(Wrap { trim: false });
    frame.render_widget(row4, rows[3]);
}
