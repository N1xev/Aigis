use std::collections::HashMap;
use std::path::PathBuf;

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

fn default_border_style() -> String { "rounded".to_string() }
fn default_corner_style() -> String { "rounded".to_string() }

/// Top-level application configuration, loaded from `~/.config/aigis/config.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_project_dirs")]
    pub project_dirs: Vec<String>,
    #[serde(default = "default_refresh_interval")]
    pub refresh_interval: u64,
    #[serde(default = "default_editor")]
    pub editor: String,
    #[serde(default)]
    pub keybindings: Keybindings,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default)]
    pub github: GitHubConfig,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub integrations: IntegrationsConfig,
    #[serde(default = "default_global_tasks")]
    pub global_tasks: HashMap<String, GlobalTaskConfig>,
}

/// Configurable keybindings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keybindings {
    #[serde(default = "default_quit_key")]
    pub quit: String,
    #[serde(default = "default_search_key")]
    pub search: String,
    #[serde(default = "default_open_editor_key")]
    pub open_editor: String,
    #[serde(default = "default_open_shell_key")]
    pub open_shell: String,
    #[serde(default = "default_run_tests_key")]
    pub run_tests: String,
    #[serde(default = "default_open_git_tool_key")]
    pub open_git_tool: String,
    #[serde(default = "default_help_key")]
    pub help: String,
}

/// Color theme for the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    #[serde(default = "default_color")]
    pub clean_branch: String,
    #[serde(default = "default_color")]
    pub dirty_branch: String,
    #[serde(default = "default_untracked_branch_color")]
    pub untracked_branch: String,
    #[serde(default = "default_header_color")]
    pub header: String,
    #[serde(default = "default_accent_color")]
    pub accent: String,
    #[serde(default = "default_color")]
    pub highlight: String,
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default = "default_text")]
    pub text: String,
    #[serde(default = "default_muted")]
    pub muted: String,
    #[serde(default = "default_border_style")]
    pub border_style: String,  // "rounded", "single", "double", "dots", "dashes"
    #[serde(default = "default_corner_style")]
    pub corner_style: String,  // "rounded", "sharp", "plus"
}

/// Runtime settings (toggles, theme selection).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub github_enabled: bool,
    #[serde(default = "default_true")]
    pub docker_enabled: bool,
    #[serde(default = "default_true")]
    pub tmux_enabled: bool,
    #[serde(default = "default_theme_preset")]
    pub theme_preset: String,
    #[serde(default = "default_show_hidden")]
    pub show_hidden: bool,
    #[serde(default = "default_scan_depth")]
    pub scan_depth: u64,
    #[serde(default = "default_sort_by")]
    pub sort_by: String,
}

/// A global task with extension-based matching.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalTaskConfig {
    pub command: String,
    pub args: Option<Vec<String>>,
    #[serde(default)]
    pub extensions: Vec<String>,
}

/// GitHub integration configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_pr_limit")]
    pub pr_limit: usize,
}

/// Integration toggles for external tools.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationsConfig {
    #[serde(default = "default_true")]
    pub github: bool,
    #[serde(default = "default_true")]
    pub docker: bool,
    #[serde(default = "default_true")]
    pub tmux: bool,
    #[serde(default = "default_true")]
    pub vcs: bool,
}

// ── Default implementations ─────────────────────────────────────

