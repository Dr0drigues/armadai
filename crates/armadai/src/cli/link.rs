//! `armadai link`: compile `.armadai/` (the canonical model) for each target.
//!
//! Pipeline (spec §3): load and validate (any error stops before a write) → one plan
//! per target → `native` files and collisions → preflight of the files shared with
//! the user → writes (whole files through `linker::manifest::write_files`, shared files
//! through `compile::patch`) → conformance report.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use armadai_model::Project;

use crate::claude_adapter::marketplace_registry;
use crate::compile::claude_settings::{self, HookEntry};
use crate::compile::json_keys::JsonKeys;
use crate::compile::patch::{self, PatchKind, PatchedFile};
use crate::compile::{self, Artifact, ArtifactKind, Report, Status};
use crate::linker::manifest::{self, DigestCheck, FileOutcome, Lookup, Outcome, ProducedBy};
use crate::pack::effective::{self, Effective, Vars};

type Settings = (PathBuf, Vec<HookEntry>, BTreeMap<String, serde_json::Value>);

/// Everything one target needs, computed before anything is written.
struct Prepared {
    target: String,
    output_dir: PathBuf,
    artifacts: Vec<Artifact>,
    blocks: Vec<(PathBuf, String)>,
    /// `(settings.json path relative to the root, hooks, native keys)`, Claude only.
    settings: Option<Settings>,
    /// `(opencode.json path relative to the root, owned keys)`, OpenCode only.
    json: Option<(PathBuf, JsonKeys)>,
    previous: Option<manifest::TargetManifest>,
    /// Everything the project produces for this target, `--agents` or not: what
    /// is stale is decided on this, never on a filtered subset.
    all_produced: BTreeSet<PathBuf>,
    report: Report,
    /// Agent id -> the template it is an instance of: a report line names the source.
    templates: std::collections::BTreeMap<String, String>,
    /// The directory holding the `.armadai/` that was compiled (skills are read there).
    sources: PathBuf,
    /// The keys that ask for the files of the mod (`ui.panel`, `ui.flow_band`): the report
    /// lines of those files, when one is left in place.
    mod_elements: Vec<&'static str>,
}

impl Prepared {
    /// Where an artifact lands, relative to the project root.
    fn rel(&self, a: &Artifact) -> PathBuf {
        match a.kind {
            ArtifactKind::Native | ArtifactKind::Plugin => a.path.clone(),
            _ => self.output_dir.join(&a.path),
        }
    }

    fn previous_patch(&self, rel: &Path) -> Option<&PatchedFile> {
        self.previous
            .as_ref()
            .and_then(|p| p.patched.iter().find(|f| f.path == rel))
    }
}

/// The project at or above the current directory, as its effective view (pack
/// overlay, variables resolved from the environment and the vars files), validated;
/// diagnostics go to stderr. The view owns the scratch copy: keep it until the writes
/// are done.
pub fn load_project() -> anyhow::Result<(PathBuf, Effective, Project)> {
    let root = compile::find_project(&std::env::current_dir()?)?;
    let env = |n: &str| std::env::var(n).ok();
    let view = effective::open(&root, Vars::Resolve(&env))?;
    match view.load_checked() {
        Ok((p, _)) => {
            // `load_checked` drops the warnings of a valid project; those of the permission
            // levels are the ones link is the last chance to show (they say a rule is
            // never granted, or is broad)
            for d in view.validate() {
                if d.severity == armadai_model::Severity::Warning && d.code.starts_with("grant-") {
                    eprintln!("{}", d.render());
                }
            }
            Ok((root, view, p))
        }
        Err(ds) => {
            for d in &ds {
                eprintln!("{}", d.render());
            }
            bail!("the project is invalid; nothing was written")
        }
    }
}

/// The warning when Claude Code's registry sends `armadai-ui` away from this project's
/// plugin; `None` for any registry that cannot be read or does not say so.
fn marketplace_warning(root: &Path) -> Option<String> {
    let file = marketplace_registry::registry_file(&|k| std::env::var(k).ok())?;
    let text = std::fs::read_to_string(&file).ok()?;
    // `root` comes from the working directory, already resolved, and link refuses a linked
    // `.armadai` (a separate write check: "link does not write through it"): this path is
    // the resolved one
    let plugin = root.join(compile::PLUGIN_DIR);
    marketplace_registry::armadai_ui_warning(&file, &text, &plugin)
}

/// Every path a plain `link` may write, patch or remove, relative to the project root:
/// what it compiles for each target, the files it patches, what the last link recorded, the
/// link manifest and `.armadai/.gitignore`. Nothing is written.
pub fn touched_paths() -> anyhow::Result<Vec<PathBuf>> {
    let (root, view, project) = load_project()?;
    let mut out: BTreeSet<PathBuf> = BTreeSet::new();
    for t in targets_of(&[], &project) {
        let p = prepare(
            &project,
            &root,
            &view.sources,
            &t,
            None,
            None,
            &view.skill_packs(),
        )?;
        out.extend(p.artifacts.iter().map(|a| p.rel(a)));
        out.extend(p.all_produced.iter().cloned());
        out.extend(p.blocks.iter().map(|(rel, _)| rel.clone()));
        out.extend(p.settings.iter().map(|(rel, ..)| rel.clone()));
        out.extend(p.json.iter().map(|(rel, _)| rel.clone()));
        if let Some(m) = &p.previous {
            out.extend(m.entries.iter().map(|e| e.path.clone()));
            out.extend(m.patched.iter().map(|f| f.path.clone()));
        }
    }
    out.insert(PathBuf::from(".armadai/link-manifest.yaml"));
    out.insert(PathBuf::from(".armadai/.gitignore"));
    // a path outside the project is none of ours to copy back
    out.retain(|p| {
        p.components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    });
    Ok(out.into_iter().collect())
}

