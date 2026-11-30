use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::sync::{check_source, default_sources, repo_dir, repos_dir};
use armadai_core::config::skills_registry_dir;
use armadai_core::parser::frontmatter::extract_frontmatter;
use armadai_core::skill::SkillFrontmatter;

// ---------------------------------------------------------------------------
// Index data model
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillIndexEntry {
    /// Skill name from SKILL.md frontmatter (or directory name)
    pub name: String,
    /// Optional description from frontmatter
    pub description: Option<String>,
    /// Source repo slug (e.g. "anthropics/skills")
    pub source_repo: String,
    /// Relative path inside the repo (e.g. "skills/webapp-testing")
    pub path: String,
    /// Tags extracted from frontmatter tools or metadata
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillIndex {
    pub entries: Vec<SkillIndexEntry>,
}

// ---------------------------------------------------------------------------
// Index building
// ---------------------------------------------------------------------------

/// Build a search index from all synced skill repos.
pub fn build_index(sources: &[String]) -> anyhow::Result<SkillIndex> {
    let mut entries = Vec::new();

    for source in sources {
        if let Ok((owner, repo)) = check_source(source) {
            let dir = repo_dir(&owner, &repo);
            if dir.is_dir() {
                let slug = format!("{owner}/{repo}");
                scan_repo(&dir, &dir, &slug, &mut entries)?;
            }
        }
    }

    let index = SkillIndex { entries };
    save_index(&index)?;
    Ok(index)
}

/// Load the cached index, or build it from synced repos.
pub fn load_or_build_index(sources: &[String]) -> anyhow::Result<SkillIndex> {
    let index_path = index_file_path();
    if index_path.is_file() {
        let content = std::fs::read_to_string(&index_path)?;
        let index: SkillIndex = serde_json::from_str(&content)?;
        return Ok(index);
    }

    // Try to build from whatever is already cloned
    if repos_dir().is_dir() {
        return build_index(sources);
    }

    Ok(SkillIndex::default())
}

fn index_file_path() -> PathBuf {
    skills_registry_dir().join("index.json")
}

fn save_index(index: &SkillIndex) -> anyhow::Result<()> {
    let path = index_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(index)?;
    std::fs::write(&path, content)?;
    Ok(())
}

/// Recursively scan a repo for directories containing SKILL.md.
fn scan_repo(
    dir: &Path,
    repo_root: &Path,
    source_slug: &str,
    entries: &mut Vec<SkillIndexEntry>,
) -> anyhow::Result<()> {
    let read = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return Ok(()),
    };

    for entry in read.flatten() {
        let path = entry.path();

        // Skip hidden directories
        if path
            .file_name()
            .is_some_and(|n| n.to_str().is_some_and(|s| s.starts_with('.')))
        {
            continue;
        }

        if path.is_dir() {
            let skill_file = path.join("SKILL.md");
            if skill_file.is_file()
                && let Ok(entry) = extract_skill_entry(&path, &skill_file, repo_root, source_slug)
            {
                entries.push(entry);
            }
            // Continue scanning subdirectories
            scan_repo(&path, repo_root, source_slug, entries)?;
        }
    }

    Ok(())
}

/// Extract a skill index entry from a directory with a SKILL.md.
fn extract_skill_entry(
    skill_dir: &Path,
    skill_file: &Path,
    repo_root: &Path,
    source_slug: &str,
) -> anyhow::Result<SkillIndexEntry> {
    let content = std::fs::read_to_string(skill_file)?;
    let (fm_str, _body) = extract_frontmatter(&content);

    let fm: SkillFrontmatter = match fm_str {
        Some(yaml) => armadai_model::yaml::from_str(yaml).unwrap_or_default(),
        None => SkillFrontmatter::default(),
    };

    let name = fm.name.unwrap_or_else(|| {
        skill_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string()
    });

    let rel_path = skill_dir
        .strip_prefix(repo_root)
        .unwrap_or(skill_dir)
        .to_string_lossy()
        .to_string();

    Ok(SkillIndexEntry {
        name,
        description: fm.description,
        source_repo: source_slug.to_string(),
        path: rel_path,
        tags: fm.tools, // use tools as tags for searchability
    })
}

