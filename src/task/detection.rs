use std::path::Path;

use crate::task::{TaskDef, TaskSource};

/// Detect npm scripts from package.json.
pub fn detect_npm_tasks(path: &Path) -> Vec<TaskDef> {
    let pkg_path = path.join("package.json");
    if !pkg_path.exists() {
        return vec![];
    }

    let content = match std::fs::read_to_string(&pkg_path) {
        Ok(c) => c,
        _ => return vec![],
    };
    let json: serde_json::Value = match serde_json::from_str(&content) {
        Ok(j) => j,
        _ => return vec![],
    };

    let scripts = match json.get("scripts").and_then(|s| s.as_object()) {
        Some(s) => s,
        None => return vec![],
    };

    scripts
        .iter()
        .map(|(name, _cmd)| {
            TaskDef::new(
                name,
                &format!("npm run {}", name),
                TaskSource::AutoDetected(format!("package.json:{}", name)),
            )
        })
        .collect()
}

/// Detect cargo tasks.
pub fn detect_cargo_tasks(path: &Path) -> Vec<TaskDef> {
    if !path.join("Cargo.toml").exists() {
        return vec![];
    }
    vec![
        TaskDef::new("build", "cargo build", TaskSource::AutoDetected("Cargo.toml:build".into())),
        TaskDef::new("test", "cargo test", TaskSource::AutoDetected("Cargo.toml:test".into())),
        TaskDef::new("run", "cargo run", TaskSource::AutoDetected("Cargo.toml:run".into())),
        TaskDef::new("check", "cargo check", TaskSource::AutoDetected("Cargo.toml:check".into())),
        TaskDef::new("clippy", "cargo clippy", TaskSource::AutoDetected("Cargo.toml:clippy".into())),
    ]
}

/// Detect make targets from Makefile.
pub fn detect_make_tasks(path: &Path) -> Vec<TaskDef> {
    let makefile_names = ["Makefile", "makefile", "GNUmakefile"];
    let mf = makefile_names
        .iter()
        .map(|n| path.join(n))
        .find(|p| p.exists());

    let mf = match mf {
        Some(p) => p,
        None => return vec![],
    };
    let content = match std::fs::read_to_string(&mf) {
        Ok(c) => c,
        _ => return vec![],
    };

    let mut tasks = vec![];
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(target) = trimmed.split(':').next()
            && !target.is_empty()
            && !target.starts_with('.')
            && !target.starts_with('/')
            && !target.contains(' ')
            && target != "default"
        {
            tasks.push(TaskDef::new(
                target,
                &format!("make {}", target),
                TaskSource::AutoDetected("Makefile".into()),
            ));
        }
    }
    tasks
}

/// Detect docker tasks.
pub fn detect_docker_tasks(path: &Path) -> Vec<TaskDef> {
    let compose_files = [
        "docker-compose.yml",
        "docker-compose.yaml",
        "compose.yml",
        "compose.yaml",
    ];
    let has_compose = compose_files.iter().any(|f| path.join(f).exists());
    let has_dockerfile = path.join("Dockerfile").exists();

    let mut tasks = vec![];
    if has_compose {
        tasks.push(TaskDef::new(
            "up",
            "docker compose up",
            TaskSource::AutoDetected("compose:up".into()),
        ));
        tasks.push(TaskDef::new(
            "down",
            "docker compose down",
            TaskSource::AutoDetected("compose:down".into()),
        ));
    }
    if has_dockerfile {
        tasks.push(TaskDef::new(
            "build",
            "docker build -t .",
            TaskSource::AutoDetected("Dockerfile:build".into()),
        ));
    }
    tasks
}

/// Detect justfile recipes.
pub fn detect_just_tasks(path: &Path) -> Vec<TaskDef> {
    let jf = path.join("justfile");
    if !jf.exists() {
        return vec![];
    }
    let content = match std::fs::read_to_string(&jf) {
        Ok(c) => c,
        _ => return vec![],
    };

    let mut tasks = vec![];
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(name) = trimmed.split(':').next()
            && !name.is_empty()
            && !name.starts_with('#')
            && !name.starts_with('.')
            && !name.starts_with('[')
            && !name.starts_with('_')
            && !name.contains(' ')
            && !name.contains('=')
        {
            tasks.push(TaskDef::new(
                name,
                &format!("just {}", name),
                TaskSource::AutoDetected("justfile".into()),
            ));
        }
    }
    tasks
}

/// Run all detectors.
pub fn detect_all(path: &Path) -> Vec<TaskDef> {
    let mut tasks = vec![];
    tasks.extend(detect_npm_tasks(path));
    tasks.extend(detect_cargo_tasks(path));
    tasks.extend(detect_make_tasks(path));
    tasks.extend(detect_docker_tasks(path));
    tasks.extend(detect_just_tasks(path));
    tasks
}
