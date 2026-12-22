//! `armadai docs`: the run sheets (`<docs.dir>/runs/<lot>.md`, rebuilt from the session
//! records) and the index (`<docs.dir>/INDEX.md`) of the team documents.
//!
//! Everything is decided before the first write (`plan`): the files, then the questions,
//! then the checks of the destinations. `--confirm-docs` alone is consent to replace what the
//! command did not write or to write through a symbolic link; `--force` only lifts the
//! `events` guard of a run sheet and the keep of a closed one, and appears in no conflict decision. Under `--check` nothing
//! is asked and nothing is written.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use armadai_model::{DOC_TYPES, Docs, Project};

use super::link_docs::{self, Consent};
use crate::compile::docs_index::{IndexEntry, render_index};
use crate::compile::run_sheet::{
    Free, INITIAL_FREE, SessionRuns, assign_names, cited_sessions, final_set_by_hand, free_text,
    group_by_lot, render_sheet, sheet_state,
};
use crate::docs::{Excludes, OPTIONS, documents, read_header, title};
use crate::flow_status::record::{EventKind, log_path, read_log};
use crate::flow_status::render::sessions;
use crate::flow_status::runs::runs;

const CONFIRM: &str = "run armadai docs in a terminal to confirm, or use --confirm-docs";
const NO_DOCS: &str =
    "armadai docs needs a docs block in .armadai/project.yaml (docs: {} turns it on)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Element {
    Sheet,
    Index,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// To write; the text is what the line shows in parentheses.
    Write(String),
    UpToDate,
    Kept(String),
    NotWritten(String),
}

#[derive(Debug, Clone)]
pub(crate) struct Planned {
    pub element: Element,
    /// Relative to the base (the folder holding the real `.armadai`).
    pub rel: PathBuf,
    /// Relative to `docs.dir`, as the line shows it.
    pub shown: String,
    pub content: String,
    pub outcome: Outcome,
}

#[derive(Debug, Default)]
pub(crate) struct DocsPlan {
    pub files: Vec<Planned>,
    /// Whole lines about a lot that has no sheet, with the lot name they are sorted on.
    pub lot_lines: Vec<(String, String)>,
    /// Lots whose name cannot name a sheet.
    pub sheetless: usize,
    /// `--close` lots whose sheet ends `not-written` (no name, link, damaged markers, ...).
    pub unclosed: usize,
    pub no_lot: usize,
    pub unreadable: usize,
    pub no_recording: bool,
}