/// Get the effective sources list: the built-in defaults, plus any
/// user-level (`~/.config/armadai/registries.yaml`) and project-level
/// (legacy `armadai.yaml` / `.armadai/config.yaml` only: a migrated project
/// has no registries, #479) custom skill sources.
///
/// Project config is looked up via `armadai_core::project::find_project_config`,
/// which walks up from the current working directory — this matches how
/// the `armadai skills` CLI commands are invoked. Without a `registries:`
/// section anywhere, this returns exactly `default_sources()`, unchanged.
pub fn effective_sources() -> Vec<String> {
    let defaults = default_sources();
    let default_refs: Vec<&str> = defaults.iter().map(String::as_str).collect();

    let user = armadai_core::registries::load_user_registries();
    let project = armadai_core::project::find_project_config().map(|(_, cfg)| cfg);
    // skills only: the legacy `agents`/`models`/`starters` lists are not skill sources
    let project_registries = project.and_then(|cfg| cfg.registries).map(|r| {
        armadai_core::registries::RegistriesConfig {
            skills: r.skills,
            ..Default::default()
        }
    });

    armadai_core::registries::resolved_sources(
        armadai_core::registries::RegistryKind::Skills,
        &default_refs,
        &user,
        project_registries.as_ref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_skill_entry() {
        let dir = tempfile::tempdir().unwrap();
        let skill_dir = dir.path().join("webapp-testing");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(
            skill_dir.join("SKILL.md"),
            "---\nname: webapp-testing\ndescription: Web application testing skill\ntools:\n  - playwright\n  - jest\n---\n# WebApp Testing\n\nTest web apps.",
        ).unwrap();

        let entry = extract_skill_entry(
            &skill_dir,
            &skill_dir.join("SKILL.md"),
            dir.path(),
            "anthropics/skills",
        )
        .unwrap();

        assert_eq!(entry.name, "webapp-testing");
        assert_eq!(
            entry.description.as_deref(),
            Some("Web application testing skill")
        );
        assert_eq!(entry.source_repo, "anthropics/skills");
        assert_eq!(entry.path, "webapp-testing");
        assert_eq!(entry.tags, vec!["playwright", "jest"]);
    }

    #[test]
    fn test_extract_skill_entry_no_frontmatter() {
        let dir = tempfile::tempdir().unwrap();
        let skill_dir = dir.path().join("simple");
        std::fs::create_dir_all(&skill_dir).unwrap();
        std::fs::write(skill_dir.join("SKILL.md"), "# Simple Skill\n\nJust a body.").unwrap();

        let entry = extract_skill_entry(
            &skill_dir,
            &skill_dir.join("SKILL.md"),
            dir.path(),
            "owner/repo",
        )
        .unwrap();

        assert_eq!(entry.name, "simple");
        assert!(entry.description.is_none());
        assert!(entry.tags.is_empty());
    }

    #[test]
    fn test_index_roundtrip() {
        let index = SkillIndex {
            entries: vec![SkillIndexEntry {
                name: "docker-compose".to_string(),
                description: Some("Docker Compose management".to_string()),
                source_repo: "anthropics/skills".to_string(),
                path: "skills/docker-compose".to_string(),
                tags: vec!["docker".to_string(), "compose".to_string()],
            }],
        };

        let json = serde_json::to_string(&index).unwrap();
        let deserialized: SkillIndex = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.entries.len(), 1);
        assert_eq!(deserialized.entries[0].name, "docker-compose");
    }

    #[test]
    fn a_refused_source_is_left_out_of_the_index() {
        let _iso = armadai_core::test_support::IsolatedConfigDir::enter();
        for repo in ["r$", "r"] {
            let skill = repo_dir("o", repo).join("s");
            std::fs::create_dir_all(&skill).unwrap();
            std::fs::write(skill.join("SKILL.md"), "---\nname: s\n---\nbody\n").unwrap();
        }
        let index = build_index(&["o/r$".to_string(), "o/r".to_string()]).unwrap();
        // `o/r` is the positive witness: a valid source is still indexed.
        let slugs: Vec<&str> = index
            .entries
            .iter()
            .map(|e| e.source_repo.as_str())
            .collect();
        assert_eq!(slugs, ["o/r"]);
    }
}
