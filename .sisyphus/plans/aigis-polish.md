# Aigis — UI Polish & Behavioral Fixes

## Overview

5 issues to fix across the Aigis codebase. `cargo build` 0 warnings after each.

---

## Issue 1: History Overlay → 2-Pane Layout

**Current**: Single-pane overlay with list of past runs. Scrolling moves the viewport.

**Target**: Split history overlay into left pane (40%: run list with #/started/duration/exit/status) and right pane (60%: full log content of the selected run, scrollable independently).

**Files**: `src/ui/history_pane.rs`, `src/app.rs`

**Changes**:
- Add `history_selected_index: usize` and `history_log_scroll: usize` to `App` struct
- In `render_history()`: split the overlay area 40/60 horizontally
- Left pane: render run list (same as current but with `>` selection indicator on `history_selected_index`)
- Right pane: load and render log file of the selected run via `task::log::read_log()`
- ↑/↓ move `history_selected_index` (not scroll viewport)
- Inline scroll within the log pane uses `history_log_scroll`

---

## Issue 2: Arrow Keys = History Selection, Not Viewport Scroll

**Current**: In history mode, ↑/↓ scroll the Paragraph viewport. In log view mode, ↑/↓ scroll the log viewport.

**Target**: In history mode, ↑/↓ move the selected history entry. The right pane updates to show that run's logs. In log view mode, ↑/↓ scroll log content.

**Files**: `src/app.rs` (handle_history_key)

**Changes**:
- `handle_history_key`: ↑/↓ change `history_selected_index` (clamp to 0..len-1), not scroll offset
- When selection changes, load the corresponding log file into a display buffer
- Keep separate `history_log_scroll` for vertical scrolling within the log pane

---

## Issue 3: Task Start/Stop Should NOT Suspend TUI

**Current**: ALL actions go through `restore_terminal() → do_action → reinit_terminal()`. This means even `StartTask` (which just spawns a background process with piped I/O) and `StopTask` (which just sends a kill signal) flicker the terminal.

**Target**: Only actions that require user terminal interaction should suspend:
- SUSPEND: `OpenEditor`, `OpenShell`, `RunTests`, `OpenGitTool` (lazygit)
- NO SUSPEND: `StartTask`, `StopTask`, `RestartTask`, `DockerLogs`, `DockerRestart`, `DockerStop`, `TmuxAttach`, `TmuxKill`

**Files**: `src/main.rs` (dispatch_action + event loop)

**Changes**:
- Split the action dispatch into two paths in the event loop:
  ```rust
  // Background actions — no terminal suspend needed
  if action.is_background() {
      dispatch_action(&action, app);
  } else {
      // Terminal actions — need suspend/resume
      restore_terminal()?;
      dispatch_action(&action, app);
      reinit_terminal(terminal)?;
  }
  ```
- Add `fn is_background(&self) -> bool` method on Action enum in `app.rs`

---

## Issue 4: Ctrl+L Opens Multi-Tab Log Dashboard

**Current**: `l` opens logs for the currently selected/focused task. Terminal suspend happens for task actions.

**Target**: `Ctrl+l` opens a new log dashboard overlay showing ALL running tasks for the current project, with tabs at the top. Each tab = one task's live log stream. ←/→ or Tab switches tabs.

**Files**: `src/app.rs`, `src/ui/log_overlay.rs`, `src/ui/mod.rs`

**Changes**:
- Add `log_dashboard_tab: usize` to `App` (which task tab is selected)
- Add `AppMode::LogDashboard` variant (or reuse LogView for this)
- `Ctrl+l` handler: open LogDashboard mode, set `log_dashboard_tab = 0`
- In `render_log_overlay()` (or new render function): render tab bar at top showing task names, highlight active tab
- Content shows live log stream of the selected task
- ←/→ change `log_dashboard_tab`, Esc closes
- Keep `l` (no Ctrl) for existing behavior or redirect it to the dashboard

---

## Issue 5: UI Polish Pass

**Current**: Many visual inconsistencies — cramped text, inconsistent spacing, bare-bones overlays.

**Target**: Clean, professional TUI with consistent spacing, better use of color, visual hierarchy.

**Files**: `src/ui/mod.rs`, `src/ui/detail_pane.rs`, `src/ui/dashboard.rs`, `src/ui/settings_pane.rs`, `src/ui/help_screen.rs`, `src/ui/activity_pane.rs`

**Changes**:
1. **Detail pane**: Add top/bottom padding (1 line) in each section. Use consistent `Style` spacing.
2. **Dashboard**: Add alternating row colors (zebra striping) for readability. Better column alignment.
3. **Settings**: Use consistent toggle style [x]/[ ] with proper spacing. Add section separators.
4. **Help screen**: Better key/description alignment. Consistent border style.
5. **Activity pane**: Better date group headers. Consistent spacing between entries.
6. **Status bar**: Add subtle separators between button groups. Better use of dim/bright colors.
7. **Lists**: Ensure consistent highlight style across all lists (project list, history, dashboard).
8. **Background**: Verify opaque background fills properly on all screens.

---

## Execution Plan

| Step | Issue | Files | Scope |
|------|-------|-------|-------|
| 1 | 3: No-suspend dispatch | `src/main.rs`, `src/app.rs` | ~30 lines |
| 2 | 4: Ctrl+L tab dashboard | `src/app.rs`, `src/ui/log_overlay.rs` | ~100 lines |
| 3 | 1+2: History 2-pane | `src/ui/history_pane.rs`, `src/app.rs` | ~120 lines |
| 4 | 5: UI polish | All `src/ui/*.rs` | ~200 lines across all files |

Steps 1 and 3 are independent. Step 2 depends on 1. Step 4 is independent.

**Execute order**: Step 1 → Step 2 → Step 3 → Step 4
