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
