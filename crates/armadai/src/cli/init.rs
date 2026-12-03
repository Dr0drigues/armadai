use std::path::Path;

use anyhow::Context;

use crate::linker::{LinkTarget, supported_target_names};
use armadai_core::config;
use armadai_core::registries::redact_url;
use armadai_core::starter::{
    FoundPack, ProjectAmbiguity, StarterPack, find_pack, list_available_packs, pack_commands,
    printable,
};

pub fn execute(
    force: bool,
    project: bool,
    pack: Option<String>,
    link: bool,
    no_link: bool,
) -> anyhow::Result<()> {
    let root = std::env::current_dir()?;
    if let Some(pack_name) = pack {
        // a pack always becomes a project here: the user library is gone (C11)
        init_project_from_pack(&root, &pack_name, force)?;
        let interactive = {
            use std::io::IsTerminal;
            std::io::stdin().is_terminal() && std::io::stderr().is_terminal()
        };
        let ask = || {
            Ok(dialoguer::Confirm::new()
                .with_prompt("Run `armadai link` now?")
                .default(true)
                .interact()?)
        };
        if should_link(link, no_link, interactive, ask)? {
            // the project is created and stays so: a failed link undoes nothing
            super::link::execute(vec![], false, false, None, None, false, false)
                .map_err(|e| anyhow::anyhow!("the project was created, but link failed: {e:#}"))?;
        } else {
            let m = crate::cli::style::muted();
            anstream::println!("{m}  Run `armadai link` to generate the target files.{m:#}");
        }
        return Ok(());
    }
    if project {
        return init_project(&root);
    }
    init_global(force)?;
    super::setup::prompt_shell_setup();
    Ok(())
}

/// Whether `init --pack` runs `link` afterwards: the flags decide; without one, ask on a
/// terminal, and never link when no one can answer.
fn should_link(
    link: bool,
    no_link: bool,
    interactive: bool,
    ask: impl FnOnce() -> anyhow::Result<bool>,
) -> anyhow::Result<bool> {
    if link || no_link {
        return Ok(link);
    }
    // a failed question (Ctrl-C, I/O error) counts as "no": the project already exists
    Ok(interactive && ask().unwrap_or(false))
}

/// Create the global config directory and default files.
fn init_global(force: bool) -> anyhow::Result<()> {
    let dir = config::config_dir();

    // Create directory tree
    config::ensure_config_dirs()?;
    let o = crate::cli::style::ok();
    let m = crate::cli::style::muted();
    anstream::println!(
        "{o}Created config directory:{o:#} {m}{}{m:#}",
        dir.display()
    );

    // Write config.yaml
    let config_path = config::config_file_path();
    write_if_missing_or_force(&config_path, config::DEFAULT_CONFIG_YAML, force)?;

    // Install built-in skills
    let skills_installed = armadai_core::skill::install_embedded_skills(force)?;

    anstream::println!("\n{o}ArmadAI initialized at{o:#} {m}{}{m:#}", dir.display());
    anstream::println!("{m}  config:    {}{m:#}", config_path.display());
    anstream::println!(
        "{m}  skills:    {}{m:#}",
        config::user_skills_dir().display()
    );
    anstream::println!(
        "{m}  registry:  {} (remote starter-pack cache){m:#}",
        config::registry_cache_dir().display()
    );
    if skills_installed > 0 {
        anstream::println!(
            "{o}  built-in:  {} skill(s) installed{o:#}",
            skills_installed
        );
    }

    Ok(())
}