impl Default for Config {
    fn default() -> Self {
        Self {
            project_dirs: default_project_dirs(),
            refresh_interval: default_refresh_interval(),
            editor: default_editor(),
            keybindings: Keybindings::default(),
            theme: Theme::default(),
            github: GitHubConfig::default(),
            settings: AppSettings::default(),
            integrations: IntegrationsConfig::default(),
            global_tasks: default_global_tasks(),
        }
    }
}

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            quit: default_quit_key(),
            search: default_search_key(),
            open_editor: default_open_editor_key(),
            open_shell: default_open_shell_key(),
            run_tests: default_run_tests_key(),
            open_git_tool: default_open_git_tool_key(),
            help: default_help_key(),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            clean_branch: default_color(),
            dirty_branch: default_color(),
            untracked_branch: default_untracked_branch_color(),
            header: default_header_color(),
            accent: default_accent_color(),
            highlight: default_color(),
            background: default_background(),
            text: default_text(),
            muted: default_muted(),
            border_style: default_border_style(),
            corner_style: default_corner_style(),
        }
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            github_enabled: default_true(),
            docker_enabled: default_true(),
            tmux_enabled: default_true(),
            theme_preset: default_theme_preset(),
            show_hidden: default_show_hidden(),
            scan_depth: default_scan_depth(),
            sort_by: default_sort_by(),
        }
    }
}

impl Default for GitHubConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            pr_limit: default_pr_limit(),
        }
    }
}

impl Default for IntegrationsConfig {
    fn default() -> Self {
        Self {
            github: default_true(),
            docker: default_true(),
            tmux: default_true(),
            vcs: default_true(),
        }
    }
}

// ── Theme helpers ───────────────────────────────────────────────

impl Theme {
    /// Return the appropriate branch colour based on git status.
    pub fn branch_color(&self, untracked: bool, dirty: bool) -> Color {
        if untracked {
            color_from_string(&self.untracked_branch)
        } else if dirty {
            color_from_string(&self.dirty_branch)
        } else {
            color_from_string(&self.clean_branch)
        }
    }

    /// Header / title colour.
    pub fn header_color(&self) -> Color {
        color_from_string(&self.header)
    }

    /// Accent colour used for labels and highlights.
    pub fn accent_color(&self) -> Color {
        color_from_string(&self.accent)
    }

    /// Highlight (selected item) colour.
    pub fn highlight_color(&self) -> Color {
        color_from_string(&self.highlight)
    }

    /// Background colour for the UI.
    pub fn bg_color(&self) -> Color {
        color_from_string(&self.background)
    }

    pub fn text_color(&self) -> Color {
        color_from_string(&self.text)
    }

    pub fn muted_color(&self) -> Color {
        color_from_string(&self.muted)
    }

