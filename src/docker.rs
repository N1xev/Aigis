use std::path::Path;
use std::process::Command;

/// Info about a running container.
#[derive(Debug, Clone)]
pub struct ContainerInfo {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    pub image: String,
    #[allow(dead_code)]
    pub ports: String,
    pub status: String,
}

/// Check if docker CLI is available.
pub fn docker_available() -> bool {
    Command::new("docker").arg("--version").output().is_ok()
}

/// Get all running containers.
pub fn get_containers() -> Vec<ContainerInfo> {
    if !docker_available() {
        return Vec::new();
    }

    let output = Command::new("docker")
        .args([
            "ps",
            "--format",
            "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Ports}}\t{{.Status}}",
        ])
        .output();

    let output = match output {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };

    let stdout = String::from_utf8(output.stdout).unwrap_or_default();
    let mut containers = Vec::new();

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 5 {
            containers.push(ContainerInfo {
                id: parts[0].to_string(),
                name: parts[1].to_string(),
                image: parts[2].to_string(),
                ports: parts[3].to_string(),
                status: parts[4].to_string(),
            });
        }
    }

    containers
}

/// Match containers related to `project_path` by comparing the project
/// directory name against container names and images.
pub fn get_containers_for_project(
    project_path: &Path,
    all_containers: &[ContainerInfo],
) -> Vec<ContainerInfo> {
    let dir_name = project_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");

    if dir_name.is_empty() {
        return Vec::new();
    }

    all_containers
        .iter()
        .filter(|c| c.name.contains(dir_name) || c.image.contains(dir_name))
        .cloned()
        .collect()
}

/// View last 50 lines of container logs (follow mode).
pub fn view_container_logs(container_name: &str) {
    let _ = Command::new("docker")
        .args(["logs", "--tail", "50", "-f", container_name])
        .status();
}

/// Restart a container.
pub fn restart_container(container_name: &str) {
    let _ = Command::new("docker")
        .args(["restart", container_name])
        .status();
}

/// Stop a container.
pub fn stop_container(container_name: &str) {
    let _ = Command::new("docker")
        .args(["stop", container_name])
        .status();
}
