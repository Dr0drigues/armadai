//! `armadai pack sync`, `status`, `add`, `update`, `pin` and `unpin`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use armadai_core::registries::{RegistrySource, cache_key};
use clap::Subcommand;

use crate::cli::new_wizard::{PackAnswers, ask_pack, pack_answers_of, plan_pack};
use crate::pack::cache::{self, Available};
use crate::pack::lock::{self, TagState};
use crate::pack::outputs::Outputs;
use crate::pack::{source, status};
use crate::starters_registry::{effective_starter_sources, sync_warning};
use armadai_core::starter::PackKind;

/// The `--kind` values of `pack new`.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum KindArg {
    Team,
    Standards,
}

#[derive(Subcommand)]
pub enum PackCommand {
    /// Refresh the pack sources now (network), and the snapshot the project locks
    Sync {
        /// Only this source
        #[arg(long)]
        source: Option<String>,
    },
    /// Show the project's pack, its locked and newest cached versions (no network)
    Status,
    /// Build the project on a pack of a source, by reference (cache and lock)
    Add {
        /// `<name>` or `<name>@<range>` (`@latest`, `@1.2.3`, `@^1.3`)
        pack: String,
        /// The source holding the pack, when more than one of yours does
        #[arg(long)]
        source: Option<String>,
        /// Add it to `standards:` (a pack of skills only) instead of making it the project's pack
        #[arg(long)]
        standards: bool,
    },
    /// Move the pack to the best cached version of its range (or the one given), then link
    Update {
        /// An exact version instead of the range's best
        version: Option<String>,
    },
    /// Keep this checkout on the pack version it locks now, even when .armadai/pack.lock moves
    Pin,
    /// Follow .armadai/pack.lock again
    Unpin,
    /// Run the scripts a pack lists under tests: in an isolated copy (no network isolation)
    #[command(
        long_about = "Run the scripts a pack lists under tests: in pack.yaml, with bash, in a copy of the pack \
            and with HOME, CLAUDE_CONFIG_DIR and ARMADAI_CONFIG_DIR pointing at temporary folders. Without a \
            folder, the snapshot the project locks (from the local cache, never the network); with one, that \
            folder. Each test may run 60 seconds; the exit code is 1 when one fails.\n\n\
            The scripts run with your permissions and see your network: the copy and the three variables are \
            the only isolation."
    )]
    Test {
        /// A pack folder instead of the project's locked snapshot
        dir: Option<PathBuf>,
    },
    /// Create a native pack: guided, minimal (--empty) or from this project (--from-project)
    New {
        name: String,
        /// A minimal pack, no questions
        #[arg(long, conflicts_with = "from_project")]
        empty: bool,
        /// Capture this project's .armadai/ (not the link manifest, state or variables)
        #[arg(long)]
        from_project: bool,
        /// What the pack holds: a whole team (default) or standards (skills only)
        #[arg(long, value_enum, conflicts_with = "from_project")]
        kind: Option<KindArg>,
        #[arg(long)]
        description: Option<String>,
        /// Parent folder (default: the current directory)
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

pub fn execute(what: PackCommand) -> anyhow::Result<()> {
    if let PackCommand::New {
        name,
        empty,
        from_project,
        kind,
        description,
        dir,
    } = what
    {
        let parent = match dir {
            Some(d) => d,
            None => std::env::current_dir()?,
        };
        let line = if from_project {
            let cwd = std::env::current_dir()?;
            new_from_project(
                &crate::compile::find_project(&cwd)?,
                &parent,
                &name,
                description,
            )?
        } else {
            let kind = match kind {
                Some(KindArg::Standards) => PackKind::Standards,
                Some(KindArg::Team) | None => PackKind::Team,
            };
            let answers = if empty {
                pack_answers_of(kind, &name, description.as_deref())
            } else {
                ask_pack(kind, &name, description.as_deref())?
            };
            new_minimal(&parent, &answers)?
        };
        println!("{line}");
        return Ok(());
    }
    let root = crate::compile::find_project(&std::env::current_dir()?);
    let registry = armadai_core::config::registry_cache_dir();
    if let PackCommand::Test { dir } = what {
        // the scratch folders of the run are gone before the process ends
        if !crate::cli::pack_test::execute(dir, &registry)? {
            std::process::exit(1);
        }
        return Ok(());
    }
    match what {
        PackCommand::Sync { source } => sync(root.ok().as_deref(), &registry, source),
        PackCommand::Add {
            pack,
            source,
            standards,
        } => {
            let cwd = std::env::current_dir()?;
            let root = match crate::compile::find_project(&cwd) {
                Ok(r) => r,
                Err(e) if e.to_string().contains("legacy format") => return Err(e),
                Err(_) => cwd,
            };
            let env = |n: &str| std::env::var(n).ok();
            let done = crate::pack::add_in(
                &root,
                &armadai_core::config::config_dir(),
                &registry,
                &effective_starter_sources(),
                &pack,
                source.as_deref(),
                standards,
                &env,
            )?;
            finish(&root, done)
        }
        PackCommand::Update { version } => {
            let env = |n: &str| std::env::var(n).ok();
            let root = root?;
            let done = crate::pack::update_in(
                &root,
                &armadai_core::config::config_dir(),
                &registry,
                &effective_starter_sources(),
                version.as_deref(),
                &env,
            )?;
            finish(&root, done)
        }
        PackCommand::Pin => {
            let pin = lock::pin(&root?)?;
            if let Some(t) = &pin.team {
                println!(
                    "pinned pack {} {} for this checkout; pack update is refused here until armadai pack unpin",
                    t.pack, t.resolved.version
                );
            }
            for e in &pin.standards {
                println!(
                    "pinned standards {} {} for this checkout; pack update is refused here until armadai pack unpin",
                    e.pack, e.resolved.version
                );
            }
            Ok(())
        }
        PackCommand::Unpin => {
            let root = root?;
            let Some(old) = lock::unpin(&root)? else {
                anyhow::bail!("this checkout pins no pack");
            };
            let now = lock::read_committed(&root)?.unwrap_or_default();
            let missing = || "missing".to_string();
            if let Some(t) = &old.team {
                let now = now
                    .team
                    .as_ref()
                    .map_or_else(missing, |l| l.resolved.version.clone());
                println!(
                    "unpinned pack {} (was {}); this checkout follows .armadai/pack.lock ({now}) again",
                    t.pack, t.resolved.version
                );
            }
            for e in &old.standards {
                let now = (now.standards_entry(&e.pack))
                    .map_or_else(missing, |l| l.resolved.version.clone());
                println!(
                    "unpinned standards {} (was {}); this checkout follows .armadai/pack.lock ({now}) again",
                    e.pack, e.resolved.version
                );
            }
            Ok(())
        }
        PackCommand::New { .. } | PackCommand::Test { .. } => unreachable!("handled above"),
        PackCommand::Status => {
            let config = armadai_core::config::config_dir();
            print!("{}", status::report(&root?, &registry, &config)?);
            Ok(())
        }
    }
}

/// Link the project on its new lock, then say what changed.
fn finish(root: &Path, done: crate::pack::Done) -> anyhow::Result<()> {
    if done.relink {
        // only a command that changed something has anything to put back; what link may
        // write is copied first (its own list of paths, never a folder)
        let outputs = match &done.undo {
            None => None,
            Some(undo) => match crate::cli::link::touched_paths()
                .and_then(|paths| Ok(Outputs::take(root, &paths)?))
            {
                Ok(o) => Some(o),
                Err(e) => {
                    undo.restore();
                    eprintln!("{}", undo.message());
                    return Err(e);
                }
            },
        };
        if let Err(e) = crate::cli::link::execute(vec![], false, false, None, None, false, false) {
            if let Some(undo) = &done.undo {
                // the files first: the record of the pack is read from the link manifest
                if let Some(o) = &outputs {
                    o.restore();
                }
                undo.restore();
                eprintln!("{}", undo.message());
            }
            return Err(e);
        }
    }
    for l in done.lines {
        println!("{l}");
    }
    Ok(())
}

/// One reference of the project to a source: the `pack:` or a `standards:` entry.
struct Entry {
    what: &'static str,
    name: String,
    /// as recorded in `project.yaml` (masked)
    source: String,
    real: Option<String>,
}

fn sync(root: Option<&Path>, registry: &Path, only: Option<String>) -> anyhow::Result<()> {
    let mut entries: Vec<Entry> = Vec::new();
    if let Some(root) = root {
        if let Some(d) = status::declared(root) {
            entries.push(Entry {
                what: "pack",
                name: d.name,
                source: d.source,
                real: None,
            });
        }
        for (name, source, _) in crate::pack::effective::standards_refs(root) {
            entries.push(Entry {
                what: "standards",
                name,
                source,
                real: None,
            });
        }
    }
    // the project records its source masked: the entry of the user's it stands for
    let mut failed = 0;
    for e in &mut entries {
        match source::real_url(&e.source) {
            Ok(u) => e.real = Some(u),
            Err(err) => {
                eprintln!("  warn: {err}");
                failed += 1;
            }
        }
    }
    let mut sources = effective_starter_sources();
    // The project's own sources are synced too, registered or not.
    let mut unregistered = Vec::new();
    for e in &entries {
        if let Some(real) = &e.real
            && !sources.iter().any(|s| &s.url == real)
        {
            unregistered.push(e);
            sources.push(RegistrySource {
                url: real.clone(),
                kind: None,
            });
        }
    }
    if let Some(url) = &only {
        sources.retain(|s| &s.url == url);
        if sources.is_empty() {
            sources.push(RegistrySource {
                url: url.clone(),
                kind: None,
            });
        }
    }
    let mut noted = BTreeSet::new();
    for e in unregistered {
        let real = e.real.as_ref().expect("only resolved entries are listed");
        if sources.iter().any(|s| &s.url == real) && noted.insert((e.what, e.name.clone())) {
            eprintln!(
                "note: {} comes from .armadai/project.yaml ({} {}), not from your registries.yaml",
                source::recorded(&e.source),
                e.what,
                e.name
            );
        }
    }

    let mut synced = BTreeSet::new();
    let mut unsynced = BTreeSet::new();
    for s in &sources {
        match cache::sync_source_in(registry, s) {
            Ok(v) => {
                let n: usize = v.packs.values().map(|p| p.versions.len()).sum();
                println!(
                    "Synced {}: {} pack(s), {n} version(s)",
                    source::recorded(&s.url),
                    v.packs.len()
                );
                synced.insert(s.url.clone());
            }
            Err(e) => {
                eprintln!("{}", sync_warning(&s.url, &e));
                failed += 1;
                unsynced.insert(s.url.clone());
            }
        }
    }

    if let Some(root) = root
        && entries.iter().any(|e| e.real.is_some())
    {
        failed += check_lock(root, registry, &sources, &synced);
    }
    if let Some(root) = root {
        failed += report_masking(".armadai/pack.lock", mask_lock_secrets(root));
        failed += report_masking(".armadai/project.yaml", mask_project_secrets(root));
    }
    // a source that failed keeps its old `versions.yaml` (already warned about): no
    // signal read from it, one from a source that just synced stays
    if let Some(root) = root
        && !entries
            .iter()
            .any(|e| e.real.as_ref().is_some_and(|r| unsynced.contains(r)))
        && !crate::linker::manifest::installed_packs(root)
            .values()
            .any(|p| unsynced.contains(&p.source))
        && let Some(n) = status::newer(root, registry)
    {
        eprintln!("{}", status::note(&n));
    }
    if failed > 0 {
        anyhow::bail!("{failed} source(s) or check(s) did not complete: see the warnings above");
    }
    Ok(())
}

enum MaskOutcome {
    Nothing,
    /// the sources now written masked
    Masked(Vec<String>),
    /// the sources left in clear because this checkout pins its pack
    Pinned(Vec<String>),
}

/// Says what masking `file` did; returns the number of failures (a refusal under a pin, an error).
fn report_masking(file: &str, outcome: anyhow::Result<MaskOutcome>) -> usize {
    match outcome {
        Ok(MaskOutcome::Nothing) => 0,
        Ok(MaskOutcome::Masked(shown)) => {
            for s in shown {
                println!("  {file}: the secret in the source {s} is now masked");
            }
            0
        }
        Ok(MaskOutcome::Pinned(shown)) => {
            for s in &shown {
                eprintln!(
                    "  warn: {file} shows a secret of {s} in clear and this checkout pins its pack, so pack sync does not rewrite it: run armadai pack unpin, armadai pack sync, then armadai pack pin"
                );
            }
            shown.len()
        }
        Err(e) => {
            eprintln!("  warn: {e}");
            1
        }
    }
}

/// `project.yaml`, the user's versioned file, may name a source with a secret in clear (a
/// project added before the fragment was masked): `pack sync` rewrites that text, masked, and
/// leaves the rest of the file as it is; under a pin it writes nothing.
fn mask_project_secrets(root: &Path) -> anyhow::Result<MaskOutcome> {
    let mut sources: Vec<String> = status::declared(root)
        .map(|d| d.source)
        .into_iter()
        .collect();
    sources.extend(
        crate::pack::effective::standards_refs(root)
            .into_iter()
            .map(|(_, s, _)| s),
    );
    sources.sort();
    sources.dedup();
    sources.retain(|s| source::recorded(s) != *s);
    if sources.is_empty() {
        return Ok(MaskOutcome::Nothing);
    }
    if lock::read_pin(root)?.is_some() {
        return Ok(MaskOutcome::Pinned(
            sources.iter().map(|s| source::recorded(s)).collect(),
        ));
    }
    let path = root.join(".armadai/project.yaml");
    let (text, done) = mask_source_values(&std::fs::read_to_string(&path)?, &sources);
    if done.is_empty() {
        return Ok(MaskOutcome::Nothing);
    }
    std::fs::write(&path, text)?;
    Ok(MaskOutcome::Masked(done))
}

/// Rewrites, in the text of `project.yaml`, each `source:` value that is exactly one of
/// `sources` into its masked form, keeping its quotes (a bare value becomes single-quoted: a
/// masked `***@host` is not a bare YAML scalar). Nothing else is touched, a comment holding
/// the token included. Returns the text and the masked sources it rewrote.
fn mask_source_values(text: &str, sources: &[String]) -> (String, Vec<String>) {
    let mut done = Vec::new();
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let flow = line.contains('{');
        let mut rest = line;
        while let Some(at) = rest.find("source:") {
            let (head, tail) = rest.split_at(at + "source:".len());
            out.push_str(head);
            let key_ok = head[..at]
                .chars()
                .next_back()
                .is_none_or(|c| " \t-{,".contains(c));
            let value = tail.trim_start_matches([' ', '\t']);
            out.push_str(&tail[..tail.len() - value.len()]);
            rest = value;
            if !key_ok {
                continue;
            }
            let (quote, body) = match value.chars().next() {
                Some(q @ ('\'' | '"')) => match value[1..].find(q) {
                    Some(end) => (Some(q), &value[1..1 + end]),
                    None => continue,
                },
                _ => {
                    let stop = value
                        .find(" #")
                        .or_else(|| flow.then(|| value.find([',', '}'])).flatten())
                        .unwrap_or(value.trim_end().len());
                    (None, value[..stop].trim_end())
                }
            };
            if !sources.iter().any(|s| s == body) {
                continue;
            }
            let masked = source::recorded(body);
            let (new, len) = match quote {
                Some('"') => (format!("\"{masked}\""), body.len() + 2),
                Some(_) => (format!("'{}'", masked.replace('\'', "''")), body.len() + 2),
                None => (format!("'{}'", masked.replace('\'', "''")), body.len()),
            };
            out.push_str(&new);
            rest = &value[len..];
            if !done.contains(&masked) {
                done.push(masked);
            }
        }
        out.push_str(rest);
    }
    (out, done)
}