/// `1 lot has no sheet` / `3 lots have no sheet`.
fn no_sheet(n: usize) -> String {
    if n == 1 {
        "1 lot has no sheet".into()
    } else {
        format!("{n} lots have no sheet")
    }
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// A path relative to `docs.dir`, with `/` whatever the platform.
fn slashed(p: &Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn is_link(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink())
}

fn read_existing(path: &Path) -> anyhow::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn generated(text: &str) -> bool {
    read_header(text).is_some_and(|(h, _)| h.generated.as_deref() == Some("armadai"))
}

/// A file to write, with what it may still need before it is: consent for a link on the way
/// (`at`), consent to replace a foreign index.
struct Cand {
    planned: Planned,
    at: Option<PathBuf>,
    foreign: bool,
}

/// What one run is asked to cover.
#[derive(Debug, Default)]
pub(crate) struct Select {
    /// `--index-only` or `docs.runs: false`: no record is read, no sheet is written.
    pub index_only: bool,
    /// `--lot` patterns (whole-name match); empty means every lot.
    pub lots: Vec<String>,
    /// `--close` lot ids (exact): their sheet is written closed.
    pub close: Vec<String>,
    /// `--force`: lifts the `events` guard and the keep of a closed run sheet.
    pub force: bool,
}

/// Everything decided before any write; each question goes through `ask`, never under
/// `--check` (`consent.dry_run`) and never without a terminal (`consent.interactive`).
pub(crate) fn plan(
    root: &Path,
    base: &Path,
    docs: &Docs,
    project: &Project,
    select: &Select,
    consent: Consent,
    ask: &mut dyn FnMut(&str) -> anyhow::Result<bool>,
) -> anyhow::Result<DocsPlan> {
    let dir = docs.dir().trim_end_matches('/');
    let dir_abs = base.join(dir);
    let excludes = Excludes::new(&docs.exclude)
        .map_err(|(p, why)| anyhow::anyhow!("docs.exclude pattern {p} is refused: {why}"))?;

    // one `runs()` call per session: the events of two sessions are never merged
    let mut sessions_runs = Vec::new();
    let ids = if select.index_only {
        Vec::new()
    } else {
        sessions(root)
    };
    for (id, _) in ids {
        let Some(path) = log_path(root, &id) else {
            continue;
        };
        let events = read_log(&path);
        let (Some(first), Some(last)) = (
            events.iter().map(|e| e.ts).min(),
            events.iter().map(|e| e.ts).max(),
        ) else {
            continue;
        };
        let mut lot_marks: BTreeMap<String, usize> = BTreeMap::new();
        for lot in events
            .iter()
            .filter(|e| e.event == EventKind::Mark)
            .filter_map(|e| e.lot.as_ref())
        {
            *lot_marks.entry(lot.clone()).or_default() += 1;
        }
        sessions_runs.push(SessionRuns {
            id,
            first,
            last,
            lot_marks,
            runs: runs(project, &events),
        });
    }
    sessions_runs.sort_by(|a, b| (a.first, &a.id).cmp(&(b.first, &b.id)));
    let (lots, no_lot) = group_by_lot(&sessions_runs);

    // `--lot`: whole-name patterns; one that matches no lot refuses the run before any write
    let patterns: Vec<(&str, glob::Pattern)> = select
        .lots
        .iter()
        .map(|p| {
            glob::Pattern::new(p)
                .map(|g| (p.as_str(), g))
                .map_err(|e| anyhow::anyhow!("--lot pattern {p} is refused: {}", e.msg))
        })
        .collect::<anyhow::Result<_>>()?;
    let unmatched: Vec<&str> = patterns
        .iter()
        .filter(|(_, g)| !lots.iter().any(|l| g.matches_with(&l.lot, OPTIONS)))
        .map(|(p, _)| *p)
        .collect();
    if !unmatched.is_empty() {
        bail!("no lot matches {}", unmatched.join(", "));
    }
    // `--close` names lots exactly; one the records do not hold refuses the run too
    let unknown: Vec<&str> = select
        .close
        .iter()
        .map(String::as_str)
        .filter(|c| !lots.iter().any(|l| l.lot == *c))
        .collect();
    if !unknown.is_empty() {
        bail!(
            "--close {}: no lot of that name in the local records",
            unknown.join(", ")
        );
    }
    // `--lot` and `--close` together select both; either alone selects only its own
    let has_selection = !patterns.is_empty() || !select.close.is_empty();
    let selected = |lot: &str| {
        !has_selection
            || select.close.iter().any(|c| c == lot)
            || patterns.iter().any(|(_, g)| g.matches_with(lot, OPTIONS))
    };

    // the documents on disk (relative to docs.dir, sorted)
    let mut unreadable = 0;
    let mut disk: BTreeMap<String, String> = BTreeMap::new();
    for found in documents(&dir_abs, &excludes) {
        let Ok(path) = found else {
            unreadable += 1;
            continue;
        };
        let rel = slashed(path.strip_prefix(&dir_abs).unwrap_or(&path));
        match std::fs::read_to_string(&path) {
            Ok(t) => {
                disk.insert(rel, t);
            }
            Err(_) => unreadable += 1,
        }
    }
    let run_docs: Vec<(String, String)> = disk
        .iter()
        .filter_map(|(rel, t)| Some((rel.clone(), read_header(t)?.0.run?)))
        .collect();

    let mut cands: Vec<Cand> = Vec::new();
    let mut lot_lines = Vec::new();
    let no_recording = !select.index_only && sessions_runs.is_empty();
    let runs_dir = Path::new(dir).join("runs");

    // the sheet files already in runs/, with the lot their header names
    let on_disk: Vec<(String, Option<String>)> = std::fs::read_dir(base.join(&runs_dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            // only a run sheet owns a lot: a deliverable that names a lot is not its sheet
            let lot = std::fs::read_to_string(e.path()).ok().and_then(|t| {
                let h = read_header(&t)?.0;
                h.lot.filter(|_| h.doc_type.as_deref() == Some("run"))
            });
            name.ends_with(".md").then_some((name, lot))
        })
        .collect();
    // the sheets under runs/archive/, by the lot their header names (exact: rc.19 writes the lot as is, only the file name is lower case):
    // such a lot has its sheet, so it takes no name in runs/ and is never rewritten
    let archive_dir = runs_dir.join("archive");
    let mut archived: Vec<(String, String, bool)> = std::fs::read_dir(base.join(&archive_dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let header = read_header(&std::fs::read_to_string(e.path()).ok()?)?.0;
            // closed: what `--close` would have written, or a state that ends the lot
            let closed = header.closed == Some(true)
                || matches!(header.state.as_deref(), Some("final" | "obsolete"));
            let lot = header
                .lot
                .filter(|_| header.doc_type.as_deref() == Some("run"))?;
            name.ends_with(".md").then_some((lot, name, closed))
        })
        .collect();
    archived.sort();
    let archived_name = |lot: &str| {
        archived
            .iter()
            .find(|(l, _, _)| l == lot)
            .map(|(_, n, c)| (n, *c))
    };
    // over every lot of the records, not a selection: a name never depends on the others shown
    let all: Vec<&str> = lots
        .iter()
        .map(|l| l.lot.as_str())
        .filter(|l| archived_name(l).is_none())
        .collect();
    let names = assign_names(&all, &on_disk);
    let mut sheetless = 0;
    let mut unclosed = 0;
    for lot in lots.iter().filter(|l| selected(&l.lot)) {
        if let Some((name, closed)) = archived_name(&lot.lot) {
            // the archive is never rewritten; --close only reports whether the lot is closed
            let outcome = match (select.close.contains(&lot.lot), closed) {
                (false, _) => Outcome::Kept("archived".into()),
                (true, true) => Outcome::Kept("archived, already closed".into()),
                (true, false) => {
                    unclosed += 1;
                    Outcome::NotWritten(
                        "archived sheet is not closed: set its state by hand".into(),
                    )
                }
            };
            cands.push(Cand {
                planned: Planned {
                    element: Element::Sheet,
                    rel: archive_dir.join(name),
                    shown: format!("runs/archive/{name}"),
                    content: String::new(),
                    outcome,
                },
                at: None,
                foreign: false,
            });
            continue;
        }
        let Ok(name) = names[&lot.lot].clone() else {
            sheetless += 1;
            unclosed += usize::from(select.close.contains(&lot.lot));
            lot_lines.push((lot.lot.clone(), format!(
                "docs: run sheet for lot {}: not-written (a lot must start with a letter or a digit to name a sheet)",
                lot.lot
            )));
            continue;
        };
        let shown = format!("runs/{name}");
        let rel = runs_dir.join(&name);
        let abs = base.join(&rel);
        let mut planned = Planned {
            element: Element::Sheet,
            rel,
            shown: shown.clone(),
            content: String::new(),
            outcome: Outcome::UpToDate,
        };
        if is_link(&abs) {
            planned.outcome = Outcome::NotWritten(format!(
                "{shown} is a symbolic link; armadai docs does not write through it"
            ));
            cands.push(Cand {
                planned,
                at: None,
                foreign: false,
            });
            continue;
        }
        let existing = read_existing(&abs)?;
        let closing = select.close.contains(&lot.lot);
        // a run sheet marked closed, or one whose `final` was set by hand, is kept; --force
        // rebuilds it. A `final` armadai inferred itself stays updated: a generated sheet counts
        // as hand-set only when it differs from the rebuilt one by that state alone (see below).
        let shut = existing
            .as_deref()
            .and_then(read_header)
            .is_some_and(|(h, _)| {
                h.doc_type.as_deref() == Some("run")
                    && (h.closed == Some(true)
                        || (h.state.as_deref() == Some("final")
                            && h.generated.as_deref() != Some("armadai")))
            });
        if shut && !select.force {
            planned.outcome = Outcome::Kept("closed".into());
            cands.push(Cand {
                planned,
                at: None,
                foreign: false,
            });
            continue;
        }
        let (free, moved) = match free_text(existing.as_deref()) {
            Free::New => (INITIAL_FREE.to_string(), false),
            Free::Kept(t) => (t, false),
            Free::Moved(t) => (t, true),
            Free::Damaged => {
                planned.outcome = Outcome::NotWritten(
                    "the free block markers are missing; restore them or delete the sheet".into(),
                );
                cands.push(Cand {
                    planned,
                    at: None,
                    foreign: false,
                });
                continue;
            }
        };
        planned.content = render_sheet(lot, &sessions_runs, &free, &run_docs, closing);
        let header = existing
            .as_deref()
            .filter(|t| generated(t))
            .and_then(|t| Some(read_header(t)?.0));
        let held = header.as_ref().and_then(|h| h.events);
        // a sheet of rc.19 counted the events of whole sessions: it is replaced once, unless it
        // cites a session this machine does not have (another machine held more runs)
        let rc19 = header
            .as_ref()
            .is_some_and(|h| h.counted.as_deref() != Some("lot"));
        let local: BTreeSet<String> = sessions_runs
            .iter()
            .map(|s| s.id.chars().take(6).collect())
            .collect();
        let foreign_sessions = rc19
            && existing
                .as_deref()
                .is_some_and(|t| cited_sessions(t).iter().any(|c| !local.contains(c)));
        planned.outcome = match (&existing, held) {
            // `final` set by hand on a sheet armadai wrote: the rebuilt sheet is the same text
            // but for the state armadai infers (`draft`), so nothing moved since (events, runs,
            // cited deliverables); the whole text is the proof, not the state line alone. An rc.19
            // sheet has no `counted: lot` and counted whole sessions, so its `events` line is
            // left out of the proof. Under `--close` the rebuilt text carries `closed: true`, so
            // it never equals the sheet. This arm comes before the rc.19 transition.
            (Some(t), _)
                if !select.force
                    && final_set_by_hand(t, &planned.content, rc19)
                    && sheet_state(lot) == "draft" =>
            {
                Outcome::Kept("closed".into())
            }
            (Some(_), _) if closing && foreign_sessions && !select.force => bail!(
                "--close {}: sheet written by rc.19 from sessions this machine does not have; --force to close it anyway",
                lot.lot
            ),
            (Some(_), Some(n)) if closing && !rc19 && !select.force && (lot.events as u64) < n => {
                bail!(
                    "--close {}: local records hold {} events, the sheet rests on {n}; --force to close it anyway",
                    lot.lot,
                    lot.events
                )
            }
            (Some(_), _) if foreign_sessions && !select.force => Outcome::Kept(
                "sheet written by rc.19 from sessions this machine does not have; --force to replace it"
                    .into(),
            ),
            (Some(_), _) if rc19 => {
                Outcome::Write("events now count the lot's own events".into())
            }
            (Some(_), Some(n)) if !select.force && (lot.events as u64) < n => Outcome::Kept(format!(
                "local records hold {} events, the sheet rests on {n}; --force to replace it",
                lot.events
            )),
            (Some(t), _) if *t == planned.content => Outcome::UpToDate,
            _ if moved => Outcome::Write("hand-written text moved into the free block".into()),
            _ => Outcome::Write(format!(
                "{}, {}, {}",
                plural(lot.flows.len(), "flow"),
                plural(lot.flows.iter().map(|(_, r)| r.len()).sum(), "run"),
                plural(lot.events, "event")
            )),
        };
        if closing && matches!(planned.outcome, Outcome::Write(_)) {
            planned.outcome = Outcome::Write("closed".into());
        }
        let at = matches!(planned.outcome, Outcome::Write(_))
            .then(|| link_docs::symlink_on_the_way(base, &runs_dir))
            .flatten();
        cands.push(Cand {
            planned,
            at,
            foreign: false,
        });
    }

    // sheets armadai docs wrote whose lot this machine has no record of: left as they are
    if !select.index_only
        && !no_recording
        && let Ok(entries) = std::fs::read_dir(base.join(&runs_dir))
    {
        let known: BTreeSet<String> = names
            .values()
            .filter_map(|n| n.as_ref().ok())
            .map(|n| n.to_ascii_lowercase())
            .collect();
        let mut left: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
            .filter(|(n, _)| n.ends_with(".md") && !known.contains(&n.to_ascii_lowercase()))
            .collect();
        left.sort();
        for (name, path) in left {
            let header = std::fs::read_to_string(&path)
                .ok()
                .and_then(|t| read_header(&t).map(|(h, _)| h))
                .filter(|h| {
                    h.generated.as_deref() == Some("armadai")
                        && h.doc_type.as_deref() == Some("run")
                });
            let Some(header) = header else { continue };
            // a selection leaves out the files of the other lots, and those of no lot
            if has_selection && header.lot.as_deref().is_none_or(|l| !selected(l)) {
                continue;
            }
            // a second file claiming a lot that has its sheet elsewhere
            let owner = header.lot.as_ref().and_then(|l| {
                let n = match archived_name(l) {
                    Some((n, _)) => format!("archive/{n}"),
                    None => names.get(l)?.as_ref().ok()?.clone(),
                };
                Some((l, n))
            });
            let why = match owner {
                Some((l, n)) => format!("lot {l} already has its sheet runs/{n}"),
                None => "no local record of this lot".to_string(),
            };
            cands.push(Cand {
                planned: Planned {
                    element: Element::Sheet,
                    rel: runs_dir.join(&name),
                    shown: format!("runs/{name}"),
                    content: String::new(),
                    outcome: Outcome::Kept(why),
                },
                at: None,
                foreign: false,
            });
        }
    }
    cands.sort_by(|a, b| a.planned.shown.cmp(&b.planned.shown));
    let mut gate = Gate {
        consent,
        ask,
        dir,
        linked: None,
    };
    // the sheets are final before the index lists them
    for c in &mut cands {
        finalize(base, &mut gate, c);
    }

    unclosed += select
        .close
        .iter()
        .filter_map(|l| names.get(l)?.as_ref().ok())
        .filter(|n| {
            let shown = format!("runs/{n}");
            cands.iter().any(|c| {
                c.planned.shown == shown && matches!(c.planned.outcome, Outcome::NotWritten(_))
            })
        })
        .count();

    // the index lists what will be on disk once the sheets are written
    let mut texts: BTreeMap<String, String> = disk;
    texts.remove("INDEX.md");
    for c in &cands {
        let p = &c.planned;
        if matches!(p.outcome, Outcome::Write(_) | Outcome::UpToDate)
            && !excludes.excludes(Path::new(&p.shown))
        {
            texts.insert(p.shown.clone(), p.content.clone());
        }
    }
    let mut entries = Vec::new();
    for (rel, text) in &texts {
        match read_header(text) {
            Some((h, _)) if h.doc_type.as_deref() == Some("index") => {}
            Some((h, _))
                if h.doc_type
                    .as_deref()
                    .is_some_and(|t| DOC_TYPES.contains(&t)) =>
            {
                let file = rel.rsplit('/').next().unwrap_or(rel);
                entries.push(IndexEntry {
                    rel: rel.clone(),
                    header: h,
                    title: title(text, file),
                });
            }
            _ => unreadable += 1,
        }
    }

    let index_rel = Path::new(dir).join("INDEX.md");
    let index_abs = base.join(&index_rel);
    let existing = read_existing(&index_abs)?;
    let foreign = existing.as_deref().is_some_and(|t| !generated(t));
    if !(foreign && excludes.excludes(Path::new("INDEX.md"))) {
        let mut planned = Planned {
            element: Element::Index,
            rel: index_rel,
            shown: "INDEX.md".into(),
            content: render_index(&entries),
            outcome: Outcome::UpToDate,
        };
        let mut at = None;
        if is_link(&index_abs) {
            planned.outcome = Outcome::NotWritten(
                "INDEX.md is a symbolic link; armadai docs does not write through it".into(),
            );
        } else if existing.as_deref() != Some(planned.content.as_str()) {
            planned.outcome = Outcome::Write(plural(entries.len(), "document"));
            at = link_docs::symlink_on_the_way(base, Path::new(dir));
        }
        let mut c = Cand {
            planned,
            at,
            foreign,
        };
        finalize(base, &mut gate, &mut c);
        cands.push(c);
    }

    Ok(DocsPlan {
        files: cands.into_iter().map(|c| c.planned).collect(),
        lot_lines,
        sheetless,
        unclosed,
        no_lot,
        unreadable,
        no_recording,
    })
}

/// The questions of one run: the link on the way (asked once for every file behind it), then
/// a foreign index. `--force` is not a parameter on purpose.
struct Gate<'a> {
    consent: Consent,
    ask: &'a mut dyn FnMut(&str) -> anyhow::Result<bool>,
    dir: &'a str,
    /// The answer to the link question, once asked.
    linked: Option<bool>,
}