/// Resolve a pack reference: a path (holding `/`, or starting with `.` or `~`; a leading
/// `~` or `~/` is the home directory) names a local folder holding `pack.yaml`; a bare
/// name goes through the starter sources only, never the current directory, where a
/// cloned repository's `<name>/` would mask a trusted pack (#490).
///
/// If the name misses, or only project sources hold it, auto-sync kicks in: known starter
/// registry sources (user ∪ project, see
/// `crate::starters_registry::effective_starter_sources`) are synced once, then the
/// lookup is retried, so a user source not synced yet still wins over the project's;
/// if one of the user's sources fails to sync, a project pack is refused. Network is
/// only touched then — a pack found in the user's own folders or sources never syncs.
pub(crate) fn resolve_pack_dir(name: &str) -> anyhow::Result<Option<FoundPack>> {
    if name.trim().is_empty() {
        anyhow::bail!("empty pack name: give a pack name or a pack folder");
    }
    if is_path(name) {
        let dir = match name.strip_prefix('~') {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => {
                let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) else {
                    anyhow::bail!("cannot expand `~` in '{name}': HOME is not set");
                };
                std::path::PathBuf::from(home).join(rest.trim_start_matches('/'))
            }
            Some(_) => {
                anyhow::bail!("'{name}': `~user` is not expanded, write the folder's full path")
            }
            None => std::path::PathBuf::from(name),
        };
        if !dir.join("pack.yaml").is_file() {
            anyhow::bail!(
                "{} holds no pack.yaml",
                printable(&dir.display().to_string())
            );
        }
        let project_source = None;
        return Ok(Some(FoundPack {
            dir,
            project_source,
        }));
    }
    let found = find_pack(name);
    match &found {
        Ok(Some(f)) if f.project_source.is_none() => return found,
        Err(e) if !e.is::<ProjectAmbiguity>() => return found,
        _ => {}
    }

    // Auto-sync: fetch remote starter sources, then retry once.
    let sources = crate::starters_registry::effective_starter_sources();
    if sources.is_empty() {
        return found;
    }
    let r = crate::cli::style::running();
    let why = match found {
        Ok(None) => "not found locally",
        _ => "found only in project sources",
    };
    anstream::eprintln!("{r}Pack '{name}' {why} — syncing remote starter registries...{r:#}");
    let failed = crate::starters_registry::sync_starters(&sources);
    let found = find_pack(name);
    let project_only = match &found {
        Ok(Some(f)) => f.project_source.is_some(),
        Err(e) => e.is::<ProjectAmbiguity>(),
        Ok(None) => false,
    };
    let user = armadai_core::registries::load_user_registries().starters;
    let unsynced: Vec<String> = (failed.iter())
        .filter(|u| user.iter().any(|s| &s.url == *u))
        .map(|u| format!("  {}", printable(&redact_url(u))))
        .collect();
    if project_only && !unsynced.is_empty() {
        let candidates = match &found {
            Ok(Some(f)) => vec![(f.project_source.clone().unwrap_or_default(), f.dir.clone())],
            Err(e) => (e.downcast_ref::<ProjectAmbiguity>())
                .map(|a| a.candidates.clone())
                .unwrap_or_default(),
            Ok(None) => vec![],
        };
        anyhow::bail!(
            "pack '{name}' is found only in project sources, and these sources of yours did \
             not sync (one of them may hold it):\n{}\nretry once they can be reached, or \
             install a project's pack with its command:\n{}",
            unsynced.join("\n"),
            pack_commands(&candidates)
        );
    }
    found
}

/// A pack reference naming a folder rather than a pack.
fn is_path(name: &str) -> bool {
    name.contains(['/', '\\'])
        || name.starts_with(['.', '~'])
        || std::path::Path::new(name).is_absolute()
}

/// Refuse to overwrite a project: the new format, or a legacy one to migrate.
fn ensure_no_project(root: &Path) -> anyhow::Result<()> {
    if root.join(".armadai/project.yaml").exists() {
        anyhow::bail!("{} already holds .armadai/project.yaml", root.display());
    }
    if (crate::compile::LEGACY_CONFIGS.iter()).any(|c| root.join(c).is_file()) {
        anyhow::bail!(
            "{} holds a legacy project: run `armadai migrate` instead",
            root.display()
        );
    }
    Ok(())
}

/// An empty project: `project.yaml`, the four folders (kept by `.gitkeep`) and
/// `.armadai/.gitignore`.
fn init_project(root: &Path) -> anyhow::Result<()> {
    ensure_no_project(root)?;
    let base = root.join(".armadai");
    for dir in ["agents", "skills", "flows", "automations"] {
        std::fs::create_dir_all(base.join(dir))?;
        std::fs::write(base.join(dir).join(".gitkeep"), "")?;
    }
    std::fs::write(base.join("project.yaml"), "schema_version: 1\n")?;
    crate::linker::manifest::ensure_gitignore(root)?;
    let o = crate::cli::style::ok();
    let m = crate::cli::style::muted();
    anstream::println!("{o}Created .armadai/:{o:#}");
    for f in [
        "project.yaml",
        "agents/",
        "skills/",
        "flows/",
        "automations/",
        ".gitignore",
    ] {
        anstream::println!("{m}  .armadai/{f}{m:#}");
    }
    anstream::println!("\n{m}  Add agents under .armadai/agents/, then run `armadai link`.{m:#}");
    Ok(())
}

