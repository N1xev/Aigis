use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::github::CiStatus;

pub fn render_detail(app: &App, area: Rect, frame: &mut Frame) {
    if app.filtered_indices.is_empty() {
        return;
    }

    let real_index = app.filtered_indices[app.selected_index];
    let project = &app.projects[real_index];
    let git_status = &project.git_status;

    let block = Block::bordered().title("Details");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [row1_area, row2_area, row3_area, row4_area, row5_area] =
        Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Fill(1),
        ])
        .areas(inner);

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
    frame.render_widget(row1, row1_area);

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
    frame.render_widget(row2, row2_area);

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
    frame.render_widget(row3, row3_area);

    // ── Row 4: GitHub info ────────────────────────────────────────
    let github_section: Vec<Line> = match &project.github_info {
        Some(info) => {
            let repo_line = Line::from(vec![
                Span::styled("GitHub: ", Style::new().fg(Color::DarkGray)),
                Span::styled(
                    format!("{}/{}", info.owner, info.repo),
                    Style::new().fg(Color::Cyan),
                ),
            ]);

            let pr_count = info.pr_count.unwrap_or(0);
            let pr_color = if pr_count > 0 { Color::Magenta } else { Color::DarkGray };
            let pr_text = format!("PRs: {}", pr_count);

            let (ci_icon, ci_color) = match &info.ci_status {
                Some(CiStatus::Success) => ("✓", Color::Green),
                Some(CiStatus::Failure) => ("✗", Color::Red),
                Some(CiStatus::Pending) => ("◌", Color::Yellow),
                Some(CiStatus::Unknown) | None => ("?", Color::DarkGray),
            };
            let ci_text = format!("CI: {} ", ci_icon);

            let status_line = Line::from(vec![
                Span::styled(pr_text, Style::new().fg(pr_color)),
                Span::raw("  "),
                Span::styled(ci_text, Style::new().fg(ci_color)),
            ]);

            vec![repo_line, status_line]
        }
        None => {
            if app.github_pending > 0 {
                vec![Line::from(Span::styled(
                    "GitHub: fetching...",
                    Style::new().fg(Color::DarkGray),
                ))]
            } else {
                vec![]
            }
        }
    };

    let row4 = Paragraph::new(github_section);
    frame.render_widget(row4, row4_area);

    // ── Row 5: Recent commits ───────────────────────────────────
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

    let row5 = Paragraph::new(commit_lines).wrap(Wrap { trim: false });
    frame.render_widget(row5, row5_area);
}
