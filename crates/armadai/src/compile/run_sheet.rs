//! The run sheet of a lot (`runs/<lot>.md`): pure rendering of the runs recorded for
//! that lot, the free block the team keeps across regenerations, and the takeover of a
//! sheet written by hand. Text in, text out: the disk is the caller's business.

use std::collections::BTreeMap;

use crate::docs::{DocHeader, escape_md, link_target, read_header};
use crate::flow_status::render::{cell, status_word, utc};
use crate::flow_status::runs::Run;

pub const FREE_START: &str = "<!-- armadai:free:start -->";
pub const FREE_END: &str = "<!-- armadai:free:end -->";
/// What a new sheet holds between the markers.
pub const INITIAL_FREE: &str =
    "\nNotes of the team: kept as written when `armadai docs` regenerates this sheet.\n";

const WHEN: &str = "%Y-%m-%d %H:%M:%S";

/// What one session log holds: its runs, from one `runs()` call on that session alone.
pub struct SessionRuns {
    pub id: String,
    /// `ts` of the first and of the last event.
    pub first: u64,
    pub last: u64,
    /// `mark` lines per lot (exact id): the only lines the log ties to a lot.
    pub lot_marks: BTreeMap<String, usize>,
    pub runs: Vec<Run>,
}

/// The runs of one lot: per flow, each run with the index of its session.
pub struct LotRuns {
    pub lot: String,
    pub flows: Vec<(String, Vec<(usize, Run)>)>,
    /// `mark` lines of the lot over every session.
    pub events: usize,
}

/// The runs of every session grouped by lot (as written, case kept), lots sorted; plus the
/// number of runs without a lot. `sessions` come sorted by the caller (first event, id):
/// the runs of a flow keep that order.
pub fn group_by_lot(sessions: &[SessionRuns]) -> (Vec<LotRuns>, usize) {
    type ByFlow<'a> = BTreeMap<&'a str, Vec<(usize, &'a Run)>>;
    let mut lots: BTreeMap<&str, ByFlow> = BTreeMap::new();
    let mut without = 0;
    for (i, s) in sessions.iter().enumerate() {
        for run in &s.runs {
            match &run.lot {
                Some(lot) => lots
                    .entry(lot)
                    .or_default()
                    .entry(&run.flow)
                    .or_default()
                    .push((i, run)),
                None => without += 1,
            }
        }
    }
    let grouped = lots
        .into_iter()
        .map(|(lot, flows)| {
            let mut flows: Vec<(String, Vec<(usize, Run)>)> = flows
                .into_iter()
                .map(|(f, runs)| {
                    (
                        f.to_string(),
                        runs.into_iter().map(|(i, r)| (i, r.clone())).collect(),
                    )
                })
                .collect();
            flows.sort_by(|a, b| {
                (sessions[a.1[0].0].first, &a.0).cmp(&(sessions[b.1[0].0].first, &b.0))
            });
            // every session counts, whether or not one of its runs landed on this lot
            let events = sessions
                .iter()
                .map(|s| s.lot_marks.get(lot).copied().unwrap_or(0))
                .sum();
            LotRuns {
                lot: lot.to_string(),
                flows,
                events,
            }
        })
        .collect();
    (grouped, without)
}

/// The sheet file name of each lot (`Err`: the lot does not start with a letter or a digit,
/// the journal's rule, so it cannot name a sheet). `existing` is every file of `runs/` with the
/// `lot:` of its header when it has one.
///
/// A lot keeps its case (`Y2.md`). A lot that already has a sheet (header `lot:` equal to it)
/// keeps that file's name; any other lot takes `<lot>.md`, or `<lot>_2.md`, `_3`... when that
/// name, lower-cased, is already taken: names are compared lower-cased so that no two lots name
/// one file on a case-insensitive disk. Pure: no decision reads the file system.
pub fn assign_names(
    lots: &[&str],
    existing: &[(String, Option<String>)],
) -> BTreeMap<String, Result<String, ()>> {
    let mut names = BTreeMap::new();
    let mut taken: std::collections::BTreeSet<String> = existing
        .iter()
        .filter(|(_, l)| l.is_some())
        .map(|(f, _)| f.to_ascii_lowercase())
        .collect();
    let mut sorted: Vec<&str> = lots.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut files: Vec<&(String, Option<String>)> = existing.iter().collect();
    files.sort();
    let mut pending = Vec::new();
    for lot in sorted {
        if !lot
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        {
            names.insert(lot.to_string(), Err(()));
        } else if let Some((f, _)) = files.iter().find(|(_, l)| l.as_deref() == Some(lot)) {
            names.insert(lot.to_string(), Ok(f.clone()));
        } else {
            pending.push(lot);
        }
    }
    for lot in pending {
        let mut n = 1;
        let name = loop {
            let name = if n == 1 {
                format!("{lot}.md")
            } else {
                format!("{lot}_{n}.md")
            };
            if !taken.contains(&name.to_ascii_lowercase()) {
                break name;
            }
            n += 1;
        };
        taken.insert(name.to_ascii_lowercase());
        names.insert(lot.to_string(), Ok(name));
    }
    names
}

/// Whether `sheet` is `rebuilt` but for `state: final` where `rebuilt` says `state: draft`.
/// `rc19`: the sheet has no `counted: lot`; the `events:` line of both headers and the
/// `counted: lot` line of `rebuilt` are then left out of the comparison. Header lines only:
/// a line of the body or of the free block is always compared.
pub fn final_set_by_hand(sheet: &str, rebuilt: &str, rc19: bool) -> bool {
    fn split(t: &str) -> Option<(&str, &str)> {
        let rest = t.strip_prefix("---\n")?;
        let end = rest.find("\n---\n")?;
        Some(rest.split_at(end))
    }
    let (Some((sh, sb)), Some((rh, rb))) = (split(sheet), split(rebuilt)) else {
        return false;
    };
    if !rh.lines().any(|l| l == "state: draft") {
        return false;
    }
    let keep = |l: &&str| !rc19 || !l.starts_with("events: ");
    let sheet_head: Vec<&str> = sh.lines().filter(keep).collect();
    let rebuilt_head: Vec<&str> = rh
        .lines()
        .filter(keep)
        .filter(|l| !(rc19 && *l == "counted: lot"))
        .map(|l| {
            if l == "state: draft" {
                "state: final"
            } else {
                l
            }
        })
        .collect();
    sheet_head == rebuilt_head && sb == rb
}

/// `final` when the last run of every flow of the lot is finished, else `draft`.
pub fn sheet_state(lot: &LotRuns) -> &'static str {
    let done = lot
        .flows
        .iter()
        .all(|(_, runs)| runs.last().is_some_and(|(_, r)| r.finished));
    if done { "final" } else { "draft" }
}