impl Gate<'_> {
    fn asking(&self) -> bool {
        !self.consent.dry_run && self.consent.interactive
    }

    /// `Err(reason)` when a file behind the link at `at` is not to be written.
    fn link(&mut self, at: &Path) -> Result<(), String> {
        if self.consent.confirm {
            return Ok(());
        }
        // a link below docs.dir (the runs folder) names that folder; a link on docs.dir's own
        // path names docs.dir
        let below = !Path::new(self.dir).starts_with(at);
        let dir = if below {
            at.display().to_string()
        } else {
            self.dir.to_string()
        };
        if !self.asking() {
            return Err(format!(
                "{dir} is reached through a symbolic link at {}; {CONFIRM}",
                at.display()
            ));
        }
        let yes = match self.linked {
            Some(a) => a,
            None => {
                let what = if below {
                    "the run sheets"
                } else {
                    "the run sheets and the index"
                };
                let q = format!(
                    "{dir} goes through a symbolic link at {}. Write {what} there?",
                    at.display()
                );
                // an interrupted or failed question is a no
                let a = (self.ask)(&q).unwrap_or(false);
                self.linked = Some(a);
                a
            }
        };
        if yes {
            Ok(())
        } else {
            Err("you answered no".into())
        }
    }

    fn foreign(&mut self, rel: &Path) -> Result<(), String> {
        if self.consent.confirm {
            return Ok(());
        }
        if !self.asking() {
            return Err("INDEX.md exists and was not written by armadai docs; --confirm-docs replaces it, or exclude it with docs.exclude".into());
        }
        let q = format!(
            "{} exists and was not written by armadai docs. Replace it?",
            rel.display()
        );
        if (self.ask)(&q).unwrap_or(false) {
            Ok(())
        } else {
            Err("you answered no".into())
        }
    }
}