/// A lock written before the fragment was masked may hold a secret in clear: `pack sync`, an
/// explicit command, rewrites `.armadai/pack.lock` masked (no reader ever writes), and under a
/// pin writes nothing.
fn mask_lock_secrets(root: &Path) -> anyhow::Result<MaskOutcome> {
    // an unreadable lock is already warned about by `check_lock`
    let Ok(Some(mut file)) = lock::read_committed(root) else {
        return Ok(MaskOutcome::Nothing);
    };
    let mut shown = Vec::new();
    for l in file.team.iter_mut().chain(file.standards.iter_mut()) {
        let masked = source::recorded(&l.source);
        if masked != l.source {
            l.source = masked.clone();
            shown.push(masked);
        }
    }
    if shown.is_empty() {
        return Ok(MaskOutcome::Nothing);
    }
    if lock::read_pin(root)?.is_some() {
        return Ok(MaskOutcome::Pinned(shown));
    }
    lock::write(root, &file)?;
    Ok(MaskOutcome::Masked(shown))
}

/// The locked snapshot (M5c's cure) and the lock's tag (M3, M3b) of the team pack and of each
/// standards pack, once its source is fresh. The lock is never written. Returns the number
/// of failures, each already warned.
fn check_lock(
    root: &Path,
    registry: &Path,
    sources: &[RegistrySource],
    synced: &BTreeSet<String>,
) -> usize {
    let file = match lock::read(root) {
        Ok(Some(file)) => file,
        Ok(None) => return 0,
        Err(e) => {
            eprintln!("  warn: {e}");
            return 1;
        }
    };
    // the lock read above is the pin when this checkout has one
    let pinned = lock::read_pin(root).is_ok_and(|p| p.is_some());
    let entries = (file.team.iter().map(|l| ("pack", l)))
        .chain(file.standards.iter().map(|l| ("standards", l)));
    entries
        .map(|(what, l)| check_entry(registry, sources, synced, what, l, pinned))
        .sum()
}

