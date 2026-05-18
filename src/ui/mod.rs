use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};

use crate::app::App;

mod activity_pane;
mod dashboard;
mod detail_pane;
mod git_log_pane;
mod help_screen;
mod history_pane;
mod log_overlay;
pub mod file_explorer;
mod settings_pane;
mod terminal_pane;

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
    let status_area = if has_search { chunks[3] } else { chunks[2] };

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
            .style(Style::new().bg(app.config.theme.accent_color()).fg(app.config.theme.muted_color()));
        frame.render_widget(search_bar, search_area);
    }

    // ── Main content ────────────────────────────────────────────
    match app.mode {
        crate::app::AppMode::Activity => {
            activity_pane::render_activity(app, main_area, frame);
        }
        crate::app::AppMode::Dashboard => {
            dashboard::render_dashboard(app, main_area, frame);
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
            app,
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

    // ── Log overlay ──────────────────────────────────────────
    if matches!(app.mode, crate::app::AppMode::LogView) {
        log_overlay::render_log_overlay(app, frame, app.log_scroll, app.log_follow);
    }

    // ── History overlay ──────────────────────────────────────
    if matches!(app.mode, crate::app::AppMode::History) {
        history_pane::render_history(app, frame);
    }

    // ── Log Dashboard overlay ───────────────────────────────
    if matches!(app.mode, crate::app::AppMode::LogDashboard) {
        log_overlay::render_log_dashboard(app, frame);
    }

    // ── Terminal overlay ──────────────────────────────────
    if matches!(app.mode, crate::app::AppMode::Terminal) {
        terminal_pane::render_terminal(app, frame);
    }

    // ── File explorer overlay ────────────────────────────
    if matches!(app.mode, crate::app::AppMode::Explore) {
        file_explorer::render_file_explorer(app, frame);
    }
}

// ── Header ───────────────────────────────────────────────────

fn render_header(app: &App, area: Rect, frame: &mut Frame) {
    let theme = &app.config.theme;
    let bg = Style::new().bg(theme.bg_color());

    let mut left_spans = vec![
        Span::styled(
            " Aigis ",
            Style::new()
                .fg(theme.accent_color())
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("──", Style::new().fg(theme.muted_color())),
        Span::styled(
            format!(" {} projects ", app.projects.len()),
            Style::new().fg(theme.muted_color()),
        ),
    ];

    let running = app.running_tasks.len();
    if running > 0 {
        left_spans.push(Span::styled("──", Style::new().fg(theme.muted_color())));
        left_spans.push(Span::styled(
            format!(" {} running ", running),
            Style::new().fg(theme.accent_color()).add_modifier(Modifier::BOLD),
        ));
    }

    let mut right_spans: Vec<Span> = Vec::new();
    if app.selection_mode {
        right_spans.push(Span::styled(
            format!(
                " VISUAL {}/{} ",
                app.selected_projects.len(),
                app.filtered_indices.len()
            ),
            Style::new().fg(theme.highlight_color()).add_modifier(Modifier::BOLD),
        ));
    }

    let left_w: usize = left_spans.iter().map(|s| s.content.chars().count()).sum();
    let right_w: usize = right_spans.iter().map(|s| s.content.chars().count()).sum();
    let fill_w = (area.width as usize).saturating_sub(left_w + right_w);
    left_spans.push(Span::raw(" ".repeat(fill_w)));
    left_spans.extend(right_spans);

    let line = Line::from(left_spans);
    let para = Paragraph::new(line).style(bg);
    frame.render_widget(para, area);
}

// ── Empty state ──────────────────────────────────────────────

fn render_empty(app: &App, area: Rect, frame: &mut Frame) {
    let msg = if app.projects.is_empty() {
        "No projects found. Add projects to ~/Projects"
    } else {
        "No matching projects"
    };
    let empty_msg = Paragraph::new(msg)
        .style(Style::new().fg(app.config.theme.muted_color()))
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

    let list_height = list_area.height.saturating_sub(2) as usize;
    let total = app.filtered_indices.len();
    let visible_rows = list_height.max(1);

    let scroll_offset = if total > visible_rows && app.selected_index > visible_rows / 2 {
        let offset = app.selected_index.saturating_sub(visible_rows / 2);
        offset.min(total.saturating_sub(visible_rows))
    } else {
        0
    };

    let items: Vec<ListItem> = app
        .filtered_indices
        .iter()
        .skip(scroll_offset)
        .take(visible_rows)
        .map(|&i| {
            let p = &app.projects[i];
            let is_selected = app.selected_projects.contains(&i);
            let sel_marker = if is_selected { "▸" } else { " " };
            let name_style = if is_selected {
                Style::new().fg(app.config.theme.highlight_color()).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(app.config.theme.text_color())
            };
            let name_span = Span::styled(format!(" {} {}", sel_marker, &p.name), name_style);
            let branch_span = match &p.git_status {
                Some(gs) => {
                    let color = app.config.theme.branch_color(gs.untracked > 0, gs.dirty);
                    Span::styled(format!("  {}", gs.branch), Style::new().fg(color))
                }
                None => Span::styled("  ?", Style::new().fg(app.config.theme.muted_color())),
            };
            let pr_span = match &p.github_info {
                Some(info) if info.pr_count.unwrap_or(0) > 0 => {
                    Span::styled(
                        format!(" PR:{}", info.pr_count.unwrap_or(0)),
                        Style::new().fg(app.config.theme.accent_color()),
                    )
                }
                _ => Span::raw(""),
            };
            ListItem::new(Line::from(vec![name_span, branch_span, pr_span]))
        })
        .collect();

    let list = Block::default()
        .borders(Borders::ALL)
        .border_set(app.config.theme.border_set())
        .title("Projects")
        .style(Style::new().fg(app.config.theme.text_color()));

    let list_widget = List::new(items)
        .block(list)
        .highlight_style(
            Style::new()
                .fg(app.config.theme.highlight_color())
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    let mut list_state = ratatui::widgets::ListState::default();
    let display_index = app.selected_index.saturating_sub(scroll_offset);
    list_state.select(Some(display_index));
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
    let theme = &app.config.theme;
    let is_activity = matches!(app.mode, crate::app::AppMode::Activity);
    let is_dashboard = matches!(app.mode, crate::app::AppMode::Dashboard);
    let bg = Style::new().bg(theme.bg_color());

    let key = |k: &str| -> Span<'static> {
        Span::styled(
            format!("[{}]", k),
            Style::new()
                .fg(theme.accent_color())
                .add_modifier(Modifier::BOLD),
        )
    };
    let label = |l: &str| -> Span<'static> {
        Span::styled(format!(" {} ", l), Style::new().fg(theme.muted_color()))
    };
    let sep = || -> Span<'static> {
        Span::styled(" │ ", Style::new().fg(theme.muted_color()))
    };
    let btn = |k: &str, l: &str| -> Vec<Span<'static>> {
        vec![key(k), label(l)]
    };

    let mut spans: Vec<Span> = Vec::new();

    if is_dashboard {
        spans.extend(btn("Tab", "back"));
        spans.push(sep());
        spans.extend(btn("s", "stop"));
        spans.extend(btn("r", "restart"));
        spans.push(sep());
        spans.extend(btn("q", "quit"));
    } else if is_activity {
        spans.extend(btn("Tab", "dashboard"));
        spans.push(sep());
        spans.extend(btn("q", "quit"));
    } else if has_search {
        spans.extend(btn("/", "type to filter"));
        spans.push(sep());
        spans.extend(btn("Esc", "cancel"));
        spans.extend(btn("Enter", "confirm"));
    } else {
        // ── Group 1: Search & Open ──
        spans.extend(btn("/", "search"));
        spans.extend(btn("v", "select"));
        spans.extend(btn("o", "open"));
        spans.extend(btn("Ctrl+o", "shell"));
        spans.push(sep());

        // ── Group 2: Task management ──
        spans.extend(btn("s", "start"));
        spans.extend(btn("S", "stop"));
        spans.extend(btn("r", "restart"));
        spans.push(sep());

        // ── Group 3: Logs & Git ──
        spans.extend(btn("l", "logs"));
        spans.extend(btn("g", "git-log"));
        spans.extend(btn("L", "lazygit"));
        spans.extend(btn("h", "history"));
        spans.push(sep());

        // ── Group 4: Navigation ──
        spans.extend(btn("Tab", "activity"));
        spans.extend(btn("Ctrl+d", "dash"));
        spans.push(sep());

        // ── Explore & Terminal ──
        spans.extend(btn("e", "explore"));
        spans.extend(btn("`", "term"));
        spans.push(sep());

        // ── Group 5: Help & Quit ──
        spans.extend(btn("?", "help"));
        spans.extend(btn("q", "quit"));
    }

    let line = Line::from(spans);
    let para = Paragraph::new(line).style(bg);
    frame.render_widget(para, area);
}
