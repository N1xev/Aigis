use std::collections::BTreeMap;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::task::TaskDef;

pub fn render_detail(app: &App, area: Rect, frame: &mut Frame) {
    if app.filtered_indices.is_empty() { return; }

    let real_index = app.filtered_indices[app.selected_index];
    let project = &app.projects[real_index];
    let git_status = &project.git_status;

    let [top_area, bottom_area] = Layout::vertical([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ]).areas(area);

    render_project_info(app, project, git_status, top_area, frame);
    render_task_list(app, project, bottom_area, frame);
}

fn render_project_info(app: &App, project: &crate::project::Project, git_status: &Option<crate::git::GitStatus>, area: Rect, frame: &mut Frame) {
    use crate::docker::docker_available;
    use crate::github::CiStatus;

    let theme = &app.config.theme;

    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(app.config.theme.border_set())
        .title("Info");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    // 1 line padding at top
    lines.push(Line::from(""));

    // Name
    lines.push(Line::from(vec![
        Span::styled(&project.name, Style::new().fg(theme.accent_color()).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  {}", project.display_path), Style::new().fg(theme.muted_color())),
    ]));

    // Branch
    if let Some(gs) = git_status {
        let bc = theme.branch_color(gs.untracked > 0, gs.dirty);
        lines.push(Line::from(vec![
            Span::styled("Branch: ", Style::new().fg(theme.muted_color())),
            Span::styled(&gs.branch, Style::new().fg(bc)),
            Span::styled(format!("  ↑{} ↓{}", gs.ahead, gs.behind), Style::new().fg(theme.muted_color())),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Staged: ", Style::new().fg(theme.muted_color())),
            Span::styled(format!("{}", gs.staged), Style::new().fg(if gs.staged == 0 { Color::Green } else { Color::Yellow })),
            Span::styled("  Unstaged: ", Style::new().fg(theme.muted_color())),
            Span::styled(format!("{}", gs.unstaged), Style::new().fg(if gs.unstaged == 0 { Color::Green } else { Color::Yellow })),
            Span::styled("  Untracked: ", Style::new().fg(theme.muted_color())),
            Span::styled(format!("{}", gs.untracked), Style::new().fg(if gs.untracked == 0 { theme.text_color() } else { Color::Red })),
        ]));
    }

    // GitHub
    if let Some(ref gh) = project.github_info {
        let pr_color = if gh.pr_count.unwrap_or(0) > 0 { theme.accent_color() } else { theme.muted_color() };
        let (ci_icon, ci_color) = match &gh.ci_status {
            Some(CiStatus::Success) => ("✓", Color::Green),
            Some(CiStatus::Failure) => ("✗", Color::Red),
            Some(CiStatus::Pending) => ("◌", Color::Yellow),
            _ => ("?", theme.muted_color()),
        };
        lines.push(Line::from(vec![
            Span::styled("GitHub: ", Style::new().fg(theme.muted_color())),
            Span::styled(format!("{}/{}", gh.owner, gh.repo), Style::new().fg(theme.accent_color())),
            Span::styled(format!("  PRs: {}", gh.pr_count.unwrap_or(0)), Style::new().fg(pr_color)),
            Span::styled(format!("  CI: {}", ci_icon), Style::new().fg(ci_color)),
        ]));
    }

    // Docker
    if docker_available() {
        let containers = crate::docker::get_containers_for_project(&project.path, &app.containers);
        if !containers.is_empty() {
            let c = &containers[0];
            let sc = if c.status.starts_with("Up") { Color::Green } else { Color::Red };
            lines.push(Line::from(vec![
                Span::styled("Docker: ", Style::new().fg(theme.muted_color())),
                Span::styled(c.name.clone(), Style::new().fg(theme.accent_color())),
                Span::styled(format!("  {}", c.status), Style::new().fg(sc)),
            ]));
        }
    }

    // tmux
    if crate::tmux_mod::tmux_available()
        && let Some(s) = crate::tmux_mod::find_session_for_project(&project.name, &app.tmux_sessions)
    {
        lines.push(Line::from(vec![
            Span::styled("tmux: ", Style::new().fg(theme.muted_color())),
            Span::styled(s.name, Style::new().fg(Color::Green)),
            Span::styled(format!("  {}w", s.windows), Style::new().fg(theme.muted_color())),
        ]));
    }

    // Recent commits
    let commits = crate::git::get_commit_history(&project.path, 6);
    if !commits.is_empty() {
        lines.push(Line::from(Span::styled("Recent:", Style::new().fg(theme.muted_color()))));
        for c in commits.iter().take(6) {
            lines.push(Line::from(vec![
                Span::styled(format!(" {}", c.hash), Style::new().fg(theme.muted_color())),
                Span::styled(format!(" {}", c.message), Style::new().fg(theme.text_color())),
                Span::styled(format!("  ({})", c.time_ago), Style::new().fg(theme.muted_color())),
            ]));
        }
    }

    // 1 line padding at bottom
    lines.push(Line::from(""));

    let para = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(para, inner);
}

fn render_task_list(app: &App, project: &crate::project::Project, area: Rect, frame: &mut Frame) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(app.config.theme.border_set())
        .title(" Tasks ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let theme = &app.config.theme;
    let project_path = project.path.to_string_lossy().to_string();
    let tasks = app.project_tasks.get(&project_path);

    let mut task_lines: Vec<Line> = Vec::new();

    // 1 line padding at top
    task_lines.push(Line::from(""));

    match tasks {
        Some(task_list) if !task_list.is_empty() => {
            let selected = app.task_selected_index.min(task_list.len().saturating_sub(1));

            let mut groups: BTreeMap<Option<String>, Vec<(usize, &TaskDef)>> = BTreeMap::new();
            for (i, t) in task_list.iter().enumerate() {
                groups.entry(t.group.clone()).or_default().push((i, t));
            }

            // Render groups
            for (group_name, group_tasks) in &groups {
                if let Some(name) = group_name {
                    task_lines.push(Line::from(vec![
                        Span::styled(format!(" ── {} ──", name), Style::new().fg(theme.header_color()).add_modifier(Modifier::BOLD)),
                    ]));
                }
                for (i, t) in group_tasks {
                    let task_key = format!("{}:{}", project_path, t.name);
                    let instance = app.running_tasks.get(&task_key);
                    let (status_text, status_color) = match instance {
                        Some(inst) => match inst.status {
                            crate::task::TaskStatus::Running => (" ● RUNNING", Color::Green),
                            crate::task::TaskStatus::Failed(_) => (" ✗ FAILED", Color::Red),
                            crate::task::TaskStatus::Stopped => (" ■ STOPPED", Color::Yellow),
                            crate::task::TaskStatus::Crashing => (" ⚠ CRASHING", Color::Red),
                            crate::task::TaskStatus::Idle => (" ○ idle", theme.muted_color()),
                        },
                        None => (" ○ idle", theme.muted_color()),
                    };
                    let is_selected = *i == selected;
                    let prefix = if is_selected { "▸" } else { " " };
                    let item_style = if is_selected {
                        Style::new().fg(theme.highlight_color()).add_modifier(Modifier::BOLD)
                    } else {
                        Style::new().fg(theme.text_color())
                    };

                    task_lines.push(Line::from(vec![
                        Span::styled(prefix, item_style),
                        Span::styled(format!(" {}", t.name), item_style),
                        Span::styled(status_text, Style::new().fg(status_color)),
                    ]));
                }
            }

            task_lines.push(Line::from(""));
            task_lines.push(Line::from(vec![
                Span::styled(" [s]tart  [x]stop  [r]estart", Style::new().fg(theme.accent_color()).add_modifier(Modifier::BOLD)),
            ]));
            task_lines.push(Line::from(vec![
                Span::styled(" [l]ogs  [h]istory", Style::new().fg(theme.accent_color()).add_modifier(Modifier::BOLD)),
            ]));
            // 1 line padding at bottom
            task_lines.push(Line::from(""));
        }
        _ => {
            task_lines.push(Line::from(Span::styled(" No tasks detected", Style::new().fg(theme.muted_color()))));
        }
    }

    let para = Paragraph::new(task_lines).wrap(Wrap { trim: false });
    frame.render_widget(para, inner);
}