fn check_entry(
    registry: &Path,
    sources: &[RegistrySource],
    synced: &BTreeSet<String>,
    what: &str,
    lock: &lock::PackLock,
    pinned: bool,
) -> usize {
    let Ok(real) = source::real_url(&lock.source) else {
        return 0;
    };
    let Some(source) = sources.iter().find(|s| s.url == real) else {
        return 0;
    };
    if !synced.contains(&source.url) {
        return 0;
    }
    let r = &lock.resolved;
    let mut failed = 0;
    let path = (cache::versions_in(registry, &source.url))
        .and_then(|v| v.packs.get(&lock.pack).map(|p| p.path.clone()));
    if let Some(path) = path {
        let at = Available {
            version: r.version.clone(),
            tag: r.tag.clone(),
            commit: r.commit.clone(),
            digest: r.digest.clone(),
        };
        if let Err(e) = cache::ensure_snapshot_in(registry, source, &lock.pack, &path, &at) {
            eprintln!("  warn: {e}");
            failed += 1;
        }
    }
    let clone = registry.join("starters").join(cache_key(&source.url));
    let (says, keeps) = if pinned {
        ("the pack pin of this checkout says", "the pin is kept")
    } else {
        (".armadai/pack.lock says", "the lock is kept")
    };
    let keeps_id = if pinned {
        "the pack pin of this checkout keeps"
    } else {
        ".armadai/pack.lock keeps"
    };
    match lock::tag_moved(&clone, &lock.pack, r) {
        Ok(Some(TagState::Moved(now))) => eprintln!(
            "  warn: tag {} of {what} {} now points to {}, {says} {}: {keeps} (link uses its commit)",
            r.tag.as_deref().unwrap_or_default(),
            lock.pack,
            status::id12(&now),
            status::id12(&r.id())
        ),
        Ok(Some(TagState::Gone)) => eprintln!(
            "  warn: tag {} of {what} {} no longer exists, {keeps_id} {}",
            r.tag.as_deref().unwrap_or_default(),
            lock.pack,
            status::id12(&r.id())
        ),
        Ok(None) => {}
        Err(e) => {
            eprintln!("  warn: {e}");
            failed += 1;
        }
    }
    failed
}