/// What a file that is still to be written needs first: consent for the link on the way, a
/// destination `check_destination` accepts, consent to replace a foreign index.
fn finalize(base: &Path, gate: &mut Gate, c: &mut Cand) {
    if !matches!(c.planned.outcome, Outcome::Write(_)) {
        return;
    }
    let mut trust = PathBuf::from(".");
    if let Some(at) = &c.at {
        if let Err(why) = gate.link(at) {
            c.planned.outcome = Outcome::NotWritten(why);
            return;
        }
        let folder = match c.planned.element {
            Element::Sheet => Path::new(gate.dir).join("runs"),
            Element::Index => PathBuf::from(gate.dir),
        };
        trust = crate::linker::manifest::resolve_real(base, &folder);
    }
    if let Err(e) = crate::compile::check_destination(base, &trust, &c.planned.rel) {
        c.planned.outcome = Outcome::NotWritten(e.to_string());
        return;
    }
    if c.foreign
        && let Err(why) = gate.foreign(&c.planned.rel)
    {
        c.planned.outcome = Outcome::NotWritten(why);
    }
}

/// Writes every file decided `Write`: the sheets, then the index. `runs/` is created here,
/// with the first sheet.
pub(crate) fn write(plan: &DocsPlan, base: &Path) -> anyhow::Result<()> {
    for f in &plan.files {
        if matches!(f.outcome, Outcome::Write(_)) {
            crate::compile::patch::write_atomic(&base.join(&f.rel), &f.content)?;
        }
    }
    Ok(())
}