/// Take the whole plugin out of the plan: its artifacts, its paths in `all_produced`
/// and its dotted keys.
fn drop_plugin(p: &mut Prepared, keys: &mut BTreeMap<String, serde_json::Value>) {
    p.artifacts.retain(|a| a.kind != ArtifactKind::Plugin);
    p.all_produced
        .retain(|r| !r.starts_with(compile::PLUGIN_DIR));
    keys.retain(|k, _| !claude_settings::is_plugin_key(k));
}

/// `--target`, else `targets` of project.yaml, else claude.
pub fn targets_of(flag: &[crate::linker::LinkTarget], project: &Project) -> Vec<String> {
    if !flag.is_empty() {
        flag.iter().map(|t| t.to_string()).collect()
    } else if !project.manifest.targets.is_empty() {
        project.manifest.targets.clone()
    } else {
        vec!["claude".into()]
    }
}

/// `--output`, else `outputs.<target>` of project.yaml, else the target's default.
pub fn output_of(target: &str, output: Option<&Path>, project: &Project) -> PathBuf {
    output
        .map(Path::to_path_buf)
        .or_else(|| project.manifest.outputs.get(target).map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(compile::default_output(target)))
}

/// A path compared as a case-insensitive file system would.
fn folded(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

fn prepare(
    project: &Project,
    root: &Path,
    sources: &Path,
    target: &str,
    output: Option<&Path>,
    agents: Option<&[String]>,
    skill_packs: &BTreeMap<String, String>,
) -> anyhow::Result<Prepared> {
    compile::check_output(root, &output_of(target, output, project), output.is_some())?;
    let output_dir = output_of(target, output, project);
    let plan = compile::compiler_for(target, &output_dir)?.compile_with_origins(
        project,
        root,
        sources,
        skill_packs,
    )?;
    let mut p = Prepared {
        target: target.to_string(),
        output_dir,
        artifacts: plan.artifacts,
        blocks: plan.blocks,
        settings: None,
        json: plan.json,
        previous: match manifest::lookup_target(root, target) {
            Lookup::Found(t) => Some(t),
            Lookup::Fallback => None,
        },
        report: plan.report,
        all_produced: BTreeSet::new(),
        sources: sources.to_path_buf(),
        templates: (project.agents.iter())
            .filter_map(|(id, a)| Some((id.clone(), a.instance.as_ref()?.from.clone())))
            .collect(),
        mod_elements: [
            (project.manifest.ui.panel, "ui.panel"),
            (project.manifest.ui.flow_band, "ui.flow_band"),
        ]
        .into_iter()
        .filter_map(|(on, key)| on.then_some(key))
        .collect(),
    };
    p.all_produced = p.artifacts.iter().map(|a| p.rel(a)).collect();

    // `--agents` narrows the agent files only, never the root file nor the hooks
    if let Some(filter) = agents {
        let unknown: Vec<&str> = (filter.iter())
            .filter(|a| !project.agents.contains_key(*a))
            .map(String::as_str)
            .collect();
        if !unknown.is_empty() {
            bail!(
                "--agents names no agent of the project: {}",
                unknown.join(", ")
            );
        }
        let skipped: BTreeSet<String> = (p.artifacts.iter())
            .filter(|a| a.kind == ArtifactKind::Agent && !filter.contains(&a.produced_by.name))
            .map(|a| a.produced_by.name.clone())
            .collect();
        p.artifacts
            .retain(|a| !(a.kind == ArtifactKind::Agent && skipped.contains(&a.produced_by.name)));
        for id in &skipped {
            let element = format!("agent {id}");
            let detail = format!("{element} ");
            (p.report.lines).retain(|l| l.element != element && !l.element.starts_with(&detail));
            p.report.push(
                target,
                element,
                Status::NotCompiled,
                Some("skipped (--agents)"),
            );
        }
        // OpenCode's default agent must be a file that exists: written now, or kept
        // from a previous link
        if let Some(lead) = project.manifest.coordinator.as_ref()
            && skipped.contains(lead)
            && let Some((_, keys)) = &mut p.json
        {
            let file = p.output_dir.join(format!("agents/{lead}.md"));
            let kept = (p.previous.iter().flat_map(|t| &t.entries)).any(|e| e.path == file);
            if !kept && keys.values.remove("default_agent").is_some() {
                p.report.push(
                    target,
                    "default_agent",
                    Status::NotCompiled,
                    Some("coordinator skipped (--agents)"),
                );
            }
        }
    }

    if target == "claude" {
        let rel = p.output_dir.join("settings.json");
        let hooks = claude_settings::hook_entries(project)?;
        let mut keys = claude_settings::native_settings(project)?;
        let ui = &project.manifest.ui;
        if ui.subagent_status_line || ui.panel || ui.flow_band {
            let existing = std::fs::read_to_string(root.join(&rel)).ok();
            let previous = match p.previous_patch(&rel).map(|f| &f.kind) {
                Some(PatchKind::SettingsHooks(o)) => o.clone(),
                _ => Default::default(),
            };
            let clash =
                claude_settings::keep_users_plugin(existing.as_deref(), &mut keys, &previous)
                    .with_context(|| rel.display().to_string())?;
            // the plugin is link's when an earlier link recorded it (a file entry, or a
            // value of its settings entries); a plugin found without that record is not
            let recorded = !previous.plugin.is_empty()
                || (p.previous.iter().flat_map(|t| &t.entries)).any(|e| {
                    e.produced_by.kind == manifest::ProducedByKind::Plugin
                        && e.outcome == Outcome::Created
                });
            // one line for each key that asks for the plugin: (status, reason) by key
            let mut plugin_stays = false;
            let (sub, panel, band): ((Status, String), (Status, String), (Status, String)) =
                match clash {
                    Some(path) => {
                        // a plugin the settings do not load would be a file nobody reads
                        drop_plugin(&mut p, &mut keys);
                        let line = (
                            Status::NotCompiled,
                            format!(
                                "key {path} of .claude/settings.json already has another value; \
                             link leaves it"
                            ),
                        );
                        (line.clone(), line.clone(), line)
                    }
                    None => {
                        let found = if recorded {
                            claude_settings::FoundPlugin::Absent
                        } else {
                            claude_settings::found_plugin(root, existing.as_deref(), ui)?
                        };
                        plugin_stays = matches!(
                            found,
                            claude_settings::FoundPlugin::Absent
                                | claude_settings::FoundPlugin::Identical
                        );
                        match found {
                        claude_settings::FoundPlugin::Absent => (
                            (
                                Status::Compiled,
                                "plugin armadai-ui in .armadai/plugins/armadai-ui, enabled in \
                                 .claude/settings.json; Claude Code loads it once you trust \
                                 the folder"
                                    .to_string(),
                            ),
                            (
                                // never `compiled`: link cannot know whether the mod loads
                                Status::Approximated,
                                "mod in .armadai/plugins/armadai-ui: runs JavaScript and the \
                                 armadai command with your permissions; needs Claude Code \
                                 2.1.318 or later, off under --safe-mode, disableAllHooks or \
                                 claude -p"
                                    .to_string(),
                            ),
                            (
                                Status::Approximated,
                                "a band above the prompt drawn by the armadai-ui mod (terminal \
                                 and Desktop), refreshed from flow status every 2 s"
                                    .to_string(),
                            ),
                        ),
                        claude_settings::FoundPlugin::Identical => {
                            drop_plugin(&mut p, &mut keys);
                            let line = (
                                Status::Approximated,
                                "existing identical plugin kept, not owned: unlink leaves it"
                                    .to_string(),
                            );
                            (line.clone(), line.clone(), line)
                        }
                        claude_settings::FoundPlugin::Differs(element) => {
                            drop_plugin(&mut p, &mut keys);
                            let line = (
                                Status::NotCompiled,
                                format!(
                                    "existing plugin differs from what link writes at {element}, \
                                     not owned: link leaves it; remove it to let link write it"
                                ),
                            );
                            (line.clone(), line.clone(), line)
                        }
                    }
                    }
                };
            for (on, element, (status, why)) in [
                (ui.subagent_status_line, "ui.subagent_status_line", sub),
                (ui.panel, "ui.panel", panel),
                (ui.flow_band, "ui.flow_band", band),
            ] {
                if on {
                    p.report.push(target, element, status, Some(&why));
                }
            }
            if plugin_stays && let Some(why) = marketplace_warning(root) {
                p.report
                    .push(target, "ui marketplace", Status::Approximated, Some(&why));
            }
        }
        if project.manifest.ui.status_line {
            let existing = std::fs::read_to_string(root.join(&rel)).ok();
            let previous = match p.previous_patch(&rel).map(|f| &f.kind) {
                Some(PatchKind::SettingsHooks(o)) => o.clone(),
                _ => Default::default(),
            };
            let kept =
                claude_settings::keep_users_status_line(existing.as_deref(), &mut keys, &previous)
                    .with_context(|| rel.display().to_string())?;
            let (status, why) = if kept {
                (
                    Status::NotCompiled,
                    ".claude/settings.json already has a statusLine; link leaves it \
                     (add armadai flow status --line to your own bar instead)",
                )
            } else {
                (
                    Status::Compiled,
                    "chained after your user status line when there is one",
                )
            };
            p.report.push(target, "ui.status_line", status, Some(why));
        }
        patch::preflight_settings(
            root,
            &rel,
            &p.output_dir,
            &hooks,
            &keys,
            p.previous_patch(&rel),
        )?;
        p.settings = Some((rel, hooks, keys));
    }
    if let Some((rel, keys)) = &p.json {
        let previous = (p.previous.iter().flat_map(|t| &t.patched)).find(|f| f.path == *rel);
        patch::preflight_json(
            root,
            rel,
            Path::new("."),
            keys,
            previous,
            &["opencode.jsonc"],
        )?;
    }
    for (rel, _) in &p.blocks {
        patch::preflight_markdown(root, rel)?;
    }

    // `.armadai/native/<target>/<path>` is copied as is to `<root>/<path>`
    let native_dir = root.join(".armadai/native").join(target);
    if native_dir.is_dir() {
        // everything the project produces, `--agents` or not
        // compared case-insensitively: on macOS `.CLAUDE/agents/DEV.md` is the
        // generated `.claude/agents/dev.md`
        let mut generated: BTreeSet<String> = (p.all_produced.iter().cloned())
            .chain(p.blocks.iter().map(|(r, _)| r.clone()))
            .chain(p.settings.iter().map(|(r, _, _)| r.clone()))
            .chain(p.json.iter().map(|(r, _)| r.clone()))
            .map(|r| folded(&r))
            .collect();
        let (files, backups) = compile::read_tree_skipping(&native_dir, &root.join(".armadai"))?;
        for rel in backups {
            p.report.push(
                target,
                format!("native {}", rel.display()),
                Status::NotCompiled,
                Some("stray backup ignored"),
            );
        }
        for (path, content) in files {
            compile::check_destination(root, Path::new("."), &path)
                .map_err(|e| anyhow::anyhow!("native file: {e}"))?;
            if !generated.insert(folded(&path)) {
                bail!(
                    "native file .armadai/native/{target}/{} collides with a file ArmadAI \
                     generates (paths are compared ignoring case, also on a case-sensitive \
                     file system, so the project links the same everywhere); nothing was written",
                    path.display()
                );
            }
            p.report.push(
                target,
                format!("native {}", path.display()),
                Status::Compiled,
                Some("copied as is"),
            );
            p.artifacts.push(Artifact {
                produced_by: ProducedBy::native(path.display().to_string()),
                path,
                content,
                kind: ArtifactKind::Native,
            });
        }
    }

    // every destination, before any write: an output from project.yaml must stay in
    // the project; only `--output` may lead elsewhere, for its own files
    let trust = if output.is_some() {
        p.output_dir.clone()
    } else {
        PathBuf::from(".")
    };
    for a in &p.artifacts {
        if a.kind == ArtifactKind::Plugin {
            compile::check_plugin_destination(root, &p.rel(a))?;
            continue;
        }
        let t = if a.kind == ArtifactKind::Native {
            Path::new(".")
        } else {
            trust.as_path()
        };
        compile::check_destination(root, t, &p.rel(a))?;
    }
    for (rel, _) in &p.blocks {
        compile::check_destination(root, Path::new("."), rel)?;
    }
    if let Some((rel, _, _)) = &p.settings {
        compile::check_destination(root, &trust, rel)?;
    }
    if let Some((rel, _)) = &p.json {
        compile::check_destination(root, Path::new("."), rel)?;
    }

    // the root file of the former Claude linker, which Claude Code still reads: flagged
    // only when it carries that linker's response-protocol markers (`<!--ARMADAI_`, written
    // from v0.12.0 on until the markers were removed). Known gap: the files it wrote
    // without markers (every release before v0.12.0, v0.1.0 to v0.11.0, and master from
    // #459 to #468) are no longer flagged, nor is a hand-written team file at that path
    // (never ours to flag).
    if target == "claude"
        && std::fs::read_to_string(root.join(".claude/CLAUDE.md"))
            .is_ok_and(|c| c.contains("<!--ARMADAI_"))
    {
        let recorded = (p.previous.iter().flat_map(|t| &t.entries))
            .any(|e| e.path == Path::new(".claude/CLAUDE.md"));
        if !recorded {
            p.report.push(
                target,
                ".claude/CLAUDE.md",
                Status::Approximated,
                Some("stale file left in place: not recorded by link, remove it by hand"),
            );
        }
    }
    Ok(p)
}

/// Files the previous link wrote that this one no longer produces: removed while
/// still exactly what link wrote, otherwise left in place and reported.
fn remove_stale(root: &Path, p: &mut Prepared, produced: &BTreeSet<PathBuf>, dry_run: bool) {
    let Some(prev) = &p.previous else { return };
    let mut lines = Vec::new();
    for e in &prev.entries {
        if e.outcome != Outcome::Created || produced.contains(&e.path) {
            continue;
        }
        let trust_root = match e.produced_by.kind {
            manifest::ProducedByKind::Native => Path::new("."),
            manifest::ProducedByKind::Plugin if e.path.starts_with(compile::PLUGIN_DIR) => {
                Path::new(".")
            }
            _ => prev.root.as_path(),
        };
        let path = manifest::resolve_real(root, &e.path);
        if !path.exists() {
            continue;
        }
        let own = manifest::is_trusted(root, trust_root, &e.path)
            && (e.digest.as_deref())
                .is_some_and(|d| manifest::check_digest(d, &path) == DigestCheck::Matches);
        let element = format!("stale {}", e.path.display());
        if own && dry_run {
            lines.push((
                element,
                Status::Compiled,
                "would be removed: no longer produced",
            ));
        } else if own && std::fs::remove_file(&path).is_ok() {
            if e.produced_by.kind == manifest::ProducedByKind::Plugin
                && let Some(parent) = path.parent()
            {
                super::unlink::remove_empty_ancestors(
                    parent,
                    &manifest::resolve_real(root, Path::new(".armadai")),
                );
            }
            lines.push((element, Status::Compiled, "removed: no longer produced"));
        } else {
            lines.push((
                element,
                Status::Approximated,
                "stale file left in place: edited since link wrote it",
            ));
        }
    }
    for (element, status, reason) in lines {
        p.report.push(&p.target, element, status, Some(reason));
    }
}

/// Skill and native files keep the executable bit of their source (scripts).
#[cfg(unix)]
fn copy_executable_bits(root: &Path, p: &Prepared) {
    use std::os::unix::fs::PermissionsExt;
    for a in &p.artifacts {
        let source = match a.kind {
            ArtifactKind::Skill => a
                .path
                .strip_prefix("skills")
                .ok()
                .map(|rest| p.sources.join(".armadai/skills").join(rest)),
            ArtifactKind::Native => {
                Some(root.join(".armadai/native").join(&p.target).join(&a.path))
            }
            _ => None,
        };
        let exec = source
            .and_then(|s| std::fs::metadata(s).ok())
            .is_some_and(|m| m.permissions().mode() & 0o111 != 0);
        let dest = root.join(p.rel(a));
        if let (true, Ok(m)) = (exec, std::fs::metadata(&dest)) {
            let mode = m.permissions().mode() | ((m.permissions().mode() & 0o444) >> 2);
            let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(mode));
        }
    }
}