/// The names come from the pack's `pack.yaml`, and `src` holds one: shown escaped.
fn missing_agent_warning(name: &str, src: &Path) -> String {
    format!(
        "  warn: agent '{}' not found in pack at {}",
        printable(name),
        printable(&src.display().to_string())
    )
}

fn missing_skill_warning(name: &str) -> String {
    format!(
        "  warn: skill '{}' is not bundled in the pack: not added",
        printable(name)
    )
}

fn md_name(name: &str) -> String {
    if name.ends_with(".md") {
        name.to_string()
    } else {
        format!("{name}.md")
    }
}

/// The pack, materialised as a legacy project under `tmp`: its files copied
/// under `tmp/.armadai/`, and a synthetic config naming them by path (never by
/// name, which would also search the user's library).
fn materialize_pack(pack_dir: &Path, pack: &StarterPack, tmp: &Path) -> anyhow::Result<()> {
    let base = tmp.join(".armadai");
    let unsafe_name = |n: &str| n.contains('/') || n.contains('\\') || n.contains("..");
    // `key:` with no item is a null, which the YAML reader refuses for a list: `key: []`.
    let section = |key: &str, items: &[String]| {
        if items.is_empty() {
            format!("{key}: []\n")
        } else {
            format!("{key}:\n{}", items.concat())
        }
    };
    let mut agents = Vec::new();
    std::fs::create_dir_all(base.join("agents"))?;
    for name in pack.agents.iter().filter(|n| !unsafe_name(n)) {
        let file = md_name(name);
        let src = pack_dir.join("agents").join(&file);
        if !src.is_file() {
            eprintln!("{}", missing_agent_warning(name, &src));
            continue;
        }
        std::fs::copy(&src, base.join("agents").join(&file))?;
        agents.push(format!("  - path: .armadai/agents/{file}\n"));
    }
    let mut prompts = Vec::new();
    std::fs::create_dir_all(base.join("prompts"))?;
    for name in pack.prompts.iter().filter(|n| !unsafe_name(n)) {
        let file = md_name(name);
        let src = pack_dir.join("prompts").join(&file);
        if src.is_file() {
            std::fs::copy(&src, base.join("prompts").join(&file))?;
            prompts.push(format!("  - path: .armadai/prompts/{file}\n"));
        }
    }
    let mut skills = Vec::new();
    for name in pack.skills.iter().filter(|n| !unsafe_name(n)) {
        let src = pack_dir.join("skills").join(name);
        if !src.is_dir() {
            eprintln!("{}", missing_skill_warning(name));
            continue;
        }
        copy_tree(&src, &base.join("skills").join(name))?;
        skills.push(format!("  - path: .armadai/skills/{name}\n"));
    }
    let mut config = section("agents", &agents) + &section("prompts", &prompts);
    config.push_str(&section("skills", &skills));
    let coordinator = detect_pack_coordinator(pack, pack_dir);
    let target = detect_pack_link_target(pack_dir);
    if coordinator.is_some() || target.is_some() {
        config.push_str("link:\n");
        if let Some(t) = &target {
            config.push_str(&format!("  target: {t}\n"));
        }
        if let Some(c) = &coordinator {
            config.push_str(&format!("  coordinator: {c}\n"));
        }
    }
    if let Some(c) = &coordinator {
        let team: Vec<String> = pack
            .agents
            .iter()
            .filter(|a| *a != c)
            .map(|a| format!("        - {a}\n"))
            .collect();
        let team = if team.is_empty() {
            " []\n".to_string()
        } else {
            format!("\n{}", team.concat())
        };
        config.push_str(&format!(
            "orchestration:\n  enabled: true\n  pattern: hierarchical\n  coordinator: {c}\n  teams:\n    - agents:{team}"
        ));
    }
    std::fs::write(base.join("config.yaml"), config)?;
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let dest = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree(&e.path(), &dest)?;
        } else if e.file_type()?.is_file() {
            std::fs::copy(e.path(), dest)?;
        }
    }
    Ok(())
}

