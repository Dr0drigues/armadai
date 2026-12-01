//! `armadai __claude-policy-gate` — the Claude Code `PreToolUse` adapter.
//!
//! Reads the hook payload on stdin, judges the delegation against the flows of
//! `.armadai/project.yaml` (`policy.delegation: strict`), and writes a decision on
//! stdout.
//!
//! Contract, and the reason this file is deliberately dull: **printing
//! nothing means "no opinion"**: Claude Code then goes on with its normal
//! permission flow (not an approval). So every parse failure, missing field or
//! absent project simply returns without output. A gate that refuses because it
//! did not understand is a gate that gets uninstalled the same day.
//!
//! One exception, decided on purpose: a project that references a pack whose view
//! does not open (lock missing or inconsistent, snapshot absent from the cache) gets
//! a denial naming the error, because a gate that goes quiet after a successful
//! `link` would let the delegation policy lapse unseen.
//!
//! Nothing may be written to stdout except the decision JSON (tracing and the
//! invalid-project warning go to stderr).

use std::io::Read;
use std::path::{Path, PathBuf};

use armadai_model::{Delegation, allowed_targets};
use serde_json::Value;

/// Read a hook payload from stdin and emit a decision. Never fails the hook.
pub fn gate_from_stdin() -> anyhow::Result<()> {
    let mut raw = String::new();
    if std::io::stdin().read_to_string(&mut raw).is_err() {
        return Ok(());
    }
    if let Some(json) = decide(&raw) {
        println!("{json}");
    }
    Ok(())
}

/// The nearest ancestor of `cwd` holding `.armadai/project.yaml`, without
/// crossing a `.git` boundary.
fn find_root(cwd: &Path) -> Option<PathBuf> {
    let mut dir = Some(cwd);
    while let Some(d) = dir {
        if d.join(".armadai/project.yaml").is_file() {
            return Some(d.to_path_buf());
        }
        if crate::worktree::has_dot_git(d) {
            return None;
        }
        dir = d.parent();
    }
    None
}

/// The nearest ancestor of `cwd` holding a legacy project file (no `.git` crossing).
fn legacy_root(cwd: &Path) -> Option<PathBuf> {
    let mut dir = Some(cwd);
    while let Some(d) = dir {
        if (crate::compile::LEGACY_CONFIGS.iter()).any(|c| d.join(c).is_file()) {
            return Some(d.to_path_buf());
        }
        if crate::worktree::has_dot_git(d) {
            return None;
        }
        dir = d.parent();
    }
    None
}

/// The project for `cwd`, reaching into the main checkout when `cwd` sits in a git
/// worktree that has no `.armadai/` of its own (an untracked or older checkout).
pub(crate) fn resolve_project(cwd: &Path) -> Option<PathBuf> {
    find_root(cwd).or_else(|| find_root(&crate::worktree::main_checkout_of(cwd)?))
}

/// The sub-agent Claude Code spawns when an `Agent` call omits
/// `subagent_type`. Observed on 2026-08-20, NOT a documented contract: two
/// such calls ran as `general-purpose` and slipped past the gate, because an
/// absent field read as "no target" and the gate stayed silent. Treating the
/// omission as this target is what stops omitting the field from being a way
/// around the policy — and if a project declares this agent, such calls are
/// allowed again, because the policy decides rather than the shape of the call.
pub const IMPLICIT_SUBAGENT: &str = "general-purpose";