/// The stdout lines, and the number of differences for `--check`: a file that would be
/// written or is not written. `kept`, up to date, the lots without a sheet and the counts are
/// not differences.
pub(crate) fn lines(plan: &DocsPlan, check: bool) -> (Vec<String>, usize) {
    let mut out = Vec::new();
    let mut diffs = 0;
    if plan.no_recording {
        out.push("docs: no recording found under .armadai/state/claude: run sheets are not written or checked".to_string());
    }
    let line = |p: &Planned| {
        let what = match p.element {
            Element::Sheet => "run sheet",
            Element::Index => "index",
        };
        let how = match &p.outcome {
            Outcome::Write(d) => format!("{} ({d})", if check { "would write" } else { "written" }),
            Outcome::UpToDate => "up-to-date".to_string(),
            Outcome::Kept(r) => format!("kept ({r})"),
            Outcome::NotWritten(r) => format!("not-written ({r})"),
        };
        format!("docs: {what} {}: {how}", p.shown)
    };
    let (sheets, index): (Vec<&Planned>, Vec<&Planned>) =
        plan.files.iter().partition(|p| p.element == Element::Sheet);
    out.extend(sheets.iter().map(|p| line(p)));
    let mut lot_lines = plan.lot_lines.clone();
    lot_lines.sort();
    out.extend(lot_lines.into_iter().map(|(_, l)| l));
    out.extend(index.iter().map(|p| line(p)));
    if plan.sheetless > 0 {
        out.push(format!(
            "docs: {} (a lot must start with a letter or a digit to name a sheet)",
            no_sheet(plan.sheetless)
        ));
    }
    diffs += plan
        .files
        .iter()
        .filter(|p| matches!(p.outcome, Outcome::Write(_) | Outcome::NotWritten(_)))
        .count();
    if plan.unreadable > 0 {
        out.push(if plan.unreadable == 1 {
            "docs: 1 document has no readable header and is not indexed (armadai validate lists them)".to_string()
        } else {
            format!(
                "docs: {} documents have no readable header and are not indexed (armadai validate lists them)",
                plan.unreadable
            )
        });
    }
    if plan.no_lot > 0 {
        out.push(if plan.no_lot == 1 {
            "docs: 1 run has no lot and is left out of the run sheets (start delegations with [flow/step#lot])".to_string()
        } else {
            format!(
                "docs: {} runs have no lot and are left out of the run sheets (start delegations with [flow/step#lot])",
                plan.no_lot
            )
        });
    }
    (out, diffs)
}

