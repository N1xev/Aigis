# Aigis — Behavioral Fixes & UI Overhaul Plan

## Issues & Fixes

### 1. Keybinding Conflicts (HIGH PRIORITY)

| Current | Problem | New Binding |
|---------|---------|-------------|
| `s` = start task, `S` = shell | `s`/`S` too similar | `s` = start task, **`Ctrl+o`** = shell |
| `x` = stop task | Not intuitive | **`S`** = stop task (S for Stop) |
| `r` = restart task | OK | Keep `r` |
| `l` = logs, `L` = lazygit | `l` for logs is OK | Keep `l`, `L` for lazygit |
| `Ctrl+l` = logs dashboard | Redundant with `l` | **`Ctrl+d`** = dashboard view |
| `t` = tests | OK | Keep `t` |
| `o` = editor | OK | Keep `o` |
| `?` = help | OK | Keep `?` |
| `/` = search | OK | Keep `/` |
| `h` = history | OK | Keep `h` |
| `Ctrl+r` = docker restart | Conflicts with restart `r` | Remove, use **`D`** for docker submenu |
| `Ctrl+s` = docker stop | Conflicts with start `s` | Remove, use `D` menu |
| `Ctrl+t` = tmux attach | OK | Keep `Ctrl+t` |
| `Ctrl+k` = tmux kill | OK | Keep `Ctrl+k` |

### 2. Overlay Background (MEDIUM)
- Current: `Clear` widget → shows terminal background color
- Fix: Render overlay with a distinct semi-transparent or dark background:
  - Overlay fill: `Color::Indexed(235)` (dark gray) or configurable `overlay_bg` theme field
  
### 3. Task Persistence (HIGH)
- Save active task PIDs to `~/.local/share/aigis/active-tasks.json`
- On startup, load and re-register still-running PIDs
- Kill stale PIDs on startup (optional, configurable)

### 4. Border & Corner Theming (LOW)
Add to Theme config:
```toml
[theme]
border_style = "rounded"   # "rounded", "single", "double", "dots", "dashes"
corner_style = "rounded"   # "rounded", "sharp", "plus"
```

### 5. More Themes (MEDIUM)
Add 5+ more theme presets.

### 6. UI Polish (MEDIUM)
- Fix visual inconsistencies
- Better spacing
- Consistent borders

## Execution Plan

| Step | What | Files | Effort |
|------|------|-------|--------|
| 1 | Keybinding cleanup | `src/app.rs`, `src/ui/mod.rs`, `src/ui/help_screen.rs` | ~50 lines |
| 2 | Overlay background color | `src/config.rs`, `src/ui/*.rs` | ~30 lines |
| 3 | Task persistence (state file) | `src/task/runner.rs`, `src/app.rs` | ~80 lines |
| 4 | Border/corner theming | `src/config.rs`, `src/ui/*.rs` | ~100 lines |
| 5 | More themes | `src/config.rs` | ~50 lines |
| 6 | UI polish | All `src/ui/*.rs` | ~200 lines |