    /// Border character set based on the configured border style.
    pub fn border_set(&self) -> ratatui::symbols::border::Set<'_> {
        match self.border_style.as_str() {
            "single" => ratatui::symbols::border::PLAIN,
            "double" => ratatui::symbols::border::DOUBLE,
            "thick" => ratatui::symbols::border::THICK,
            "dots" => ratatui::symbols::border::LIGHT_QUADRUPLE_DASHED,
            "dashes" => ratatui::symbols::border::LIGHT_DOUBLE_DASHED,
            _ => ratatui::symbols::border::ROUNDED,
        }
    }

    /// Apply a named preset to this theme.
    pub fn preset(name: &str) -> Self {
        match name {
            "rose-pine" => Self {
                clean_branch: "#9ccfd8".into(), dirty_branch: "#f6c177".into(), untracked_branch: "#eb6f92".into(),
                header: "#c4a7e7".into(), accent: "#ebbcba".into(), highlight: "#9ccfd8".into(),
                background: "#191724".into(), text: "#e0def4".into(), muted: "#6e6a86".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "rose-pine-moon" => Self {
                clean_branch: "#9ccfd8".into(), dirty_branch: "#f6c177".into(), untracked_branch: "#eb6f92".into(),
                header: "#c4a7e7".into(), accent: "#ea9a97".into(), highlight: "#3e8fb0".into(),
                background: "#232136".into(), text: "#e0def4".into(), muted: "#6e6a86".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "catppuccin-mocha" => Self {
                clean_branch: "#a6e3a1".into(), dirty_branch: "#f9e2af".into(), untracked_branch: "#f38ba8".into(),
                header: "#89b4fa".into(), accent: "#cba6f7".into(), highlight: "#89dceb".into(),
                background: "#1e1e2e".into(), text: "#cdd6f4".into(), muted: "#6c7086".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "catppuccin-latte" => Self {
                clean_branch: "#40a02b".into(), dirty_branch: "#df8e1d".into(), untracked_branch: "#d20f39".into(),
                header: "#1e66f5".into(), accent: "#8839ef".into(), highlight: "#04a5e5".into(),
                background: "#eff1f5".into(), text: "#4c4f69".into(), muted: "#9ca0b0".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "tokyo-night" => Self {
                clean_branch: "#9ece6a".into(), dirty_branch: "#e0af68".into(), untracked_branch: "#f7768e".into(),
                header: "#7aa2f7".into(), accent: "#bb9af7".into(), highlight: "#73daca".into(),
                background: "#1a1b26".into(), text: "#c0caf5".into(), muted: "#565f89".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "tokyo-night-storm" => Self {
                clean_branch: "#9ece6a".into(), dirty_branch: "#e0af68".into(), untracked_branch: "#f7768e".into(),
                header: "#7aa2f7".into(), accent: "#bb9af7".into(), highlight: "#73daca".into(),
                background: "#24283b".into(), text: "#c0caf5".into(), muted: "#565f89".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "dracula" => Self {
                clean_branch: "#50fa7b".into(), dirty_branch: "#f1fa8c".into(), untracked_branch: "#ff5555".into(),
                header: "#bd93f9".into(), accent: "#ff79c6".into(), highlight: "#8be9fd".into(),
                background: "#282a36".into(), text: "#f8f8f2".into(), muted: "#6272a4".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "nord" => Self {
                clean_branch: "#a3be8c".into(), dirty_branch: "#ebcb8b".into(), untracked_branch: "#bf616a".into(),
                header: "#81a1c1".into(), accent: "#b48ead".into(), highlight: "#88c0d0".into(),
                background: "#2e3440".into(), text: "#eceff4".into(), muted: "#616e88".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "solarized-dark" => Self {
                clean_branch: "#859900".into(), dirty_branch: "#b58900".into(), untracked_branch: "#dc322f".into(),
                header: "#268bd2".into(), accent: "#d33682".into(), highlight: "#2aa198".into(),
                background: "#002b36".into(), text: "#839496".into(), muted: "#586e75".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "gruvbox-dark" => Self {
                clean_branch: "#b8bb26".into(), dirty_branch: "#fabd2f".into(), untracked_branch: "#fb4934".into(),
                header: "#83a598".into(), accent: "#d3869b".into(), highlight: "#8ec07c".into(),
                background: "#282828".into(), text: "#ebdbb2".into(), muted: "#928374".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "one-dark" => Self {
                clean_branch: "#98c379".into(), dirty_branch: "#e5c07b".into(), untracked_branch: "#e06c75".into(),
                header: "#61afef".into(), accent: "#c678dd".into(), highlight: "#56b6c2".into(),
                background: "#282c34".into(), text: "#abb2bf".into(), muted: "#5c6370".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "everforest" => Self {
                clean_branch: "#a7c080".into(), dirty_branch: "#dbbc7f".into(), untracked_branch: "#e67e80".into(),
                header: "#7fbbb3".into(), accent: "#d699b6".into(), highlight: "#83c092".into(),
                background: "#2d353b".into(), text: "#d3c6aa".into(), muted: "#859289".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "monochrome" => Self {
                clean_branch: "white".into(), dirty_branch: "white".into(), untracked_branch: "white".into(),
                header: "white".into(), accent: "white".into(), highlight: "white".into(),
                background: "black".into(), text: "white".into(), muted: "darkgray".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "ayu-dark" => Self {
                clean_branch: "#bae67e".into(), dirty_branch: "#ffd580".into(), untracked_branch: "#f28779".into(),
                header: "#5ccfe6".into(), accent: "#ffa759".into(), highlight: "#d4bfff".into(),
                background: "#1f2430".into(), text: "#cbccc6".into(), muted: "#5c6773".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "monokai" => Self {
                clean_branch: "#a9dc76".into(), dirty_branch: "#ffd866".into(), untracked_branch: "#ff6188".into(),
                header: "#78dce8".into(), accent: "#ab9df2".into(), highlight: "#fc9867".into(),
                background: "#2d2a2e".into(), text: "#fcfcfa".into(), muted: "#727072".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "synthwave" => Self {
                clean_branch: "#72f1b8".into(), dirty_branch: "#ffe66d".into(), untracked_branch: "#fe4450".into(),
                header: "#36f9f6".into(), accent: "#ff7edb".into(), highlight: "#b6a1ff".into(),
                background: "#262335".into(), text: "#e2e2e2".into(), muted: "#6c6a84".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "github-dark" => Self {
                clean_branch: "#3fb950".into(), dirty_branch: "#d29922".into(), untracked_branch: "#ff7b72".into(),
                header: "#58a6ff".into(), accent: "#bc8cff".into(), highlight: "#f0883e".into(),
                background: "#0d1117".into(), text: "#e6edf3".into(), muted: "#848d97".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            "night-owl" => Self {
                clean_branch: "#22da6e".into(), dirty_branch: "#ffcb8b".into(), untracked_branch: "#ef5350".into(),
                header: "#82aaff".into(), accent: "#c792ea".into(), highlight: "#7fdbca".into(),
                background: "#011627".into(), text: "#d6deeb".into(), muted: "#637777".into(),
                border_style: "rounded".into(), corner_style: "rounded".into(),
            },
            _ => Self::preset("rose-pine"),
        }
    }
}

/// Parse a colour name or hex string into a `ratatui::style::Color`.
///
/// Supports common colour names and hex colours like `"#ebbcba"`.
/// Returns `Color::Green` for unknown values.
pub fn color_from_string(s: &str) -> Color {
    let s = s.trim();
    // Hex colour support: "#rrggbb"
    if s.starts_with('#') && s.len() == 7
        && let Ok(r) = u8::from_str_radix(&s[1..3], 16)
        && let Ok(g) = u8::from_str_radix(&s[3..5], 16)
        && let Ok(b) = u8::from_str_radix(&s[5..7], 16)
    {
        return Color::Rgb(r, g, b);
    }
    match s.to_lowercase().as_str() {
        "red" => Color::Red,
        "reset" => Color::Reset,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "black" => Color::Black,
        "darkgray" | "dark_gray" => Color::DarkGray,
        "lightred" | "light_red" => Color::LightRed,
        "lightgreen" | "light_green" => Color::LightGreen,
        "lightyellow" | "light_yellow" => Color::LightYellow,
        "lightblue" | "light_blue" => Color::LightBlue,
        "lightmagenta" | "light_magenta" => Color::LightMagenta,
        "lightcyan" | "light_cyan" => Color::LightCyan,
        _ => Color::Green,
    }
}

// ── Config loading ──────────────────────────────────────────────

/// All available theme presets for cycling in settings.
pub const THEME_PRESETS: &[&str] = &[
    "rose-pine", "rose-pine-moon",
    "catppuccin-mocha", "catppuccin-latte",
    "tokyo-night", "tokyo-night-storm",
    "dracula", "nord",
    "solarized-dark", "gruvbox-dark",
    "one-dark", "everforest",
    "monochrome",
    "ayu-dark", "monokai", "synthwave",
    "github-dark", "night-owl",
];

/// Save configuration to the default path (`~/.config/aigis/config.toml`).
pub fn save_config(config: &Config) -> std::io::Result<()> {
    let path = default_config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let toml_str =
        toml::to_string_pretty(config).map_err(std::io::Error::other)?;
    std::fs::write(&path, toml_str)
}

/// Load configuration from the given path, or fall back to the default
/// location (`~/.config/aigis/config.toml`).
///
/// If the file does not exist a default configuration is written to disk
/// and returned.
pub fn load_config(custom_path: Option<PathBuf>) -> Config {
    let config_path = custom_path.unwrap_or_else(default_config_path);

    // If config doesn't exist, write the default
    if !config_path.exists() {
        if let Some(parent) = config_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let default = Config::default();
        let toml_str = toml::to_string_pretty(&default).unwrap_or_default();
        let _ = std::fs::write(&config_path, toml_str);
        return default;
    }

    // Read and parse
    let content = std::fs::read_to_string(&config_path).unwrap_or_default();
    toml::from_str(&content).unwrap_or_else(|e| {
        // On parse error, log a warning and fall back to defaults
        eprintln!("Warning: could not parse config: {e}");
        Config::default()
    })
}

// ── Default helpers ─────────────────────────────────────────────

fn default_config_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/aigis/config.toml")
}

fn default_project_dirs() -> Vec<String> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    vec![
        home.join("Projects").to_string_lossy().to_string(),
        home.join("dev").to_string_lossy().to_string(),
        home.join("src").to_string_lossy().to_string(),
    ]
}

fn default_refresh_interval() -> u64 {
    30
}

fn default_editor() -> String {
    std::env::var("EDITOR").unwrap_or_else(|_| "nvim".to_string())
}

fn default_quit_key() -> String {
    "q".to_string()
}
fn default_search_key() -> String {
    "/".to_string()
}
fn default_open_editor_key() -> String {
    "o".to_string()
}
fn default_open_shell_key() -> String {
    "s".to_string()
}
fn default_run_tests_key() -> String {
    "t".to_string()
}
fn default_open_git_tool_key() -> String {
    "l".to_string()
}
fn default_help_key() -> String {
    "?".to_string()
}

fn default_theme_preset() -> String {
    "rose-pine".to_string()
}

fn default_color() -> String {
    "green".to_string()
}
fn default_untracked_branch_color() -> String {
    "red".to_string()
}
fn default_header_color() -> String {
    "cyan".to_string()
}
fn default_accent_color() -> String {
    "cyan".to_string()
}
fn default_background() -> String {
    "black".to_string()
}
fn default_text() -> String {
    "white".to_string()
}
fn default_muted() -> String {
    "darkgray".to_string()
}
fn default_global_tasks() -> HashMap<String, GlobalTaskConfig> {
    let mut m = HashMap::new();
    m.insert(
        "npm-dev".into(),
        GlobalTaskConfig {
            command: "npm run dev".into(),
            args: None,
            extensions: vec!["package.json".into()],
        },
    );
    m.insert(
        "npm-build".into(),
        GlobalTaskConfig {
            command: "npm run build".into(),
            args: None,
            extensions: vec!["package.json".into()],
        },
    );
    m.insert(
        "cargo-build".into(),
        GlobalTaskConfig {
            command: "cargo build".into(),
            args: None,
            extensions: vec!["Cargo.toml".into()],
        },
    );
    m.insert(
        "cargo-test".into(),
        GlobalTaskConfig {
            command: "cargo test".into(),
            args: None,
            extensions: vec!["Cargo.toml".into()],
        },
    );
    m.insert(
        "cargo-run".into(),
        GlobalTaskConfig {
            command: "cargo run".into(),
            args: None,
            extensions: vec!["Cargo.toml".into()],
        },
    );
    m.insert(
        "docker-up".into(),
        GlobalTaskConfig {
            command: "docker compose up".into(),
            args: None,
            extensions: vec!["docker-compose.yml".into(), "compose.yml".into()],
        },
    );
    m.insert(
        "docker-down".into(),
        GlobalTaskConfig {
            command: "docker compose down".into(),
            args: None,
            extensions: vec!["docker-compose.yml".into(), "compose.yml".into()],
        },
    );
    m.insert(
        "make-build".into(),
        GlobalTaskConfig {
            command: "make build".into(),
            args: None,
            extensions: vec!["Makefile".into(), "makefile".into()],
        },
    );
    m
}

fn default_true() -> bool {
    true
}
fn default_pr_limit() -> usize {
    10
}
fn default_show_hidden() -> bool {
    false
}
fn default_scan_depth() -> u64 {
    3
}
fn default_sort_by() -> String {
    "modified".to_string()
}
