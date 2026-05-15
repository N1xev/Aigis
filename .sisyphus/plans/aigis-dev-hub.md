# Aigis — Terminal Dev Project Hub

## TL;DR

> **Quick Summary**: Build "Aigis" — a terminal-based Dev Project Hub that auto-discovers your projects, shows git status at a glance, enables quick actions (open in editor, run tests, cd), integrates with GitHub PRs/CI, Docker, and tmux. It's the "home screen" for your terminal development workflow.
>
> **Deliverables**:
> - A TUI application written in Rust using ratatui 0.30 + crossterm 0.29
> - 11 incremental phases, each producing a `cargo run`-able program
> - Project auto-discovery from configurable directories
> - Git status display (branch, dirty files, ahead/behind, commit history)
> - Quick actions (spawn editor, shell, test runner, lazygit)
> - Fuzzy search across projects
> - GitHub PR count + CI status integration
> - Activity feed (recent commits across all projects)
> - Docker container awareness + process monitoring
> - tmux session management per project
> - Config file, color themes, custom keybindings, CLI args
>
> **Estimated Effort**: Large (~11 phases, ~40-60 hours total for a Rust beginner)
> **Parallel Execution**: YES — 5 waves
> **Critical Path**: Phase 0 → Phase 1 → Phase 2 → Phase 3 → Phase 4 → Phase 5 → Phase 6 → Phase 7 → Phase 8 → Phase 9 → Phase 10

---

## Context

### Original Request

The user wanted to build a "full-featured" TUI tool in Rust that is genuinely needed by developers, not another file manager (crowded space). After research, we identified the TUI Dev Project Hub as a genuinely underserved category with high daily need.

### Interview Summary