#[cfg(not(unix))]
fn copy_executable_bits(_: &Path, _: &Prepared) {}

/// A file link left in place is not compiled: its element's report line says so
/// (never `compiled` for a file link did not write).
fn not_written(p: &mut Prepared, root: &Path, path: &Path) {
    let Some(a) = p.artifacts.iter().find(|a| root.join(p.rel(a)) == path) else {
        return;
    };
    let elements: Vec<String> = match a.produced_by.kind {
        manifest::ProducedByKind::Skill => vec![format!("skill {}", a.produced_by.name)],
        manifest::ProducedByKind::Command => vec![format!("command {}", a.produced_by.name)],
        manifest::ProducedByKind::Native => vec![format!("native {}", a.produced_by.name)],
        manifest::ProducedByKind::Plugin => {
            // the mod's files belong to the keys that ask for the mod, the rest of the
            // plugin to the other key
            if claude_settings::is_mod_file(a.produced_by.name.as_str()) {
                p.mod_elements.iter().map(|k| k.to_string()).collect()
            } else {
                vec!["ui.subagent_status_line".to_string()]
            }
        }
        _ => vec![format!("agent {}", a.produced_by.name)],
    };
    let rel = p.rel(a);
    let ours_before = (p.previous.iter().flat_map(|t| &t.entries))
        .any(|e| e.path == rel && e.outcome == Outcome::Created);
    let mut reason = if ours_before {
        format!(
            "edited since the last link (use --force): {}",
            rel.display()
        )
    } else {
        format!(
            "file exists and was not written by link (use --force): {}",
            rel.display()
        )
    };
    if matches!(
        a.produced_by.kind,
        manifest::ProducedByKind::Agent | manifest::ProducedByKind::Coordinator
    ) && let Some(t) = p.templates.get(&a.produced_by.name)
    {
        reason.push_str(&format!(" (from template {t})"));
    }
    p.report.lines.retain(|l| !elements.contains(&l.element));
    let target = p.target.clone();
    for element in elements {
        p.report
            .push(&target, element, Status::NotCompiled, Some(&reason));
    }
}

