use std::path::PathBuf;

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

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
}

/// GitHub integration configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_pr_limit")]
    pub pr_limit: usize,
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

    /// Apply a named preset to this theme.
    pub fn preset(name: &str) -> Self {
        match name {
            "dark-cyan" => Self {
                clean_branch: "green".into(),
                dirty_branch: "yellow".into(),
                untracked_branch: "red".into(),
                header: "cyan".into(),
                accent: "cyan".into(),
                highlight: "green".into(),
            },
            "light" => Self {
                clean_branch: "green".into(),
                dirty_branch: "yellow".into(),
                untracked_branch: "red".into(),
                header: "blue".into(),
                accent: "blue".into(),
                highlight: "blue".into(),
            },
            "monochrome" => Self {
                clean_branch: "white".into(),
                dirty_branch: "white".into(),
                untracked_branch: "white".into(),
                header: "white".into(),
                accent: "white".into(),
                highlight: "white".into(),
            },
            _ => Self::default(),
        }
    }
}

/// Parse a colour name into a `ratatui::style::Color`.
///
/// Supports common colour names. Returns `Color::Green` for unknown values.
pub fn color_from_string(s: &str) -> Color {
    match s.to_lowercase().trim() {
        "red" => Color::Red,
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
    "dark-cyan".to_string()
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
fn default_true() -> bool {
    true
}
fn default_pr_limit() -> usize {
    10
}