/// A versioned pack of a source, installed as `pack update` would: the snapshot of the
/// commit (or digest) of its version, whatever the clone holds now.
struct Pinned {
    dir: std::path::PathBuf,
    version: String,
    id: String,
}

/// `Some` for a versioned pack of a registry source; refuses a name that is not an id
/// (M27) before anything is written.
fn pin(asked: &str, dir: &Path, name: &str) -> anyhow::Result<Option<Pinned>> {
    use armadai_core::registries::cache_key;
    let cache = armadai_core::starter::starters_cache_dir();
    let Some(source) = crate::starters_registry::effective_starter_sources()
        .into_iter()
        .find(|s| dir.starts_with(cache.join(cache_key(&s.url))))
    else {
        return Ok(None);
    };
    anyhow::ensure!(
        is_path(asked) || crate::pack::cache::valid_name(asked),
        "pack {asked} has an invalid name or version id: {asked}"
    );
    let Some(version) = crate::pack::cache::read_index(&cache.join(cache_key(&source.url)))
        .and_then(|i| i.packs.into_iter().find(|p| p.name == name))
        .and_then(|p| p.version)
    else {
        return Ok(None);
    };
    let registry = config::registry_cache_dir();
    let held = |v: Option<crate::pack::cache::Versions>| {
        let pv = v?.packs.get(name).cloned()?;
        let a = pv.versions.iter().find(|a| a.version == version)?.clone();
        Some((pv.path, a))
    };
    // never synced yet: the sync gives the clone its tags
    let synced = || match crate::pack::cache::sync_source_in(&registry, &source) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!(
                "{}",
                crate::starters_registry::sync_warning(&source.url, &e)
            );
            None
        }
    };
    let Some((path, a)) =
        held(crate::pack::cache::versions_in(&registry, &source.url)).or_else(|| held(synced()))
    else {
        return Ok(None);
    };
    let dir = crate::pack::cache::ensure_snapshot_in(&registry, &source, name, &path, &a)?;
    Ok(Some(Pinned {
        dir,
        version,
        id: a.id(),
    }))
}

/// Remember where a copied pack came from and what the install wrote, for `pack update`:
/// the URL of its source (as `.armadai/` may show it), `embedded`, or the folder.
fn record_origin(
    root: &Path,
    asked: &str,
    dir: &Path,
    name: &str,
    pin: Option<&Pinned>,
    written: std::collections::BTreeMap<std::path::PathBuf, String>,
) -> anyhow::Result<()> {
    use armadai_core::registries::cache_key;
    let cache = armadai_core::starter::starters_cache_dir();
    let url = crate::starters_registry::effective_starter_sources()
        .into_iter()
        .find(|s| dir.starts_with(cache.join(cache_key(&s.url))))
        .map(|s| s.url);
    let mut id = None;
    let (source, version) = match (url, pin) {
        (Some(url), Some(p)) => {
            id = Some(p.id.clone());
            (crate::pack::source::recorded(&url), Some(p.version.clone()))
        }
        (Some(url), None) => {
            let version = crate::pack::cache::read_index(&cache.join(cache_key(&url)))
                .and_then(|i| i.packs.into_iter().find(|p| p.name == name))
                .and_then(|p| p.version);
            (crate::pack::source::recorded(&url), version)
        }
        (None, _)
            if !is_path(asked)
                && dir.parent()
                    == Some(armadai_core::starter::builtin_starters_dir().as_path()) =>
        {
            ("embedded".to_string(), None)
        }
        (None, _) => (dir.canonicalize()?.display().to_string(), None),
    };
    // a file kept by an earlier install of the same pack stays recorded as it was
    let mut files = crate::linker::manifest::installed_packs(root)
        .remove(name)
        .map(|p| p.files)
        .unwrap_or_default();
    files.extend(written);
    crate::linker::manifest::write_installed_pack(
        root,
        name,
        crate::linker::manifest::InstalledPack {
            source,
            version,
            id: match id {
                Some(id) => Some(id),
                None => Some(crate::pack::cache::tree_digest(dir)?),
            },
            files,
        },
    )
    .context("cannot record the origin of the pack in .armadai/link-manifest.yaml")
}