/// Whether undoing the previous JSON patch (settings.json hooks, opencode.json keys)
/// removes the file link created (its record says created, and nothing else would
/// be left in it).
fn patched_file_goes(root: &Path, prev: &PatchedFile) -> bool {
    let Ok(text) = std::fs::read_to_string(root.join(&prev.path)) else {
        return false;
    };
    let rest = match &prev.kind {
        PatchKind::SettingsHooks(owned) => claude_settings::remove_entries(&text, owned).ok(),
        PatchKind::JsonKeys(owned) => {
            crate::compile::json_keys::remove_json_keys(&text, owned).ok()
        }
        PatchKind::MarkdownBlock => None,
    };
    prev.created
        && rest
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .is_some_and(|v| v.as_object().is_some_and(|m| m.is_empty()))
}

const SETTINGS_GONE: &str = "removed: link created it and no hook is left";
const JSON_GONE: &str = "removed: link created it and no owned key is left";

/// The `--dry-run` side of `write_files`' decision: the files a real run would
/// leave in place (they exist with other bytes, are not link's previous output,
/// and `--force` is not given), reported exactly as the real run reports them.
/// Returns them, so the dry run never lists them among the files it would generate.
fn simulate_skips(root: &Path, p: &mut Prepared, force: bool) -> BTreeSet<PathBuf> {
    let previous: std::collections::BTreeMap<PathBuf, String> =
        (p.previous.iter().flat_map(|t| &t.entries))
            .filter(|e| e.outcome == Outcome::Created)
            .filter_map(|e| e.digest.clone().map(|d| (e.path.clone(), d)))
            .collect();
    let skipped: Vec<PathBuf> = (p.artifacts.iter())
        .map(|a| (root.join(p.rel(a)), p.rel(a), &a.content))
        .filter(|(path, rel, content)| {
            manifest::left_in_place(path, content, force, previous.get(rel))
        })
        .map(|(path, _, _)| path)
        .collect();
    for path in &skipped {
        not_written(p, root, path);
    }
    skipped.into_iter().collect()
}