/// `pack new --empty` and the guide: the plan of `plan_pack`, written.
fn new_minimal(parent: &Path, a: &PackAnswers) -> anyhow::Result<String> {
    crate::cli::new_target::check_id(&a.name)?;
    let files = plan_pack(a)
        .into_iter()
        .map(|(r, b)| (r, b, false))
        .collect();
    let dir = write_pack(parent, &parent.join(&a.name), &a.name, files)?;
    let held = match a.kind {
        PackKind::Team => "pack.yaml, project.yaml, agents/, skills/, flows/, automations/",
        PackKind::Standards => "pack.yaml, skills/",
    };
    Ok(format!(
        "Created pack {} in {}: {held}",
        a.name,
        dir.display()
    ))
}

/// `pack new --from-project`: the white list of the project's `.armadai/`, plus `pack.yaml`.
fn new_from_project(
    root: &Path,
    parent: &Path,
    name: &str,
    description: Option<String>,
) -> anyhow::Result<String> {
    crate::cli::new_target::check_id(name)?;
    if let Some(d) = status::declared(root) {
        anyhow::bail!(
            "this project references pack {}: its .armadai/ is an overlay, not a pack; \
             create the pack from its source instead",
            d.name
        );
    }
    if let Some((n, ..)) = crate::pack::effective::standards_refs(root).first() {
        anyhow::bail!(
            "this project references standards {n}: its .armadai/ is an overlay, not a pack; \
             create the pack from its source instead"
        );
    }
    let mut files = crate::cli::native_pack::read_listed(&root.join(".armadai"), true)?;
    let pack_yaml = plan_pack(&pack_answers_of(
        PackKind::Team,
        name,
        description.as_deref(),
    ))
    .into_iter()
    .find(|(r, _)| r == Path::new("pack.yaml"))
    .map(|(r, b)| (r, b, false));
    files.extend(pack_yaml);
    let count = |dir: &str| {
        (files.iter())
            .filter(|(r, ..)| r.starts_with(dir))
            .filter(|(r, ..)| dir != "skills" || r.ends_with("SKILL.md"))
            .count()
    };
    let (a, s, f, u, t, c) = (
        count("agents"),
        count("skills"),
        count("flows"),
        count("automations"),
        count("templates"),
        count("commands"),
    );
    let dir = write_pack(parent, &root.join(".armadai"), name, files)?;
    Ok(format!(
        "Created pack {name} in {} from .armadai/: {a} agent(s), {s} skill(s), {f} flow(s), \
         {u} automation(s), {t} template(s), {c} command(s) \
         (link-manifest.yaml, state/, pack.lock and the vars files left out)",
        dir.display()
    ))
}