/// A canonical project from a starter pack. A native pack (`format: 1`) is
/// copied (`native_pack`); a legacy one is materialised as a legacy project in a
/// scratch directory and converted by `migrate`, then its `.armadai/` is copied
/// here, backup excluded.
fn init_project_from_pack(root: &Path, pack_name: &str, force: bool) -> anyhow::Result<()> {
    if !force {
        ensure_no_project(root)?;
    }
    let Some(found) = resolve_pack_dir(pack_name)? else {
        let available = list_available_packs();
        anyhow::bail!(
            "Starter pack '{pack_name}' not found. Available packs: {}",
            if available.is_empty() {
                "none".into()
            } else {
                printable(&available.join(", "))
            }
        );
    };
    if let Some(source) = &found.project_source {
        let w = crate::cli::style::warn();
        anstream::eprintln!(
            "{w}note: pack '{pack_name}' comes from a project source, not from your own \
             folders or sources: {source}{w:#}"
        );
    }
    let found_dir = found.dir;
    let first = StarterPack::load(&found_dir)?;
    // a versioned pack of a source is installed as its version, as `pack update` would
    let pinned = pin(pack_name, &found_dir, &first.name)?;
    let pack_dir = pinned.as_ref().map_or(found_dir.clone(), |p| p.dir.clone());
    let pack = StarterPack::load(&pack_dir)?;
    no_link_at(&root.join(".armadai"))?;
    match pack.format {
        Some(1) => {
            let written = super::native_pack::install(root, &pack_dir, &pack.name)?;
            return record_origin(
                root,
                pack_name,
                &found_dir,
                &pack.name,
                pinned.as_ref(),
                written,
            );
        }
        Some(n) => anyhow::bail!(
            "pack '{}' uses format {n}; this armadai reads format 1: update armadai",
            printable(&pack.name)
        ),
        None => {}
    }
    let tmp = tempfile::tempdir()?;
    materialize_pack(&pack_dir, &pack, tmp.path())?;
    let report = crate::migrate::run(tmp.path(), false, false)?;
    let built = tmp.path().join(".armadai");
    // every destination, before the first write: never through a symbolic link
    let mut todo = vec![built.clone()];
    while let Some(dir) = todo.pop() {
        for e in std::fs::read_dir(&dir)? {
            let path = e?.path();
            let rel = path.strip_prefix(&built)?;
            if rel.starts_with(".migrated") {
                continue;
            }
            let mut at = root.join(".armadai");
            for c in rel.components() {
                at.push(c);
                no_link_at(&at)?;
            }
            if path.is_dir() {
                todo.push(path);
            }
        }
    }
    for e in std::fs::read_dir(&built)? {
        let e = e?;
        if e.file_name() == ".migrated" {
            continue;
        }
        let dest = root.join(".armadai").join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree(&e.path(), &dest)?;
        } else {
            std::fs::create_dir_all(root.join(".armadai"))?;
            std::fs::copy(e.path(), dest)?;
        }
    }
    let o = crate::cli::style::ok();
    let a = crate::cli::style::accent();
    let m = crate::cli::style::muted();
    anstream::println!(
        "{o}Created .armadai/ from pack{o:#} {a}'{}'{a:#}: {m}{} agent(s), {} skill(s){m:#}",
        printable(&pack.name),
        report
            .written
            .iter()
            .filter(|p| p.starts_with(".armadai/agents"))
            .count(),
        report
            .written
            .iter()
            .filter(|p| p.starts_with(".armadai/skills") && p.ends_with("SKILL.md"))
            .count(),
    );
    anstream::println!("{m}  legacy pack converted (no `format: 1` in its pack.yaml){m:#}");
    for w in &report.warnings {
        let s = crate::cli::style::warn();
        anstream::eprintln!("{s}  warn: {w}{s:#}");
    }
    Ok(())
}

/// Refuse a destination that is a symbolic link (dangling or not): a pack never
/// writes through one.
fn no_link_at(path: &Path) -> anyhow::Result<()> {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        if !path.exists() {
            anyhow::bail!(
                "{} is a dangling symbolic link: remove it, or create what it points to",
                path.display()
            );
        }
        anyhow::bail!(
            "{} is a symbolic link: refusing to write a pack through it",
            path.display()
        );
    }
    Ok(())
}