/// The bytes of `path`, `None` when absent: to tell a real patch from a no-op.
fn bytes(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

fn write(
    root: &Path,
    p: &mut Prepared,
    force: bool,
    adopt_hooks: bool,
    out: &mut Vec<String>,
) -> anyhow::Result<()> {
    let mut patched = Vec::new();
    let mut changed: BTreeSet<PathBuf> = BTreeSet::new();

    // the root CLAUDE.md block: written, or removed once no longer produced
    let blocks = std::mem::take(&mut p.blocks);
    for (rel, block) in &blocks {
        let before = bytes(&root.join(rel));
        patched.push(patch::apply_markdown_block(
            root,
            rel,
            block,
            p.previous_patch(rel),
        )?);
        if bytes(&root.join(rel)) != before {
            changed.insert(rel.clone());
        }
    }
    let stale_blocks: Vec<PatchedFile> = (p.previous.iter().flat_map(|t| &t.patched))
        .filter(|f| matches!(f.kind, PatchKind::MarkdownBlock))
        .filter(|f| !blocks.iter().any(|(r, _)| *r == f.path))
        .cloned()
        .collect();
    for f in stale_blocks
        .iter()
        .filter(|f| f.path == Path::new("CLAUDE.md"))
    {
        patch::remove_patch(root, &p.output_dir, f)?;
    }

    if let Some((rel, hooks, keys)) = p.settings.take() {
        let prev = p.previous_patch(&rel).cloned();
        if hooks.is_empty() && keys.is_empty() {
            if let Some(prev) = &prev {
                let goes = patched_file_goes(root, prev);
                patch::remove_patch(root, &p.output_dir, prev)?;
                if goes {
                    p.report.push(
                        &p.target,
                        prev.path.display().to_string(),
                        Status::Compiled,
                        Some(SETTINGS_GONE),
                    );
                }
            }
        } else {
            let before = bytes(&root.join(&rel));
            let (done, reformatted, notes) = patch::apply_settings(
                root,
                &rel,
                &p.output_dir,
                &hooks,
                &keys,
                prev.as_ref(),
                adopt_hooks,
            )?;
            if bytes(&root.join(&rel)) != before {
                changed.insert(rel.clone());
            }
            if reformatted {
                p.report.push(
                    &p.target,
                    rel.display().to_string(),
                    Status::Approximated,
                    Some("settings.json reformatted (values and key order kept)"),
                );
            }
            for h in &notes.kept {
                p.report.push(
                    &p.target,
                    format!("hook {} {}", h.event, h.command),
                    Status::Approximated,
                    Some(
                        "existing identical hook kept, not owned: unlink leaves it; adopt it \
                         with `armadai link --adopt-hooks`",
                    ),
                );
            }
            for h in &notes.adopted {
                p.report.push(
                    &p.target,
                    format!("hook {} {}", h.event, h.command),
                    Status::Compiled,
                    Some("existing identical hook adopted: unlink removes it"),
                );
            }
            for rule in &notes.deny_over_allow {
                p.report.push(
                    &p.target,
                    format!("permissions.deny {rule}"),
                    Status::Compiled,
                    Some("also in your permissions.allow: Claude Code applies deny"),
                );
            }
            patched.push(done);
        }
    }

    // the owned keys of opencode.json (project root): merged, or removed once no
    // longer wanted
    let json = p.json.take();
    if let Some((rel, keys)) = &json {
        let before = bytes(&root.join(rel));
        let (done, reformatted) =
            patch::apply_json(root, rel, Path::new("."), keys, p.previous_patch(rel))?;
        if bytes(&root.join(rel)) != before {
            changed.insert(rel.clone());
        }
        if reformatted {
            p.report.push(
                &p.target,
                rel.display().to_string(),
                Status::Approximated,
                Some("reformatted (values and key order kept)"),
            );
        }
        patched.push(done);
    }
    let stale_json: Vec<PatchedFile> = (p.previous.iter().flat_map(|t| &t.patched))
        .filter(|f| matches!(f.kind, PatchKind::JsonKeys(_)))
        .filter(|f| json.as_ref().is_none_or(|(r, _)| *r != f.path))
        .cloned()
        .collect();
    for f in &stale_json {
        let goes = patched_file_goes(root, f);
        patch::remove_patch(root, Path::new("."), f)?;
        if goes {
            let element = f.path.display().to_string();
            p.report
                .push(&p.target, element, Status::Compiled, Some(JSON_GONE));
        }
    }

    let files: Vec<(PathBuf, Vec<u8>, ProducedBy)> = (p.artifacts.iter())
        .map(|a| {
            (
                root.join(p.rel(a)),
                a.content.clone(),
                a.produced_by.clone(),
            )
        })
        .collect();
    let produced = p.all_produced.clone();
    remove_stale(root, p, &produced, false);

    let target_root = root.join(&p.output_dir);
    let outcomes = manifest::write_files(
        root,
        &p.target,
        &p.output_dir,
        &target_root,
        files,
        force,
        &patched,
    )?;
    copy_executable_bits(root, p);

    // files `--agents` left out stay recorded as they were
    let written: BTreeSet<PathBuf> = p.artifacts.iter().map(|a| p.rel(a)).collect();
    let kept: Vec<manifest::ManifestEntry> = (p.previous.iter().flat_map(|t| &t.entries))
        .filter(|e| p.all_produced.contains(&e.path) && !written.contains(&e.path))
        .cloned()
        .collect();
    manifest::append_entries(root, &p.target, kept)?;
    for o in outcomes {
        out.push(match o {
            FileOutcome::Wrote(path) => format!("  wrote {}", path.display()),
            FileOutcome::UpToDate(path) => format!("  up-to-date {}", path.display()),
            FileOutcome::SkippedExisting(path) => {
                eprintln!(
                    "  skip: {} already exists (use --force to overwrite)",
                    path.display()
                );
                not_written(p, root, &path);
                continue;
            }
        });
    }
    for f in patched.iter().filter(|f| changed.contains(&f.path)) {
        out.push(format!("  patched {}", root.join(&f.path).display()));
    }
    Ok(())
}

/// `<version> (<id12>), from the cache`: how the report names a locked pack.
fn locked_reason(l: &effective::LockedPack) -> String {
    let r = &l.lock.resolved;
    let id = r.id();
    let id = id.strip_prefix("sha256-").unwrap_or(&id);
    format!(
        "{} ({}), from the cache",
        r.version,
        &id[..id.len().min(12)]
    )
}

/// The report lines of the effective view: the locked pack, each standards pack, the
/// skills of those that fill a slot no agent declares, and each variable no layer sets.
fn report_view(view: &Effective, project: &Project, p: &mut Prepared) {
    if let Some(l) = &view.pack {
        let reason = locked_reason(l);
        p.report.push(
            &p.target,
            format!("pack {}", l.name),
            Status::Compiled,
            Some(&reason),
        );
    }
    for l in &view.standards {
        let reason = locked_reason(l);
        p.report.push(
            &p.target,
            format!("standards {}", l.name),
            Status::Compiled,
            Some(&reason),
        );
    }
    let declared: BTreeSet<&str> = (project.agents.values())
        .flat_map(|a| a.front.slots.iter().map(String::as_str))
        .collect();
    for (id, pack) in view.skill_packs() {
        let Some(skill) = project.skills.get(&id) else {
            continue;
        };
        for slot in armadai_model::slots::filled_by(skill) {
            if !declared.contains(slot) {
                p.report.push(
                    &p.target,
                    format!("standards {pack} skill {id}"),
                    Status::NotCompiled,
                    Some(&format!("no agent declares slot {slot}")),
                );
            }
        }
    }
    if view.uses_vars {
        report_unrendered(view, p);
    }
    for name in &view.missing_vars {
        p.report.push(
            &p.target,
            format!("var {name}"),
            Status::Approximated,
            Some(&format!(
                "set by none of {}, .armadai/vars.local.yaml, .armadai/vars.yaml: \
                 replaced by an empty value",
                armadai_model::pack_vars::env_name(name)
            )),
        );
    }
}

/// `unrendered` on a clean path under `.armadai/` (`scope` refuses any component but a
/// plain name, so `./agents/x.md` would wrongly look unrendered).
fn unrendered_names(rel: &Path, text: &str) -> BTreeSet<String> {
    let clean: PathBuf = rel
        .components()
        .filter(|c| matches!(c, std::path::Component::Normal(_)))
        .collect();
    armadai_model::pack_vars::unrendered(&clean, text)
}

/// A line per file `link` copies (or compiles) for this target that holds a pack variable
/// `render_files` does not render: it stays literal in the output.
fn report_unrendered(view: &Effective, p: &mut Prepared) {
    // what the target copies: the files of a skill folder and `native/<target>/**` (both
    // are artifacts), plus the flows (and, for Claude, the automations) it compiles
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for a in &p.artifacts {
        match a.kind {
            ArtifactKind::Skill => files.push((a.path.clone(), a.content.clone())),
            ArtifactKind::Native => files.push((
                Path::new("native").join(&p.target).join(&a.path),
                a.content.clone(),
            )),
            _ => {}
        }
    }
    let dirs: &[&str] = match p.target.as_str() {
        "claude" => &["flows", "automations"],
        "opencode" => &["flows"],
        _ => &[],
    };
    for d in dirs {
        let dir = view.sources.join(".armadai").join(d);
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name();
            if name.to_str().is_some_and(|n| n.ends_with(".yaml"))
                && let Ok(c) = std::fs::read(e.path())
            {
                files.push((Path::new(d).join(name), c));
            }
        }
    }
    files.sort();
    for (rel, bytes) in files {
        // not UTF-8: skipped
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        let names = unrendered_names(&rel, text);
        if names.is_empty() {
            continue;
        }
        let list: Vec<String> = names.iter().map(|n| format!("{{{{var.{n}}}}}")).collect();
        p.report.push(
            &p.target.clone(),
            format!("file {}", rel.display()),
            Status::Approximated,
            Some(&format!(
                "{} left as is: only the native key of project.yaml, agents, templates, \
                 commands and SKILL.md are rendered; write \\{{{{ for a literal",
                list.join(", ")
            )),
        );
    }
}