/// Validate the files as a pack (diagnostics placed on `source`, where they come from),
/// then write them in a new folder `parent/name`. Nothing is written when the pack is
/// invalid; a failed write removes what this call created (the folder and the parents it
/// had to make).
fn write_pack(
    parent: &Path,
    source: &Path,
    name: &str,
    files: Vec<(PathBuf, Vec<u8>, bool)>,
) -> anyhow::Result<PathBuf> {
    let dir = parent.join(name);
    if std::fs::symlink_metadata(&dir).is_ok() {
        anyhow::bail!(
            "{} already exists: choose another name, or --dir",
            dir.display()
        );
    }
    let pack = crate::cli::native_pack::PackFiles {
        files,
        ignored: Vec::new(),
    };
    let (_tmp, ds) = crate::cli::native_pack::stage(source, &pack)?;
    if armadai_model::has_errors(&ds) {
        for d in &ds {
            eprintln!("{}", d.render());
        }
        anyhow::bail!("pack '{name}' is invalid; nothing was written");
    }
    write_all(&dir, &pack.files)?;
    Ok(dir)
}

/// Write `files` under `dir`; on failure remove what this call created: `dir` and the
/// parents it had to make, never a folder that was there before.
fn write_all(dir: &Path, files: &[(PathBuf, Vec<u8>, bool)]) -> anyhow::Result<()> {
    use anyhow::Context;
    // the outermost folder this call creates
    let top = dir
        .ancestors()
        .take_while(|a| std::fs::symlink_metadata(a).is_err())
        .last()
        .unwrap_or(dir)
        .to_path_buf();
    // exclusive creation: a folder that appears meanwhile is never written into nor removed
    let made = std::fs::create_dir_all(dir.parent().context("a pack folder has a parent")?)
        .and_then(|()| std::fs::create_dir(dir));
    if let Err(e) = made {
        if e.kind() != std::io::ErrorKind::AlreadyExists {
            let _ = std::fs::remove_dir_all(&top);
        }
        return Err(e).with_context(|| format!("creating {}", dir.display()));
    }
    let built = (|| -> anyhow::Result<()> {
        for (rel, bytes, exec) in files {
            let at = dir.join(rel);
            std::fs::create_dir_all(at.parent().context("a file has a parent")?)?;
            std::fs::write(&at, bytes).with_context(|| format!("writing {}", at.display()))?;
            #[cfg(unix)]
            if *exec {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(&at)?.permissions().mode();
                std::fs::set_permissions(&at, std::fs::Permissions::from_mode(mode | 0o111))?;
            }
            #[cfg(not(unix))]
            let _ = exec;
        }
        Ok(())
    })();
    if let Err(e) = built {
        let _ = std::fs::remove_dir_all(&top);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: &str = "https://example.com/packs.tar.gz#TOKENFRAG";
    const LONG: &str = "https://example.com/packs.tar.gz#TOKENFRAGXX";

    #[test]
    fn mask_source_values_rewrites_whole_values_only() {
        let text = format!(
            "# was {LONG} before\npack: {{ name: demo, source: '{SHORT}', version: '^1' }}\nstandards:\n  - name: other\n    source: \"{LONG}\"\n    version: '^1'\n  - name: bare\n    source: {SHORT} # note\n  - name: kept\n    source: git@example.com:org/p.git\n"
        );
        let sources = vec![SHORT.to_string(), LONG.to_string()];
        let (out, done) = mask_source_values(&text, &sources);
        assert_eq!(
            out,
            "# was https://example.com/packs.tar.gz#TOKENFRAGXX before\npack: { name: demo, source: 'https://example.com/packs.tar.gz#***', version: '^1' }\nstandards:\n  - name: other\n    source: \"https://example.com/packs.tar.gz#***\"\n    version: '^1'\n  - name: bare\n    source: 'https://example.com/packs.tar.gz#***' # note\n  - name: kept\n    source: git@example.com:org/p.git\n"
        );
        assert_eq!(
            done,
            vec!["https://example.com/packs.tar.gz#***".to_string()]
        );
    }

    #[test]
    fn a_failed_write_removes_the_folders_it_created_and_only_those() {
        let t = tempfile::tempdir().unwrap();
        let kept = t.path().join("kept");
        std::fs::create_dir(&kept).unwrap();
        let dir = kept.join("out/x/pack");
        // `a` is a file, so writing `a/b` fails after the folders and `a` exist
        let files = vec![
            (PathBuf::from("a"), b"1".to_vec(), false),
            (PathBuf::from("a/b"), b"2".to_vec(), false),
        ];
        assert!(write_all(&dir, &files).is_err());
        assert!(kept.is_dir(), "a folder that was there stays");
        assert_eq!(std::fs::read_dir(&kept).unwrap().count(), 0);
    }

    #[test]
    fn a_folder_that_appeared_is_neither_written_into_nor_removed() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("pack");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("mine.txt"), "mine").unwrap();
        let files = vec![(PathBuf::from("pack.yaml"), b"x".to_vec(), false)];
        assert!(write_all(&dir, &files).is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        assert_eq!(
            std::fs::read_to_string(dir.join("mine.txt")).unwrap(),
            "mine"
        );
    }
}
