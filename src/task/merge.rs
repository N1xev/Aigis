use std::collections::HashMap;
use std::path::Path;

use crate::config::GlobalTaskConfig;
use crate::task::{TaskDef, TaskSource};

use super::detection;

/// Get all filenames in a project root directory (for extension matching).
fn get_root_files(path: &Path) -> Vec<String> {
    let mut files = vec![];
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                files.push(entry.file_name().to_string_lossy().to_string());
            }
        }
    }
    files
}

/// Parse per-project aigis.toml [tasks] section.
fn load_project_tasks(path: &Path) -> Option<HashMap<String, TaskDef>> {
    let config_path = path.join("aigis.toml");
    if !config_path.exists() {
        return None;
    }
    let content = std::fs::read_to_string(&config_path).ok()?;
    let table: toml::Value = toml::from_str(&content).ok()?;
    let tasks_table = table.get("tasks")?.as_table()?;

    let mut tasks = HashMap::new();
    for (name, value) in tasks_table {
        if let Some(task_table) = value.as_table()
            && let Some(command) = task_table.get("command").and_then(|c| c.as_str())
        {
            let mut def = TaskDef::new(name, command, TaskSource::Custom);
            if let Some(args) = task_table.get("args").and_then(|a| a.as_array()) {
                def.args =
                    args.iter().filter_map(|v| v.as_str().map(String::from)).collect();
            }
            if let Some(depends) = task_table.get("depends_on").and_then(|d| d.as_array()) {
                def.depends_on =
                    depends.iter().filter_map(|v| v.as_str().map(String::from)).collect();
            }
            tasks.insert(name.clone(), def);
        }
    }
    if tasks.is_empty() {
        None
    } else {
        Some(tasks)
    }
}

/// Check if a global task's extensions match a project's files.
fn global_task_matches(task: &GlobalTaskConfig, project_files: &[String]) -> bool {
    task.extensions.iter().any(|ext| {
        if ext.starts_with('.') {
            project_files.iter().any(|f| f.ends_with(ext))
        } else {
            project_files.iter().any(|f| f == ext)
        }
    })
}

/// Merge tasks from all three sources: auto-detect → global → per-project.
/// Later sources override earlier ones with the same name.
pub fn resolve_tasks(
    project_path: &Path,
    global_tasks: &HashMap<String, GlobalTaskConfig>,
) -> Vec<TaskDef> {
    let mut tasks: HashMap<String, TaskDef> = HashMap::new();

    // 1. Auto-detected tasks (lowest priority)
    for task in detection::detect_all(project_path) {
        tasks.insert(task.name.clone(), task);
    }

    // 2. Global tasks with extension matching
    let project_files = get_root_files(project_path);
    for (name, config) in global_tasks {
        if global_task_matches(config, &project_files) {
            let mut def = TaskDef::new(name, &config.command, TaskSource::Global);
            if let Some(ref args) = config.args {
                def.args = args.clone();
            }
            tasks.insert(name.clone(), def);
        }
    }

    // 3. Per-project aigis.toml (highest priority)
    if let Some(project_config) = load_project_tasks(project_path) {
        for (name, def) in project_config {
            tasks.insert(name, def);
        }
    }

    tasks.into_values().collect()
}