/// What to put between the markers of the sheet about to be written.
#[derive(Debug, PartialEq, Eq)]
pub enum Free {
    /// No sheet yet: the initial text.
    New,
    /// A sheet of armadai docs: the text between its markers, byte for byte.
    Kept(String),
    /// A sheet written by hand: its old header in a code block, then its whole body.
    Moved(String),
    /// Markers missing, doubled or reversed, or text that would break them: not written.
    Damaged,
}

pub fn free_text(existing: Option<&str>) -> Free {
    let Some(text) = existing else {
        return Free::New;
    };
    let generated =
        read_header(text).is_some_and(|(h, _)| h.generated.as_deref() == Some("armadai"));
    if generated {
        let (starts, ends) = (
            text.matches(FREE_START).count(),
            text.matches(FREE_END).count(),
        );
        return match (text.find(FREE_START), text.find(FREE_END)) {
            (Some(s), Some(e)) if starts == 1 && ends == 1 && s + FREE_START.len() <= e => {
                Free::Kept(text[s + FREE_START.len()..e].to_string())
            }
            _ => Free::Damaged,
        };
    }
    if text.contains("<!-- armadai:free:") {
        return Free::Damaged;
    }
    // shortcut: a header that itself holds a ``` line would end the block early; upgrade
    // when a real header does.
    let mut moved = match armadai_model::split_frontmatter(text) {
        Some((yaml, body, _)) => format!("\n```yaml\n{yaml}```\n\n{body}"),
        None => format!("\n{text}"),
    };
    // the end marker must sit on its own line
    if !moved.ends_with('\n') {
        moved.push('\n');
    }
    Free::Moved(moved)
}