/// The whole gate, as a pure string→string function so it can be tested
/// without a subprocess. `None` means "no opinion".
pub fn decide(raw: &str) -> Option<String> {
    let v: Value = serde_json::from_str(raw).ok()?;
    // Only a delegation carries a topology decision. The hook's matcher
    // should already guarantee this; checking here means a hook installed
    // without a matcher cannot have every tool judged as a delegation.
    let tool = v.get("tool_name").and_then(Value::as_str)?;
    if tool != "Agent" && tool != "Task" {
        return None;
    }
    // `.and_then`, not `?`: an absent `tool_input` must be judged exactly like
    // `tool_input: null`, or the shape of the call decides again.
    let target = v
        .get("tool_input")
        .and_then(|i| i.get("subagent_type"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(IMPLICIT_SUBAGENT);
    // Absent or empty on the main thread; a sub-agent carries its own name.
    let caller = v
        .get("agent_type")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let cwd = v.get("cwd").and_then(Value::as_str)?;
    let Some(root) = resolve_project(Path::new(cwd)) else {
        // an unmigrated project would otherwise lose its gate in silence
        if let Some(legacy) = legacy_root(Path::new(cwd)) {
            eprintln!(
                "armadai policy gate: {} uses the legacy format, run armadai migrate; gate inactive",
                legacy.display()
            );
        }
        return None;
    };
    // the project as `link` compiled it: a pack reference reads its locked snapshot,
    // variables stay as written. A view that does not open is refused below; a project
    // that opens but does not load is "no opinion".
    let invalid = |why: String| {
        eprintln!(
            "armadai policy gate: {} is invalid, the delegation gate is inactive{why}",
            root.join(".armadai").display()
        );
    };
    let view = match crate::pack::effective::open(&root, crate::pack::effective::Vars::Literal) {
        Ok(v) => v,
        // a pack the view cannot open must not silence the gate after a link that
        // worked (cache removed, lock advanced by a `git pull`): refuse (Dimitri,
        // 2026-11-03). An invalid project outside a pack never gets here: it opens in
        // place and is judged by `load_checked` below.
        Err(e) => {
            eprintln!(
                "armadai policy gate: {} could not be opened, delegation refused: {e}",
                root.join(".armadai").display()
            );
            return Some(deny(format!(
                "the project's pack cannot be read, so the delegation policy cannot be \
                 checked: {e}"
            )));
        }
    };
    let project = match view.load_checked() {
        Ok((p, _)) => p,
        Err(ds) => {
            let first = ds
                .iter()
                .find(|d| d.severity == armadai_model::Severity::Error);
            invalid(
                first
                    .map(|d| format!(": {}", d.render()))
                    .unwrap_or_default(),
            );
            return None;
        }
    };
    if project.manifest.policy.delegation != Delegation::Strict {
        return None;
    }
    let allowed = allowed_targets(&project, caller);
    if allowed.contains(target) {
        let description = v
            .get("tool_input")
            .and_then(|i| i.get("description"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        return marker_refusal(&project, target, description).map(deny);
    }
    let from = caller.map_or("the main thread".to_string(), |c| format!("agent `{c}`"));
    let reason = if allowed.is_empty() {
        // About the CALLER: naming the target would advise an action with no effect.
        format!(
            "{from} may not delegate under the declared flows; hand the work back, \
             or add a link from {from} in .armadai/flows/"
        )
    } else {
        format!(
            "the declared flows allow only [{}] from {from}; hand the work to one of \
             those, or add `{target}` to policy.free_agents in .armadai/project.yaml",
            allowed.into_iter().collect::<Vec<_>>().join(", ")
        )
    };
    Some(deny(reason))
}

/// The refusal of a step delegation whose description does not carry the
/// `[flow/step#lot]` marker of a step the target holds. A free agent and an agent
/// holding no step need none. Any doubt is a refusal: the only way through is a marker
/// that names a flow of the project and a step of that flow held by `target`.
fn marker_refusal(
    project: &armadai_model::Project,
    target: &str,
    description: &str,
) -> Option<String> {
    if project
        .manifest
        .policy
        .free_agents
        .iter()
        .any(|a| a == target)
    {
        return None;
    }
    let held: std::collections::BTreeSet<String> = project
        .flows
        .iter()
        .flat_map(|(fid, f)| {
            f.steps
                .iter()
                .filter(|(_, s)| s.agent == target)
                .map(move |(sid, _)| format!("{fid}/{sid}"))
        })
        .collect();
    if held.is_empty() {
        return None;
    }
    let among = held.iter().cloned().collect::<Vec<_>>().join(", ");
    let Some(m) = crate::flow_status::marker::parse(description) else {
        return Some(format!(
            "the description of a delegation to `{target}` must start with [flow/step] or \
             [flow/step#lot] (a lot is up to 40 letters, digits, `.` or `-`), with flow/step among: {among}"
        ));
    };
    if held.contains(&format!("{}/{}", m.flow, m.step)) {
        return None;
    }
    let lot = m.lot.map(|l| format!("#{l}")).unwrap_or_default();
    Some(format!(
        "the marker [{}/{}{lot}] does not name a step `{target}` holds; use one of: {among}",
        m.flow, m.step
    ))
}

fn deny(reason: String) -> String {
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    })
    .to_string()
}

/// Fixtures of a checkout that pins pack `demo` 1.3.0 (`C1`) while its committed lock
/// has moved on to 1.4.0 (`C2`); tests plant a snapshot of each in the cache.
#[cfg(test)]
pub(crate) mod pinned_fixture {
    use crate::pack::lock::{self, PackLock, Resolved};
    use std::path::{Path, PathBuf};

    pub const URL: &str = "https://example.com/packs.git";
    pub const C1: &str = "1111111111111111111111111111111111111111";
    pub const C2: &str = "2222222222222222222222222222222222222222";

    pub fn lock_at(version: &str, commit: &str) -> PackLock {
        PackLock {
            format: 1,
            pack: "demo".into(),
            source: URL.into(),
            resolved: Resolved {
                version: version.into(),
                tag: None,
                commit: Some(commit.into()),
                digest: None,
            },
        }
    }

    pub fn put(dir: &Path, rel: &str, text: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// A snapshot of `demo` at `commit` in the registry of the isolated config dir.
    pub fn snapshot(registry: &Path, commit: &str, files: &[(&str, &str)]) {
        let dir = crate::pack::cache::snapshot_dir_in(registry, URL, "demo", commit);
        for (rel, text) in files {
            put(&dir, rel, text);
        }
    }

    /// The project: a `.git` folder, a pack reference, the lock at `C1` pinned, then the
    /// committed lock moved to `C2` (what a `pack update` of another checkout does).
    pub fn pinned_project() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".git")).unwrap();
        put(
            root.path(),
            ".armadai/project.yaml",
            "pack: { name: demo, source: 'https://example.com/packs.git', version: latest }\n",
        );
        lock::write(root.path(), &lock_at("1.3.0", C1).into()).unwrap();
        lock::pin(root.path()).unwrap();
        std::fs::write(
            root.path().join(lock::LOCK),
            armadai_model::yaml::to_string(&lock_at("1.4.0", C2)).unwrap(),
        )
        .unwrap();
        root
    }

    pub fn registry_of(config: &Path) -> PathBuf {
        config.join("registry")
    }

    pub const STD_URL: &str = "https://example.com/std-a.git";

    /// A project with no `pack:` and one `standards: std-a` entry, `manifest` after it. The
    /// committed lock holds `std-a` at `C1` (its snapshot cached under `registry`) when
    /// `locked`; otherwise it holds only an unrelated standards entry, `other`.
    pub fn standards_project(manifest: &str, locked: bool, registry: &Path) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".git")).unwrap();
        put(
            root.path(),
            ".armadai/project.yaml",
            &format!(
                "schema_version: 1\n{manifest}standards:\n  - {{ name: std-a, source: '{STD_URL}', version: latest }}\n"
            ),
        );
        let name = if locked { "std-a" } else { "other" };
        let mut entry = lock_at("1.0.0", C1);
        entry.pack = name.into();
        entry.source = STD_URL.into();
        lock::write(
            root.path(),
            &lock::LockFile {
                team: None,
                standards: vec![entry],
            },
        )
        .unwrap();
        if locked {
            let dir = crate::pack::cache::snapshot_dir_in(registry, STD_URL, "std-a", C1);
            put(
                &dir,
                "pack.yaml",
                "format: 1\nname: std-a\nkind: standards\ndescription: d\n",
            );
            put(
                &dir,
                "skills/s/SKILL.md",
                "---\nname: s\ndescription: d\n---\nbody\n",
            );
        }
        root
    }

    /// A checkout `<parent>/dang` of the same pack whose `.git` is a dangling link, under
    /// `parent` (which carries a pin at `C1`). Its committed lock, at `C2`, is the only
    /// view a fallback could read; returns the checkout and the text a refusal carries.
    #[cfg(unix)]
    pub fn dangling_checkout(parent: &Path) -> (PathBuf, String) {
        let dang = parent.join("dang");
        put(
            &dang,
            ".armadai/project.yaml",
            "pack: { name: demo, source: 'https://example.com/packs.git', version: latest }\n",
        );
        std::fs::write(
            dang.join(lock::LOCK),
            armadai_model::yaml::to_string(&lock_at("1.4.0", C2)).unwrap(),
        )
        .unwrap();
        std::os::unix::fs::symlink(parent.join("nowhere"), dang.join(".git")).unwrap();
        let why = format!(
            "{} does not lead to a git directory, where this checkout keeps its pack pin; repair it (git worktree repair) and run the command again",
            dang.join(".git").display()
        );
        (dang, why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Payload shaped like the ones captured from a real session during the
    /// feasibility spike — not invented.
    fn payload(agent_type: &str, subagent_type: &str, cwd: &Path) -> String {
        serde_json::json!({
            "session_id": "s1",
            "cwd": cwd.to_string_lossy(),
            "permission_mode": "default",
            "hook_event_name": "PreToolUse",
            "tool_name": "Agent",
            "agent_type": agent_type,
            "tool_input": {
                "description": "do work",
                "prompt": "...",
                "subagent_type": subagent_type,
            },
            "tool_use_id": "toolu_01",
        })
        .to_string()
    }

    /// A call to a step agent, its description opening with `marker`.
    fn marked(agent_type: &str, subagent_type: &str, marker: &str, cwd: &Path) -> String {
        let mut v: Value = serde_json::from_str(&payload(agent_type, subagent_type, cwd)).unwrap();
        v["tool_input"]["description"] = format!("{marker} do work").into();
        v.to_string()
    }

    const AGENTS: [&str; 5] = ["lead", "dev", "qa", "doc", "helper"];

    /// `lead` coordinates; flow ship: build(dev) -> test(qa); `doc` is in no flow.
    /// `Explore` is a Claude Code built-in, not a project agent: allowed as a free agent.
    fn write_project(dir: &Path, manifest: &str) {
        std::fs::create_dir_all(dir.join(".armadai/agents")).unwrap();
        std::fs::create_dir_all(dir.join(".armadai/flows")).unwrap();
        std::fs::write(dir.join(".armadai/project.yaml"), manifest).unwrap();
        for a in AGENTS {
            std::fs::write(
                dir.join(format!(".armadai/agents/{a}.md")),
                "---\ndescription: d\n---\nB\n",
            )
            .unwrap();
        }
        std::fs::write(
            dir.join(".armadai/flows/ship.yaml"),
            "steps:\n  build: { agent: dev }\n  test: { agent: qa }\nlinks:\n  - { from: build, to: test }\n",
        )
        .unwrap();
    }

    const STRICT: &str = "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n  free_agents: [helper, Explore]\n";

    fn strict() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        write_project(dir.path(), STRICT);
        dir
    }

    fn reason(out: Option<String>) -> String {
        let v: Value = serde_json::from_str(&out.expect("expected a denial")).unwrap();
        assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PreToolUse");
        assert_eq!(v["hookSpecificOutput"]["permissionDecision"], "deny");
        v["hookSpecificOutput"]["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn the_main_thread_reaches_every_step_agent_when_a_coordinator_leads() {
        let dir = strict();
        assert!(decide(&marked("", "dev", "[ship/build]", dir.path())).is_none());
        assert!(decide(&marked("", "qa", "[ship/test]", dir.path())).is_none());
    }

    #[test]
    fn an_agent_outside_the_flows_is_refused_with_the_permitted_ones() {
        let dir = strict();
        let r = reason(decide(&payload("", "doc", dir.path())));
        assert!(r.contains("[Explore, dev, helper, qa]"), "{r}");
        assert!(r.contains("free_agents"), "{r}");
    }

    /// The coordinator lives in CLAUDE.md, it is no sub-agent: a step it runs is
    /// never offered as a delegation target, from the main thread or an agent.
    #[test]
    fn the_coordinator_is_never_listed_as_a_target() {
        let dir = strict();
        std::fs::write(
            dir.path().join(".armadai/flows/plan.yaml"),
            "steps:\n  plan: { agent: lead }\n  build: { agent: dev }\n  review: { agent: lead }\nlinks:\n  - { from: plan, to: build }\n  - { from: build, to: review }\n",
        )
        .unwrap();
        let r = reason(decide(&payload("", "doc", dir.path())));
        assert!(r.contains("[Explore, dev, helper, qa]"), "{r}");
        let r = reason(decide(&payload("dev", "doc", dir.path())));
        assert!(!r.contains("lead"), "{r}");
    }

    #[test]
    fn a_step_reaches_only_its_successors() {
        let dir = strict();
        assert!(decide(&marked("dev", "qa", "[ship/test]", dir.path())).is_none());
        let r = reason(decide(&payload("qa", "dev", dir.path())));
        assert!(r.contains("agent `qa`"), "{r}");
        // `doc` is the source of no link: reaching `qa` is not its to do
        assert!(decide(&payload("doc", "qa", dir.path())).is_some());
    }

    #[test]
    fn the_coordinator_as_agent_is_the_main_thread() {
        let dir = strict();
        assert!(decide(&marked("lead", "qa", "[ship/test]", dir.path())).is_none());
    }

    fn with_description(raw: &str, description: &str) -> String {
        let mut v: Value = serde_json::from_str(raw).unwrap();
        v["tool_input"]["description"] = description.into();
        v.to_string()
    }

    #[test]
    fn a_step_agent_without_a_marker_is_refused_with_the_form() {
        let dir = strict();
        // `dev` holds a second step: the list is every `flow/step` it holds, sorted
        std::fs::write(
            dir.path().join(".armadai/flows/extra.yaml"),
            "steps:\n  s1: { agent: dev }\n",
        )
        .unwrap();
        let expected = "the description of a delegation to `dev` must start with [flow/step] \
                        or [flow/step#lot] (a lot is up to 40 letters, digits, `.` or `-`), with flow/step among: extra/s1, ship/build";
        for description in [
            "do work",
            "",
            " [ship/build] x",
            "x [ship/build]",
            "[Ship/build] x",
            "[ship/build x",
        ] {
            let raw = with_description(&payload("", "dev", dir.path()), description);
            assert_eq!(reason(decide(&raw)), expected, "{description:?}");
        }
        // an absent description is no marker either
        let mut v: Value = serde_json::from_str(&payload("", "dev", dir.path())).unwrap();
        v["tool_input"]
            .as_object_mut()
            .unwrap()
            .remove("description");
        assert_eq!(reason(decide(&v.to_string())), expected);
    }

    #[test]
    fn a_marker_naming_another_agents_step_is_refused() {
        let dir = strict();
        for (description, shown) in [
            ("[ship/test#l1] x", "ship/test#l1"),
            ("[ship/test] x", "ship/test"),
            ("[nope/build] x", "nope/build"),
            ("[ship/nope#a-b] x", "ship/nope#a-b"),
        ] {
            let raw = with_description(&payload("", "dev", dir.path()), description);
            assert_eq!(
                reason(decide(&raw)),
                format!(
                    "the marker [{shown}] does not name a step `dev` holds; use one of: ship/build"
                ),
                "{description}"
            );
        }
    }

    #[test]
    fn a_valid_marker_passes() {
        let dir = strict();
        for description in ["[ship/build] x", "[ship/build#menu] x", "[ship/build#menu]"] {
            let raw = with_description(&payload("", "dev", dir.path()), description);
            assert!(decide(&raw).is_none(), "{description}");
        }
    }

    #[test]
    fn a_free_agent_needs_no_marker() {
        let dir = strict();
        // a free agent that also holds a step is still free
        std::fs::write(
            dir.path().join(".armadai/flows/aid.yaml"),
            "steps:\n  help: { agent: helper }\n",
        )
        .unwrap();
        let raw = with_description(&payload("", "helper", dir.path()), "no marker here");
        assert!(decide(&raw).is_none());
    }

    #[test]
    fn an_agent_holding_no_step_needs_no_marker() {
        let dir = strict();
        let (project, _) = armadai_model::load_checked(dir.path()).unwrap();
        assert_eq!(marker_refusal(&project, "doc", "no marker"), None);
        assert!(marker_refusal(&project, "dev", "no marker").is_some());
    }

    #[test]
    fn policy_off_ignores_the_marker() {
        let dir = tempfile::tempdir().unwrap();
        write_project(
            dir.path(),
            "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: off\n",
        );
        for description in ["no marker", "[nope/nope] x"] {
            let raw = with_description(&payload("", "dev", dir.path()), description);
            assert!(decide(&raw).is_none(), "{description}");
        }
    }

    #[test]
    fn a_resumed_agent_is_not_judged_by_its_marker() {
        let dir = strict();
        let raw = serde_json::json!({
            "cwd": dir.path().to_string_lossy(),
            "hook_event_name": "PreToolUse",
            "tool_name": "SendMessage",
            "tool_input": { "to": "a1b2", "summary": "s", "message": "again" },
        })
        .to_string();
        assert!(decide(&raw).is_none());
    }

    #[test]
    fn a_free_agent_is_reachable_from_anywhere() {
        let dir = strict();
        assert!(decide(&payload("", "helper", dir.path())).is_none());
        assert!(decide(&payload("qa", "helper", dir.path())).is_none());
        assert!(decide(&payload("qa", "Explore", dir.path())).is_none());
    }

    #[test]
    fn without_a_coordinator_the_main_thread_reaches_entry_steps_only() {
        let dir = tempfile::tempdir().unwrap();
        write_project(
            dir.path(),
            "schema_version: 1\npolicy:\n  delegation: strict\n",
        );
        assert!(decide(&marked("", "dev", "[ship/build]", dir.path())).is_none());
        assert!(decide(&payload("", "qa", dir.path())).is_some());
    }

    /// Without a coordinator the main thread starts a review loop at its author:
    /// the `rejected` path back does not hide the entry, and the `approved`
    /// step is where the loop ends, not a way in.
    #[test]
    fn without_a_coordinator_a_review_loop_starts_at_its_author() {
        let dir = tempfile::tempdir().unwrap();
        write_project(
            dir.path(),
            "schema_version: 1\npolicy:\n  delegation: strict\n",
        );
        std::fs::remove_file(dir.path().join(".armadai/flows/ship.yaml")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/flows/review.yaml"),
            "steps:\n  write: { agent: dev }\n  review: { agent: qa, states: [approved, rejected] }\n  ship: { agent: doc }\nlinks:\n  - { from: write, to: review }\n  - { from: review, to: write, when: rejected }\n  - { from: review, to: ship, when: approved }\n",
        )
        .unwrap();
        assert!(decide(&marked("", "dev", "[review/write]", dir.path())).is_none());
        let r = reason(decide(&payload("", "doc", dir.path())));
        assert!(r.contains("[dev]"), "{r}");
    }

    /// The review's counter-example: a cycle holding an unconditional link
    /// (`fix -> write`). With `start: write` the main thread starts at `dev`.
    #[test]
    fn a_declared_start_is_where_the_main_thread_begins() {
        let dir = tempfile::tempdir().unwrap();
        write_project(
            dir.path(),
            "schema_version: 1\npolicy:\n  delegation: strict\n",
        );
        std::fs::remove_file(dir.path().join(".armadai/flows/ship.yaml")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/flows/fix.yaml"),
            "start: write\nsteps:\n  write: { agent: dev }\n  review: { agent: qa, states: [rejected] }\n  fix: { agent: doc }\nlinks:\n  - { from: write, to: review }\n  - { from: review, to: fix, when: rejected }\n  - { from: fix, to: write }\n",
        )
        .unwrap();
        assert!(decide(&marked("", "dev", "[fix/write]", dir.path())).is_none());
        let r = reason(decide(&payload("", "doc", dir.path())));
        assert!(r.contains("[dev]"), "{r}");
    }

    #[test]
    fn on_failure_counts_as_a_path() {
        let dir = strict();
        std::fs::write(
            dir.path().join(".armadai/flows/fix.yaml"),
            "steps:\n  check: { agent: qa, on_failure: write }\n  write: { agent: doc }\n",
        )
        .unwrap();
        assert!(decide(&marked("qa", "doc", "[fix/write]", dir.path())).is_none());
    }

    /// Regression: an `Agent` call may omit `subagent_type` entirely — Claude
    /// Code then spawns its default agent. Omitting the target must not be a
    /// way around the policy.
    #[test]
    fn an_agent_call_without_subagent_type_is_still_policed() {
        let dir = strict();
        let raw = serde_json::json!({
            "cwd": dir.path().to_string_lossy(),
            "hook_event_name": "PreToolUse",
            "tool_name": "Agent",
            "agent_type": "",
            "tool_input": { "description": "run the tests", "prompt": "..." },
        })
        .to_string();
        let r = reason(decide(&raw));
        assert!(r.contains("general-purpose"), "{r}");
    }

    #[test]
    /// `general-purpose` is Claude Code's own agent: a free agent, not a project one.
    fn an_implicit_target_passes_when_it_is_declared() {
        let dir = tempfile::tempdir().unwrap();
        write_project(
            dir.path(),
            "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n  free_agents: [general-purpose]\n",
        );
        let raw = serde_json::json!({
            "cwd": dir.path().to_string_lossy(),
            "tool_name": "Agent",
            "agent_type": "qa",
            "tool_input": { "description": "d", "prompt": "p" },
        })
        .to_string();
        assert!(decide(&raw).is_none());
    }

    /// An absent `tool_input` must be judged exactly like `tool_input: null`.
    #[test]
    fn an_absent_tool_input_is_judged_like_a_null_one() {
        let dir = strict();
        let cwd = dir.path().to_string_lossy().to_string();
        let absent =
            serde_json::json!({ "cwd": cwd, "tool_name": "Agent", "agent_type": "" }).to_string();
        let null = serde_json::json!({
            "cwd": cwd, "tool_name": "Agent", "agent_type": "", "tool_input": null
        })
        .to_string();
        assert_eq!(decide(&absent), decide(&null));
        assert!(decide(&absent).is_some());
    }

    /// The `Task` alias is the tool's former name and still reaches the gate.
    #[test]
    fn the_task_alias_is_policed_too() {
        let dir = strict();
        let raw = payload("", "doc", dir.path()).replace("\"Agent\"", "\"Task\"");
        assert!(decide(&raw).is_some(), "Task must be policed like Agent");
    }

    #[test]
    fn a_non_delegation_tool_is_never_judged() {
        let dir = strict();
        let raw = payload("", "doc", dir.path()).replace("\"Agent\"", "\"Bash\"");
        assert!(decide(&raw).is_none());
    }

    #[test]
    fn malformed_or_truncated_payload_yields_no_opinion() {
        let dir = strict();
        let full = payload("", "doc", dir.path());
        assert!(decide(&full[..full.len() / 2]).is_none());
        assert!(decide("not json").is_none());
        assert!(decide("").is_none());
        assert!(decide("{}").is_none());
    }

    #[test]
    fn policy_off_yields_no_opinion() {
        let dir = tempfile::tempdir().unwrap();
        write_project(dir.path(), "schema_version: 1\ncoordinator: lead\n");
        assert!(decide(&payload("", "doc", dir.path())).is_none());
    }

    #[test]
    fn an_empty_subagent_type_is_the_implicit_target() {
        let dir = strict();
        let r = reason(decide(&payload("", "", dir.path())));
        assert!(r.contains("general-purpose"), "{r}");
    }

    #[test]
    fn a_legacy_project_yields_no_opinion() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".armadai")).unwrap();
        std::fs::write(dir.path().join(".armadai/config.yaml"), "agents: []\n").unwrap();
        assert!(decide(&payload("", "doc", dir.path())).is_none());
        assert!(legacy_root(dir.path()).is_some());
        assert!(legacy_root(tempfile::tempdir().unwrap().path()).is_none());
    }

    #[test]
    fn outside_any_project_yields_no_opinion() {
        let dir = tempfile::tempdir().unwrap();
        assert!(decide(&payload("", "doc", dir.path())).is_none());
    }

    #[test]
    fn an_invalid_project_yields_no_opinion() {
        let dir = strict();
        // `ghost` is not an agent: a validation error
        std::fs::write(
            dir.path().join(".armadai/flows/bad.yaml"),
            "steps:\n  x: { agent: ghost }\n",
        )
        .unwrap();
        assert!(decide(&payload("", "doc", dir.path())).is_none());
    }

    #[test]
    fn a_subdirectory_finds_the_project() {
        let dir = strict();
        let sub = dir.path().join("src/deep");
        std::fs::create_dir_all(&sub).unwrap();
        assert!(decide(&payload("", "doc", &sub)).is_some());
    }

    #[test]
    fn a_worktree_session_is_policed_via_the_main_checkout() {
        let root = tempfile::tempdir().unwrap();
        let main = root.path().join("repo");
        std::fs::create_dir_all(main.join(".git")).unwrap();
        write_project(&main, STRICT);
        let wt = root.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        // the git directory exists: a `gitdir:` that leads nowhere is no worktree
        std::fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}/.git/worktrees/wt\n", main.to_string_lossy()),
        )
        .unwrap();
        assert!(decide(&payload("", "doc", &wt)).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn no_opinion_under_a_dangling_dot_git() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("parent");
        std::fs::create_dir_all(parent.join(".git")).unwrap();
        write_project(&parent, STRICT);
        let child = parent.join("child");
        std::fs::create_dir_all(&child).unwrap();
        std::os::unix::fs::symlink(root.path().join("nowhere"), child.join(".git")).unwrap();
        // the parent would judge this call; the child's checkout decides alone
        assert!(decide(&payload("", "doc", &parent)).is_some());
        assert_eq!(decide(&payload("", "doc", &child)), None);
    }

    #[test]
    fn no_opinion_behind_a_gitdir_that_leads_nowhere() {
        let root = tempfile::tempdir().unwrap();
        let main = root.path().join("repo");
        std::fs::create_dir_all(main.join(".git")).unwrap();
        write_project(&main, STRICT);
        let wt = root.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        // shaped like a worktree's, but `.git/worktrees/wt` does not exist
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}/.git/worktrees/wt\n", main.to_string_lossy()),
        )
        .unwrap();
        assert_eq!(decide(&payload("", "doc", &wt)), None);
    }

    /// The gate reads the project per call: a rewrite must be picked up.
    #[test]
    fn a_project_rewritten_between_calls_changes_the_verdict() {
        let dir = strict();
        let raw = payload("", "doc", dir.path());
        assert!(decide(&raw).is_some());
        std::fs::write(
            dir.path().join(".armadai/project.yaml"),
            "schema_version: 1\ncoordinator: lead\n",
        )
        .unwrap();
        assert!(decide(&raw).is_none());
    }

    const POLICY: &str = "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n";
    const LEAD: &str = "---\ndescription: d\n---\nB\n";

    /// Pack 1.3.0 (`C1`) holds `review` with `qa`; 1.4.0 (`C2`) holds it with `rev`.
    fn two_snapshots(registry: &Path) {
        use pinned_fixture::*;
        for (commit, holder) in [(C1, "qa"), (C2, "rev")] {
            snapshot(
                registry,
                commit,
                &[
                    ("project.yaml", POLICY),
                    ("agents/lead.md", LEAD),
                    (&format!("agents/{holder}.md"), LEAD),
                    (
                        "flows/f.yaml",
                        &format!("steps:\n  review: {{ agent: {holder} }}\nlinks: []\n"),
                    ),
                ],
            );
        }
    }

    #[test]
    fn the_gate_decides_on_the_pinned_view() {
        let iso = armadai_core::test_support::IsolatedConfigDir::enter();
        two_snapshots(&pinned_fixture::registry_of(iso.config_dir()));
        let root = pinned_fixture::pinned_project();
        // pinned at 1.3.0: `qa` holds the step, `rev` does not exist
        assert!(decide(&marked("", "qa", "[f/review]", root.path())).is_none());
        assert!(decide(&marked("", "rev", "[f/review]", root.path())).is_some());
        // unpinned, the committed lock (1.4.0) rules: the verdicts swap
        crate::pack::lock::unpin(root.path()).unwrap();
        assert!(decide(&marked("", "rev", "[f/review]", root.path())).is_none());
        assert!(decide(&marked("", "qa", "[f/review]", root.path())).is_some());
    }

    #[test]
    fn a_pinned_snapshot_missing_from_the_cache_is_denied_by_name() {
        let iso = armadai_core::test_support::IsolatedConfigDir::enter();
        // only the committed lock's snapshot (C2) is cached, not the pinned one (C1)
        let registry = pinned_fixture::registry_of(iso.config_dir());
        two_snapshots(&registry);
        std::fs::remove_dir_all(crate::pack::cache::snapshot_dir_in(
            &registry,
            pinned_fixture::URL,
            "demo",
            pinned_fixture::C1,
        ))
        .unwrap();
        let root = pinned_fixture::pinned_project();
        let r = reason(decide(&marked("", "rev", "[f/review]", root.path())));
        assert_eq!(
            r,
            "the project's pack cannot be read, so the delegation policy cannot be checked: pack demo 1.3.0 (111111111111) is not in the local cache: run `armadai pack sync`"
        );
    }

    /// A project that only references standards packs: the gate reads the same view, so a
    /// standards entry missing from the lock is refused, and a locked one is judged.
    #[test]
    fn the_gate_denies_when_a_standards_entry_is_not_locked() {
        let iso = armadai_core::test_support::IsolatedConfigDir::enter();
        let registry = pinned_fixture::registry_of(iso.config_dir());
        let manifest = "coordinator: lead\npolicy:\n  delegation: strict\n";
        for locked in [false, true] {
            let root = pinned_fixture::standards_project(manifest, locked, &registry);
            pinned_fixture::put(root.path(), ".armadai/agents/lead.md", LEAD);
            pinned_fixture::put(root.path(), ".armadai/agents/qa.md", LEAD);
            pinned_fixture::put(root.path(), ".armadai/agents/rev.md", LEAD);
            pinned_fixture::put(
                root.path(),
                ".armadai/flows/f.yaml",
                "steps:\n  review: { agent: qa }\nlinks: []\n",
            );
            let allowed = decide(&marked("", "qa", "[f/review]", root.path()));
            let refused = decide(&marked("", "rev", "[f/review]", root.path()));
            if locked {
                assert!(allowed.is_none());
                assert!(reason(refused).contains("rev"));
            } else {
                let why = "the project's pack cannot be read, so the delegation policy cannot be checked: .armadai/project.yaml references standards std-a but .armadai/pack.lock has no entry for it: run `armadai pack update`";
                assert_eq!(reason(allowed), why);
                assert_eq!(reason(refused), why);
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_pin_is_denied_by_name_by_the_gate() {
        let iso = armadai_core::test_support::IsolatedConfigDir::enter();
        two_snapshots(&pinned_fixture::registry_of(iso.config_dir()));
        let root = pinned_fixture::pinned_project();
        let pin = crate::pack::lock::pin_path(root.path()).unwrap().unwrap();
        std::fs::remove_file(&pin).unwrap();
        std::os::unix::fs::symlink(root.path().join(crate::pack::lock::LOCK), &pin).unwrap();
        let r = reason(decide(&marked("", "rev", "[f/review]", root.path())));
        assert!(
            r.starts_with(
                "the project's pack cannot be read, so the delegation policy cannot be checked: "
            ),
            "{r}"
        );
        assert!(
            r.ends_with("is a symbolic link; it is not read through"),
            "{r}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_git_that_leads_nowhere_is_denied_by_the_gate_not_read_from_the_committed_lock() {
        let iso = armadai_core::test_support::IsolatedConfigDir::enter();
        two_snapshots(&pinned_fixture::registry_of(iso.config_dir()));
        let parent = pinned_fixture::pinned_project();
        let (dang, why) = pinned_fixture::dangling_checkout(parent.path());
        // the committed lock (C2) holds `review` with `rev`: read as such, the call is allowed
        let r = reason(decide(&marked("", "rev", "[f/review]", &dang)));
        assert_eq!(
            r,
            format!(
                "the project's pack cannot be read, so the delegation policy cannot be checked: {why}"
            )
        );
    }
}
