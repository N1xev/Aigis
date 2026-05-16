use std::io;
use std::path::Path;

/// Template presets map: name → aigis.toml content
pub fn get_template(name: &str) -> Option<&'static str> {
    match name {
        "react-dev" => Some(indoc::indoc! {r#"
            [tasks.dev]
            command = "npm run dev"

            [tasks.build]
            command = "npm run build"

            [tasks.test]
            command = "npm run test"

            [tasks.lint]
            command = "npm run lint"
        "#}),
        "rust-watch" => Some(indoc::indoc! {r#"
            [tasks.build]
            command = "cargo build"

            [tasks.watch]
            command = "cargo watch -x run"

            [tasks.test]
            command = "cargo test"

            [tasks.check]
            command = "cargo check"

            [tasks.clippy]
            command = "cargo clippy -- -D warnings"
        "#}),
        "docker-compose" => Some(indoc::indoc! {r#"
            [tasks.up]
            command = "docker compose up"
            group = "services"

            [tasks.down]
            command = "docker compose down"
            group = "services"

            [tasks.build]
            command = "docker compose build"
        "#}),
        "nextjs" => Some(indoc::indoc! {r#"
            [tasks.dev]
            command = "npm run dev"

            [tasks.build]
            command = "npm run build"

            [tasks.start]
            command = "npm run start"

            [tasks.lint]
            command = "npm run lint"
        "#}),
        "express-api" => Some(indoc::indoc! {r#"
            [tasks.dev]
            command = "npm run dev"

            [tasks.start]
            command = "npm start"

            [tasks.test]
            command = "npm test"
        "#}),
        "python-flask" => Some(indoc::indoc! {r#"
            [tasks.dev]
            command = "flask run"

            [tasks.test]
            command = "pytest"

            [tasks.lint]
            command = "ruff check ."
        "#}),
        _ => None,
    }
}

/// Returns a list of all available template names.
pub fn list_templates() -> Vec<&'static str> {
    vec![
        "react-dev",
        "rust-watch",
        "docker-compose",
        "nextjs",
        "express-api",
        "python-flask",
    ]
}

/// Suggest a template based on project files.
pub fn suggest_template(project_path: &Path) -> Option<&'static str> {
    if project_path.join("package.json").exists() {
        if project_path.join("next.config.js").exists()
            || project_path.join("next.config.ts").exists()
        {
            return Some("nextjs");
        }
        return Some("react-dev");
    }
    if project_path.join("Cargo.toml").exists() {
        return Some("rust-watch");
    }
    if project_path.join("docker-compose.yml").exists()
        || project_path.join("compose.yml").exists()
    {
        return Some("docker-compose");
    }
    if project_path.join("requirements.txt").exists()
        || project_path.join("pyproject.toml").exists()
    {
        return Some("python-flask");
    }
    None
}

/// Scaffold an aigis.toml file in the project directory using a template.
pub fn scaffold_aigis_toml(project_path: &Path, template: &str) -> io::Result<()> {
    let content = get_template(template).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Unknown template: {template}"),
        )
    })?;
    let dest = project_path.join("aigis.toml");
    std::fs::write(&dest, content)
}
