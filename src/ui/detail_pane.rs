use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::docker::docker_available;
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

    let [row1_area, row2_area, row3_area, docker_area, row4_area, tmux_area, row5_area] =
        Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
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
            &project.display_path,
            Style::new()
                .fg(app.config.theme.accent_color())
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
            let color = app.config.theme.branch_color(gs.untracked > 0, gs.dirty);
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

    // ── Docker section ────────────────────────────────────────────
    let docker_containers = crate::docker::get_containers_for_project(&project.path, &app.containers);
    let docker_lines = if app.docker_enabled && docker_available() && !docker_containers.is_empty() {
        let mut lines = vec![Line::from(vec![
            Span::styled("Docker:", Style::new().fg(Color::DarkGray)),
        ])];
        for container in &docker_containers {
            let status_color = if container.status.starts_with("Up") {
                Color::Green
            } else if container.status.starts_with("Exited") {
                Color::Red
            } else {
                Color::Yellow
            };
            lines.push(Line::from(vec![
                Span::styled("  ", Style::new().fg(Color::DarkGray)),
                Span::styled(&container.name, Style::new().fg(Color::Cyan)),
                Span::styled("  ", Style::new().fg(Color::DarkGray)),
                Span::styled(&container.status, Style::new().fg(status_color)),
            ]));
            if !container.ports.is_empty() && container.ports != "0.0.0.0:0->0/tcp" {
                lines.push(Line::from(vec![
                    Span::styled("     ", Style::new().fg(Color::DarkGray)),
                    Span::styled(&container.image, Style::new().fg(Color::White)),
                    Span::styled("  ", Style::new().fg(Color::DarkGray)),
                    Span::styled(&container.ports, Style::new().fg(Color::DarkGray)),
                ]));
            }
        }
        lines
    } else if app.docker_enabled && docker_available() && docker_containers.is_empty() {
        vec![Line::from(vec![
            Span::styled("Docker:", Style::new().fg(Color::DarkGray)),
            Span::styled("  No containers", Style::new().fg(Color::DarkGray)),
        ])]
    } else {
        // Docker not available — skip section entirely
        Vec::new()
    };

    let docker_widget = Paragraph::new(docker_lines);
    frame.render_widget(docker_widget, docker_area);

    // ── Row 4: GitHub info ────────────────────────────────────────
    let github_section: Vec<Line> = if app.github_enabled {
        match &project.github_info {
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
    }
    } else {
        Vec::new()
    };

    let row4 = Paragraph::new(github_section);
    frame.render_widget(row4, row4_area);

    // ── Tmux section ──────────────────────────────────────────────
    let session_opt =
        crate::tmux_mod::find_session_for_project(&project.name, &app.tmux_sessions);
    let tmux_lines = if app.tmux_enabled && crate::tmux_mod::tmux_available() {
        match &session_opt {
            Some(s) => {
                vec![
                    Line::from(vec![
                        Span::styled("tmux: ", Style::new().fg(Color::DarkGray)),
                        Span::styled(&s.name, Style::new().fg(Color::Green)),
                        Span::styled(
                            format!("  ({} windows)", s.windows),
                            Style::new().fg(Color::DarkGray),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Ctrl-k to kill", Style::new().fg(Color::DarkGray)),
                        Span::styled("  |  ", Style::new().fg(Color::DarkGray)),
                        Span::styled("Ctrl-t to attach", Style::new().fg(Color::DarkGray)),
                    ]),
                ]
            }
            None => {
                vec![
                    Line::from(vec![
                        Span::styled("tmux: ", Style::new().fg(Color::DarkGray)),
                        Span::styled("No session", Style::new().fg(Color::DarkGray)),
                    ]),
                    Line::from(Span::styled(
                        "Ctrl-t to create",
                        Style::new().fg(Color::DarkGray),
                    )),
                ]
            }
        }
    } else {
        Vec::new()
    };
    let tmux_widget = Paragraph::new(tmux_lines);
    frame.render_widget(tmux_widget, tmux_area);

    // ── Row 5: Recent commits ───────────────────────────────────
    let commits = crate::git::get_commit_history(&project.path, 5);
    let mut commit_lines: Vec<Line> = vec![Line::from(Span::styled(
        "Recent Commits:",
        Style::new()
            .fg(app.config.theme.header_color())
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
