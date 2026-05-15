# Aigis — Decisions

## Architecture
- **Pattern**: Single App struct with AppMode enum (Browse, Search, Detail, Help)
- **Event loop**: sync event::poll(250ms) — 0% CPU when idle
- **Git status**: std::process::Command calling git CLI (not git2 crate)
- **Async**: None for Phases 0-5, background threads for Phases 6+
- **External editors**: Terminal suspend/resume pattern
- **Config**: TOML file at ~/.config/aigis/config.toml
