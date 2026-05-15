use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum CiStatus {
    Success,
    Failure,
    Pending,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct GitHubInfo {
    pub owner: String,
    pub repo: String,
    pub pr_count: Option<usize>,
    pub ci_status: Option<CiStatus>,
}

pub fn parse_remote_url(url: &str) -> Option<(String, String)> {
    let url = url.trim();
    if !url.contains("github.com") {
        return None;
    }
    let after = url.split("github.com").nth(1)?;
    let after = after.trim_start_matches(':').trim_start_matches('/');
    let after = after.strip_suffix(".git").unwrap_or(after);
    let parts: Vec<&str> = after.split('/').collect();
    if parts.len() >= 2 {
        Some((parts[0].to_string(), parts[1].to_string()))
    } else {
        None
    }
}

pub fn get_remote_url(path: &Path) -> Option<String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(path.as_os_str())
        .args(["remote", "get-url", "origin"])
        .output()
        .ok()?;
    if output.status.success() {
        String::from_utf8(output.stdout).ok().map(|s| s.trim().to_string())
    } else {
        None
    }
}

pub fn query_pr_count(owner: &str, repo: &str) -> Option<usize> {
    let output = std::process::Command::new("gh")
        .args([
            "pr",
            "list",
            "--repo",
            &format!("{}/{}", owner, repo),
            "--limit",
            "100",
            "--json",
            "number",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    serde_json::from_str::<Vec<serde_json::Value>>(&stdout)
        .ok()
        .map(|prs| prs.len())
}

pub fn query_ci_status(owner: &str, repo: &str) -> Option<CiStatus> {
    let output = std::process::Command::new("gh")
        .args([
            "run",
            "list",
            "--repo",
            &format!("{}/{}", owner, repo),
            "--limit",
            "1",
            "--json",
            "conclusion,status",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let runs: Vec<serde_json::Value> = serde_json::from_str(&stdout).ok()?;
    let run = runs.first()?;
    let status = run["status"].as_str()?;
    let conclusion = run["conclusion"].as_str();

    match status {
        "completed" => match conclusion {
            Some("success") | Some("neutral") => Some(CiStatus::Success),
            Some("failure") | Some("cancelled") | Some("timed_out") => Some(CiStatus::Failure),
            _ => Some(CiStatus::Unknown),
        },
        "in_progress" | "queued" | "pending" | "waiting" | "requested" => Some(CiStatus::Pending),
        _ => Some(CiStatus::Unknown),
    }
}

pub fn fetch_github_info(path: &Path) -> Option<GitHubInfo> {
    let remote_url = get_remote_url(path)?;
    let (owner, repo) = parse_remote_url(&remote_url)?;
    let pr_count = query_pr_count(&owner, &repo);
    let ci_status = query_ci_status(&owner, &repo);
    Some(GitHubInfo {
        owner,
        repo,
        pr_count,
        ci_status,
    })
}
