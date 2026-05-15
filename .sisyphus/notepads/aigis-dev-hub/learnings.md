# Aigis — Learnings

## Phase 0: Initial Setup
- Project initialized at `/home/samouly/Projects/Rust/Aigis`
- Stack: ratatui 0.30 + crossterm 0.29
- Edition: 2024
- Rust toolchain: nightly 1.94.0
- NixOS linker issue: rustup toolchain's gcc-ld/ld.lld wrapper references stale Nix store path. Fix: replace wrapper with direct exec call to gcc-ld-unwrapped/ld.lld
- ratatui 0.30 with `default-features = false` requires explicit features: `["crossterm", "all-widgets", "macros"]`
- ratatui `Layout::vertical` with `Constraint::Fill(1)` for top/bottom + `Constraint::Length(1)` for content = simple vertical centering
- `cargo init --edition 2024` requires nightly toolchain
- Terminal restore pattern: panic hook → restore_terminal(), then normal restore after event loop
- `crossterm::cursor::Show` ensures cursor visible after leaving alternate screen

## Phase 1: Project Auto-Discovery
- `dirs` crate v6.0 resolves `$HOME` via `dirs::home_dir()` — cross-platform home detection
- `ratatui 0.30` `ListState` is in `ratatui::widgets::ListState` — used for `render_stateful_widget` with selection tracking
- `ListState::select(Option<usize>)` sets the current selected item index
- `List::highlight_style()` + `highlight_symbol("> ")` provides visual selection indicator
- Focus-style `#[allow(dead_code)]` on `path` field needed since only `name` is read in Phase 1 (path used in Phase 2+)
- `std::time::SystemTime` implements `Ord`, enabling `.sort_by()` for most-recently-modified ordering
- Up/down wrapping: `(index + 1) % len` for down, manual wrap to `len - 1` for up at 0
- Empty state guard: both up/down handlers `if self.projects.is_empty() { return false; }` prevents underflow
- `eprintln!` for permission-denied warnings (not visible in TUI alternate screen, but logged to stderr)