/// The M4 note when the cache holds a newer version of the project's pack (no network);
/// `link`, `list` and `inspect` write it on stderr.
pub fn newer_pack_note(root: &std::path::Path) -> Option<String> {
    let registry = armadai_core::config::registry_cache_dir();
    crate::pack::status::newer(root, &registry).map(|n| crate::pack::status::note(&n))
}

/// `.claude` and `.armadai` that are symbolic links leaving the checkout: link would write
/// through them into another checkout (`verb` is `link` or `unlink`, `note`: write T10).
/// Refused (T9) when this checkout pins its pack, a
/// note (T10) otherwise (for `.armadai` only). Resolved paths are compared, so a link inside the root is fine.
pub(crate) fn check_outgoing_links(root: &Path, verb: &str, note: bool) -> anyhow::Result<()> {
    let Ok(real_root) = std::fs::canonicalize(root) else {
        return Ok(());
    };
    for name in [".claude", ".armadai"] {
        let p = root.join(name);
        if !std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
            continue;
        }
        // a dangling link has nothing to write through
        let Ok(target) = std::fs::canonicalize(&p) else {
            continue;
        };
        if target.starts_with(&real_root) {
            continue;
        }
        let target = target.display();
        // a project without `pack:` nor `standards:` has no pin to keep: a `.git` that leads
        // nowhere is not its concern
        let pinned = match crate::pack::lock::read_pin(root) {
            Ok(pin) => pin.is_some(),
            Err(_) if !crate::pack::effective::references_packs(root) => false,
            Err(e) => return Err(e),
        };
        if pinned {
            bail!(
                "{verb} refused: {name} is a symbolic link to {target}, outside this checkout, and this checkout pins its pack; give the worktree its own {name}/ or run armadai pack unpin"
            );
        }
        // without a pin, a `.claude` leading out is already refused by the patching of
        // settings.json ("resolves outside the project"); only `.armadai` is written through
        if name == ".claude" || !note {
            continue;
        }
        eprintln!(
            "note: {name} is a symbolic link to {target}, outside this checkout; link writes through it"
        );
    }
    Ok(())
}

