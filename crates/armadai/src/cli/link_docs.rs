//! The docs step of `armadai link`: `<docs.dir>/team.md`, written once per project (not per
//! target) through `linker::manifest::write_files` under the manifest key `docs`.
//!
//! The step is planned with the targets, before anything is written: a conflict (a `team.md`
//! that link did not write or that was edited since, or a symbolic link on the way) is
//! decided there, by `--confirm-docs` or by `ask`. `--force` is deliberately not a parameter:
//! it is no consent for the team page.

use std::path::{Path, PathBuf};

use armadai_model::{Docs, Project};

use crate::compile::docs::team_page;
use crate::compile::{Report, Status};
use crate::linker::manifest::{self, DigestCheck, FileOutcome, Lookup, Outcome, ProducedBy};

/// The manifest key (and report target) of the team page.
pub const KEY: &str = "docs";
const ELEMENT: &str = "team page";
const REMOVED: &str = "removed: no longer produced";
const WOULD_REMOVE: &str = "would be removed: no longer produced";
const KEPT_EDITED: &str = "stale file left in place: edited since link wrote it";
const UNTRUSTED_RECORD: &str = "previous record not trusted: its root is not this project; remove the file by hand if it is stale";
const CONFIRM: &str = "run armadai link in a terminal to confirm, or use --confirm-docs";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocsConflict {
    /// `team.md` exists and link never wrote it.
    Foreign,
    /// link wrote it, and it was edited since.
    Edited,
    /// A component of `docs.dir` under the base is a symbolic link; `at` is the first one.
    Symlink { at: PathBuf },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocsDecision {
    /// `trust`: where `check_destination` lets the page land (`.`, or the resolved folder
    /// once a link was accepted). `overwrite`: only after a yes or `--confirm-docs`.
    Write { trust: PathBuf, overwrite: bool },
    /// Not written; the reason is the report line.
    Skip(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocsStep {
    /// The folder holding `.armadai` (links followed), or the project root when it is the same.
    pub base: PathBuf,
    /// `<docs.dir>/team.md`, relative to `base`.
    pub rel: PathBuf,
    pub content: Vec<u8>,
    pub decision: DocsDecision,
}

/// The base of the docs folder: the project root itself when `.armadai` really lives there
/// (so manifest entries stay relative), else the parent of the resolved `.armadai`.
pub fn base_of(root: &Path) -> anyhow::Result<PathBuf> {
    let base = crate::docs::project_base(root)?;
    Ok(match std::fs::canonicalize(root) {
        Ok(r) if r == base => root.to_path_buf(),
        _ => base,
    })
}

/// The page an entry of the record names, as an absolute path. The record is shared by every
/// checkout of one `.armadai`, and each wrote its entry its own way (relative to its own
/// root, or absolute), so entries are compared resolved against the base, never as text.
fn entry_path(base: &Path, p: &Path) -> PathBuf {
    manifest::resolve_real(base, p)
}

/// The question put to the terminal for a conflict (default: no).
pub fn question(c: &DocsConflict, rel: &Path, dir: &str) -> String {
    match c {
        DocsConflict::Foreign => format!(
            "{} exists and was not written by armadai link. Replace it?",
            rel.display()
        ),
        DocsConflict::Edited => format!(
            "{} was edited since the last link. Replace it?",
            rel.display()
        ),
        DocsConflict::Symlink { at } => format!(
            "{dir} goes through a symbolic link at {}. Write the team page there?",
            at.display()
        ),
    }
}

/// The report reason of a conflict left unanswered (no terminal, or a dry run).
fn reason(c: &DocsConflict, rel: &Path, dir: &str) -> String {
    match c {
        DocsConflict::Foreign => format!(
            "{} exists and was not written by link; {CONFIRM}",
            rel.display()
        ),
        DocsConflict::Edited => format!(
            "{} was edited since the last link; {CONFIRM}",
            rel.display()
        ),
        DocsConflict::Symlink { at } => format!(
            "{dir} is reached through a symbolic link at {}; {CONFIRM}",
            at.display()
        ),
    }
}

/// The digest link recorded for `rel` the last time, when it wrote it.
fn previous_digest(root: &Path, base: &Path, rel: &Path) -> Option<String> {
    let Lookup::Found(t) = manifest::lookup_target(root, KEY) else {
        return None;
    };
    let page = entry_path(base, rel);
    t.entries
        .into_iter()
        .find(|e| e.outcome == Outcome::Created && entry_path(base, &e.path) == page)
        .and_then(|e| e.digest)
}

/// The first component of `dir` under `base` that is a symbolic link, relative to `base`.
#[allow(dead_code)] // also used by armadai docs (task 4); the allow goes with the wiring
pub fn symlink_on_the_way(base: &Path, dir: &Path) -> Option<PathBuf> {
    let mut at = PathBuf::new();
    for c in dir.components() {
        at.push(c);
        if std::fs::symlink_metadata(base.join(&at)).is_ok_and(|m| m.file_type().is_symlink()) {
            return Some(at);
        }
    }
    None
}

/// The conflicts, symbolic link first.
fn conflicts(root: &Path, base: &Path, dir: &str, rel: &Path, content: &[u8]) -> Vec<DocsConflict> {
    let mut out = Vec::new();
    if let Some(at) = symlink_on_the_way(base, Path::new(dir)) {
        out.push(DocsConflict::Symlink { at });
    }
    let path = base.join(rel);
    let digest = previous_digest(root, base, rel);
    if manifest::left_in_place(&path, content, false, digest.as_ref()) {
        out.push(if digest.is_some() {
            DocsConflict::Edited
        } else {
            DocsConflict::Foreign
        });
    }
    out
}

/// How a conflict may be accepted. `--force` is not here on purpose.
#[derive(Debug, Clone, Copy, Default)]
pub struct Consent {
    /// `--confirm-docs`.
    pub confirm: bool,
    pub dry_run: bool,
    /// Both stdin and stderr are terminals (set by `link`).
    pub interactive: bool,
}

/// Plans the step before any write. With a terminal (`interactive`, never in a dry run) each
/// conflict is asked in turn; any no (or an interrupted question) leaves the page where it is.
pub fn plan_docs(
    root: &Path,
    base: &Path,
    docs: &Docs,
    project: &Project,
    consent: Consent,
    ask: &mut dyn FnMut(&str) -> anyhow::Result<bool>,
) -> DocsStep {
    let Consent {
        confirm,
        dry_run,
        interactive,
    } = consent;
    let dir = docs.dir().trim_end_matches('/');
    let rel = Path::new(dir).join("team.md");
    let content = team_page(project).into_bytes();
    let found = conflicts(root, base, dir, &rel, &content);
    let mut trust = PathBuf::from(".");
    let mut decision = None;
    if let Some(DocsConflict::Symlink { .. }) = found.first() {
        trust = manifest::resolve_real(base, Path::new(dir));
    }
    if !found.is_empty() && !confirm {
        for c in &found {
            if dry_run || !interactive {
                decision = Some(DocsDecision::Skip(reason(c, &rel, dir)));
                break;
            }
            // an interrupted or failed question is a no
            if !ask(&question(c, &rel, dir)).unwrap_or(false) {
                decision = Some(DocsDecision::Skip(format!(
                    "{} left in place: you answered no",
                    rel.display()
                )));
                break;
            }
        }
    }
    let decision = decision.unwrap_or(DocsDecision::Write {
        trust,
        // a page in the way is replaced once accepted; so is a page that is still link's own
        // output but out of date (no conflict was found, so its recorded digest matched)
        overwrite: found
            .iter()
            .any(|c| matches!(c, DocsConflict::Foreign | DocsConflict::Edited))
            || (found.is_empty() && std::fs::read(base.join(&rel)).is_ok_and(|b| b != content)),
    });
    DocsStep {
        base: base.to_path_buf(),
        rel,
        content,
        decision,
    }
}

/// Writes the page (or reports why not), recording it in the manifest. A destination that
/// `check_destination` refuses is a report line, not an error of `link`.
pub fn write_docs(
    root: &Path,
    step: &DocsStep,
    lines: &mut Vec<String>,
    report: &mut Report,
) -> anyhow::Result<()> {
    let shown = step.rel.display().to_string();
    let DocsDecision::Write { trust, overwrite } = &step.decision else {
        if let DocsDecision::Skip(why) = &step.decision {
            report.push(KEY, ELEMENT, Status::NotCompiled, Some(why));
        }
        return Ok(());
    };
    if let Err(e) = crate::compile::check_destination(&step.base, trust, &step.rel) {
        report.push(KEY, ELEMENT, Status::NotCompiled, Some(&e.to_string()));
        return Ok(());
    }
    let outcomes = manifest::write_files(
        root,
        KEY,
        Path::new("."),
        &step.base,
        vec![(
            step.base.join(&step.rel),
            step.content.clone(),
            ProducedBy::native(&shown),
        )],
        *overwrite,
        &[],
    )?;
    for o in outcomes {
        match o {
            FileOutcome::Wrote(p) => lines.push(format!("  wrote {}", p.display())),
            FileOutcome::UpToDate(p) => lines.push(format!("  up-to-date {}", p.display())),
            // unreachable after the plan; still never a silent skip
            FileOutcome::SkippedExisting(_) => {
                report.push(
                    KEY,
                    ELEMENT,
                    Status::NotCompiled,
                    Some(&format!(
                        "{shown} left in place: it changed during the link"
                    )),
                );
                return Ok(());
            }
        }
    }
    report.push(KEY, ELEMENT, Status::Compiled, Some(&shown));
    Ok(())
}

/// What the dry run lists for the step: the page that would be written, or the one that is
/// already up to date.
pub fn dry_run_lines(step: &DocsStep, lines: &mut Vec<String>, report: &mut Report) {
    match &step.decision {
        DocsDecision::Skip(why) => report.push(KEY, ELEMENT, Status::NotCompiled, Some(why)),
        DocsDecision::Write { trust, .. } => {
            if let Err(e) = crate::compile::check_destination(&step.base, trust, &step.rel) {
                report.push(KEY, ELEMENT, Status::NotCompiled, Some(&e.to_string()));
                return;
            }
            let path = step.base.join(&step.rel);
            lines.push(format!(
                "Dry run — files that would be generated for '{KEY}':"
            ));
            if std::fs::read(&path).is_ok_and(|b| b == step.content) {
                lines.push(format!("Files unchanged for '{KEY}' (already up to date):"));
            }
            lines.push(format!("  {}", path.display()));
            report.push(
                KEY,
                ELEMENT,
                Status::Compiled,
                Some(&step.rel.display().to_string()),
            );
        }
    }
}

/// What the manifest holds for the page that the project no longer produces: `docs` gone from
/// `project.yaml`, or `docs.dir` changed (`keep` is the page now planned, relative to the base).
/// The old page is removed if it is still what link wrote, the folders link created if they
/// are empty, then the record. A page edited since stays, with the line the targets use.
/// Everything is resolved against the base (the folder holding the real `.armadai`), because
/// the record is shared by every checkout of it.
pub fn remove_stale_docs(
    root: &Path,
    keep: Option<&Path>,
    dry_run: bool,
    report: &mut Report,
) -> anyhow::Result<()> {
    let Lookup::Found(prev) = manifest::lookup_target(root, KEY) else {
        return Ok(());
    };
    let base = base_of(root)?;
    if keep.is_some_and(|k| {
        let page = entry_path(&base, k);
        prev.entries
            .iter()
            .any(|e| entry_path(&base, &e.path) == page)
    }) {
        return Ok(());
    }
    // the trusted root is computed here, never read from the manifest: a forged `root` would
    // make every entry trusted. A record whose root is not this project's is not trusted: it
    // is left as it is, and each of its entries says so.
    let trust = Path::new(".");
    if !manifest::root_confirmed(&base, trust, &prev.root) {
        for e in &prev.entries {
            report.push(
                KEY,
                format!("stale {}", e.path.display()),
                Status::Approximated,
                Some(UNTRUSTED_RECORD),
            );
        }
        return Ok(());
    }
    for e in prev
        .entries
        .iter()
        .filter(|e| e.outcome == Outcome::Created)
    {
        let path = entry_path(&base, &e.path);
        if !path.exists() {
            continue;
        }
        let element = format!("stale {}", e.path.display());
        let trusted = manifest::is_trusted(&base, trust, &e.path);
        let own = trusted
            && (e.digest.as_deref())
                .is_some_and(|d| manifest::check_digest(d, &path) == DigestCheck::Matches);
        if !trusted {
            // outside the base: never touched, and not "edited" either
            report.push(KEY, element, Status::Approximated, Some(UNTRUSTED_RECORD));
        } else if own && dry_run {
            report.push(KEY, element, Status::Compiled, Some(WOULD_REMOVE));
        } else if own && std::fs::remove_file(&path).is_ok() {
            report.push(KEY, element, Status::Compiled, Some(REMOVED));
        } else {
            report.push(KEY, element, Status::Approximated, Some(KEPT_EDITED));
        }
    }
    if dry_run {
        return Ok(());
    }
    for dir in manifest::deepest_first(&prev.created_dirs) {
        if manifest::decide_created_dir(&base, trust, &dir, &prev.entries)
            == manifest::CreatedDirDecision::Eligible
        {
            // `remove_dir` refuses a folder that is not empty: a deliverable stays
            let _ = std::fs::remove_dir(entry_path(&base, &dir));
        }
    }
    manifest::remove_target(root, KEY)?;
    Ok(())
}

/// What `unlink` prints for the lines `remove_stale_docs` reported: its own wording (§5),
/// the untrusted-record line unchanged. A path is shown relative to `base`, whatever form the
/// record holds (an absolute path when `.armadai` is shared).
pub fn unlink_text(base: &Path, report: &Report) -> String {
    let mut out = String::new();
    for l in &report.lines {
        let recorded = l.element.strip_prefix("stale ").unwrap_or(&l.element);
        let real = entry_path(base, Path::new(recorded));
        let shown = real
            .strip_prefix(base)
            .map_or_else(|_| PathBuf::from(recorded), Path::to_path_buf);
        let path = shown.display();
        match l.reason.as_deref() {
            Some(REMOVED) => out.push_str(&format!("docs: removed {path}\n")),
            Some(WOULD_REMOVE) => out.push_str(&format!("docs: would remove {path}\n")),
            Some(KEPT_EDITED) => {
                out.push_str(&format!("docs: kept {path} (edited since link wrote it)\n"))
            }
            _ => out.push_str(
                &Report {
                    lines: vec![l.clone()],
                }
                .render_text(),
            ),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        _dir: tempfile::TempDir,
        root: PathBuf,
        project: Project,
    }

    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join("p");
        std::fs::create_dir_all(root.join(".armadai/agents")).unwrap();
        std::fs::write(
            root.join(".armadai/project.yaml"),
            "schema_version: 1\ndocs: {}\n",
        )
        .unwrap();
        std::fs::write(
            root.join(".armadai/agents/a.md"),
            "---\ndescription: d\ndocs: write\n---\nB\n",
        )
        .unwrap();
        let (project, _) = armadai_model::load_checked(&root).unwrap();
        Fixture {
            _dir: dir,
            root,
            project,
        }
    }

    const FOREIGN_Q: &str =
        "docs/team/team.md exists and was not written by armadai link. Replace it?";
    const EDITED_Q: &str = "docs/team/team.md was edited since the last link. Replace it?";
    const SYMLINK_Q: &str =
        "docs/team goes through a symbolic link at docs. Write the team page there?";

    fn plan(
        f: &Fixture,
        consent: Consent,
        ask: &mut dyn FnMut(&str) -> anyhow::Result<bool>,
    ) -> DocsStep {
        let base = base_of(&f.root).unwrap();
        plan_docs(
            &f.root,
            &base,
            f.project.manifest.docs.as_ref().unwrap(),
            &f.project,
            consent,
            ask,
        )
    }

    fn never(_: &str) -> anyhow::Result<bool> {
        panic!("no question was expected")
    }

    fn terminal() -> Consent {
        Consent {
            interactive: true,
            ..Consent::default()
        }
    }

    fn put(f: &Fixture, rel: &str, text: &str) {
        let p = f.root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn write(f: &Fixture, step: &DocsStep) -> Report {
        let mut report = Report::default();
        write_docs(&f.root, step, &mut Vec::new(), &mut report).unwrap();
        report
    }

    fn only(r: &Report) -> (Status, String) {
        assert_eq!(r.lines.len(), 1, "{r:?}");
        (r.lines[0].status, r.lines[0].reason.clone().unwrap())
    }

    fn skip(step: &DocsStep) -> String {
        match &step.decision {
            DocsDecision::Skip(why) => why.clone(),
            d => panic!("not skipped: {d:?}"),
        }
    }

    #[test]
    fn foreign_team_md_answers() {
        let f = fixture();
        put(&f, "docs/team/team.md", "mine\n");
        let mut asked = Vec::new();
        let step = plan(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(true)
        });
        assert_eq!(asked, [FOREIGN_Q]);
        assert_eq!(
            step.decision,
            DocsDecision::Write {
                trust: ".".into(),
                overwrite: true
            }
        );
        let no = plan(&f, terminal(), &mut |_| Ok(false));
        assert_eq!(
            skip(&no),
            "docs/team/team.md left in place: you answered no"
        );
        // an interrupted question is a no
        let err = plan(&f, terminal(), &mut |_| anyhow::bail!("interrupted"));
        assert_eq!(
            skip(&err),
            "docs/team/team.md left in place: you answered no"
        );
        // yes then write: the page replaces the file
        write(&f, &step);
        assert_eq!(
            std::fs::read(f.root.join("docs/team/team.md")).unwrap(),
            step.content
        );
    }

    #[test]
    fn without_a_terminal_or_in_a_dry_run_nothing_is_asked() {
        let f = fixture();
        put(&f, "docs/team/team.md", "mine\n");
        let reason = "docs/team/team.md exists and was not written by link; run armadai link in a terminal to confirm, or use --confirm-docs";
        assert_eq!(skip(&plan(&f, Consent::default(), &mut never)), reason);
        let dry = Consent {
            dry_run: true,
            interactive: true,
            ..Consent::default()
        };
        assert_eq!(skip(&plan(&f, dry, &mut never)), reason);
    }

    #[test]
    fn confirm_docs_writes_without_asking() {
        let f = fixture();
        put(&f, "docs/team/team.md", "mine\n");
        let c = Consent {
            confirm: true,
            interactive: true,
            ..Consent::default()
        };
        let step = plan(&f, c, &mut never);
        assert_eq!(
            only(&write(&f, &step)),
            (Status::Compiled, "docs/team/team.md".to_string())
        );
        assert_eq!(
            std::fs::read(f.root.join("docs/team/team.md")).unwrap(),
            step.content
        );
        // an edited page: same
        put(&f, "docs/team/team.md", "edited\n");
        let step = plan(&f, c, &mut never);
        write(&f, &step);
        assert_eq!(
            std::fs::read(f.root.join("docs/team/team.md")).unwrap(),
            step.content
        );
    }

    #[test]
    fn edited_page_asks_the_edited_question() {
        let f = fixture();
        write(&f, &plan(&f, Consent::default(), &mut never));
        let page = f.root.join("docs/team/team.md");
        let mut text = std::fs::read_to_string(&page).unwrap();
        text.push_str("note\n");
        std::fs::write(&page, text).unwrap();
        let mut asked = Vec::new();
        plan(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(false)
        });
        assert_eq!(asked, [EDITED_Q]);
    }

    #[test]
    fn an_untouched_page_is_no_conflict() {
        let f = fixture();
        write(&f, &plan(&f, Consent::default(), &mut never));
        let step = plan(&f, terminal(), &mut never);
        assert_eq!(
            step.decision,
            DocsDecision::Write {
                trust: ".".into(),
                overwrite: false
            }
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_on_the_way_is_a_conflict() {
        let f = fixture();
        std::fs::create_dir_all(f.root.join("real/team")).unwrap();
        // only the first component is a link: `docs/team` itself is a real folder behind it
        std::os::unix::fs::symlink("real", f.root.join("docs")).unwrap();
        let why = "docs/team is reached through a symbolic link at docs; run armadai link in a terminal to confirm, or use --confirm-docs";
        assert_eq!(skip(&plan(&f, Consent::default(), &mut never)), why);
        let mut asked = Vec::new();
        let step = plan(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(true)
        });
        assert_eq!(asked, [SYMLINK_Q]);
        let real = std::fs::canonicalize(f.root.join("real/team")).unwrap();
        assert_eq!(
            step.decision,
            DocsDecision::Write {
                trust: real,
                overwrite: false
            }
        );
        assert_eq!(only(&write(&f, &step)).0, Status::Compiled);
        assert!(f.root.join("real/team/team.md").exists());
        // `--confirm-docs` writes without a question
        std::fs::remove_file(f.root.join("real/team/team.md")).unwrap();
        let c = Consent {
            confirm: true,
            interactive: true,
            ..Consent::default()
        };
        write(&f, &plan(&f, c, &mut never));
        assert!(f.root.join("real/team/team.md").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_and_a_foreign_page_are_asked_one_after_the_other() {
        let f = fixture();
        put(&f, "real/team/team.md", "mine\n");
        std::os::unix::fs::symlink("real", f.root.join("docs")).unwrap();
        let mut asked = Vec::new();
        let step = plan(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(q != FOREIGN_Q)
        });
        assert_eq!(asked, [SYMLINK_Q, FOREIGN_Q]);
        assert_eq!(
            skip(&step),
            "docs/team/team.md left in place: you answered no"
        );
        assert_eq!(
            std::fs::read_to_string(f.root.join("real/team/team.md")).unwrap(),
            "mine\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_into_git_or_armadai_is_refused_even_when_confirmed() {
        let c = Consent {
            confirm: true,
            ..Consent::default()
        };
        for target in [".git/x", ".armadai/x"] {
            let f = fixture();
            std::fs::create_dir_all(f.root.join(target).join("team")).unwrap();
            std::os::unix::fs::symlink(target, f.root.join("docs")).unwrap();
            let step = plan(&f, c, &mut never);
            let (status, why) = only(&write(&f, &step));
            assert_eq!(
                (status, why.as_str()),
                (
                    Status::NotCompiled,
                    "docs/team/team.md would write into .git/ or .armadai/"
                ),
                "{target}"
            );
            assert!(
                !f.root.join(target).join("team/team.md").exists(),
                "{target}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_confirmed_link_out_of_the_project_is_written_through() {
        let f = fixture();
        let out = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(out.path().join("team")).unwrap();
        std::os::unix::fs::symlink(out.path(), f.root.join("docs")).unwrap();
        let c = Consent {
            confirm: true,
            ..Consent::default()
        };
        assert_eq!(
            only(&write(&f, &plan(&f, c, &mut never))).0,
            Status::Compiled
        );
        assert!(out.path().join("team/team.md").exists());
        // unconfirmed, the same link is only a conflict: nothing lands outside
        std::fs::remove_file(out.path().join("team/team.md")).unwrap();
        let step = plan(&f, Consent::default(), &mut never);
        assert_eq!(only(&write(&f, &step)).0, Status::NotCompiled);
        assert!(!out.path().join("team/team.md").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_at_team_md_is_never_written_through() {
        let f = fixture();
        put(&f, "elsewhere.md", "x\n");
        std::fs::create_dir_all(f.root.join("docs/team")).unwrap();
        std::os::unix::fs::symlink("../../elsewhere.md", f.root.join("docs/team/team.md")).unwrap();
        let c = Consent {
            confirm: true,
            ..Consent::default()
        };
        let (status, why) = only(&write(&f, &plan(&f, c, &mut never)));
        assert_eq!(
            (status, why.as_str()),
            (
                Status::NotCompiled,
                "docs/team/team.md is a symbolic link; link does not write through it"
            )
        );
        assert_eq!(
            std::fs::read_to_string(f.root.join("elsewhere.md")).unwrap(),
            "x\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlink_on_the_way_cases() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let on = |d: &str| symlink_on_the_way(&base, Path::new(d));
        std::fs::create_dir_all(base.join("plain/team/runs")).unwrap();
        assert_eq!(on("plain/team/runs"), None);
        assert_eq!(on("missing/dir"), None);
        // the first link wins, even when a later component is one too
        std::fs::create_dir_all(base.join("elsewhere/team")).unwrap();
        std::os::unix::fs::symlink(base.join("elsewhere"), base.join("docs")).unwrap();
        std::os::unix::fs::symlink(base.join("plain"), base.join("elsewhere/team/runs")).unwrap();
        assert_eq!(on("docs/team/runs"), Some(PathBuf::from("docs")));
        // a link only at the last component
        std::os::unix::fs::symlink(base.join("plain"), base.join("plain/team/runs2")).unwrap();
        assert_eq!(
            on("plain/team/runs2"),
            Some(PathBuf::from("plain/team/runs2"))
        );
    }
}