/// The 6-character session ids a sheet cites (`### Session xxxxxx`), outside its free block.
pub fn cited_sessions(text: &str) -> Vec<String> {
    let after = text
        .find(FREE_END)
        .map_or(text, |e| &text[e + FREE_END.len()..]);
    after
        .lines()
        .filter_map(|l| l.strip_prefix("### Session "))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// A lot as a YAML scalar that reads back as the same string (`null` would not).
fn yaml_lot(lot: &str) -> String {
    let back: Option<DocHeader> = armadai_model::yaml::from_str(&format!("lot: {lot}")).ok();
    if back.and_then(|h| h.lot).as_deref() == Some(lot) {
        lot.to_string()
    } else {
        format!("\"{lot}\"")
    }
}

/// The whole sheet. `free` is the text between the markers (`INITIAL_FREE`, or what
/// `free_text` returned). `docs`: (path relative to `docs.dir`, `run` value) of the readable,
/// non-excluded documents; a flow section links those whose `run` is `<flow>#<lot>`.
pub fn render_sheet(
    lot: &LotRuns,
    sessions: &[SessionRuns],
    free: &str,
    docs: &[(String, String)],
    closed: bool,
) -> String {
    let mut out = format!(
        "---\ntype: run\nlot: {}\nstate: {}\ngenerated: armadai\nevents: {}\ncounted: lot\n{}---\n\n# Runs of lot {}\n\n{FREE_START}{free}{FREE_END}\n",
        yaml_lot(&lot.lot),
        if closed { "final" } else { sheet_state(lot) },
        lot.events,
        if closed { "closed: true\n" } else { "" },
        lot.lot
    );
    for (flow, runs) in &lot.flows {
        let last = runs.last().map_or("", |(_, r)| status_word(r));
        out += &format!("\n## {flow}: {last}\n");
        let mut seen: Vec<usize> = Vec::new();
        for (i, run) in runs {
            seen.push(*i);
            let n = seen.iter().filter(|s| *s == i).count();
            let s = &sessions[*i];
            let again = if n > 1 {
                format!(", run {n}")
            } else {
                String::new()
            };
            out += &format!(
                "\n### Session {} ({} to {} UTC){again}\n",
                s.id.chars().take(6).collect::<String>(),
                utc(s.first, WHEN),
                utc(s.last, WHEN)
            );
            out += "\n| Step | Agent | Mark | State | REF |\n|---|---|---|---|---|\n";
            for v in &run.steps {
                let state: Vec<String> =
                    [v.state.clone(), v.note.as_ref().map(|n| format!("({n})"))]
                        .into_iter()
                        .flatten()
                        .collect();
                out += &format!(
                    "| {} | {} | {} | {} | {} |\n",
                    cell(&v.step),
                    cell(&v.agent),
                    v.mark.name(),
                    cell(&state.join(" ")),
                    cell(v.reference.as_deref().unwrap_or(""))
                );
            }
            if !run.loops.is_empty() {
                let links: Vec<String> = (run.loops.iter())
                    .map(|(from, to, n)| format!("{from} → {to} ({n})"))
                    .collect();
                out += &format!("\nLinks taken more than once: {}.\n", links.join(", "));
            }
            if !run.transitions.is_empty() {
                out += "\n| Time (UTC) | From | To | State |\n|---|---|---|---|\n";
                let mut day = None;
                for (ts, from, to, state) in &run.transitions {
                    // the date shows on the first row and whenever the UTC day changes
                    let today = ts / 86_400;
                    let fmt = if day == Some(today) { "%H:%M:%S" } else { WHEN };
                    day = Some(today);
                    out += &format!(
                        "| {} | {} | {} | {} |\n",
                        utc(*ts, fmt),
                        cell(from),
                        cell(to),
                        cell(state.as_deref().unwrap_or(""))
                    );
                }
            }
        }
        let wanted = format!("{flow}#{}", lot.lot);
        let mut linked: Vec<&String> = docs
            .iter()
            .filter(|(_, r)| *r == wanted)
            .map(|(p, _)| p)
            .collect();
        linked.sort();
        if !linked.is_empty() {
            let links: Vec<String> = linked
                .iter()
                .map(|p| format!("[{}]({})", escape_md(p), link_target(&format!("../{p}"))))
                .collect();
            out += &format!("\nDocuments of this run: {}\n", links.join(", "));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flow_status::record::{EventKind, FlowEvent};
    use crate::flow_status::runs::{Mark, StepView, runs};
    use std::path::Path;

    const T0: u64 = 1_797_585_300; // 2026-12-18 09:15:00 UTC

    fn step(
        step: &str,
        agent: &str,
        mark: Mark,
        state: Option<&str>,
        reference: Option<&str>,
    ) -> StepView {
        StepView {
            step: step.into(),
            agent: agent.into(),
            mark,
            state: state.map(Into::into),
            note: None,
            reference: reference.map(Into::into),
        }
    }

    fn run(
        flow: &str,
        lot: Option<&str>,
        steps: Vec<StepView>,
        finished: bool,
        interrupted: bool,
    ) -> Run {
        Run {
            flow: flow.into(),
            lot: lot.map(Into::into),
            steps,
            loops: vec![],
            transitions: vec![],
            finished,
            interrupted,
        }
    }

    /// `marks`: (lot, number of `mark` lines of that lot in the session).
    fn session(
        id: &str,
        first: u64,
        last: u64,
        marks: &[(&str, usize)],
        runs: Vec<Run>,
    ) -> SessionRuns {
        SessionRuns {
            id: id.into(),
            first,
            last,
            lot_marks: marks.iter().map(|(l, n)| (l.to_string(), *n)).collect(),
            runs,
        }
    }

    /// Menu lot: `deliver` runs on two sessions (the second with a loop), `review` on the first.
    fn menu_sessions() -> Vec<SessionRuns> {
        let mut d1 = run(
            "deliver",
            Some("menu"),
            vec![
                step("design", "architect", Mark::Done, Some("done"), None),
                step(
                    "build",
                    "dev",
                    Mark::Done,
                    Some("done"),
                    Some("feature/menu"),
                ),
                {
                    let mut v = step("guard", "qa", Mark::Done, Some("approved"), None);
                    v.note = Some("two nits".into());
                    v
                },
                step("ship", "lead", Mark::Relay, None, None),
            ],
            true,
            false,
        );
        d1.loops = vec![("build".into(), "guard".into(), 2)];
        d1.transitions = vec![
            (
                T0 + 20,
                "design".into(),
                "build".into(),
                Some("done".into()),
            ),
            (T0 + 54_000, "build".into(), "guard".into(), None),
        ];
        let r1 = run(
            "review",
            Some("menu"),
            vec![step(
                "read",
                "analyst",
                Mark::Done,
                Some("approved"),
                Some("pr#7"),
            )],
            true,
            false,
        );
        let d2 = run(
            "deliver",
            Some("menu"),
            vec![step("design", "architect", Mark::Running, None, None)],
            false,
            false,
        );
        vec![
            session("3f2a9c11", T0, T0 + 60_000, &[("menu", 5)], vec![d1, r1]),
            session(
                "b81d40ee",
                T0 + 100_000,
                T0 + 100_500,
                &[("menu", 1)],
                vec![d2],
            ),
        ]
    }

    fn docs() -> Vec<(String, String)> {
        vec![
            ("2026-12-18-menu-plan.md".into(), "deliver#menu".into()),
            ("other.md".into(), "deliver#other".into()),
        ]
    }

    fn menu_sheet() -> String {
        let s = menu_sessions();
        let (lots, _) = group_by_lot(&s);
        render_sheet(&lots[0], &s, INITIAL_FREE, &docs(), false)
    }

    fn golden(name: &str, got: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden/docs")
            .join(name);
        if std::env::var("UPDATE_GOLDEN").is_ok_and(|v| !v.is_empty() && v != "0") {
            std::fs::write(&path, got).unwrap();
        }
        assert_eq!(
            got,
            std::fs::read_to_string(&path).unwrap(),
            "regenerate with UPDATE_GOLDEN=1 if deliberate"
        );
    }

    #[test]
    fn a_sheet_golden() {
        golden("run-sheet.md", &menu_sheet());
    }

    #[test]
    fn two_sessions_are_never_merged() {
        let sheet = menu_sheet();
        assert!(
            sheet.contains("### Session 3f2a9c (2026-12-18 09:15:00 to 2026-12-19 01:55:00 UTC)\n"),
            "{sheet}"
        );
        assert!(
            sheet.contains("### Session b81d40 (2026-12-19 13:01:40 to 2026-12-19 13:10:00 UTC)\n"),
            "{sheet}"
        );
        assert_eq!(sheet.matches("### Session").count(), 3);
        assert_eq!(sheet.matches("| design | architect |").count(), 2);
    }

    #[test]
    fn sessions_are_grouped_not_concatenated() {
        // the grouping keeps each run with the index of its own session
        let s = menu_sessions();
        let (lots, _) = group_by_lot(&s);
        let deliver = &lots[0]
            .flows
            .iter()
            .find(|(f, _)| f == "deliver")
            .unwrap()
            .1;
        assert_eq!(
            deliver.iter().map(|(i, _)| *i).collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn the_last_finished_run_makes_it_final() {
        let interrupted = run("deliver", Some("a1"), vec![], false, true);
        let finished = run("deliver", Some("a1"), vec![], true, false);
        let sheet = |runs: Vec<Run>| {
            let s = vec![session("s1", T0, T0 + 1, &[], runs)];
            sheet_state(&group_by_lot(&s).0[0])
        };
        assert_eq!(sheet(vec![interrupted.clone(), finished.clone()]), "final");
        assert_eq!(sheet(vec![finished, interrupted]), "draft");
    }

    #[test]
    fn an_interrupted_run_makes_the_sheet_draft() {
        let s = vec![session(
            "s1",
            T0,
            T0 + 1,
            &[],
            vec![run("deliver", Some("a1"), vec![], false, true)],
        )];
        let (lots, _) = group_by_lot(&s);
        assert_eq!(sheet_state(&lots[0]), "draft");
        assert!(
            render_sheet(&lots[0], &s, INITIAL_FREE, &[], false)
                .contains("\n## deliver: interrupted\n")
        );
    }

    #[test]
    fn every_flow_must_be_finished_for_final() {
        let s = vec![session(
            "s1",
            T0,
            T0 + 1,
            &[],
            vec![
                run("deliver", Some("a1"), vec![], true, false),
                run("review", Some("a1"), vec![], false, false),
            ],
        )];
        assert_eq!(sheet_state(&group_by_lot(&s).0[0]), "draft");
    }

    #[test]
    fn a_resumed_run_stays_one_block() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join(".armadai");
        std::fs::create_dir_all(a.join("agents")).unwrap();
        std::fs::create_dir_all(a.join("flows")).unwrap();
        std::fs::write(a.join("project.yaml"), "schema_version: 1\n").unwrap();
        for agent in ["architect", "dev"] {
            std::fs::write(
                a.join(format!("agents/{agent}.md")),
                "---\ndescription: d\n---\nB\n",
            )
            .unwrap();
        }
        std::fs::write(
            a.join("flows/deliver.yaml"),
            "steps:\n  design: { agent: architect }\n  build: { agent: dev }\nlinks:\n  - { from: design, to: build }\n",
        )
        .unwrap();
        let project = armadai_model::load_checked(dir.path()).unwrap().0;
        let ev = |ts, event, id: &str, agent: &str| FlowEvent {
            ts,
            event,
            agent_id: id.into(),
            agent_type: agent.into(),
            state: None,
            command: None,
            flow: None,
            step: None,
            lot: None,
            reference: None,
        };
        let events = vec![
            ev(T0, EventKind::Start, "a1", "architect"),
            ev(T0 + 5, EventKind::Stop, "a1", "architect"),
            ev(T0 + 20, EventKind::Start, "b1", "dev"),
            ev(T0 + 30, EventKind::Start, "b1", "dev"), // resumed: same agent id
            ev(T0 + 40, EventKind::Stop, "b1", "dev"),
        ];
        let r = runs(&project, &events);
        let mut marked = r;
        for x in &mut marked {
            x.lot = Some("v1".into());
        }
        assert_eq!(marked.len(), 1, "{marked:?}");
        let s = vec![session("s1", T0, T0 + 40, &[], marked)];
        let (lots, _) = group_by_lot(&s);
        let sheet = render_sheet(&lots[0], &s, INITIAL_FREE, &[], false);
        assert_eq!(sheet.matches("### Session").count(), 1, "{sheet}");
        assert_eq!(
            sheet.matches("| design | architect |").count(),
            1,
            "{sheet}"
        );
    }

    #[test]
    fn two_runs_of_one_flow_in_one_session() {
        let r = |agent: &str| {
            run(
                "deliver",
                Some("a1"),
                vec![step("s", agent, Mark::Done, None, None)],
                true,
                false,
            )
        };
        let s = vec![session(
            "abcdef0123",
            T0,
            T0 + 60,
            &[],
            vec![r("one"), r("two")],
        )];
        let (lots, _) = group_by_lot(&s);
        let sheet = render_sheet(&lots[0], &s, INITIAL_FREE, &[], false);
        let titles: Vec<&str> = sheet.lines().filter(|l| l.starts_with("### ")).collect();
        assert_eq!(
            titles,
            vec![
                "### Session abcdef (2026-12-18 09:15:00 to 2026-12-18 09:16:00 UTC)",
                "### Session abcdef (2026-12-18 09:15:00 to 2026-12-18 09:16:00 UTC), run 2",
            ]
        );
    }

    #[test]
    fn a_coordinator_step_shows_coordinator() {
        let s = vec![session(
            "s1",
            T0,
            T0 + 1,
            &[],
            vec![run(
                "deliver",
                Some("a1"),
                vec![step("plan", "lead", Mark::Relay, None, None)],
                false,
                false,
            )],
        )];
        let sheet = render_sheet(&group_by_lot(&s).0[0], &s, INITIAL_FREE, &[], false);
        assert!(
            sheet
                .lines()
                .any(|l| l == "| plan | lead | coordinator |  |  |"),
            "{sheet}"
        );
    }

    #[test]
    fn runs_without_a_lot_are_counted() {
        let s = vec![session(
            "s1",
            T0,
            T0 + 1,
            &[],
            vec![
                run("deliver", None, vec![], true, false),
                run("review", None, vec![], true, false),
                run("deliver", Some("a1"), vec![], true, false),
            ],
        )];
        let (lots, without) = group_by_lot(&s);
        assert_eq!(without, 2);
        assert_eq!(
            lots.iter().map(|l| l.lot.as_str()).collect::<Vec<_>>(),
            vec!["a1"]
        );
    }

    #[test]
    fn events_count_the_marks_of_the_lot() {
        // one session of 100 lines holds 3 marks of `a1` and 2 of `b2`: the lot counts its own
        let r = |lot: &str| run("deliver", Some(lot), vec![], true, false);
        let s = vec![session(
            "s1",
            T0,
            T0 + 1,
            &[("a1", 3), ("b2", 2)],
            vec![r("a1"), r("b2")],
        )];
        let (lots, _) = group_by_lot(&s);
        assert_eq!(
            lots.iter()
                .map(|l| (l.lot.as_str(), l.events))
                .collect::<Vec<_>>(),
            vec![("a1", 3), ("b2", 2)]
        );
    }

    #[test]
    fn marks_of_a_lot_count_in_every_session() {
        // s2 holds a mark of `a1` but none of its runs landed there: it still counts
        let r = |lot: &str| run("deliver", Some(lot), vec![], true, false);
        let s = vec![
            session("s1", T0, T0 + 1, &[("a1", 2)], vec![r("a1")]),
            session("s2", T0 + 2, T0 + 3, &[("a1", 4), ("b2", 1)], vec![r("b2")]),
        ];
        let (lots, _) = group_by_lot(&s);
        assert_eq!(
            lots.iter()
                .map(|l| (l.lot.as_str(), l.events))
                .collect::<Vec<_>>(),
            vec![("a1", 6), ("b2", 1)]
        );
    }

    #[test]
    fn cited_sessions_skip_the_free_block() {
        let text = format!(
            "---\ntype: run\n---\n\n{FREE_START}\n### Session zzzzzz (x)\n{FREE_END}\n\n## f: finished\n\n### Session aaaaaa (2026-12-18 09:15:00 to 2026-12-18 09:16:00 UTC)\n\n### Session bbbbbb (y), run 2\n"
        );
        assert_eq!(cited_sessions(&text), vec!["aaaaaa", "bbbbbb"]);
    }

    fn names(
        lots: &[&str],
        existing: &[(&str, Option<&str>)],
    ) -> Vec<(String, Result<String, ()>)> {
        let existing: Vec<(String, Option<String>)> = existing
            .iter()
            .map(|(f, l)| (f.to_string(), l.map(String::from)))
            .collect();
        assign_names(lots, &existing).into_iter().collect()
    }

    fn ok(lot: &str, name: &str) -> (String, Result<String, ()>) {
        (lot.to_string(), Ok(name.to_string()))
    }

    #[test]
    fn names_keep_the_case_and_suffix_collisions() {
        assert_eq!(
            names(&["y2", "Y2", "v1.2-a", "-x"], &[]),
            vec![
                ("-x".to_string(), Err(())),
                ok("Y2", "Y2.md"),
                ok("v1.2-a", "v1.2-a.md"),
                ok("y2", "y2_2.md"),
            ]
        );
    }

    #[test]
    fn an_existing_sheet_keeps_its_name() {
        assert_eq!(
            names(&["Y2"], &[("y2.md", Some("Y2"))]),
            vec![ok("Y2", "y2.md")]
        );
    }

    #[test]
    fn a_name_taken_by_another_lot_in_another_case() {
        assert_eq!(
            names(&["Y2"], &[("y2.md", Some("y2"))]),
            vec![ok("Y2", "Y2_2.md")]
        );
    }

    const GENERATED: &str = "---\ntype: run\nlot: a1\nstate: draft\ngenerated: armadai\nevents: 3\n---\n\n# Runs of lot a1\n\n<!-- armadai:free:start -->\nmine\n<!-- armadai:free:end -->\n\n## deliver: finished\n";

    #[test]
    fn free_text_cases() {
        assert_eq!(free_text(None), Free::New);
        assert_eq!(free_text(Some(GENERATED)), Free::Kept("\nmine\n".into()));
        // markers reversed, doubled, missing: damaged
        let swapped = GENERATED
            .replace(FREE_START, "@@")
            .replace(FREE_END, FREE_START)
            .replace("@@", FREE_END);
        assert_eq!(free_text(Some(&swapped)), Free::Damaged);
        let doubled = format!("{GENERATED}{FREE_START}\nx\n{FREE_END}\n");
        assert_eq!(free_text(Some(&doubled)), Free::Damaged);
        let missing = GENERATED.replace(FREE_END, "");
        assert_eq!(free_text(Some(&missing)), Free::Damaged);
        // hand-written: old header kept in a code block, whole body after it
        let hand = "---\ntype: run\nlot: a1\nstate: draft\n---\n\n# My notes\n\nline 2\n";
        assert_eq!(
            free_text(Some(hand)),
            Free::Moved(
                "\n```yaml\ntype: run\nlot: a1\nstate: draft\n```\n\n\n# My notes\n\nline 2\n"
                    .into()
            )
        );
        // hand-written without a header: the whole text
        assert_eq!(
            free_text(Some("just notes\n")),
            Free::Moved("\njust notes\n".into())
        );
        // hand-written text that already holds a marker would be lost on the next run
        let tricky = "---\ntype: run\n---\n<!-- armadai:free:start -->\n";
        assert_eq!(free_text(Some(tricky)), Free::Damaged);
    }

    #[test]
    fn a_blank_line_follows_the_moved_header() {
        assert_eq!(
            free_text(Some("---\ntype: run\nlot: a1\nstate: draft\n---\n# Old\n")),
            Free::Moved("\n```yaml\ntype: run\nlot: a1\nstate: draft\n```\n\n# Old\n".into())
        );
    }

    #[test]
    fn a_moved_sheet_is_not_moved_twice() {
        let Free::Moved(t) = free_text(Some(
            "---\ntype: run\nlot: menu\nstate: draft\n---\n# Old\n",
        )) else {
            panic!("expected Moved");
        };
        let s = menu_sessions();
        let (lots, _) = group_by_lot(&s);
        let sheet = render_sheet(&lots[0], &s, &t, &[], false);
        assert_eq!(free_text(Some(&sheet)), Free::Kept(t));
    }

    #[test]
    fn the_sheet_header_passes_check_doc() {
        let sheet = menu_sheet();
        let d = armadai_model::check_doc(Path::new("docs/team/runs/menu.md"), "menu.md", &sheet);
        assert!(d.is_empty(), "{d:?}");
        assert!(sheet.contains("\nlot: menu\n"), "plain lots stay unquoted");
        // lots a YAML reader could take for another type read back as written
        for lot in [
            "12", "1.2", "true", "null", "Null", "NULL", "no", "1e3", "0x1f",
        ] {
            let s = vec![session(
                "s1",
                T0,
                T0 + 1,
                &[],
                vec![run("deliver", Some(lot), vec![], true, false)],
            )];
            let sheet = render_sheet(&group_by_lot(&s).0[0], &s, INITIAL_FREE, &[], false);
            let d = armadai_model::check_doc(Path::new("docs/team/runs/x.md"), "x.md", &sheet);
            assert!(d.is_empty(), "{lot}: {d:?}");
            assert_eq!(
                crate::docs::read_header(&sheet).unwrap().0.lot.as_deref(),
                Some(lot),
                "{lot}"
            );
        }
    }

    #[test]
    fn a_hand_body_is_moved_whole() {
        let hand = "---\ntype: run\n---\n\n\n  indented\n\n\n";
        assert_eq!(
            free_text(Some(hand)),
            Free::Moved("\n```yaml\ntype: run\n```\n\n\n\n  indented\n\n\n".into())
        );
        assert_eq!(
            free_text(Some("\n\nraw\n\n")),
            Free::Moved("\n\n\nraw\n\n".into())
        );
    }

    #[test]
    fn a_doc_link_with_a_space_or_a_parenthesis_uses_chevrons() {
        let s = menu_sessions();
        let (lots, _) = group_by_lot(&s);
        let docs = vec![
            ("my plan.md".to_string(), "deliver#menu".to_string()),
            ("plan (v2).md".to_string(), "deliver#menu".to_string()),
        ];
        let sheet = render_sheet(&lots[0], &s, INITIAL_FREE, &docs, false);
        assert!(
            sheet.contains("Documents of this run: [my plan.md](<../my plan.md>), [plan (v2).md](<../plan (v2).md>)\n"),
            "{sheet}"
        );
    }

    #[test]
    fn render_sheet_is_stable() {
        let a = menu_sheet();
        assert_eq!(a, menu_sheet());
        // only the fixtures' own timestamps carry a year
        let years = a.matches("2026-").count() + a.matches("2025-").count();
        assert_eq!(years, a.matches("2026-12-").count());
        assert!(!a.contains("generated: 20"));
    }

    #[test]
    fn a_hand_sheet_without_a_final_newline_gets_the_marker_on_its_own_line() {
        let Free::Moved(t) = free_text(Some("---\ntype: run\nlot: menu\n---\nlast line")) else {
            panic!("expected Moved");
        };
        assert!(t.ends_with("last line\n"), "{t:?}");
        let s = menu_sessions();
        let (lots, _) = group_by_lot(&s);
        let sheet = render_sheet(&lots[0], &s, &t, &[], false);
        assert!(
            sheet.contains("last line\n<!-- armadai:free:end -->\n"),
            "{sheet}"
        );
        assert_eq!(free_text(Some(&sheet)), Free::Kept(t));
        let Free::Moved(t) = free_text(Some("raw")) else {
            panic!("expected Moved");
        };
        assert_eq!(t, "\nraw\n");
    }

    #[test]
    fn a_doc_link_text_escapes_brackets() {
        let s = menu_sessions();
        let (lots, _) = group_by_lot(&s);
        let docs = vec![("a]b<c.md".to_string(), "deliver#menu".to_string())];
        let sheet = render_sheet(&lots[0], &s, INITIAL_FREE, &docs, false);
        assert!(
            sheet.contains("Documents of this run: [a\\]b\\<c.md](<../a]b\\<c.md>)\n"),
            "{sheet}"
        );
    }

    #[test]
    fn final_set_by_hand_cases() {
        let sheet = |state: &str, events: u32, counted: bool, free: &str| {
            format!(
                "---\ntype: run\nlot: menu\nstate: {state}\ngenerated: armadai\nevents: {events}\n{}---\n\n# Runs\n\n{free}\n",
                if counted { "counted: lot\n" } else { "" }
            )
        };
        // counted sheet: the state alone differs
        assert!(final_set_by_hand(
            &sheet("final", 5, true, "x"),
            &sheet("draft", 5, true, "x"),
            false
        ));
        // counted sheet: one more event moved since
        assert!(!final_set_by_hand(
            &sheet("final", 4, true, "x"),
            &sheet("draft", 5, true, "x"),
            false
        ));
        // rc.19 sheet: events and the counted line are left out
        assert!(final_set_by_hand(
            &sheet("final", 12568, false, "x"),
            &sheet("draft", 4, true, "x"),
            true
        ));
        // rc.19 sheet: a body line differs
        assert!(!final_set_by_hand(
            &sheet("final", 12568, false, "x"),
            &sheet("draft", 4, true, "y"),
            true
        ));
        // rc.19 sheet: an `events:` line of the free block is compared
        assert!(!final_set_by_hand(
            &sheet("final", 12568, false, "events: 9"),
            &sheet("draft", 4, true, "events: 7"),
            true
        ));
        // armadai would infer final itself: nothing was set by hand
        assert!(!final_set_by_hand(
            &sheet("final", 5, true, "x"),
            &sheet("final", 5, true, "x"),
            false
        ));
    }
}