**Key Decisions**:
- **Language**: Rust (user is a beginner — knows basic syntax, ownership, borrowing)
- **TUI Framework**: ratatui 0.30 + crossterm 0.29 (latest stable, May 2026)
- **Project name**: "Aigis" (after Zeus's shield)
- **Concept**: Dev Project Hub — terminal home screen showing all projects, their git status, quick actions, integrations
- **Build approach**: Incremental phases, each `cargo run`-able, progressive complexity
- **No async for early phases**: Git status via `std::process::Command` (sync, fast)
- **GitHub API added in Phase 6+**: reqwest async with tokio runtime
- **Git status via `git` CLI commands**, not `git2` crate (simpler, more portable, beginner-friendly)
- **Terminal suspend/resume pattern** for spawning external editors/shells

**Research Findings**:
- **ATAC** (3.6K★) dominates the TUI API client space — API client path is crowded
- **TUI Project Hub space is EMPTY** — no good terminal-native solution exists
- `gh` CLI (v2.92) available for GitHub integration
- `tmux` (v3.6) available for workspace management
- `nvim` available as editor ($EDITOR)
- ratatui 0.30 uses modular architecture (ratatui-core, ratatui-widgets, ratatui-crossterm)
- `ratatui-textarea` v0.9.1 available for text input (compatible with ratatui 0.30)
- git commands confirmed working: `branch --show-current`, `status --short`, `log -1`, `rev-list --count`

### Metis Review

[Metis findings to be incorporated post-generation — see Metis session]

---

## Work Objectives

### Core Objective

Build a TUI Dev Project Hub ("Aigis") that serves as the developer's terminal "home screen" — auto-discovering projects, showing live git status, enabling quick actions, and integrating with GitHub/Docker/tmux to reduce context-switching overhead.

### Concrete Deliverables

- `src/main.rs` — Entry point, CLI arg parsing (clap), TUI initialization
- `src/app.rs` — App state machine, mode enum (Browse/Search/Detail/Help), event loop
- `src/project.rs` — Project discovery (filesystem scanning), metadata caching
- `src/git.rs` — Git status detection via CLI commands, status parsing
- `src/github.rs` — GitHub API client (PR counts, CI status via gh CLI or reqwest)
- `src/actions.rs` — Quick action dispatchers (spawn editor, shell, test runner)
- `src/activity.rs` — Cross-project activity aggregation (commits, PRs)
- `src/docker.rs` — Docker container awareness
- `src/tmux.rs` — tmux session management
- `src/config.rs` — Configuration file loading (TOML), defaults
- `src/ui/` — All TUI rendering (main layout, sidebar, detail pane, status bar, help screen)
- `~/.config/aigis/config.toml` — User configuration file
- Package via `cargo` for distribution

### Definition of Done

- [ ] After each phase: `cargo run` starts the app in alternate screen
- [ ] After each phase: 'q' quits the app cleanly and restores terminal
- [ ] After each phase: No dead code, no warnings, `cargo clippy` clean
- [ ] Final product covers ALL projects in configured directories
- [ ] Final product shows git status (branch, dirty, ahead/behind, commits) per project
- [ ] Final product enables quick actions (editor, shell, tests, git log)
- [ ] Final product has fuzzy search across projects
- [ ] Final product integrates GitHub PRs/CI
- [ ] Final product has activity feed, Docker awareness, tmux integration
- [ ] Final product is configurable via TOML file + CLI args

### Must Have

- Auto-discovery of projects from configurable base directories
- Git status at a glance (branch name, dirty/clean, color-coded)
- Quick actions (open in $EDITOR, open shell, run tests, open lazygit)
- Fuzzy search / filter by project name
- Split-pane layout (project list + details)
- Clean, performant TUI (0% CPU when idle, instant response to input)
- Quit cleanly, restore terminal state

### Must NOT Have (Guardrails)

- NO persistent database (projects are discovered from filesystem each session)
- NO cloud sync/collaboration features (keep it local-first)
- NO JavaScript/scripting engine (avoid boa_engine bloat)
- NO external dependencies beyond what's explicitly listed
- NO async for git operations (sync git commands are fast enough for <100 repos)
- NO daemon mode (it's a TUI app, not a background service)
- NO GUI/Web interface (terminal-only)

---

## Verification Strategy

> **UNIVERSAL RULE: ZERO HUMAN INTERVENTION**
>
> ALL tasks in this plan MUST be verifiable WITHOUT any human action.
> The executing agent verifies everything programmatically.

### Test Decision
- **Infrastructure exists**: NO (new project)
- **Automated tests**: NO (beginner project, focus on working app)
- **Framework**: N/A
- **Primary verification**: Agent-Executed QA Scenarios (Bash + interactive_bash/tmux)

### Agent-Executed QA Scenarios (MANDATORY — ALL tasks)

Every task includes scenarios using:
- **Bash** — for `cargo build`, `cargo run`, file operations, git operations
- **interactive_bash (tmux)** — for TUI interaction (send keystrokes, capture output, verify rendering)

**Evidence paths**: `.sisyphus/evidence/task-{N}-{scenario-name}.{png,txt}`

---

## Execution Strategy

### Parallel Execution Waves

```
Wave 1 (Phase 0-1): Project skeleton + project discovery
├── Phase 0: "Hello Aigis" — cargo init, TUI bootstrap
└── Phase 1: "Show Me Projects" — directory scanning, List widget

Wave 2 (Phase 2-3): Git awareness + actions
├── Phase 2: "Git Status" — branch, dirty, colors
└── Phase 3: "Quick Actions" — editor, shell, tests

Wave 3 (Phase 4-5): Rich display + search
├── Phase 4: "Rich Detail" — split pane, full git info
└── Phase 5: "Find Your Project" — fuzzy search

Wave 4 (Phase 6-7): External integrations
├── Phase 6: "GitHub Integration" — PRs, CI status
└── Phase 7: "Activity Feed" — commit timeline

Wave 5 (Phase 8-10): Power features + polish
├── Phase 8: "Docker & Services" — container awareness
├── Phase 9: "tmux Workspaces" — session management
└── Phase 10: "Your Aigis" — config, themes, help
```

### Dependency Matrix

| Phase | Depends On | Blocks | Can Parallelize With |
|-------|------------|--------|---------------------|
| 0 | None | 1 | — |
| 1 | 0 | 2, 3, 4, 5 | — |
| 2 | 1 | 3, 4 | — |
| 3 | 2 | 6, 7, 8, 9 | — |
| 4 | 2 | 5 | — |
| 5 | 4 | 6 | — |
| 6 | 5 | 7 | — |
| 7 | 6 | 10 | — |
| 8 | 3 | 10 | 9 |
| 9 | 3 | 10 | 8 |
| 10 | 7, 8, 9 | — | — |

---

## TODOs

---

- [ ] 0. **Phase 0: "Hello Aigis" — Project Skeleton & TUI Bootstrap**

  **What to do**:
  - Initialize cargo project in `/home/samouly/Projects/Rust/Aigis`
  - Set up Cargo.toml with dependencies:
    ```toml
    [dependencies]
    ratatui = { version = "0.30", default-features = false, features = ["crossterm", "all-widgets", "macros"] }
    crossterm = "0.29"
    ```
  - Create `src/main.rs` with minimal TUI:
    - Enter alternate screen, enable raw mode via crossterm
    - Clear screen, display centered text: "Aigis — Dev Project Hub v0.1.0"
    - Event loop: `event::poll(250ms)`, handle 'q' to quit
    - On quit: leave alternate screen, disable raw mode, restore cursor
  - Create `src/app.rs` with skeleton `App` struct and `AppMode` enum
  - Create `src/ui/mod.rs` with basic `render` function
  - Ensure `cargo build` succeeds with no warnings
  - Ensure `cargo clippy` passes (or configure clippy)

  **Must NOT do**:
  - NO project scanning yet (Phase 1)
  - NO git operations yet (Phase 2)
  - NO complex state management
  - NO external UI libraries beyond ratatui + crossterm

  **Recommended Agent Profile**:
  - **Category**: `quick`
    - Reason: Bootstrap task — well-defined, straightforward, no exploration needed
  - **Skills**: none needed

  **Parallelization**: NO — Phase 0. Sequential: Phase 0 → Phase 1.
  **Blocks**: Phase 1

  **Acceptance Criteria**:
  - [ ] `cargo build` exits with code 0, no warnings
  - [ ] `cargo run` shows "Aigis — Dev Project Hub" centered on screen
  - [ ] Pressing 'q' exits cleanly, terminal is restored
  - [ ] `cargo clippy` passes (or explicitly configured to allow certain lints)
  - [ ] No dead code, no unused imports

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: App starts and renders correctly
    Tool: Bash
    Preconditions: Cargo project initialized, dependencies resolved
    Steps:
      1. cd /home/samouly/Projects/Rust/Aigis && cargo build 2>&1
      2. Assert: exit code 0
      3. cargo run & (background)
      4. sleep 1
      5. Assert: process is running (pgrep -f "target/debug/aigis" or cargo run output)
      6. kill %1 2>/dev/null
    Expected Result: Build succeeds, app starts
    Evidence: Build output captured

  Scenario: Quit restores terminal
    Tool: interactive_bash (tmux)
    Preconditions: Build complete
    Steps:
      1. tmux new-session -d -s aigis-test
      2. tmux send-keys -t aigis-test "cd /home/samouly/Projects/Rust/Aigis && cargo run" Enter
      3. sleep 2
      4. tmux send-keys -t aigis-test "q"
      5. sleep 1
      6. tmux capture-pane -t aigis-test -p
      7. Assert: Terminal prompt is visible (app exited cleanly)
      8. tmux kill-session -t aigis-test
    Expected Result: App exits cleanly, terminal prompt visible
    Evidence: tmux pane capture
  ```

  **Commit**: YES
  - Message: `feat: initialize Aigis TUI project skeleton`
  - Files: Cargo.toml, src/main.rs, src/app.rs, src/ui/mod.rs
  - Pre-commit: `cargo build`

---

- [ ] 1. **Phase 1: "Show Me Projects" — Auto-Discovery & Listing**

  **What to do**:
  - Create `src/project.rs` with project discovery logic:
    - Scan configurable directories (default: `$HOME/Projects`, `$HOME/dev`, `$HOME/src`)
    - Directories must be git repos (contain `.git` dir) to be included
    - Collect: project name (directory name), full path, last modified time
    - Store in `Vec<Project>` on the `App` struct
  - Add dependency: `dirs` crate (for finding home directory)
  - Update `src/ui/mod.rs` to render:
    - Header bar with app name + project count
    - List widget showing project names
    - Selected item highlighted with different style
  - Add arrow key navigation (up/down) to change selection
  - Handle edge cases:
    - No projects found → show "No projects found" message
    - Config directory doesn't exist → show warning
    - Permission denied → skip and continue
  - Create test projects for verification: `/tmp/aigis-test-repos/proj-a`, `/tmp/aigis-test-repos/proj-b`

  **Must NOT do**:
  - NO git status yet (Phase 2)
  - NO detail pane yet (Phase 4)
  - NO search yet (Phase 5)
  - Don't scan recursively beyond 1 level per base dir

  **Recommended Agent Profile**:
  - **Category**: `visual-engineering`
    - Reason: First TUI rendering with List widget, layout, styling
  - **Skills**: none needed

  **Parallelization**: NO — Sequential: Phase 0 → Phase 1.
  **Blocks**: Phase 2, 3, 4, 5
  **Blocked By**: Phase 0

  **References**:
  - Pattern: `std::fs::read_dir` for scanning directories (native, no external crate needed)
  - Pattern: ratatui `List` widget for displaying items
  - Pattern: ratatui `Style` and `Color` for highlighting

  **Acceptance Criteria**:
  - [ ] `cargo build` succeeds with no warnings
  - [ ] App shows list of discovered git repos from default directories
  - [ ] Up/down arrow keys change selection
  - [ ] "No projects found" displayed when scanning yields nothing
  - [ ] Test repos in `/tmp/` are discoverable when added to config

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Discovers projects and navigates
    Tool: Bash
    Preconditions: Phase 0 complete
    Steps:
      1. mkdir -p /tmp/aigis-test-repos/proj-a /tmp/aigis-test-repos/proj-b
      2. cd /tmp/aigis-test-repos/proj-a && git init -q
      3. cd /tmp/aigis-test-repos/proj-b && git init -q
      4. cd /home/samouly/Projects/Rust/Aigis
      5. cargo build 2>&1
      6. Assert: exit code 0
    Expected Result: Build succeeds
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add project auto-discovery with List widget navigation`
  - Files: src/project.rs, src/app.rs, src/ui/mod.rs, Cargo.toml
  - Pre-commit: `cargo build`

---

- [ ] 2. **Phase 2: "Git Status" — Branch, Dirty State & Colors**

  **What to do**:
  - Create `src/git.rs` with git status detection:
    - `fn get_branch(path: &Path) -> Option<String>` — runs `git branch --show-current`
    - `fn is_dirty(path: &Path) -> io::Result<bool>` — runs `git status --short` and checks for output
    - `fn get_git_status(path: &Path) -> Option<GitStatus>` — aggregates all info
  - Define `GitStatus` struct:
    ```rust
    struct GitStatus {
        branch: String,
        dirty: bool,
        ahead: usize,
        behind: usize,
        staged: usize,
        unstaged: usize,
        untracked: usize,
    }
    ```
  - On app start, for each discovered project, run git status commands **sequentially** (no parallelism yet — keep it simple for a beginner)
  - Cache results on the `Project` struct
  - Display in the List widget:
    - `{branch_name}` next to project name
    - Color: green (clean), yellow (dirty), red (untracked/uncommitted)
    - Use different `Style` per status
  - Handle edge cases:
    - Non-git directory → skip (shouldn't happen since Phase 1 filters)
    - Git command fails → show "?" for unknown, don't crash
    - Detached HEAD → show commit hash

  **Must NOT do**:
  - NO detail pane yet (Phase 4)
  - NO async/parallel git operations (Phase 6+)
  - NO ahead/behind display yet (Phase 4 — needs remote tracking)
  - NO periodic refresh (manual restart for now)

  **Recommended Agent Profile**:
  - **Category**: `visual-engineering`
    - Reason: Styling, color-coding, rendering git status in list
  - **Skills**: none needed

  **Parallelization**: NO — Sequential: Phase 1 → Phase 2.
  **Blocks**: Phase 3, 4
  **Blocked By**: Phase 1

  **Acceptance Criteria**:
  - [ ] Each project shows branch name next to its name
  - [ ] Clean repos highlighted in green, dirty in yellow/red
  - [ ] Projects without git detected gracefully
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Git status displayed correctly
    Tool: Bash
    Preconditions: Test repos from Phase 1 exist
    Steps:
      1. cd /tmp/aigis-test-repos/proj-a
      2. touch dirty-file.txt
      3. cd /home/samouly/Projects/Rust/Aigis
      4. cargo build 2>&1
      5. Assert: exit code 0
      6. cargo run &
      7. sleep 2
      8. # Verify via tmux that branch names are displayed
      9. kill %1 2>/dev/null
    Expected Result: Build succeeds, branch names visible
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add git status detection with color-coded branch display`
  - Files: src/git.rs, src/project.rs, src/app.rs, src/ui/mod.rs
  - Pre-commit: `cargo build`

---

- [ ] 3. **Phase 3: "Quick Actions" — Interactive Project Actions**

  **What to do**:
  - Create `src/actions.rs` with action handlers:
    - `Enter` / `o`: Open project in `$EDITOR` (spawn editor, suspend TUI)
    - `Enter` / `s`: Open shell in project directory (spawn shell, suspend TUI)
    - `t`: Run tests (detect `Cargo.toml` → `cargo test`, `package.json` → `npm test`, `Makefile` → `make test`, else fallback)
    - `l`: Open `lazygit` if available, else show git log
    - `y`: Copy project path to clipboard (if clipboard crate available)
  - Implement terminal suspend/resume pattern:
    - Leave alternate screen
    - Spawn external process (inherit stdin/stdout/stderr)
    - Wait for process to exit
    - Re-enter alternate screen, clear, re-render
  - Add status bar at bottom showing available keybindings
  - Handle errors gracefully (editor not found, tests failing, etc. — show message in status bar)
  - Add dependency: `clap` (for future CLI args — add now for structure)

  **Must NOT do**:
  - NO project detail pane yet (Phase 4)
  - NO search yet (Phase 5)
  - NO complex keybinding system (simple match for now)

  **Recommended Agent Profile**:
  - **Category**: `unspecified-low`
    - Reason: Process spawning and terminal management — system-level but straightforward
  - **Skills**: none needed

  **Parallelization**: NO — Sequential.
  **Blocks**: Phase 6, 7, 8, 9
  **Blocked By**: Phase 2

  **Acceptance Criteria**:
  - [ ] `Enter`/`o` opens project in $EDITOR (or shows helpful error if none set)
  - [ ] `s` opens shell in project directory
  - [ ] `t` runs tests for detected build system
  - [ ] `l` opens lazygit or shows git log
  - [ ] Status bar shows available keybindings
  - [ ] Terminal is cleanly restored after suspending/resuming

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Status bar shows keybindings
    Tool: interactive_bash (tmux)
    Preconditions: Phase 2 complete
    Steps:
      1. tmux new-session -d -s aigis-test
      2. tmux send-keys -t aigis-test "cd /home/samouly/Projects/Rust/Aigis && cargo run" Enter
      3. sleep 3
      4. tmux capture-pane -t aigis-test -p
      5. Assert: Status bar visible at bottom with keybinding hints
      6. tmux kill-session -t aigis-test
    Expected Result: Status bar visible
    Evidence: tmux pane capture
  ```

  **Commit**: YES
  - Message: `feat: add quick actions (editor, shell, tests, lazygit) with terminal suspend/resume`
  - Files: src/actions.rs, src/app.rs, src/ui/mod.rs, src/ui/status_bar.rs, Cargo.toml
  - Pre-commit: `cargo build`

---

- [ ] 4. **Phase 4: "Rich Detail" — Split-Pane with Full Git Info**

  **What to do**:
  - Convert layout from single-list to **split-pane**:
    - Left panel (30%): project list with git status
    - Right panel (70%): project detail view
  - Create `src/ui/detail_pane.rs` with:
    - Project name and full path
    - Git branch, ahead/behind counts (run `git rev-list --count HEAD..@{upstream}` etc.)
    - Staged/unstaged/untracked file counts
    - Last 5 commits: message, author, time ago, short hash
    - Color-coded indicators for each metric
  - Add `ahead` and `behind` fields to `GitStatus`
  - Run `git log -5 --format="%s|%an|%ar|%h"` for commit history
  - Add `g` key to toggle between grid modes
  - Make the split resizable (optional for now, fixed split is fine)

  **Must NOT do**:
  - NO diff viewer yet (way too complex)
  - NO inline file preview
  - NO search yet (Phase 5)
  - NO async operations (keep sync for now)

  **Recommended Agent Profile**:
  - **Category**: `visual-engineering`
    - Reason: Complex layout with split panes, formatting commit data
  - **Skills**: none needed

  **Parallelization**: NO — Sequential: Phase 2 → Phase 4.
  **Blocks**: Phase 5
  **Blocked By**: Phase 2

  **References**:
  - ratatui `Layout::split` for horizontal/vertical pane splitting
  - ratatui `Paragraph` widget for detail content
  - ratatui `Scrollbar` if detail content exceeds pane height

  **Acceptance Criteria**:
  - [ ] Split-pane layout renders correctly (list left, detail right)
  - [ ] Detail pane shows project name, path, branch, ahead/behind
  - [ ] Detail pane shows last 5 commits with message, author, time, hash
  - [ ] Navigating up/down updates the detail pane
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Split pane displays project details
    Tool: Bash
    Preconditions: Phase 2+3 complete, test repos exist
    Steps:
      1. cd /home/samouly/Projects/Rust/Aigis
      2. cargo build 2>&1
      3. Assert: exit code 0
    Expected Result: Build succeeds
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add split-pane layout with rich git detail view`
  - Files: src/ui/detail_pane.rs, src/ui/mod.rs, src/git.rs, src/app.rs
  - Pre-commit: `cargo build`

---

- [ ] 5. **Phase 5: "Find Your Project" — Fuzzy Search**

  **What to do**:
  - Add `/` key to enter search mode
  - Create an `InputState` struct (or integrate `ratatui-textarea`):
    ```rust
    struct InputState {
        buffer: String,
        cursor_position: usize,
    }
    ```
  - Display search bar at top of screen when in search mode
  - As user types, filter the project list in real-time:
    - Simple substring match first (case-insensitive)
    - Show only projects matching the query
    - Update selected index to first match
  - Add `Esc` to cancel search and restore full list
  - Add `Enter` in search mode to confirm and stay filtered
  - Add dependency: `ratatui-textarea = "0.9"` for text input widget
  - Handle edge cases:
    - Empty query → show all projects
    - No matches → show "No matching projects"
    - Very long query → truncate display, don't crash

  **Must NOT do**:
  - NO fuzzy scoring algorithm (simple substring is fine for now)
  - NO search history
  - NO persistent search state across sessions

  **Recommended Agent Profile**:
  - **Category**: `visual-engineering`
    - Reason: Text input widget, search bar UI, real-time filtering
  - **Skills**: none needed

  **Parallelization**: NO — Sequential: Phase 4 → Phase 5.
  **Blocks**: Phase 6
  **Blocked By**: Phase 4

  **Acceptance Criteria**:
  - [ ] Pressing `/` shows search bar
  - [ ] Typing filters the project list in real-time
  - [ ] `Esc` cancels search, restores full list
  - [ ] "No matching projects" shown when no matches
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Search filters project list
    Tool: interactive_bash (tmux)
    Preconditions: Phase 4 complete, test repos exist
    Steps:
      1. tmux new-session -d -s aigis-test
      2. tmux send-keys -t aigis-test "cd /home/samouly/Projects/Rust/Aigis && cargo run" Enter
      3. sleep 3
      4. tmux send-keys -t aigis-test "/"
      5. sleep 1
      6. Assert: Search bar visible
      7. tmux kill-session -t aigis-test
    Expected Result: Search bar appears on '/'
    Evidence: tmux pane capture
  ```

  **Commit**: YES
  - Message: `feat: add fuzzy search with real-time project filtering`
  - Files: Cargo.toml, src/ui/search_bar.rs, src/app.rs, src/ui/mod.rs
  - Pre-commit: `cargo build`

---

- [ ] 6. **Phase 6: "GitHub Integration" — PRs & CI Status**

  **What to do**:
  - Create `src/github.rs` with:
    - `fn get_pr_count(remote_url: &str) -> Option<usize>` — use `gh` CLI for now (simpler than API auth): `gh pr list --repo <owner/repo> --limit 100 --json number | jq length`
    - `fn get_ci_status(remote_url: &str) -> Option<CiStatus>` — `gh run list --repo <owner/repo> --limit 1 --json conclusion,status`
    - Parse remote URL from git config to get owner/repo
  - Define `CiStatus` enum: `Success`, `Failure`, `Pending`, `Unknown`
  - Add display fields to project list and detail pane:
    - Badge showing open PR count
    - CI status icon (✓ green, ✗ red, ◌ yellow, ? gray)
  - Run GitHub queries **in background thread** (first introduction of threading):
    - Spawn thread via `std::thread::spawn`
    - Use `std::sync::mpsc` channel to send results back to main thread
    - Show loading indicators while fetching
  - Handle edge cases:
    - No remote configured → show nothing, no error
    - `gh` not authenticated → show "gh not logged in" message once
    - Network error → show "?" indicator, retry on next refresh
    - Rate limiting → back off gracefully
  - Add dependency: `reqwest` (for direct API calls if gh CLI is unavailable — optional for now)

  **Must NOT do**:
  - NO OAuth flow (rely on `gh` CLI authentication)
  - NO GitHub webhooks (polling only)
  - NO rate limit handling beyond basic backoff
  - NO gitlab support yet (keep it github-only)

  **Recommended Agent Profile**:
  - **Category**: `unspecified-low`
    - Reason: Background threading, mpsc channels, subprocess management
  - **Skills**: none needed

  **Parallelization**: NO — Sequential: Phase 5 → Phase 6.
  **Blocks**: Phase 7
  **Blocked By**: Phase 5

  **Acceptance Criteria**:
  - [ ] Projects with GitHub remotes show PR count
  - [ ] Projects with GitHub Actions show CI status
  - [ ] Non-GitHub projects show nothing (no error)
  - [ ] Loading indicators shown while fetching
  - [ ] `gh` not authenticated → graceful message
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: GitHub integration loads without crashing
    Tool: Bash
    Preconditions: gh CLI authenticated (check: gh auth status)
    Steps:
      1. cd /home/samouly/Projects/Rust/Aigis
      2. cargo build 2>&1
      3. Assert: exit code 0
    Expected Result: Build succeeds
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add GitHub PR count and CI status via gh CLI`
  - Files: src/github.rs, src/app.rs, src/ui/detail_pane.rs, Cargo.toml
  - Pre-commit: `cargo build`

---

- [ ] 7. **Phase 7: "Activity Feed" — Cross-Project Timeline**

  **What to do**:
  - Create `src/activity.rs` with:
    - `fn get_recent_commits(projects: &[Project], depth: usize) -> Vec<CommitEvent>`
    - For each project, run `git log --all --since="7 days ago" --format="%h|%s|%an|%ar|%D"`
    - Parse output into `CommitEvent` structs
    - Sort all events by date (newest first)
    - Limit to top 50 events
  - Add a third "tab" or view mode:
    - Toggle with `Tab` key: Project List → Detail → Activity
    - Activity view shows timeline of commits across ALL projects
  - Display format:
    ```
    ── Today ──────────────────────────────
    aigis        fix: resolve path issue   2h ago
    my-app       feat: add user auth       4h ago
    ── Yesterday ───────────────────────────
    blog         docs: update README      22h ago
    ```
  - Add relative time formatting ("2h ago", "3d ago")
  - Handle edge cases:
    - No recent activity → show "No activity in the last 7 days"
    - Very long commit messages → truncate with ellipsis
    - Git log fails for a project → skip it silently
  - Add dependency: none needed (all via `git log` CLI)
  - **Performant implementation**: Run all git log commands using a **thread pool** (`rayon` or manual threads with channels). Collect results and sort.

  **Must NOT do**:
  - NO persistent activity log (resets on each app start)
  - NO push/PR events (commits only for now)
  - NO file-level diff display
  - NO infinite scroll (cap at 50 events)

  **Recommended Agent Profile**:
  - **Category**: `visual-engineering`
    - Reason: Date formatting, timeline layout, visual grouping
  - **Skills**: none needed

  **Parallelization**: NO — Sequential: Phase 6 → Phase 7.
  **Blocks**: Phase 10
  **Blocked By**: Phase 6

  **Acceptance Criteria**:
  - [ ] `Tab` cycles through views: List → Detail → Activity → List
  - [ ] Activity view shows commits from last 7 days across all projects
  - [ ] Events are sorted newest-first
  - [ ] Grouped by date (Today, Yesterday, etc.)
  - [ ] No duplicate or missing events
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Activity view cycles via Tab
    Tool: Bash
    Preconditions: Phase 6 complete
    Steps:
      1. cd /home/samouly/Projects/Rust/Aigis
      2. cargo build 2>&1
      3. Assert: exit code 0
    Expected Result: Build succeeds
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add cross-project activity feed with commit timeline`
  - Files: src/activity.rs, src/app.rs, src/ui/activity_pane.rs, src/ui/mod.rs
  - Pre-commit: `cargo build`

---

- [ ] 8. **Phase 8: "Docker & Services" — Container Awareness**

  **What to do**:
  - Create `src/docker.rs`:
    - `fn get_running_containers() -> Vec<ContainerInfo>` — parse `docker ps --format "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Ports}}\t{{.Status}}"`
    - `fn get_container_for_project(project_path: &Path) -> Option<&ContainerInfo>` — match containers to projects by volume mounts or naming convention
    - `struct ContainerInfo { id: String, name: String, image: String, ports: String, status: String }`
  - Add "Services" section to the detail pane (Phase 4):
    - Show running containers related to the selected project
    - Show ports exposed
    - Show status (Up X hours, Exited, etc.)
  - Add quick actions for containers (in detail pane):
    - `Ctrl-l`: View container logs
    - `Ctrl-r`: Restart container
    - `Ctrl-s`: Stop container
  - Make Docker integration **optional**:
    - Check if `docker` command exists at startup
    - If not found, show nothing (no errors)
    - Don't block startup if docker isn't available
  - Handle edge cases:
    - Docker not installed → graceful skip
    - Docker daemon not running → show warning once
    - No containers match → show "No containers"

  **Must NOT do**:
  - NO Docker SDK crate (keep it CLI-based)
  - NO docker compose integration (basic docker only)
  - NO image management (pull, build)
  - NO Kubernetes support

  **Recommended Agent Profile**:
  - **Category**: `unspecified-low`
    - Reason: CLI integration, process management, parsing docker output
  - **Skills**: none needed

  **Parallelization**: YES — Can run in parallel with Phase 9 (tmux).
  **Blocked By**: Phase 3
  **Blocks**: Phase 10

  **Acceptance Criteria**:
  - [ ] Docker section appears in detail pane for projects with containers
  - [ ] Container name, image, ports, status displayed
  - [ ] Docker not installed → no errors, empty section
  - [ ] `Ctrl-l/r/s` work for container actions (if docker available)
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Docker integration doesn't crash when docker unavailable
    Tool: Bash
    Preconditions: Phase 3 complete, docker may or may not be installed
    Steps:
      1. cd /home/samouly/Projects/Rust/Aigis
      2. cargo build 2>&1
      3. Assert: exit code 0
    Expected Result: Build succeeds regardless of docker availability
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add Docker container awareness and quick actions`
  - Files: src/docker.rs, src/ui/detail_pane.rs, src/app.rs, Cargo.toml (if needed)
  - Pre-commit: `cargo build`

---

- [ ] 9. **Phase 9: "tmux Workspaces" — Session Management**

  **What to do**:
  - Create `src/tmux.rs`:
    - `fn list_sessions() -> Vec<TmuxSession>` — parse `tmux list-sessions -F "#{session_name}:#{session_windows}:#{session_created}"`
    - `fn create_session(name: &str, path: &Path) -> Result<()>` — `tmux new-session -d -s <name> -c <path>`
    - `fn attach_session(name: &str)` — `tmux attach-session -t <name>`
    - `fn kill_session(name: &str)` — `tmux kill-session -t <name>`
    - `fn session_for_project(name: &str) -> Option<String>` — matches tmux session name to project
  - Add tmux section to the detail pane (Phase 4):
    - Show existing tmux session for this project
    - Show: session name, window count, creation time
  - Add quick actions:
    - `Ctrl-t`: Create or attach tmux session for this project
    - `Ctrl-k`: Kill tmux session for this project
  - Auto-naming convention: use project name as session name
  - Handle edge cases:
    - tmux not installed → graceful skip
    - Session name conflicts → append suffix
    - Outside of tmux (`$TMUX` not set) → can still create/manage sessions

  **Must NOT do**:
  - NO tmux configuration management (.tmux.conf editing)
  - NO session layout presets
  - NO tmuxinator-like project templates

  **Recommended Agent Profile**:
  - **Category**: `unspecified-low`
    - Reason: CLI integration, tmux command interface, session management
  - **Skills**: none needed

  **Parallelization**: YES — Can run in parallel with Phase 8 (Docker).
  **Blocked By**: Phase 3
  **Blocks**: Phase 10

  **Acceptance Criteria**:
  - [ ] tmux section appears in detail pane
  - [ ] Existing sessions for project shown with window count
  - [ ] `Ctrl-t` creates/attaches session
  - [ ] `Ctrl-k` kills session
  - [ ] tmux not installed → no errors
  - [ ] `cargo build` with no warnings

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: tmux integration loads without crashing
    Tool: Bash
    Preconditions: Phase 3 complete, tmux installed
    Steps:
      1. cd /home/samouly/Projects/Rust/Aigis
      2. cargo build 2>&1
      3. Assert: exit code 0
    Expected Result: Build succeeds
    Evidence: Build output
  ```

  **Commit**: YES
  - Message: `feat: add tmux workspace management (create/attach/kill sessions)`
  - Files: src/tmux.rs, src/ui/detail_pane.rs, src/app.rs
  - Pre-commit: `cargo build`

---

- [ ] 10. **Phase 10: "Your Aigis" — Configuration, CLI, Themes & Polish**

  **What to do**:
  - Create `src/config.rs`:
    - Load config from `~/.config/aigis/config.toml`
    - Default config if file doesn't exist (auto-create it)
    - Fields:
      ```toml
      # Directories to scan for projects
      project_dirs = ["~/Projects", "~/dev", "~/src"]
      
      # Refresh interval in seconds (0 = no auto-refresh)
      refresh_interval = 30
      
      # Editor command (default: $EDITOR env var)
      editor = "nvim"
      
      # Keybindings (customizable)
      [keybindings]
      quit = "q"
      search = "/"
      open_editor = "o"
      open_shell = "s"
      run_tests = "t"
      open_git = "g"
      next_tab = "tab"
      
      # Theme
      [theme]
      clean_branch = "green"
      dirty_branch = "yellow"
      untracked_branch = "red"
      selected_bg = "reversed"
      
      # GitHub settings
      [github]
      enabled = true
      pr_limit = 10
      ```
  - Add CLI argument parsing via `clap`:
    - `aigis` — start normally
    - `aigis --path ~/Code/my-project` — start in specific directory
    - `aigis --help` — show help
    - `aigis --version` — show version
    - `aigis --config ~/custom-config.toml` — custom config path
    - `aigis --no-integrations` — start without GitHub/Docker/tmux (pure project hub)
  - Create `src/ui/help_screen.rs`:
    - Press `?` to show full help overlay
    - List all keybindings with descriptions
    - Version info
    - Repository link
    - `Esc` or `q` to close
  - Add theme support:
    - Read colors from config
    - Apply to all styled elements
    - Provide a built-in dark theme and a light theme
  - Polish:
    - Smooth transitions between modes
    - Error messages in status bar (auto-dismiss after 5s)
    - Loading spinners for network operations
    - Mouse support (click to select projects)
    - `Ctrl-c` handling (graceful shutdown)
  - Ensure `cargo clippy` passes with minimal warnings
  - Add `README.md` with description, screenshot, install instructions
  - Add `rust-version = "1.86"` to Cargo.toml

  **Must NOT do**:
  - NO plugin system (way too complex)
  - NO package manager (cargo install is enough)
  - NO automatic updates mechanism
  - NO telemetry/analytics

  **Recommended Agent Profile**:
  - **Category**: `unspecified-high`
    - Reason: Config file handling, CLI args, theming — many small interconnected pieces
  - **Skills**: none needed

  **Parallelization**: NO — Final integration phase. Must come after Phases 7, 8, 9.
  **Blocked By**: Phase 7, 8, 9

  **Acceptance Criteria**:
  - [ ] Config file auto-created at `~/.config/aigis/config.toml`
  - [ ] Config changes picked up on restart
  - [ ] `--help`, `--version`, `--path`, `--config` CLI args work
  - [ ] `?` shows help overlay with all keybindings
  - [ ] Theme colors applied consistently
  - [ ] `Ctrl-c` exits cleanly
  - [ ] Mouse click selects project
  - [ ] `cargo clippy` passes
  - [ ] `README.md` written

  **Agent-Executed QA Scenarios**:
  ```
  Scenario: Help screen displays on '?'
    Tool: interactive_bash (tmux)
    Preconditions: All previous phases complete
    Steps:
      1. tmux new-session -d -s aigis-test
      2. tmux send-keys -t aigis-test "cd /home/samouly/Projects/Rust/Aigis && cargo run" Enter
      3. sleep 3
      4. tmux send-keys -t aigis-test "?"
      5. sleep 1
      6. tmux capture-pane -t aigis-test -p
      7. Assert: Help text visible with keybindings
      8. tmux kill-session -t aigis-test
    Expected Result: Help screen appears
    Evidence: tmux pane capture

  Scenario: CLI --help works
    Tool: Bash
    Preconditions: Build complete
    Steps:
      1. cargo run -- --help 2>&1
      2. Assert: stdout contains "Usage: aigis"
      3. Assert: stdout contains "--help"
      4. Assert: stdout contains "--version"
    Expected Result: Help text printed to stdout
    Evidence: Command output
  ```

  **Commit**: YES
  - Message: `feat: add configuration, CLI args, theming, help screen, and polish`
  - Files: src/config.rs, src/ui/help_screen.rs, src/app.rs, src/ui/mod.rs, Cargo.toml, README.md
  - Pre-commit: `cargo build && cargo clippy`

---

## Commit Strategy

| After Phase | Message | Pre-commit |
|-------------|---------|------------|
| 0 | `feat: initialize Aigis TUI project skeleton` | `cargo build` |
| 1 | `feat: add project auto-discovery with List widget navigation` | `cargo build` |
| 2 | `feat: add git status detection with color-coded branch display` | `cargo build` |
| 3 | `feat: add quick actions (editor, shell, tests, lazygit) with terminal suspend/resume` | `cargo build` |
| 4 | `feat: add split-pane layout with rich git detail view` | `cargo build` |
| 5 | `feat: add fuzzy search with real-time project filtering` | `cargo build` |
| 6 | `feat: add GitHub PR count and CI status via gh CLI` | `cargo build` |
| 7 | `feat: add cross-project activity feed with commit timeline` | `cargo build` |
| 8 | `feat: add Docker container awareness and quick actions` | `cargo build` |
| 9 | `feat: add tmux workspace management (create/attach/kill sessions)` | `cargo build` |
| 10 | `feat: add configuration, CLI args, theming, help screen, and polish` | `cargo build && cargo clippy` |

---

## Success Criteria

### Verification Commands
```bash
cd /home/samouly/Projects/Rust/Aigis

# After each phase
cargo build
# Expected: exit code 0, no errors

# Phase 10+
cargo clippy -- -D warnings
# Expected: no warnings

# Phase 10+
cargo run -- --help
# Expected: shows usage

# Phase 10+
cargo run -- --version
# Expected: shows "aigis 0.1.0"

# Full integration
cargo run
# Expected: TUI starts, shows projects with git status, all keybindings work
```

### Final Checklist
- [ ] Phase 0: TUI bootstrap, clean quit via 'q'
- [ ] Phase 1: Projects discovered from filesystem, arrow navigation
- [ ] Phase 2: Git branch + dirty status with color coding
- [ ] Phase 3: Quick actions (editor, shell, tests, lazygit)
- [ ] Phase 4: Split-pane layout with full git detail (commits, ahead/behind)
- [ ] Phase 5: Fuzzy search with real-time filtering
- [ ] Phase 6: GitHub PR counts + CI status badges
- [ ] Phase 7: Cross-project activity feed (commit timeline)
- [ ] Phase 8: Docker container awareness
- [ ] Phase 9: tmux session management
- [ ] Phase 10: Config file, CLI args, themes, help screen
- [ ] All phases: `cargo build` succeeds, 'q' quits cleanly
- [ ] Performance: 0% CPU when idle, instant input response