pub fn execute(
    targets: Vec<crate::linker::LinkTarget>,
    dry_run: bool,
    force: bool,
    output: Option<PathBuf>,
    agents: Option<Vec<String>>,
    json: bool,
    adopt_hooks: bool,
) -> anyhow::Result<()> {
    let found = compile::find_project(&std::env::current_dir()?)?;
    manifest::warn_if_tracked(&found);
    check_outgoing_links(&found, "link", true)?;
    let (root, view, project) = load_project()?;
    // after the load: a project with a pack or variables has already refused any link
    crate::cli::native_pack::links_leaving(&root)?;
    let skill_packs = view.skill_packs();
    let targets = targets_of(&targets, &project);
    if output.is_some() && targets.len() > 1 {
        bail!("--output names one directory: link one target at a time with it");
    }

    // every target is planned and checked before the first write
    let mut prepared = (targets.iter())
        .map(|t| {
            prepare(
                &project,
                &root,
                &view.sources,
                t,
                output.as_deref(),
                agents.as_deref(),
                &skill_packs,
            )
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    for p in &mut prepared {
        report_view(&view, &project, p);
    }
    if let Some(note) = newer_pack_note(&root) {
        eprintln!("{note}");
    }

    let mut lines = Vec::new();
    if dry_run {
        let mut skips = Vec::new();
        for p in &mut prepared {
            let produced = p.all_produced.clone();
            remove_stale(&root, p, &produced, true);
            skips.push(simulate_skips(&root, p, force));
            if let Some((rel, hooks, keys)) = &p.settings
                && hooks.is_empty()
                && keys.is_empty()
                && let Some(prev) = p.previous_patch(rel)
                && patched_file_goes(&root, prev)
            {
                let element = prev.path.display().to_string();
                let target = p.target.clone();
                p.report
                    .push(&target, element, Status::Compiled, Some(SETTINGS_GONE));
            }
            if p.json.is_none() {
                let gone: Vec<String> = (p.previous.iter().flat_map(|t| &t.patched))
                    .filter(|f| matches!(f.kind, PatchKind::JsonKeys(_)))
                    .filter(|f| patched_file_goes(&root, f))
                    .map(|f| f.path.display().to_string())
                    .collect();
                let target = p.target.clone();
                for element in gone {
                    p.report
                        .push(&target, element, Status::Compiled, Some(JSON_GONE));
                }
            }
        }
        for (p, skipped) in prepared.iter().zip(&skips) {
            lines.push(format!(
                "Dry run — files that would be generated for '{}':",
                p.target
            ));
            let (kept, written): (Vec<PathBuf>, Vec<PathBuf>) = (p.artifacts.iter())
                .map(|a| root.join(p.rel(a)))
                .partition(|path| skipped.contains(path));
            // what the real run reports `up-to-date`: the same bytes are already there
            let (same, written): (Vec<PathBuf>, Vec<PathBuf>) =
                written.into_iter().partition(|path| {
                    (p.artifacts.iter()).any(|a| {
                        root.join(p.rel(a)) == *path
                            && std::fs::read(path).is_ok_and(|b| b == a.content)
                    })
                });
            for path in &written {
                lines.push(format!("  {}", path.display()));
            }
            for (rel, _) in &p.blocks {
                lines.push(format!("  {} (ArmadAI block)", root.join(rel).display()));
            }
            if let Some((rel, hooks, keys)) = &p.settings
                && (!hooks.is_empty() || !keys.is_empty())
            {
                lines.push(format!("  {} (hooks merged)", root.join(rel).display()));
            }
            if let Some((rel, _)) = &p.json {
                lines.push(format!("  {} (keys merged)", root.join(rel).display()));
            }
            if !same.is_empty() {
                lines.push(format!(
                    "Files unchanged for '{}' (already up to date):",
                    p.target
                ));
                for path in &same {
                    lines.push(format!("  {}", path.display()));
                }
            }
            if !kept.is_empty() {
                lines.push(format!(
                    "Files that would be skipped for '{}' (left in place, see the report; \
                     use --force):",
                    p.target
                ));
                for path in &kept {
                    lines.push(format!("  {}", path.display()));
                }
            }
        }
    } else {
        if let Err(e) = armadai_core::project_registry::register_project(&root) {
            tracing::warn!("Failed to register project in registry: {:?}", e);
        }
        if manifest::ensure_gitignore(&root).context("cannot write .armadai/.gitignore")? {
            lines.push(format!(
                "  patched {}",
                root.join(".armadai/.gitignore").display()
            ));
        }
        for p in &mut prepared {
            write(&root, p, force, adopt_hooks, &mut lines)?;
        }
    }

    let mut report = Report::default();
    for p in prepared {
        report.lines.extend(p.report.lines);
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&report.to_json())?);
    } else {
        for l in &lines {
            println!("{l}");
        }
        println!("\nConformance report:");
        print!("{}", report.render_text());
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_rendered_file_behind_a_dot_component_is_not_unrendered() {
        let body = "body {{var.c}}";
        for rel in ["./agents/x.md", "agents/./x.md", "agents/x.md"] {
            assert!(
                super::unrendered_names(Path::new(rel), body).is_empty(),
                "{rel}"
            );
        }
        let got = super::unrendered_names(Path::new("./skills/s/run.sh"), body);
        assert_eq!(got, BTreeSet::from(["c".to_string()]));
    }

    #[test]
    fn the_executable_bit_of_a_skill_is_read_under_sources() {
        let root = tempfile::tempdir().unwrap();
        let sources = tempfile::tempdir().unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o111;
        let src = sources.path().join(".armadai/skills/s/run.sh");
        std::fs::create_dir_all(src.parent().unwrap()).unwrap();
        std::fs::write(&src, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&src, std::fs::Permissions::from_mode(0o755)).unwrap();
        let dest = root.path().join(".claude/skills/s/run.sh");
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(&dest, "#!/bin/sh\n").unwrap();
        // a decoy under root with the opposite bit must not decide
        let decoy = root.path().join(".armadai/skills/s/run.sh");
        std::fs::create_dir_all(decoy.parent().unwrap()).unwrap();
        std::fs::write(&decoy, "x").unwrap();
        let p = Prepared {
            target: "claude".into(),
            output_dir: PathBuf::from(".claude"),
            artifacts: vec![Artifact {
                path: PathBuf::from("skills/s/run.sh"),
                content: Vec::new(),
                kind: ArtifactKind::Skill,
                produced_by: ProducedBy::skill("s"),
            }],
            blocks: Vec::new(),
            settings: None,
            json: None,
            previous: None,
            all_produced: BTreeSet::new(),
            report: Report::default(),
            templates: BTreeMap::new(),
            sources: sources.path().to_path_buf(),
            mod_elements: Vec::new(),
        };
        assert_eq!(mode(&dest), 0);
        copy_executable_bits(root.path(), &p);
        assert_ne!(mode(&dest), 0);
    }
}