/// Detect a coordinator agent from a pack by scanning agent files for a
/// `tags: [... coordinator ...]` metadata entry.
fn detect_pack_coordinator(pack: &StarterPack, pack_dir: &Path) -> Option<String> {
    let agents_dir = pack_dir.join("agents");
    if !agents_dir.is_dir() {
        return None;
    }

    for agent_name in &pack.agents {
        let filename = if agent_name.ends_with(".md") {
            agent_name.clone()
        } else {
            format!("{agent_name}.md")
        };
        let path = agents_dir.join(&filename);
        if let Ok(content) = std::fs::read_to_string(&path) {
            for line in content.lines() {
                let trimmed = line.trim().trim_start_matches("- ");
                if let Some(tags_value) = trimmed.strip_prefix("tags:") {
                    let tags_lower = tags_value.to_lowercase();
                    if tags_lower.contains("coordinator") {
                        return Some(agent_name.clone());
                    }
                }
            }
        }
    }

    None
}

/// Map an agent `provider:` value to a supported link target, if it names one.
///
/// Only a supported target name is kept as is; `anthropic` (the vendor of
/// Claude Code) maps to `claude`. Anything else (`google`, `gemini`, `cli`,
/// `openai`, ...) says nothing about which tool to link and yields `None`.
fn link_target_for_provider(provider: &str) -> Option<String> {
    let provider = provider.trim();
    if provider == "anthropic" {
        return Some(LinkTarget::Claude.as_str().to_string());
    }
    supported_target_names()
        .into_iter()
        .find(|name| *name == provider)
        .map(str::to_string)
}

/// Pick the link target from the providers of a pack's agents, given in
/// agent-file order: the first provider that maps to a supported target wins.
fn pick_link_target(providers: &[String]) -> Option<String> {
    providers.iter().find_map(|p| link_target_for_provider(p))
}

/// Order agent files by file name.
fn sort_agent_files(files: &mut [std::path::PathBuf]) {
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
}

/// Read the `provider:` of every agent file in `agents_dir`, ordered by file
/// name so the result never depends on `read_dir` order.
fn read_agent_providers(agents_dir: &std::path::Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(agents_dir) else {
        return Vec::new();
    };
    let mut files: Vec<std::path::PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    sort_agent_files(&mut files);

    files
        .iter()
        .filter_map(|path| {
            let content = std::fs::read_to_string(path).ok()?;
            content.lines().find_map(|line| {
                let provider = line
                    .trim()
                    .trim_start_matches("- ")
                    .strip_prefix("provider:")?
                    .trim();
                (!provider.is_empty()).then(|| provider.to_string())
            })
        })
        .collect()
}

/// Infer the link target of a pack from its agents, or `None` when no agent
/// names a supported target.
fn detect_pack_link_target(pack_dir: &Path) -> Option<String> {
    let agents_dir = pack_dir.join("agents");
    pick_link_target(&read_agent_providers(&agents_dir))
}

