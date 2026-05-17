#[cfg(test)]
mod tests {
    use std::path::Path;

    fn create_temp_dir(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::create_dir_all(&dir);
        (dir.clone(), dir)
    }

    fn cleanup(dir: std::path::PathBuf) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_npm_detection() {
        let (dir, path) = create_temp_dir("aigis-test-npm");
        std::fs::write(
            path.join("package.json"),
            r#"{"scripts":{"dev":"vite","build":"tsc"}}"#,
        )
        .unwrap();
        let tasks = aigis::task::detection::detect_npm_tasks(&path);
        assert_eq!(tasks.len(), 2, "Should detect 2 npm scripts");
        assert!(tasks.iter().any(|t| t.name == "dev"));
        assert!(tasks.iter().any(|t| t.name == "build"));
        cleanup(dir);
    }

    #[test]
    fn test_cargo_detection() {
        let (dir, path) = create_temp_dir("aigis-test-cargo");
        std::fs::write(path.join("Cargo.toml"), "[package]\nname = \"test\"\n").unwrap();
        let tasks = aigis::task::detection::detect_cargo_tasks(&path);
        assert!(!tasks.is_empty(), "Should detect cargo tasks");
        assert!(tasks.iter().any(|t| t.name == "build"));
        cleanup(dir);
    }

    #[test]
    fn test_empty_dir_returns_empty() {
        let (dir, path) = create_temp_dir("aigis-test-empty");
        assert!(aigis::task::detection::detect_npm_tasks(&path).is_empty());
        assert!(aigis::task::detection::detect_cargo_tasks(&path).is_empty());
        assert!(aigis::task::detection::detect_make_tasks(&path).is_empty());
        assert!(aigis::task::detection::detect_docker_tasks(&path).is_empty());
        cleanup(dir);
    }

    #[test]
    fn test_makefile_detection() {
        let (dir, path) = create_temp_dir("aigis-test-make");
        std::fs::write(
            path.join("Makefile"),
            "build:\n\techo build\ntest:\n\techo test\n",
        )
        .unwrap();
        let tasks = aigis::task::detection::detect_make_tasks(&path);
        assert!(tasks.iter().any(|t| t.name == "build"));
        assert!(tasks.iter().any(|t| t.name == "test"));
        cleanup(dir);
    }

    #[test]
    fn test_docker_detection() {
        let (dir, path) = create_temp_dir("aigis-test-docker");
        std::fs::write(path.join("docker-compose.yml"), "version: '3'").unwrap();
        let tasks = aigis::task::detection::detect_docker_tasks(&path);
        assert!(tasks.iter().any(|t| t.name == "up"));
        assert!(tasks.iter().any(|t| t.name == "down"));
        cleanup(dir);
    }
}
