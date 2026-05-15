# Aigis — Terminal Dev Project Hub

A terminal-based project dashboard that auto-discovers your git repositories,
shows status at a glance, and provides quick actions for common developer
workflows.

## Features

- **Auto-discovery** — finds projects in `~/Projects`, `~/dev`, `~/src`
  (configurable)
- **Git status** — branch name, dirty state, ahead/behind, staged/unstaged/
  untracked file counts
- **Quick actions** — open in editor, shell, run tests, launch lazygit
- **Fuzzy search** — filter projects by name with `/`
- **Split-pane detail view** — recent commits, file counts, branch info
- **GitHub integration** — PR count and CI status (requires `gh` CLI)
- **Docker awareness** — view logs, restart, or stop containers per project
- **tmux integration** — create, attach, or kill tmux sessions per project
- **Activity feed** — recent commits across all projects (Tab key)
- **Customizable** — TOML configuration file with color themes
- **Mouse support** — click to select projects

## Installation

```bash
cargo install --path .
```

Requires Rust 2024 edition (1.85+).

## Usage

```
aigis                    # Start normally
aigis --path ~/Code      # Start with custom project directory
aigis --config ~/my-config.toml
aigis --no-integrations  # Disable GitHub/Docker/tmux
aigis --help             # Show CLI help
aigis --version          # Show version
```

## Keybindings

| Key | Action |
|-----|--------|
| ↑ / ↓ | Navigate projects |
| / | Search / filter |
| Tab | Toggle activity feed |
| Esc | Cancel search / close panel |
| o | Open in editor |
| s | Open shell |
| t | Run tests |
| l | Git log overlay (inline, scrollable) |
| L | Open lazygit (external, terminal suspend) |
| S | Settings overlay (toggles + theme) |
| Enter | Open in editor |
| ? | Toggle help overlay |
| q | Quit |
| Ctrl+C | Force quit |
| Mouse click | Select project |

### Docker integration

| Key | Action |
|-----|--------|
| Ctrl+L | View container logs |
| Ctrl+R | Restart container |
| Ctrl+S | Stop container |

### Tmux integration

| Key | Action |
|-----|--------|
| Ctrl+T | Attach / create session |
| Ctrl+K | Kill session |

## Configuration

On first launch Aigis creates `~/.config/aigis/config.toml`:

```toml
project_dirs = [
    "/home/user/Projects",
    "/home/user/dev",
    "/home/user/src",
]
refresh_interval = 30
editor = "nvim"

[theme]
clean_branch = "green"
dirty_branch = "yellow"
untracked_branch = "red"
header = "cyan"
accent = "cyan"
highlight = "green"

[github]
enabled = true
pr_limit = 10

[settings]
github_enabled = true
docker_enabled = true
tmux_enabled = true
theme_preset = "dark-cyan"
```

## Requirements

- Rust 1.85+
- `git` (required)
- `gh` CLI (optional, for GitHub integration)
- `docker` (optional, for container awareness)
- `tmux` (optional, for session management)
- `lazygit` (optional, for external git viewer via `L` key)

## License

MIT