fn write_if_missing_or_force(
    path: &std::path::Path,
    content: &str,
    force: bool,
) -> anyhow::Result<()> {
    if path.exists() && !force {
        let m = crate::cli::style::muted();
        anstream::println!("{m}  skip (exists): {}{m:#}", path.display());
        return Ok(());
    }
    std::fs::write(path, content)?;
    if force && path.exists() {
        let w = crate::cli::style::warn();
        anstream::println!("{w}  overwritten:   {}{w:#}", path.display());
    } else {
        let o = crate::cli::style::ok();
        anstream::println!("{o}  created:       {}{o:#}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn link_target_for_provider_maps_only_supported_targets_and_anthropic() {
        assert_eq!(
            link_target_for_provider("anthropic").as_deref(),
            Some("claude")
        );
        for t in ["claude", "codex", "copilot", "opencode"] {
            assert_eq!(link_target_for_provider(t).as_deref(), Some(t));
        }
        for p in ["google", "gemini", "cli", "openai", "gpt", ""] {
            assert_eq!(link_target_for_provider(p), None, "{p:?}");
        }
    }

    #[test]
    fn pick_link_target_first_valid_in_order_wins() {
        assert_eq!(pick_link_target(&[]), None);
        assert_eq!(pick_link_target(&strs(&["google", "cli", "gemini"])), None);
        assert_eq!(
            pick_link_target(&strs(&["cli", "anthropic", "codex"])).as_deref(),
            Some("claude")
        );
        assert_eq!(
            pick_link_target(&strs(&["google", "codex", "claude"])).as_deref(),
            Some("codex")
        );
    }

    #[test]
    fn sort_agent_files_orders_by_file_name() {
        use std::path::PathBuf;
        let mut files: Vec<PathBuf> = ["d/c.md", "d/a.md", "d/b.md"]
            .iter()
            .map(PathBuf::from)
            .collect();
        sort_agent_files(&mut files);
        assert_eq!(
            files,
            ["d/a.md", "d/b.md", "d/c.md"]
                .iter()
                .map(PathBuf::from)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn read_agent_providers_follows_sorted_file_names() {
        let dir = tempfile::tempdir().unwrap();
        // Created in the reverse of the sorted order.
        for (file, provider) in [("c.md", "codex"), ("b.md", "google"), ("a.md", "copilot")] {
            std::fs::write(
                dir.path().join(file),
                format!("# x\n\n## Metadata\n- provider: {provider}\n"),
            )
            .unwrap();
        }
        std::fs::write(dir.path().join("0.txt"), "provider: opencode\n").unwrap();
        let providers = read_agent_providers(dir.path());
        assert_eq!(providers, strs(&["copilot", "google", "codex"]));
        assert_eq!(pick_link_target(&providers).as_deref(), Some("copilot"));
    }

    use super::*;

    #[test]
    fn resolve_pack_dir_accepts_local_path() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("pack.yaml"),
            "name: local-pack\ndescription: d\n",
        )
        .unwrap();
        let resolved = resolve_pack_dir(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(resolved.unwrap().dir, dir.path());
    }

    #[test]
    fn resolve_pack_dir_miss_without_starter_sources_touches_no_network() {
        // Backward compat: with no starter registry sources configured (the
        // default — no `registries.yaml`), a miss on an unknown pack name
        // must return None without attempting any sync/network call.
        let _guard = armadai_core::test_support::env_lock();
        let orig = std::env::var("ARMADAI_CONFIG_DIR").ok();
        let config_dir = tempfile::tempdir().unwrap();
        // SAFETY: serialised via `env_lock()`; restored at end of test.
        unsafe {
            std::env::set_var("ARMADAI_CONFIG_DIR", config_dir.path());
        }

        let resolved = resolve_pack_dir("definitely-nonexistent-pack-xyz");
        assert!(resolved.unwrap().is_none());

        // SAFETY: restoring original env state at end of test scope.
        match orig {
            Some(v) => unsafe { std::env::set_var("ARMADAI_CONFIG_DIR", v) },
            None => unsafe { std::env::remove_var("ARMADAI_CONFIG_DIR") },
        }
    }

    #[test]
    fn the_pack_warnings_escape_the_names_they_cite() {
        assert_eq!(
            missing_agent_warning(
                "a\u{1b}",
                std::path::Path::new("/p\u{202e}/agents/a\u{1b}.md")
            ),
            "  warn: agent 'a\\u{1b}' not found in pack at /p\\u{202e}/agents/a\\u{1b}.md"
        );
        assert_eq!(
            missing_skill_warning("s\u{1b}"),
            "  warn: skill 's\\u{1b}' is not bundled in the pack: not added"
        );
    }
}

#[cfg(test)]
mod should_link_tests {
    use super::should_link;

    fn no_ask() -> anyhow::Result<bool> {
        panic!("must not ask")
    }

    #[test]
    fn flags_decide_without_asking() {
        assert!(should_link(true, false, true, no_ask).unwrap());
        assert!(should_link(true, false, false, no_ask).unwrap());
        assert!(!should_link(false, true, true, no_ask).unwrap());
    }

    #[test]
    fn no_flag_asks_on_a_terminal_only() {
        assert!(should_link(false, false, true, || Ok(true)).unwrap());
        assert!(!should_link(false, false, true, || Ok(false)).unwrap());
        assert!(!should_link(false, false, false, no_ask).unwrap());
    }

    #[test]
    fn a_failed_question_means_no_link() {
        let failing = || Err(anyhow::anyhow!("interrupted"));
        assert!(!should_link(false, false, true, failing).unwrap());
    }
}