pub fn execute(
    check: bool,
    force: bool,
    confirm_docs: bool,
    index_only: bool,
    lot: Vec<String>,
    close: Vec<String>,
) -> anyhow::Result<()> {
    use std::io::{IsTerminal, Write as _};
    let (root, _view, project) = super::link::load_project()?;
    let Some(docs) = &project.manifest.docs else {
        bail!(NO_DOCS);
    };
    // the two causes of "index only" refuse the same options, with the cause named
    let cause = if index_only {
        Some("with --index-only")
    } else if !docs.runs() {
        Some("while docs.runs is false in .armadai/project.yaml")
    } else {
        None
    };
    if let Some(cause) = cause {
        let mut passed = Vec::new();
        if !lot.is_empty() {
            passed.push("--lot");
        }
        if !close.is_empty() {
            passed.push("--close");
        }
        if force {
            passed.push("--force");
        }
        if let Some((last, head)) = passed.split_last() {
            let list = if head.is_empty() {
                last.to_string()
            } else {
                format!("{} and {last}", head.join(", "))
            };
            bail!("{list} cannot be used {cause}");
        }
    }
    let select = Select {
        index_only: cause.is_some(),
        lots: lot,
        close,
        force,
    };
    let base = link_docs::base_of(&root)?;
    // the records live where the hooks wrote them: the same root `flow status` reads
    let records = crate::claude_adapter::policy_gate::resolve_project(&std::env::current_dir()?)
        .unwrap_or_else(|| root.clone());
    let consent = Consent {
        confirm: confirm_docs,
        dry_run: check,
        interactive: std::io::stdin().is_terminal() && std::io::stderr().is_terminal(),
    };
    // `--force` is no consent here; the default answer is no
    let mut ask = |q: &str| -> anyhow::Result<bool> {
        Ok(dialoguer::Confirm::new()
            .with_prompt(q)
            .default(false)
            .interact()?)
    };
    let plan = plan(&records, &base, docs, &project, &select, consent, &mut ask)?;
    if !check {
        write(&plan, &base)?;
    }
    let (out, diffs) = lines(&plan, check);
    for l in out {
        println!("{l}");
    }
    if check && (diffs > 0 || plan.sheetless > 0) {
        if diffs > 0 {
            eprintln!(
                "docs: {}",
                if diffs == 1 {
                    "1 file is different or missing (run armadai docs to write it)".to_string()
                } else {
                    format!(
                        "{diffs} files are different or missing (run armadai docs to write them)"
                    )
                }
            );
        }
        if plan.sheetless > 0 {
            eprintln!("docs: {}", no_sheet(plan.sheetless));
        }
        std::io::stdout().flush()?;
        // like `pack test`: the lines are the answer, `Error:` would prefix a validated text
        std::process::exit(1);
    }
    if plan.unclosed > 0 {
        // a --close that wrote nothing: the lines above say why, `Error:` would repeat them
        std::io::stdout().flush()?;
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const LINK_Q: &str =
        "docs/team goes through a symbolic link at docs. Write the run sheets and the index there?";
    const FOREIGN_Q: &str =
        "docs/team/INDEX.md exists and was not written by armadai docs. Replace it?";

    struct Fixture {
        _dir: tempfile::TempDir,
        root: PathBuf,
        project: Project,
    }

    /// A project with one marked session (so there is a sheet), `docs` a link to `real`, and a
    /// hand-written index behind it: two files, both behind the link, one of them foreign.
    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join("p");
        let a = root.join(".armadai");
        std::fs::create_dir_all(a.join("agents")).unwrap();
        std::fs::create_dir_all(a.join("flows")).unwrap();
        std::fs::create_dir_all(a.join("state/claude")).unwrap();
        std::fs::write(a.join("project.yaml"), "schema_version: 1\ndocs: {}\n").unwrap();
        std::fs::write(
            a.join("agents/dev.md"),
            "---\ndescription: d\ndocs: write\n---\nB\n",
        )
        .unwrap();
        std::fs::write(
            a.join("flows/deliver.yaml"),
            "steps:\n  build: { agent: dev }\n",
        )
        .unwrap();
        let line = |v: serde_json::Value| format!("{v}\n");
        let log = line(serde_json::json!({"ts": 1_797_585_300u64, "event": "mark",
            "agent_type": "dev", "flow": "deliver", "step": "build", "lot": "menu"}))
            + &line(serde_json::json!({"ts": 1_797_585_301u64, "event": "start",
                "agent_id": "b1", "agent_type": "dev"}))
            + &line(serde_json::json!({"ts": 1_797_585_330u64, "event": "stop",
                "agent_id": "b1", "agent_type": "dev"}));
        std::fs::write(a.join("state/claude/s1.jsonl"), log).unwrap();
        std::fs::create_dir_all(root.join("real/team")).unwrap();
        std::fs::write(root.join("real/team/INDEX.md"), "mine\n").unwrap();
        std::os::unix::fs::symlink("real", root.join("docs")).unwrap();
        let (project, _) = armadai_model::load_checked(&root).unwrap();
        Fixture {
            _dir: dir,
            root,
            project,
        }
    }

    fn plan_with(
        f: &Fixture,
        consent: Consent,
        ask: &mut dyn FnMut(&str) -> anyhow::Result<bool>,
    ) -> DocsPlan {
        let docs = f.project.manifest.docs.as_ref().unwrap();
        plan(
            &f.root,
            &f.root,
            docs,
            &f.project,
            &Select::default(),
            consent,
            ask,
        )
        .unwrap()
    }

    fn terminal() -> Consent {
        Consent {
            interactive: true,
            ..Consent::default()
        }
    }

    fn never(q: &str) -> anyhow::Result<bool> {
        panic!("no question was expected, got: {q}")
    }

    fn outcomes(p: &DocsPlan) -> Vec<(&str, &Outcome)> {
        p.files
            .iter()
            .map(|f| (f.shown.as_str(), &f.outcome))
            .collect()
    }

    fn no() -> Outcome {
        Outcome::NotWritten("you answered no".into())
    }

    #[test]
    fn questions_go_through_ask() {
        let f = fixture();
        // yes to both: each question once, the link first, whatever the number of files
        let mut asked = Vec::new();
        let p = plan_with(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(true)
        });
        assert_eq!(asked, [LINK_Q, FOREIGN_Q]);
        assert!(
            matches!(
                outcomes(&p)[..],
                [
                    ("runs/menu.md", Outcome::Write(_)),
                    ("INDEX.md", Outcome::Write(_))
                ]
            ),
            "{:?}",
            outcomes(&p)
        );
        // no to the link: every file behind it is not written, and the index is not asked about
        let mut asked = Vec::new();
        let p = plan_with(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(false)
        });
        assert_eq!(asked, [LINK_Q]);
        assert_eq!(outcomes(&p), [("runs/menu.md", &no()), ("INDEX.md", &no())]);
        // yes to the link, no to the index
        let mut asked = Vec::new();
        let p = plan_with(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(q == LINK_Q)
        });
        assert_eq!(asked, [LINK_Q, FOREIGN_Q]);
        assert!(matches!(
            outcomes(&p)[0],
            ("runs/menu.md", Outcome::Write(_))
        ));
        assert_eq!(outcomes(&p)[1], ("INDEX.md", &no()));
        // an interrupted question is a no
        let p = plan_with(&f, terminal(), &mut |_| anyhow::bail!("interrupted"));
        assert_eq!(outcomes(&p), [("runs/menu.md", &no()), ("INDEX.md", &no())]);
        // an interrupted question about the index is a no too
        let p = plan_with(&f, terminal(), &mut |q| {
            if q == LINK_Q {
                Ok(true)
            } else {
                anyhow::bail!("interrupted")
            }
        });
        assert_eq!(outcomes(&p)[1], ("INDEX.md", &no()));
    }

    #[test]
    fn a_link_on_the_runs_folder_names_that_folder() {
        let f = fixture();
        // only `docs/team/runs` is a link: the index is not behind it
        std::fs::remove_file(f.root.join("docs")).unwrap();
        std::fs::create_dir_all(f.root.join("docs/team")).unwrap();
        std::fs::create_dir_all(f.root.join("elsewhere")).unwrap();
        std::os::unix::fs::symlink("../../elsewhere", f.root.join("docs/team/runs")).unwrap();
        let mut asked = Vec::new();
        let p = plan_with(&f, terminal(), &mut |q| {
            asked.push(q.to_string());
            Ok(false)
        });
        assert_eq!(
            asked,
            [
                "docs/team/runs goes through a symbolic link at docs/team/runs. Write the run sheets there?"
            ]
        );
        assert_eq!(outcomes(&p)[0], ("runs/menu.md", &no()));
        let p = plan_with(&f, Consent::default(), &mut never);
        assert_eq!(
            outcomes(&p)[0],
            (
                "runs/menu.md",
                &Outcome::NotWritten("docs/team/runs is reached through a symbolic link at docs/team/runs; run armadai docs in a terminal to confirm, or use --confirm-docs".into())
            )
        );
    }

    #[test]
    fn nothing_is_asked_without_a_terminal_or_under_check() {
        let f = fixture();
        let why = "docs/team is reached through a symbolic link at docs; run armadai docs in a terminal to confirm, or use --confirm-docs";
        let want = [
            ("runs/menu.md", Outcome::NotWritten(why.into())),
            ("INDEX.md", Outcome::NotWritten(why.into())),
        ];
        for consent in [
            Consent::default(),
            Consent {
                dry_run: true,
                interactive: true,
                ..Consent::default()
            },
        ] {
            let p = plan_with(&f, consent, &mut never);
            let got: Vec<_> = outcomes(&p)
                .into_iter()
                .map(|(s, o)| (s, o.clone()))
                .collect();
            assert_eq!(got, want, "{consent:?}");
        }
    }

    #[test]
    fn check_with_confirm_docs_accepts_without_asking() {
        let f = fixture();
        let c = Consent {
            confirm: true,
            dry_run: true,
            interactive: true,
        };
        let p = plan_with(&f, c, &mut never);
        assert!(
            matches!(
                outcomes(&p)[..],
                [
                    ("runs/menu.md", Outcome::Write(_)),
                    ("INDEX.md", Outcome::Write(_))
                ]
            ),
            "{:?}",
            outcomes(&p)
        );
    }
}
