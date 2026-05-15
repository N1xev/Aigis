use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, Paragraph},
    Frame,
};

use crate::app::App;

mod activity_pane;
mod detail_pane;
mod git_log_pane;
mod help_screen;
mod settings_pane;

/// Render the application UI into the given frame.
pub fn render(app: &App, frame: &mut Frame) {
    // ── Background fill ─────────────────────────────────────────
    // Opaque background using theme colour before any other widgets.
    let bg_style = Style::new().bg(app.config.theme.bg_color());
    frame.render_widget(Clear, frame.area());
    frame.render_widget(Paragraph::new("").style(bg_style), frame.area());

    let has_search = matches!(app.mode, crate::app::AppMode::Search);

    let constraints = if has_search {
        vec![
            Constraint::Length(1), // header
            Constraint::Length(1), // search bar
            Constraint::Fill(1),   // main content
            Constraint::Length(1), // status bar
        ]
    } else {
        vec![
            Constraint::Length(1), // header
            Constraint::Fill(1),   // main content
            Constraint::Length(1), // status bar
        ]
    };

    let chunks = Layout::vertical(constraints).split(frame.area());
    let header_area = chunks[0];
    let main_area = if has_search { chunks[2] } else { chunks[1] };
    let status_area = chunks[if has_search { 3 } else { 2 }];

    // ── Header bar ──────────────────────────────────────────────
    render_header(app, header_area, frame);

    // ── Search bar ──────────────────────────────────────────────
    if has_search {
        let search_area = chunks[1];
        let search_text = if app.search_query.is_empty() {
            "  Search: /".to_string()
        } else {
            format!("  Search: /{}", app.search_query)
        };
        let search_bar = Paragraph::new(search_text)
            .style(Style::new().bg(Color::Blue).fg(Color::White));
        frame.render_widget(search_bar, search_area);
    }

    // ── Main content ────────────────────────────────────────────
    match app.mode {
        crate::app::AppMode::Activity => {
            activity_pane::render_activity(app, main_area, frame);
        }
        _ => {
            if app.filtered_indices.is_empty() {
                render_empty(app, main_area, frame);
            } else {
                render_project_list(app, main_area, frame);
                render_detail_pane(app, main_area, frame);
            }
        }
    }

    // ── Status bar ──────────────────────────────────────────────
    render_status(app, has_search, status_area, frame);

    // ── Help overlay (on top of everything) ───────────────────
    if matches!(app.mode, crate::app::AppMode::Help) {
        help_screen::render_help(app, frame);
    }

    // ── Git log overlay ──────────────────────────────────────
    if matches!(app.mode, crate::app::AppMode::GitLog) {
        git_log_pane::render_git_log(
            app.git_branch.as_deref(),
            &app.git_staged,
            &app.git_unstaged,
            &app.git_untracked,
            &app.git_log_lines,
            app.git_log_scroll,
            frame,
        );
    }

    // ── Settings overlay ─────────────────────────────────────
    if matches!(app.mode, crate::app::AppMode::Settings) {
        settings_pane::render_settings(app, frame);
    }
}

// ── Header ───────────────────────────────────────────────────

fn render_header(app: &App, area: Rect, frame: &mut Frame) {
    let [header_left, header_right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    let title = Paragraph::new("Aigis")
        .style(Style::new().fg(app.config.theme.header_color()).add_modifier(Modifier::BOLD));
    frame.render_widget(title, header_left);

    let has_filter = app.filtered_indices.len() < app.projects.len();
    let count_label = if has_filter {
        Paragraph::new(format!(
            "{}/{} projects",
            app.filtered_indices.len(),
            app.projects.len()
        ))
        .style(Style::new().fg(Color::DarkGray))
        .alignment(Alignment::Right)
    } else {
        Paragraph::new(format!("{} projects", app.projects.len()))
            .style(Style::new().fg(Color::DarkGray))
            .alignment(Alignment::Right)
    };
    frame.render_widget(count_label, header_right);
}

// ── Empty state ──────────────────────────────────────────────

fn render_empty(app: &App, area: Rect, frame: &mut Frame) {
    let msg = if app.projects.is_empty() {
        "No projects found. Add projects to ~/Projects"
    } else {
        "No matching projects"
    };
    let empty_msg = Paragraph::new(msg)
        .style(Style::new().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(empty_msg, area);
}

// ── Project list ─────────────────────────────────────────────

fn render_project_list(app: &App, area: Rect, frame: &mut Frame) {
    let [list_area, _detail_area] = Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(70),
    ])
    .areas(area);

    let items: Vec<ListItem> = app
        .filtered_indices
        .iter()
        .map(|&i| {
            let p = &app.projects[i];
            let indent = "  ".repeat(p.depth.saturating_sub(1));
            let display_name = format!("{}{}", indent, p.display_path);
            let name_span = Span::raw(display_name.clone());
            let branch_span = match &p.git_status {
                Some(gs) => {
                    let color = app.config.theme.branch_color(gs.untracked > 0, gs.dirty);
                    Span::styled(format!("  {}", gs.branch), Style::new().fg(color))
                }
                None => Span::styled("  ?", Style::new().fg(Color::DarkGray)),
            };
            let pr_span = match &p.github_info {
                Some(info) if info.pr_count.is_some_and(|c| c > 0) => {
                    Span::styled(
                        format!(" PR:{}", info.pr_count.unwrap()),
                        Style::new().fg(Color::Magenta),
                    )
                }
                _ => Span::raw(""),
            };
            ListItem::new(Line::from(vec![name_span, branch_span, pr_span]))
        })
        .collect();

    let list = Block::bordered()
        .title("Projects")
        .style(Style::new().fg(Color::White));

    let list_widget = List::new(items)
        .block(list)
        .highlight_style(
            Style::new()
                .fg(app.config.theme.highlight_color())
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    let mut list_state = ratatui::widgets::ListState::default();
    list_state.select(Some(app.selected_index));
    frame.render_stateful_widget(list_widget, list_area, &mut list_state);
}

// ── Detail pane ──────────────────────────────────────────────

fn render_detail_pane(app: &App, area: Rect, frame: &mut Frame) {
    let [_list_area, detail_area] = Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(70),
    ])
    .areas(area);
    detail_pane::render_detail(app, detail_area, frame);
}

// ── Status bar ───────────────────────────────────────────────

fn render_status(app: &App, has_search: bool, area: Rect, frame: &mut Frame) {
    let is_activity = matches!(app.mode, crate::app::AppMode::Activity);
    let docker_bindings = if crate::docker::docker_available() {
        " [Ctrl+l] logs  [Ctrl+r] restart  [Ctrl+s] stop"
    } else {
        ""
    };
    let status_text: String = if is_activity {
        " [Tab] back to projects  [q] quit ".to_string()
    } else if has_search {
        " [/] type to filter  [Esc] cancel  [Enter] confirm ".to_string()
    } else {
        format!(
            " [/] search  [o] open  [s] shell  [t] tests  [l] git-log  [L] lazygit{}  [S] settings  [?] help  [Tab] activity  [q] quit ",
            docker_bindings,
        )
    };
    let status = Paragraph::new(status_text)
        .style(Style::new().bg(Color::DarkGray).fg(Color::White));
    frame.render_widget(status, area);
}
