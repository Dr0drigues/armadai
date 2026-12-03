use std::path::{Path, PathBuf};
use std::process::Command;

use armadai_core::config::skills_registry_dir;
use armadai_core::registries::{mask_url_secrets, redact_url};
use armadai_core::starter::{printable, printable_text};

use crate::starters_registry::path_arg;

/// Default skill sources (well-known GitHub repos containing skills).
pub fn default_sources() -> Vec<String> {
    vec![
        "https://github.com/anthropics/skills".to_string(),
        "https://github.com/openai/skills".to_string(),
    ]
}

/// Return the root directory for cloned skill repos.
pub fn repos_dir() -> PathBuf {
    skills_registry_dir().join("repos")
}

/// Return the directory for a specific owner/repo clone.
pub fn repo_dir(owner: &str, repo: &str) -> PathBuf {
    repos_dir().join(owner).join(repo)
}

/// Parse a GitHub URL into (owner, repo).
///
/// Accepts:
///  - `https://github.com/owner/repo`
///  - `https://github.com/owner/repo.git`
///  - `owner/repo`
pub fn parse_source(source: &str) -> Option<(String, String)> {
    // Try URL format first
    let stripped = source
        .strip_prefix("https://github.com/")
        .or_else(|| source.strip_prefix("http://github.com/"))
        .unwrap_or(source);

    let stripped = stripped.trim_end_matches(".git").trim_end_matches('/');
    let parts: Vec<&str> = stripped.splitn(3, '/').collect();
    if parts.len() >= 2 && !parts[0].is_empty() && !parts[1].is_empty() {
        Some((parts[0].to_string(), parts[1].to_string()))
    } else {
        None
    }
}

/// Parse `source` and refuse, before any `git` run, what could act as an option or
/// leave the cache directory: a source starting with `-`, an owner or repo outside
/// `[A-Za-z0-9._-]`, starting with `-`, or equal to `.` / `..`.
pub fn check_source(source: &str) -> anyhow::Result<(String, String)> {
    let shown = printable(&redact_url(source));
    if source.starts_with('-') {
        anyhow::bail!("Invalid source '{shown}'. A source cannot start with '-'.");
    }
    let (owner, repo) = parse_source(source).ok_or_else(|| {
        anyhow::anyhow!("Invalid source '{shown}'. Use owner/repo or a GitHub URL.")
    })?;
    let ok = |s: &str| {
        !s.starts_with('-')
            && s != "."
            && s != ".."
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };
    if !ok(&owner) || !ok(&repo) {
        anyhow::bail!(
            "Invalid source '{shown}'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'."
        );
    }
    Ok((owner, repo))
}

/// Clone or pull a single skill repo by GitHub URL or owner/repo slug.
pub fn sync_repo(source: &str) -> anyhow::Result<PathBuf> {
    let (owner, repo) = check_source(source)?;

    let url = format!("https://github.com/{owner}/{repo}.git");
    let dest = repo_dir(&owner, &repo);

    if dest.join(".git").is_dir() {
        pull(&dest, source)?;
    } else {
        clone(&url, &dest)?;
    }

    Ok(dest)
}

/// Sync all configured sources.
pub fn sync_all(sources: &[String]) -> anyhow::Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for source in sources {
        match sync_repo(source) {
            Ok(dir) => dirs.push(dir),
            Err(e) => eprintln!(
                "  warn: failed to sync {}: {}",
                printable(&redact_url(source)),
                mask_url_secrets(&e.to_string(), source)
            ),
        }
    }
    Ok(dirs)
}

fn clone(url: &str, dest: &Path) -> anyhow::Result<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let output = Command::new("git")
        .args(["clone", "--depth", "1", "--", url])
        .arg(path_arg(dest)?)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "git clone failed for {}: {}",
            redact_url(url),
            printable_text(&mask_url_secrets(&stderr, url))
        );
    }

    println!("  Cloned {}", redact_url(url));
    Ok(())
}

fn pull(repo: &Path, source: &str) -> anyhow::Result<()> {
    let output = Command::new("git")
        .args(["pull", "--ff-only"])
        .current_dir(repo)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "git pull failed for {}: {}",
            repo.display(),
            printable_text(&mask_url_secrets(&stderr, source))
        );
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.contains("Already up to date") {
        println!("  {} already up to date.", repo.display());
    } else {
        println!("  {} updated.", repo.display());
    }

    Ok(())
}

/// Check if the skills registry was last synced more than `days` ago.
pub fn is_stale(days: u64) -> bool {
    let dir = repos_dir();
    if !dir.is_dir() {
        return true;
    }

    match std::fs::metadata(&dir).and_then(|m| m.modified()) {
        Ok(modified) => {
            let age = std::time::SystemTime::now()
                .duration_since(modified)
                .unwrap_or_default();
            age.as_secs() > days * 86400
        }
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_source_url() {
        let (owner, repo) = parse_source("https://github.com/anthropics/skills").unwrap();
        assert_eq!(owner, "anthropics");
        assert_eq!(repo, "skills");
    }

    #[test]
    fn test_parse_source_url_with_git() {
        let (owner, repo) = parse_source("https://github.com/anthropics/skills.git").unwrap();
        assert_eq!(owner, "anthropics");
        assert_eq!(repo, "skills");
    }

    #[test]
    fn test_parse_source_slug() {
        let (owner, repo) = parse_source("openai/skills").unwrap();
        assert_eq!(owner, "openai");
        assert_eq!(repo, "skills");
    }

    #[test]
    fn test_parse_source_invalid() {
        assert!(parse_source("invalid").is_none());
        assert!(parse_source("").is_none());
        assert!(parse_source("/").is_none());
    }

    #[test]
    fn test_repo_dir_structure() {
        let dir = repo_dir("anthropics", "skills");
        assert!(dir.ends_with("anthropics/skills"));
    }

    #[test]
    fn resolved_sources_defaults_only_without_custom_config() {
        use armadai_core::registries::{RegistriesConfig, RegistryKind, resolved_sources};

        let defaults = default_sources();
        let default_refs: Vec<&str> = defaults.iter().map(String::as_str).collect();
        let user = RegistriesConfig::default();

        let result = resolved_sources(RegistryKind::Skills, &default_refs, &user, None);
        assert_eq!(result, defaults);
    }

    #[test]
    fn resolved_sources_includes_default_and_custom_skill_source() {
        use armadai_core::registries::{
            RegistriesConfig, RegistryKind, RegistrySource, resolved_sources,
        };

        let defaults = default_sources();
        let default_refs: Vec<&str> = defaults.iter().map(String::as_str).collect();
        let user = RegistriesConfig {
            skills: vec![RegistrySource {
                url: "https://github.com/custom-org/custom-skills".to_string(),
                kind: None,
            }],
            ..Default::default()
        };

        let result = resolved_sources(RegistryKind::Skills, &default_refs, &user, None);
        let mut expected = defaults;
        expected.push("https://github.com/custom-org/custom-skills".to_string());
        assert_eq!(result, expected);
    }
}
