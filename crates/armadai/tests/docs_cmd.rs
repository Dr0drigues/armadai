//! `armadai docs`: the run sheets rebuilt from the session records, and the index of the team
//! documents. Black box (the real binary, no terminal, so every question is "no terminal"):
//! the questions themselves are unit tests of `cli::docs`.

use std::path::{Path, PathBuf};

use assert_cmd::Command;

const DELIVER: &str = "steps:\n  design: { agent: architect }\n  build: { agent: dev }\n  guard: { agent: qa, states: [approved, rejected] }\nlinks:\n  - { from: design, to: build }\n  - { from: build, to: guard }\n  - { from: guard, to: build, when: rejected }\n";
const SHIP: &str = "steps:\n  release: { agent: rel }\n";

/// 2026-12-18 09:15:00 UTC
const T0: u64 = 1_797_585_300;

const SHEET: &str = "docs/team/runs/menu.md";
const INDEX: &str = "docs/team/INDEX.md";
const NO_TERMINAL_INDEX: &str = "docs: index INDEX.md: not-written (INDEX.md exists and was not written by armadai docs; --confirm-docs replaces it, or exclude it with docs.exclude)";
const NO_RECORD: &str =
    "docs: no recording found under .armadai/state/claude: run sheets are not written or checked\n";
const FREE_NOTE: &str =
    "Notes of the team: kept as written when `armadai docs` regenerates this sheet.";

struct Env {
    dir: tempfile::TempDir,
}

struct Out {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Env {
    fn with(manifest: &str) -> Env {
        let dir = tempfile::tempdir().unwrap();
        let env = Env { dir };
        std::fs::create_dir_all(env.root().join(".git")).unwrap();
        std::fs::create_dir_all(env.dir.path().join("config")).unwrap();
        env.write(".armadai/project.yaml", manifest);
        for a in ["architect", "dev", "qa", "rel"] {
            env.write(
                &format!(".armadai/agents/{a}.md"),
                "---\ndescription: d\ndocs: write\n---\nB\n",
            );
        }
        env.write(".armadai/flows/deliver.yaml", DELIVER);
        env.write(".armadai/flows/ship.yaml", SHIP);
        env
    }

    /// A project with `docs: {}`.
    fn new() -> Env {
        Env::with("schema_version: 1\ndocs: {}\n")
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap()
    }

    fn exists(&self, rel: &str) -> bool {
        self.root().join(rel).symlink_metadata().is_ok()
    }

    /// A session log made of the given JSON lines.
    fn log(&self, session: &str, text: &str) {
        self.write(&format!(".armadai/state/claude/{session}.jsonl"), text);
    }

    /// `armadai docs <args>` from `cwd`, isolated.
    fn run_in(&self, cwd: &Path, args: &[&str]) -> Out {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(cwd)
            .env("ARMADAI_CONFIG_DIR", self.dir.path().join("config"))
            .env("CLAUDE_CONFIG_DIR", self.dir.path().join("claude"))
            .env("HOME", self.dir.path())
            .env("NO_COLOR", "1")
            .args(args)
            .timeout(std::time::Duration::from_secs(20))
            .output()
            .unwrap();
        Out {
            code: out.status.code(),
            out: String::from_utf8_lossy(&out.stdout).into_owned(),
            err: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn docs(&self, args: &[&str]) -> Out {
        let mut a = vec!["docs"];
        a.extend_from_slice(args);
        self.run_in(&self.root(), &a)
    }
}

/// One delegation: a marker, then the sub-agent's start and stop (3 events).
fn step(t: u64, flow: &str, step: &str, lot: Option<&str>, agent: &str, id: &str) -> String {
    step_with(t, flow, step, lot, agent, id, None, None)
}

#[allow(clippy::too_many_arguments)]
fn step_with(
    t: u64,
    flow: &str,
    step: &str,
    lot: Option<&str>,
    agent: &str,
    id: &str,
    state: Option<&str>,
    reference: Option<&str>,
) -> String {
    let mut mark = serde_json::json!({"ts": t, "event": "mark", "agent_type": agent,
        "flow": flow, "step": step});
    if let Some(l) = lot {
        mark["lot"] = l.into();
    }
    let start = serde_json::json!({"ts": t + 1, "event": "start", "agent_id": id,
        "agent_type": agent});
    let stop = serde_json::json!({"ts": t + 30, "event": "stop", "agent_id": id,
        "agent_type": agent, "state": state, "ref": reference});
    format!("{mark}\n{start}\n{stop}\n")
}

/// An unmarked run: only a start and a stop (2 events).
fn unmarked(t: u64, agent: &str, id: &str) -> String {
    let start = serde_json::json!({"ts": t, "event": "start", "agent_id": id, "agent_type": agent});
    let stop =
        serde_json::json!({"ts": t + 30, "event": "stop", "agent_id": id, "agent_type": agent});
    format!("{start}\n{stop}\n")
}

/// Lot `menu`: two flows, three runs, two sessions, 5 `mark` lines (4 + 1).
fn menu(env: &Env) {
    let mut s1 = step(T0, "deliver", "design", Some("menu"), "architect", "a1");
    s1 += &step_with(
        T0 + 40,
        "deliver",
        "build",
        Some("menu"),
        "dev",
        "b1",
        None,
        Some("feature/menu"),
    );
    s1 += &step_with(
        T0 + 100,
        "deliver",
        "guard",
        Some("menu"),
        "qa",
        "c1",
        Some("approved"),
        None,
    );
    s1 += &step(T0 + 200, "ship", "release", Some("menu"), "rel", "d1");
    env.log("3f2a9c11", &s1);
    // a line that is no event: read as nothing, and not counted
    let s2 = step(
        T0 + 7200,
        "deliver",
        "design",
        Some("menu"),
        "architect",
        "e1",
    ) + "not json\n";
    env.log("b81d40aa", &s2);
}

const MENU_SHEET: &str = "---
type: run
lot: menu
state: draft
generated: armadai
events: 5
counted: lot
---

# Runs of lot menu

<!-- armadai:free:start -->
Notes of the team: kept as written when `armadai docs` regenerates this sheet.
<!-- armadai:free:end -->

## deliver: in progress

### Session 3f2a9c (2026-12-18 09:15:00 to 2026-12-18 09:18:50 UTC)

| Step | Agent | Mark | State | REF |
|---|---|---|---|---|
| design | architect | done | done |  |
| build | dev | done | done | feature/menu |
| guard | qa | done | approved |  |

| Time (UTC) | From | To | State |
|---|---|---|---|
| 2026-12-18 09:15:41 | design | build | done |
| 09:16:41 | build | guard | done |

### Session b81d40 (2026-12-18 11:15:00 to 2026-12-18 11:15:30 UTC)

| Step | Agent | Mark | State | REF |
|---|---|---|---|---|
| design | architect | done | done |  |
| build | dev | pending |  |  |
| guard | qa | pending |  |  |

## ship: finished

### Session 3f2a9c (2026-12-18 09:15:00 to 2026-12-18 09:18:50 UTC)

| Step | Agent | Mark | State | REF |
|---|---|---|---|---|
| release | rel | done | done |  |
";

// ---------------------------------------------------------------------------------------------
// refusals

#[test]
fn without_docs_it_refuses_and_writes_nothing() {
    let env = Env::with("schema_version: 1\n");
    menu(&env);
    let o = env.docs(&[]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "",
            "Error: armadai docs needs a docs block in .armadai/project.yaml (docs: {} turns it on)\n"
        )
    );
    assert!(!env.exists("docs"));
}

#[test]
fn an_invalid_project_exits_1_like_link() {
    let env = Env::with("schema_version: 1\ndocs: {}\ncoordinator: nobody\n");
    let o = env.docs(&[]);
    assert_eq!((o.code, o.out.as_str()), (Some(1), ""));
    assert!(
        o.err
            .ends_with("Error: the project is invalid; nothing was written\n"),
        "{}",
        o.err
    );
    assert!(!env.exists("docs"));
}

// ---------------------------------------------------------------------------------------------
// run sheets

#[test]
fn it_writes_the_sheet_of_a_marked_lot() {
    let env = Env::new();
    menu(&env);
    let o = env.docs(&[]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(0),
            "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)\n\
             docs: index INDEX.md: written (1 document)\n",
            ""
        )
    );
    assert_eq!(env.read(SHEET), MENU_SHEET);
}

#[test]
fn a_second_run_is_up_to_date_and_keeps_the_free_block() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    let noted = env
        .read(SHEET)
        .replace(FREE_NOTE, "my own notes\nsecond line");
    env.write(SHEET, &noted);
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/menu.md: up-to-date\ndocs: index INDEX.md: up-to-date\n"
    );
    assert_eq!(env.read(SHEET), noted);
    // a new event changes the sheet; the free block comes back as written
    env.log(
        "c0ffee00",
        &step(T0 + 9000, "ship", "release", Some("menu"), "rel", "f1"),
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/menu.md: written (2 flows, 4 runs, 6 events)\n\
         docs: index INDEX.md: up-to-date\n"
    );
    let text = env.read(SHEET);
    assert!(
        text.contains(
            "<!-- armadai:free:start -->\nmy own notes\nsecond line\n<!-- armadai:free:end -->"
        ),
        "{text}"
    );
    assert!(text.contains("events: 6\n"), "{text}");
}

#[test]
fn two_sessions_are_never_merged_by_the_command() {
    let env = Env::new();
    // the same flow and lot in two sessions: two blocks, each with its own steps
    env.log(
        "aaaaaa11",
        &step(T0, "deliver", "design", Some("menu"), "architect", "a1"),
    );
    env.log(
        "bbbbbb22",
        &step(T0 + 500, "deliver", "build", Some("menu"), "dev", "b1"),
    );
    env.docs(&[]);
    let text = env.read(SHEET);
    assert_eq!(text.matches("### Session ").count(), 2, "{text}");
    assert!(
        text.contains("### Session aaaaaa (2026-12-18 09:15:00 to 2026-12-18 09:15:30 UTC)\n\n| Step | Agent | Mark | State | REF |\n|---|---|---|---|---|\n| design | architect | done | done |  |\n| build | dev | pending |"),
        "{text}"
    );
    assert!(
        text.contains("### Session bbbbbb (2026-12-18 09:23:20 to 2026-12-18 09:23:50 UTC)\n\n| Step | Agent | Mark | State | REF |\n|---|---|---|---|---|\n| design | architect | pending |"),
        "{text}"
    );
}

#[test]
fn a_hand_written_sheet_is_moved_once() {
    let env = Env::new();
    menu(&env);
    env.write(
        SHEET,
        "---\ntype: run\nlot: menu\nstate: draft\n---\n\n# Old sheet\n\nwritten by hand\n",
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (hand-written text moved into the free block)"
    );
    let text = env.read(SHEET);
    let want = "<!-- armadai:free:start -->\n```yaml\ntype: run\nlot: menu\nstate: draft\n```\n\n\n# Old sheet\n\nwritten by hand\n<!-- armadai:free:end -->";
    assert!(text.contains(want), "{text}");
    assert!(text.starts_with(
        "---\ntype: run\nlot: menu\nstate: draft\ngenerated: armadai\nevents: 5\ncounted: lot\n---\n"
    ));
    // the second run keeps it as it is, and does not move it again
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: up-to-date"
    );
    assert_eq!(env.read(SHEET), text);
}

#[test]
fn the_events_guard() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    // a sheet that rests on more events than the records of this machine hold
    let rich = env
        .read(SHEET)
        .replace("events: 5\n", "events: 142\n")
        .replace(FREE_NOTE, "kept notes");
    env.write(SHEET, &rich);
    let o = env.docs(&[]);
    assert_eq!(
        (o.code, o.out.lines().next().unwrap()),
        (
            Some(0),
            "docs: run sheet runs/menu.md: kept (local records hold 5 events, the sheet rests on 142; --force to replace it)"
        )
    );
    assert_eq!(env.read(SHEET), rich);
    // a kept sheet is no difference for --check
    let o = env.docs(&["--check"]);
    assert_eq!((o.code, o.err.as_str()), (Some(0), ""));
    // --force replaces it, the free block stays
    let o = env.docs(&["--force"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
    );
    let text = env.read(SHEET);
    assert_eq!(text, MENU_SHEET.replace(FREE_NOTE, "kept notes"));
    // equal counts are no guard (the sheet is up to date)
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: up-to-date"
    );
}

#[test]
fn an_equal_events_count_still_rewrites_the_sheet() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    // a start without a `mark` line: `events` stays 5 but the sheet changes (a 4th run), so the
    // guard must not keep it on equality
    let start = serde_json::json!({"ts": T0 + 300, "event": "start", "agent_id": "d1",
        "agent_type": "rel"});
    let log = ".armadai/state/claude/3f2a9c11.jsonl";
    env.write(log, &format!("{}{start}\n", env.read(log)));
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 4 runs, 5 events)"
    );
    assert!(env.read(SHEET).contains("events: 5\n"));
}

/// A sheet as rc.19 wrote it: no `counted`, `events` is the session total (12568), citing
/// sessions `3f2a9c` and `b81d40`.
fn rc19_sheet() -> String {
    MENU_SHEET
        .replace("events: 5\ncounted: lot\n", "events: 12568\n")
        .replace(FREE_NOTE, "rc19 notes")
}

#[test]
fn an_rc19_sheet_is_replaced_once() {
    let env = Env::new();
    menu(&env);
    env.write(SHEET, &rc19_sheet());
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (events now count the lot's own events)"
    );
    assert_eq!(env.read(SHEET), MENU_SHEET.replace(FREE_NOTE, "rc19 notes"));
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: up-to-date"
    );
}

#[test]
fn an_rc19_sheet_from_another_machine_is_kept() {
    let env = Env::new();
    menu(&env);
    // cites a session this machine has no log for
    let theirs = rc19_sheet().replace("### Session b81d40", "### Session 9e9e9e");
    env.write(SHEET, &theirs);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: kept (sheet written by rc.19 from sessions this machine does not have; --force to replace it)"
    );
    assert_eq!(env.read(SHEET), theirs);
    let o = env.docs(&["--force"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (events now count the lot's own events)"
    );
    assert_eq!(env.read(SHEET), MENU_SHEET.replace(FREE_NOTE, "rc19 notes"));
}

#[test]
fn a_sheet_without_a_local_record_of_its_lot_is_kept() {
    let env = Env::new();
    menu(&env);
    let other = MENU_SHEET
        .replace("lot: menu", "lot: gone")
        .replace("lot menu", "lot gone");
    env.write("docs/team/runs/gone.md", &other);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().collect::<Vec<_>>()[..2],
        [
            "docs: run sheet runs/gone.md: kept (no local record of this lot)",
            "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)",
        ]
    );
    assert_eq!(env.read("docs/team/runs/gone.md"), other);
}

#[test]
fn damaged_markers_are_not_written() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    let good = env.read(SHEET);
    let end = "<!-- armadai:free:end -->";
    let start = "<!-- armadai:free:start -->";
    let damaged = [
        good.replace(&format!("{start}\n"), ""),
        good.replace(&format!("{end}\n"), ""),
        good.replace(start, "@@")
            .replace(end, start)
            .replace("@@", end),
        good.replace(start, &format!("{start}\n{start}")),
    ];
    for text in damaged {
        env.write(SHEET, &text);
        // a new event so that the sheet would change
        env.log(
            "c0ffee00",
            &step(T0 + 9000, "ship", "release", Some("menu"), "rel", "f1"),
        );
        let o = env.docs(&[]);
        assert_eq!(
            o.out.lines().next().unwrap(),
            "docs: run sheet runs/menu.md: not-written (the free block markers are missing; restore them or delete the sheet)"
        );
        assert_eq!(env.read(SHEET), text);
        std::fs::remove_file(env.root().join(".armadai/state/claude/c0ffee00.jsonl")).unwrap();
    }
}

#[test]
fn sheetless_lot_lines_sort_on_the_lot_name() {
    let env = Env::new();
    let mut log = step(T0, "deliver", "design", Some("-a"), "architect", "a1");
    log += &step(
        T0 + 100,
        "deliver",
        "design",
        Some("-a-b"),
        "architect",
        "a2",
    );
    env.log("s1", &log);
    let o = env.docs(&[]);
    let lots: Vec<&str> = o
        .out
        .lines()
        .filter_map(|l| l.strip_prefix("docs: run sheet for lot "))
        .map(|l| l.split(':').next().unwrap())
        .collect();
    assert_eq!(lots, ["-a", "-a-b"]);
}

#[test]
fn lots_that_cannot_name_a_sheet_get_none() {
    let env = Env::new();
    let mut log = step(T0, "deliver", "design", Some("-x"), "architect", "a1");
    log += &step(T0 + 100, "deliver", "design", Some(".y"), "architect", "a2");
    env.log("s1", &log);
    // --check: the sheetless lots are a difference of their own, the file count is unchanged
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.err.as_str()),
        (
            Some(1),
            "docs: 1 file is different or missing (run armadai docs to write it)\n\
             docs: 2 lots have no sheet\n"
        )
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet for lot -x: not-written (a lot must start with a letter or a digit to name a sheet)\n\
         docs: run sheet for lot .y: not-written (a lot must start with a letter or a digit to name a sheet)\n\
         docs: index INDEX.md: written (0 documents)\n\
         docs: 2 lots have no sheet (a lot must start with a letter or a digit to name a sheet)\n"
    );
    assert!(!env.exists("docs/team/runs"));
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.err.as_str()),
        (Some(1), "docs: 2 lots have no sheet\n")
    );
}

#[test]
fn one_lot_without_a_sheet_is_counted_in_the_singular() {
    let env = Env::new();
    env.log(
        "s1",
        &step(T0, "deliver", "design", Some("-x"), "architect", "a1"),
    );
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.err.as_str()),
        (
            Some(1),
            "docs: 1 file is different or missing (run armadai docs to write it)\n\
             docs: 1 lot has no sheet\n"
        )
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().last().unwrap(),
        "docs: 1 lot has no sheet (a lot must start with a letter or a digit to name a sheet)"
    );
}

#[test]
fn a_file_that_is_not_a_run_sheet_does_not_own_a_lot() {
    let env = Env::new();
    env.log(
        "s1",
        &step(T0, "deliver", "design", Some("a"), "architect", "a1"),
    );
    let hand = "---\ntype: deliverable\nlot: a\nstate: final\n---\n\n# Hand written\n";
    env.write("docs/team/runs/notes.md", hand);
    let o = env.docs(&[]);
    assert!(
        o.out.contains("docs: run sheet runs/a.md: written ("),
        "{}",
        o.out
    );
    assert_eq!(env.read("docs/team/runs/notes.md"), hand);
}

#[test]
fn two_lots_in_two_cases_get_two_sheets() {
    let env = Env::new();
    let mut log = step(T0, "deliver", "design", Some("Y2"), "architect", "a1");
    log += &step(T0 + 100, "deliver", "design", Some("y2"), "architect", "a2");
    env.log("s1", &log);
    let o = env.docs(&[]);
    assert!(
        o.out.contains("docs: run sheet runs/Y2.md: written ("),
        "{}",
        o.out
    );
    assert!(
        o.out.contains("docs: run sheet runs/y2_2.md: written ("),
        "{}",
        o.out
    );
    assert!(!o.out.contains("not-written"), "{}", o.out);
    assert!(env.read("docs/team/runs/Y2.md").contains("lot: Y2\n"));
    assert!(env.read("docs/team/runs/y2_2.md").contains("lot: y2\n"));
}

const ARCHIVED: &str =
    "---\ntype: run\nlot: menu\nstate: final\ngenerated: armadai\n---\n\n# Runs of lot menu\n";

#[test]
fn an_archived_sheet_is_kept_and_listed() {
    let env = Env::new();
    menu(&env);
    // the file name may be in another case than the lot; only the header counts
    env.write("docs/team/runs/archive/MENU.md", ARCHIVED);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/archive/MENU.md: kept (archived)"
    );
    assert!(!env.exists(SHEET), "{}", o.out);
    assert_eq!(env.read("docs/team/runs/archive/MENU.md"), ARCHIVED);
    let index = env.read("docs/team/INDEX.md");
    assert!(
        index.contains("\n## Archived runs\n\n- [runs/archive/MENU.md](runs/archive/MENU.md)"),
        "{index}"
    );
    assert!(!index.contains("## Runs\n"), "{index}");
}

#[test]
fn force_leaves_an_archived_sheet_alone() {
    let env = Env::new();
    menu(&env);
    env.write("docs/team/runs/archive/menu.md", ARCHIVED);
    let o = env.docs(&["--force"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/archive/menu.md: kept (archived)"
    );
    assert!(!env.exists(SHEET), "{}", o.out);
    assert_eq!(env.read("docs/team/runs/archive/menu.md"), ARCHIVED);
}

#[test]
fn only_the_lot_written_in_the_header_is_archived() {
    let env = Env::new();
    let mut log = step(T0, "deliver", "design", Some("Y2"), "architect", "a1");
    log += &step(T0 + 100, "deliver", "design", Some("y2"), "architect", "a2");
    env.log("s1", &log);
    env.write(
        "docs/team/runs/archive/Y2.md",
        &ARCHIVED.replace("menu", "Y2"),
    );
    let o = env.docs(&[]);
    let archived = "docs: run sheet runs/archive/Y2.md: kept (archived)";
    assert_eq!(
        o.out.lines().filter(|l| *l == archived).count(),
        1,
        "{}",
        o.out
    );
    assert!(
        o.out.contains("docs: run sheet runs/y2.md: written ("),
        "{}",
        o.out
    );
    assert!(env.read("docs/team/runs/y2.md").contains("lot: y2\n"));
}

#[test]
fn a_sheet_of_an_archived_lot_in_runs_names_the_archive() {
    let env = Env::new();
    menu(&env);
    env.write("docs/team/runs/archive/MENU.md", ARCHIVED);
    env.write(SHEET, MENU_SHEET);
    let o = env.docs(&[]);
    assert!(
        o.out.lines().any(|l| l
            == "docs: run sheet runs/menu.md: kept (lot menu already has its sheet runs/archive/MENU.md)"),
        "{}",
        o.out
    );
    assert_eq!(env.read(SHEET), MENU_SHEET);
}

#[test]
fn a_second_file_claiming_a_lot_is_kept() {
    let env = Env::new();
    env.log(
        "s1",
        &step(T0, "deliver", "design", Some("Y2"), "architect", "a1"),
    );
    let sheet = "---\ntype: run\nlot: Y2\nstate: draft\ngenerated: armadai\nevents: 1\ncounted: lot\n---\n\n# Runs of lot Y2\n";
    env.write("docs/team/runs/a.md", sheet);
    env.write("docs/team/runs/b.md", sheet);
    let o = env.docs(&[]);
    assert!(
        o.out.lines().any(
            |l| l == "docs: run sheet runs/b.md: kept (lot Y2 already has its sheet runs/a.md)"
        ),
        "{}",
        o.out
    );
    assert!(env.read("docs/team/runs/b.md") == sheet, "b.md was touched");
}

#[test]
fn runs_without_a_lot_are_reported() {
    let env = Env::new();
    env.log("s1", &unmarked(T0, "architect", "a1"));
    env.log("s2", &unmarked(T0 + 500, "architect", "a2"));
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: index INDEX.md: written (0 documents)\n\
         docs: 2 runs have no lot and are left out of the run sheets (start delegations with [flow/step#lot])\n"
    );
    env.log("s2", "");
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: index INDEX.md: up-to-date\n\
         docs: 1 run has no lot and is left out of the run sheets (start delegations with [flow/step#lot])\n"
    );
}

// ---------------------------------------------------------------------------------------------
// the index

const PLAN_DOC: &str = "---\ntype: deliverable\nkind: plan\ndate: 2026-12-18\nlot: menu\nstate: final\nrun: deliver#menu\n---\n\n# Plan of the menu\n";
const SPEC_DOC: &str = "---\ntype: deliverable\nkind: analysis\nstate: draft\n---\n\n# Analysis\n";
const BARE_DOC: &str = "---\ntype: deliverable\nstate: final\n---\nno title here\n";

fn documents(env: &Env) {
    env.write("docs/team/2026-12-18-menu-plan.md", PLAN_DOC);
    env.write("docs/team/analysis.md", SPEC_DOC);
    env.write("docs/team/bare.md", BARE_DOC);
    env.write(
        "docs/team/team.md",
        "---\ntype: team\nstate: final\n---\n\n# The team\n",
    );
    env.write("docs/team/old/skipped.md", PLAN_DOC);
    env.write("docs/team/noheader.md", "nothing\n");
}

const INDEX_WITH_DOCS: &str = "---
type: index
state: final
generated: armadai
---

# Index

## Deliverables

### analysis

- [analysis.md](analysis.md): Analysis (draft)

### plan

- [2026-12-18-menu-plan.md](2026-12-18-menu-plan.md): Plan of the menu (2026-12-18, lot menu, final)

### (no kind)

- [bare.md](bare.md): bare.md (final)

## Runs

- [runs/menu.md](runs/menu.md): Runs of lot menu (lot menu, draft)

## Team

- [team.md](team.md): The team (final)
";

#[test]
fn the_index_is_written_and_stable() {
    let env = Env::with("schema_version: 1\ndocs: { exclude: [old] }\n");
    menu(&env);
    documents(&env);
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)\n\
         docs: index INDEX.md: written (5 documents)\n\
         docs: 1 document has no readable header and is not indexed (armadai validate lists them)\n"
    );
    assert_eq!(env.read(INDEX), INDEX_WITH_DOCS);
    // the sheet links the deliverable whose `run` names this flow and lot
    assert!(
        env.read(SHEET).contains(
            "\nDocuments of this run: [2026-12-18-menu-plan.md](../2026-12-18-menu-plan.md)\n"
        ),
        "{}",
        env.read(SHEET)
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/menu.md: up-to-date\n\
         docs: index INDEX.md: up-to-date\n\
         docs: 1 document has no readable header and is not indexed (armadai validate lists them)\n"
    );
    // a new document: the count is the documents listed, the index among the files never one
    env.write("docs/team/extra.md", SPEC_DOC);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().nth(1).unwrap(),
        "docs: index INDEX.md: written (6 documents)"
    );
}

#[test]
fn excluded_generated_files_are_still_written() {
    let env = Env::with("schema_version: 1\ndocs: { exclude: [INDEX.md, runs] }\n");
    menu(&env);
    env.write("docs/team/analysis.md", SPEC_DOC);
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)\n\
         docs: index INDEX.md: written (1 document)\n"
    );
    let index = env.read(INDEX);
    assert!(index.contains("- [analysis.md](analysis.md): Analysis (draft)\n"));
    assert!(!index.contains("runs/menu.md"), "{index}");
    assert!(!index.contains("INDEX.md"), "{index}");
    assert!(env.exists(SHEET));
}

#[test]
fn a_foreign_index_is_not_replaced_without_consent() {
    let env = Env::new();
    env.write(INDEX, "# my own index\n");
    let o = env.docs(&[]);
    assert_eq!(
        (o.code, o.out.as_str()),
        (
            Some(0),
            format!("{NO_RECORD}{NO_TERMINAL_INDEX}\n").as_str()
        )
    );
    assert_eq!(env.read(INDEX), "# my own index\n");
    let o = env.docs(&["--confirm-docs"]);
    assert_eq!(
        o.out,
        format!("{NO_RECORD}docs: index INDEX.md: written (0 documents)\n")
    );
    assert!(env.read(INDEX).starts_with("---\ntype: index\n"));
}

#[test]
fn force_is_no_consent() {
    let env = Env::new();
    env.write(INDEX, "# my own index\n");
    let o = env.docs(&["--force"]);
    assert_eq!(o.out, format!("{NO_RECORD}{NO_TERMINAL_INDEX}\n"));
    assert_eq!(env.read(INDEX), "# my own index\n");
}

#[test]
fn an_excluded_foreign_index_is_left_alone() {
    let env = Env::with("schema_version: 1\ndocs: { exclude: [INDEX.md] }\n");
    menu(&env);
    env.write(INDEX, "# my own index\n");
    let sheet_line = "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)\n";
    let o = env.docs(&[]);
    assert_eq!((o.code, o.out.as_str()), (Some(0), sheet_line));
    assert_eq!(env.read(INDEX), "# my own index\n");
    // not even with the consent flag; and --check does not count it
    let o = env.docs(&["--confirm-docs"]);
    assert_eq!(
        (o.code, o.out.as_str()),
        (Some(0), "docs: run sheet runs/menu.md: up-to-date\n")
    );
    assert_eq!(env.read(INDEX), "# my own index\n");
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (Some(0), "docs: run sheet runs/menu.md: up-to-date\n", "")
    );
    // a generated index that is excluded is still written
    env.write(
        INDEX,
        "---\ntype: index\nstate: final\ngenerated: armadai\n---\n\n# Index\n\nstale\n",
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/menu.md: up-to-date\ndocs: index INDEX.md: written (1 document)\n"
    );
}

// ---------------------------------------------------------------------------------------------
// --check

#[test]
fn check_writes_nothing() {
    let env = Env::new();
    menu(&env);
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "docs: run sheet runs/menu.md: would write (2 flows, 3 runs, 5 events)\n\
             docs: index INDEX.md: would write (1 document)\n",
            "docs: 2 files are different or missing (run armadai docs to write them)\n"
        )
    );
    assert!(!env.exists("docs"), "--check created a folder");
    env.docs(&[]);
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(0),
            "docs: run sheet runs/menu.md: up-to-date\ndocs: index INDEX.md: up-to-date\n",
            ""
        )
    );
    // one file different: the summary is singular
    let edited = env.read(INDEX).replace("# Index", "# Index\n\nedited");
    env.write(INDEX, &edited);
    let o = env.docs(&["--check", "--force", "--confirm-docs"]);
    assert_eq!(
        (o.code, o.err.as_str()),
        (
            Some(1),
            "docs: 1 file is different or missing (run armadai docs to write it)\n"
        )
    );
    assert_eq!(env.read(INDEX), edited);
}

#[test]
fn check_without_recordings_judges_the_index_only() {
    let env = Env::new();
    // a sheet on disk from another machine; this one has no record
    env.write(SHEET, &MENU_SHEET.replace(FREE_NOTE, "from elsewhere"));
    let o = env.docs(&["--check"]);
    assert_eq!(
        (o.code, o.out.as_str()),
        (
            Some(1),
            "docs: no recording found under .armadai/state/claude: run sheets are not written or checked\n\
             docs: index INDEX.md: would write (1 document)\n"
        )
    );
    assert_eq!(
        o.err,
        "docs: 1 file is different or missing (run armadai docs to write it)\n"
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out,
        "docs: no recording found under .armadai/state/claude: run sheets are not written or checked\n\
         docs: index INDEX.md: written (1 document)\n"
    );
    assert!(
        env.read(INDEX)
            .contains("- [runs/menu.md](runs/menu.md): Runs of lot menu (lot menu, draft)\n")
    );
    let o = env.docs(&["--check"]);
    assert_eq!(o.code, Some(0));
    assert!(env.read(SHEET).contains("from elsewhere"));
}

// ---------------------------------------------------------------------------------------------
// links

#[cfg(unix)]
mod links {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn a_symbolic_link_is_not_written_through_without_consent() {
        let env = Env::new();
        menu(&env);
        std::fs::create_dir_all(env.root().join("real")).unwrap();
        symlink("real", env.root().join("docs")).unwrap();
        let why = "docs/team is reached through a symbolic link at docs; run armadai docs in a terminal to confirm, or use --confirm-docs";
        let o = env.docs(&[]);
        assert_eq!(
            (o.code, o.out.as_str()),
            (
                Some(0),
                format!(
                    "docs: run sheet runs/menu.md: not-written ({why})\n\
                     docs: index INDEX.md: not-written ({why})\n"
                )
                .as_str()
            )
        );
        assert!(!env.exists("real/team"));
        let o = env.docs(&["--confirm-docs"]);
        assert_eq!(
            o.out,
            "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)\n\
             docs: index INDEX.md: written (1 document)\n"
        );
        assert_eq!(env.read("real/team/runs/menu.md"), MENU_SHEET);
    }

    #[test]
    fn a_sheet_that_is_a_link_is_never_written() {
        let env = Env::new();
        menu(&env);
        env.write("elsewhere.md", "do not touch\n");
        std::fs::create_dir_all(env.root().join("docs/team/runs")).unwrap();
        symlink("../../../elsewhere.md", env.root().join(SHEET)).unwrap();
        for args in [&[][..], &["--confirm-docs"][..]] {
            let o = env.docs(args);
            assert_eq!(
                o.out.lines().next().unwrap(),
                "docs: run sheet runs/menu.md: not-written (runs/menu.md is a symbolic link; armadai docs does not write through it)"
            );
        }
        assert_eq!(env.read("elsewhere.md"), "do not touch\n");
    }

    #[test]
    fn an_index_that_is_a_link_is_never_written() {
        let env = Env::new();
        env.write(
            "elsewhere.md",
            "---\ntype: index\ngenerated: armadai\n---\nold\n",
        );
        std::fs::create_dir_all(env.root().join("docs/team")).unwrap();
        symlink("../../elsewhere.md", env.root().join(INDEX)).unwrap();
        let o = env.docs(&["--confirm-docs"]);
        assert_eq!(
            o.out,
            format!(
                "{NO_RECORD}docs: index INDEX.md: not-written (INDEX.md is a symbolic link; armadai docs does not write through it)\n"
            )
        );
        assert_eq!(
            env.read("elsewhere.md"),
            "---\ntype: index\ngenerated: armadai\n---\nold\n"
        );
    }

    #[test]
    fn a_folder_linked_into_the_sources_is_refused_even_confirmed() {
        for target in [".git/x", ".armadai/x"] {
            let env = Env::new();
            menu(&env);
            std::fs::create_dir_all(env.root().join(target)).unwrap();
            symlink(target, env.root().join("docs")).unwrap();
            let o = env.docs(&["--confirm-docs"]);
            assert_eq!(
                o.out,
                "docs: run sheet runs/menu.md: not-written (docs/team/runs/menu.md would write into .git/ or .armadai/)\n\
                 docs: index INDEX.md: not-written (docs/team/INDEX.md would write into .git/ or .armadai/)\n",
                "{target}"
            );
            assert!(!env.exists(&format!("{target}/team")), "{target}");
        }
    }

    #[test]
    fn a_link_below_docs_dir_is_asked_for_too() {
        let env = Env::new();
        menu(&env);
        std::fs::create_dir_all(env.root().join("docs/team")).unwrap();
        std::fs::create_dir_all(env.root().join("elsewhere")).unwrap();
        symlink("../../elsewhere", env.root().join("docs/team/runs")).unwrap();
        let o = env.docs(&[]);
        assert_eq!(
            o.out.lines().next().unwrap(),
            "docs: run sheet runs/menu.md: not-written (docs/team/runs is reached through a symbolic link at docs/team/runs; run armadai docs in a terminal to confirm, or use --confirm-docs)"
        );
        // the index is not behind that link: written
        assert_eq!(
            o.out.lines().nth(1).unwrap(),
            "docs: index INDEX.md: written (0 documents)"
        );
        let o = env.docs(&["--confirm-docs"]);
        assert_eq!(
            o.out.lines().next().unwrap(),
            "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
        );
        assert_eq!(env.read("elsewhere/menu.md"), MENU_SHEET);
    }

    #[test]
    fn a_worktree_reads_the_records_of_its_main_checkout() {
        let env = Env::new();
        menu(&env);
        // a checkout of its own whose `.armadai` is the main one (worktrees share it by link)
        let wt = env.dir.path().join("wt");
        std::fs::create_dir_all(wt.join("src/deep")).unwrap();
        std::fs::create_dir_all(env.root().join(".git/worktrees/wt")).unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}/.git/worktrees/wt\n", env.root().display()),
        )
        .unwrap();
        symlink(env.root().join(".armadai"), wt.join(".armadai")).unwrap();
        let o = env.run_in(&wt.join("src/deep"), &["docs"]);
        assert_eq!(
            (o.code, o.out.lines().next().unwrap()),
            (
                Some(0),
                "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
            ),
            "{}",
            o.err
        );
        assert_eq!(env.read(SHEET), MENU_SHEET);
    }
}

// ---------------------------------------------------------------------------------------------
// the rest

#[test]
fn generated_files_validate() {
    let env = Env::new();
    menu(&env);
    env.write("docs/team/2026-12-18-menu-plan.md", PLAN_DOC);
    env.write(
        "docs/team/team.md",
        "---\ntype: team\nstate: final\n---\n\n# The team\n",
    );
    env.docs(&[]);
    let out = env.run_in(&env.root(), &["validate"]);
    assert_eq!(out.code, Some(0), "{}{}", out.out, out.err);
    assert!(out.out.contains("0 error(s)"), "{}", out.out);
    assert!(!out.out.contains("runs/menu.md"), "{}", out.out);
    assert!(!out.out.contains("INDEX.md"), "{}", out.out);
    // a closed sheet validates too
    let o = env.docs(&["--close", "menu"]);
    assert_eq!(o.code, Some(0), "{}{}", o.out, o.err);
    assert!(env.read(SHEET).contains("closed: true\n"));
    let out = env.run_in(&env.root(), &["validate"]);
    assert_eq!(out.code, Some(0), "{}{}", out.out, out.err);
    assert!(out.out.contains("0 error(s)"), "{}", out.out);
}

#[test]
fn help_texts() {
    let env = Env::new();
    let top = env.run_in(&env.root(), &["--help"]).out;
    assert!(
        top.lines().any(|l| l.trim_start().starts_with("docs")
            && l.ends_with("Write the run sheets and the index of the team documents")),
        "{top}"
    );
    let o = env.docs(&["--help"]);
    for line in [
        "Write the run sheets and the index of the team documents",
        "Write nothing; exit 1 if a file would change",
        "Replace a run sheet even when the local records hold fewer events than it rests on, or when it is closed",
        "Write the index only, no run sheet",
        "Only the lots matching this pattern (* and ?); repeatable",
        "Write the sheet of this lot as closed (state: final, closed: true); repeatable",
        "Write even over an INDEX.md armadai docs did not write, or through a symbolic link",
    ] {
        assert!(
            o.out
                .lines()
                .any(|l| l.trim() == line || l.trim_end().ends_with(line)),
            "{line}\n{}",
            o.out
        );
    }
}

// ---------------------------------------------------------------------------------------------
// --index-only, docs.runs: false, --lot

/// Every file under `docs/`, by relative path.
fn tree(env: &Env) -> std::collections::BTreeMap<String, String> {
    fn walk(dir: &Path, base: &Path, out: &mut std::collections::BTreeMap<String, String>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                out.insert(
                    p.strip_prefix(base).unwrap().display().to_string(),
                    std::fs::read_to_string(&p).unwrap(),
                );
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(&env.root().join("docs"), &env.root(), &mut out);
    out
}

/// Three lots, one session each.
fn abc(env: &Env) {
    for (i, lot) in ["a", "b", "c"].iter().enumerate() {
        let t = T0 + 1000 * i as u64;
        env.log(
            &format!("s{i}"),
            &step(
                t,
                "deliver",
                "design",
                Some(lot),
                "architect",
                &format!("x{i}"),
            ),
        );
    }
}

#[test]
fn index_only_writes_the_index_alone() {
    let env = Env::new();
    menu(&env);
    env.write("docs/team/analysis.md", SPEC_DOC);
    let o = env.docs(&["--check", "--index-only"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "docs: index INDEX.md: would write (1 document)\n",
            "docs: 1 file is different or missing (run armadai docs to write it)\n"
        )
    );
    assert!(!env.exists(INDEX));
    let o = env.docs(&["--index-only"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (Some(0), "docs: index INDEX.md: written (1 document)\n", "")
    );
    assert!(!env.exists("docs/team/runs"));
    let o = env.docs(&["--check", "--index-only"]);
    assert_eq!(
        (o.code, o.out.as_str()),
        (Some(0), "docs: index INDEX.md: up-to-date\n")
    );
}

#[test]
fn index_only_and_docs_runs_false_agree() {
    let run = |manifest: &str, args: &[&str]| {
        let env = Env::with(manifest);
        menu(&env);
        env.write("docs/team/analysis.md", SPEC_DOC);
        let o = env.docs(args);
        (o.code, o.out, o.err, tree(&env))
    };
    let flag = run("schema_version: 1\ndocs: {}\n", &["--index-only"]);
    let key = run("schema_version: 1\ndocs: { runs: false }\n", &[]);
    assert_eq!(flag, key);
    assert_eq!(flag.1, "docs: index INDEX.md: written (1 document)\n");
    // `runs: true` is the same as no key: the sheets are written
    let on = run("schema_version: 1\ndocs: { runs: true }\n", &[]);
    let absent = run("schema_version: 1\ndocs: {}\n", &[]);
    assert_eq!(on, absent);
    assert_eq!(
        on.1.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
    );
}

#[test]
fn index_only_refuses_lot_and_force() {
    let off = "schema_version: 1\ndocs: { runs: false }\n";
    for (manifest, args, err) in [
        (
            "schema_version: 1\ndocs: {}\n",
            vec!["--index-only", "--lot", "a", "--force"],
            "Error: --lot and --force cannot be used with --index-only\n",
        ),
        (
            "schema_version: 1\ndocs: {}\n",
            vec!["--index-only", "--force"],
            "Error: --force cannot be used with --index-only\n",
        ),
        (
            off,
            vec!["--lot", "a"],
            "Error: --lot cannot be used while docs.runs is false in .armadai/project.yaml\n",
        ),
        (
            off,
            vec!["--force", "--lot", "a"],
            "Error: --lot and --force cannot be used while docs.runs is false in .armadai/project.yaml\n",
        ),
        (
            "schema_version: 1\ndocs: {}\n",
            vec!["--index-only", "--force", "--close", "a", "--lot", "b"],
            "Error: --lot, --close and --force cannot be used with --index-only\n",
        ),
        (
            off,
            vec!["--close", "a"],
            "Error: --close cannot be used while docs.runs is false in .armadai/project.yaml\n",
        ),
    ] {
        let env = Env::with(manifest);
        abc(&env);
        let o = env.docs(&args);
        assert_eq!(
            (o.code, o.out.as_str(), o.err.as_str()),
            (Some(1), "", err),
            "{args:?}"
        );
        assert!(!env.exists("docs"), "{args:?} wrote something");
    }
}

#[test]
fn lot_selects_and_leaves_the_rest() {
    let env = Env::new();
    abc(&env);
    let o = env.docs(&["--lot", "a", "--lot", "b"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(0),
            "docs: run sheet runs/a.md: written (1 flow, 1 run, 1 event)\n\
             docs: run sheet runs/b.md: written (1 flow, 1 run, 1 event)\n\
             docs: index INDEX.md: written (2 documents)\n",
            ""
        )
    );
    assert!(!env.exists("docs/team/runs/c.md"));
    // c exists, then changes behind the selection: bytes and lines stay out of the run
    env.docs(&[]);
    let c = env.read("docs/team/runs/c.md");
    env.log(
        "s9",
        &step(T0 + 9000, "ship", "release", Some("c"), "rel", "z9"),
    );
    let o = env.docs(&["--lot", "a"]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/a.md: up-to-date\ndocs: index INDEX.md: up-to-date\n"
    );
    assert_eq!(env.read("docs/team/runs/c.md"), c);
}

#[test]
fn lot_patterns_are_whole() {
    let two = |env: &Env| {
        env.log(
            "s1",
            &(step(T0, "deliver", "design", Some("v1f"), "architect", "a1")
                + &step(
                    T0 + 100,
                    "deliver",
                    "design",
                    Some("v1f-t6"),
                    "architect",
                    "a2",
                )),
        );
    };
    let env = Env::new();
    two(&env);
    let o = env.docs(&["--lot", "v1f"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/v1f.md: written (1 flow, 1 run, 1 event)"
    );
    assert!(!env.exists("docs/team/runs/v1f-t6.md"));
    let env = Env::new();
    two(&env);
    let o = env.docs(&["--lot", "v1f*"]);
    assert_eq!(
        o.out.lines().take(2).collect::<Vec<_>>(),
        [
            "docs: run sheet runs/v1f-t6.md: written (1 flow, 1 run, 1 event)",
            "docs: run sheet runs/v1f.md: written (1 flow, 1 run, 1 event)"
        ]
    );
}

#[test]
fn a_pattern_without_a_lot_writes_nothing() {
    let env = Env::new();
    abc(&env);
    // `a` matches, `zz` does not: the whole run is refused
    let o = env.docs(&["--lot", "a", "--lot", "zz"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (Some(1), "", "Error: no lot matches zz\n")
    );
    let o = env.docs(&["--lot", "v1x*", "--lot", "zz"]);
    assert_eq!(o.err, "Error: no lot matches v1x*, zz\n");
    assert!(!env.exists("docs"));
}

#[test]
fn names_do_not_depend_on_the_selection() {
    let env = Env::new();
    env.log(
        "s1",
        &(step(T0, "deliver", "design", Some("Y2"), "architect", "a1")
            + &step(T0 + 100, "deliver", "design", Some("y2"), "architect", "a2")),
    );
    let o = env.docs(&["--lot", "y2"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/y2_2.md: written (1 flow, 1 run, 1 event)"
    );
    assert!(!env.exists("docs/team/runs/Y2.md"));
    assert!(!env.exists("docs/team/runs/y2.md"));
}

// ---------------------------------------------------------------------------------------------
// --close and the closed sheets

fn closed_menu() -> String {
    MENU_SHEET
        .replace("state: draft\n", "state: final\n")
        .replace("counted: lot\n", "counted: lot\nclosed: true\n")
}

#[test]
fn close_writes_a_final_closed_sheet() {
    let env = Env::new();
    menu(&env);
    let o = env.docs(&["--check", "--close", "menu"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: would write (closed)"
    );
    assert!(!env.exists(SHEET));
    let o = env.docs(&["--close", "menu"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(0),
            "docs: run sheet runs/menu.md: written (closed)\ndocs: index INDEX.md: written (1 document)\n",
            ""
        )
    );
    assert_eq!(env.read(SHEET), closed_menu());
}

#[test]
fn a_closed_sheet_is_kept() {
    let env = Env::new();
    menu(&env);
    env.docs(&["--close", "menu"]);
    // the lot goes on: a new run in a session of the lot
    env.log(
        "c0ffee77",
        &step(T0 + 9000, "ship", "release", Some("menu"), "rel", "z9"),
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: kept (closed)"
    );
    assert_eq!(env.read(SHEET), closed_menu());
    // a kept sheet is no difference for --check
    assert_eq!(env.docs(&["--check"]).code, Some(0));
}

#[test]
fn a_hand_made_sheet_marked_closed_is_kept() {
    let env = Env::new();
    menu(&env);
    let mine = "---\ntype: run\nlot: menu\nstate: draft\nclosed: true\n---\n\n# Runs of lot menu\n\nmine\n";
    env.write(SHEET, mine);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: kept (closed)"
    );
    assert_eq!(env.read(SHEET), mine);
}

#[test]
fn a_hand_made_final_sheet_is_kept() {
    let env = Env::new();
    menu(&env);
    let mine = "---\ntype: run\nlot: menu\nstate: final\n---\n\n# Runs of lot menu\n\nmine\n";
    env.write(SHEET, mine);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: kept (closed)"
    );
    assert_eq!(env.read(SHEET), mine);
}

#[test]
fn an_armadai_made_final_sheet_is_updated() {
    let env = Env::new();
    // one finished run: armadai infers `final` on its own
    env.log(
        "s1",
        &step_with(T0, "ship", "release", Some("menu"), "rel", "d1", None, None),
    );
    env.docs(&[]);
    assert!(env.read(SHEET).contains("state: final\n"));
    assert!(!env.read(SHEET).contains("closed:"));
    // nothing moved: the inferred `final` is no hand-set one, the sheet is simply current
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: up-to-date"
    );
    // the lot resumes: a new run, the sheet follows
    env.log(
        "s2",
        &step(
            T0 + 9000,
            "deliver",
            "design",
            Some("menu"),
            "architect",
            "z9",
        ),
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 2 runs, 2 events)"
    );
    assert!(env.read(SHEET).contains("state: draft\n"));
}

#[test]
fn a_final_set_by_hand_on_a_generated_sheet_is_kept() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    let mine = env.read(SHEET).replace("state: draft\n", "state: final\n");
    env.write(SHEET, &mine);
    // the records did not change: only the hand-set state tells it apart
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: kept (closed)"
    );
    assert_eq!(env.read(SHEET), mine);
    assert_eq!(env.docs(&["--check"]).code, Some(0));
    // --force reopens it
    let o = env.docs(&["--force"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
    );
    assert_eq!(env.read(SHEET), MENU_SHEET);
    // --close closes it, kept as it is afterwards
    env.write(SHEET, &mine);
    let o = env.docs(&["--close", "menu"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (closed)"
    );
    assert_eq!(env.read(SHEET), closed_menu());
}

#[test]
fn a_hand_set_final_is_updated_when_a_deliverable_of_the_lot_is_added() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    let mine = env.read(SHEET).replace("state: draft\n", "state: final\n");
    env.write(SHEET, &mine);
    // same records, but a deliverable now names a run of the lot: the sheet lists it
    env.write("docs/team/2026-12-18-menu-plan.md", PLAN_DOC);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
    );
    let text = env.read(SHEET);
    assert!(text.contains("state: draft\n"), "{text}");
    assert!(text.contains("2026-12-18-menu-plan.md"), "{text}");
}

#[test]
fn a_hand_set_final_is_updated_when_the_lot_resumes() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    env.write(
        SHEET,
        &env.read(SHEET).replace("state: draft\n", "state: final\n"),
    );
    // a new marked run: more events than the sheet rests on
    env.log(
        "c0ffee77",
        &step(T0 + 9000, "ship", "release", Some("menu"), "rel", "z9"),
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 4 runs, 6 events)"
    );
    assert!(env.read(SHEET).contains("state: draft\n"));
}

#[test]
fn an_inferred_final_is_updated_when_only_a_stop_goes_missing() {
    let env = Env::new();
    // the first session of `menu` alone: every flow finished, armadai infers `final`
    menu(&env);
    std::fs::remove_file(env.root().join(".armadai/state/claude/b81d40aa.jsonl")).unwrap();
    env.docs(&[]);
    assert!(env.read(SHEET).contains("state: final\n"));
    // the release run loses its `stop` line: `events` (the `mark` lines) stays 4, the run is
    // open again, so armadai infers `draft` from records that count the same events
    let log = ".armadai/state/claude/3f2a9c11.jsonl";
    let kept: String = env
        .read(log)
        .lines()
        .filter(|l| !(l.contains("\"stop\"") && l.contains("\"d1\"")))
        .map(|l| format!("{l}\n"))
        .collect();
    env.write(log, &kept);
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 2 runs, 4 events)"
    );
    assert!(env.read(SHEET).contains("state: draft\n"));
}

#[test]
fn a_hand_set_final_on_an_rc19_sheet_is_kept() {
    let env = Env::new();
    menu(&env);
    let mine = rc19_sheet().replace("state: draft\n", "state: final\n");
    env.write(SHEET, &mine);
    // no `counted: lot`, `events: 12568`: the rc.19 transition would rewrite it, the proof holds
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: kept (closed)"
    );
    assert_eq!(env.read(SHEET), mine);
    assert_eq!(env.docs(&["--check"]).code, Some(0));
    let o = env.docs(&["--force"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (events now count the lot's own events)"
    );
    assert!(env.read(SHEET).contains("state: draft\n"));
}

#[test]
fn a_hand_set_final_on_an_rc19_sheet_is_updated_when_the_lot_resumes() {
    let env = Env::new();
    menu(&env);
    env.write(
        SHEET,
        &rc19_sheet().replace("state: draft\n", "state: final\n"),
    );
    env.log(
        "c0ffee77",
        &step(T0 + 9000, "ship", "release", Some("menu"), "rel", "z9"),
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (events now count the lot's own events)"
    );
    let text = env.read(SHEET);
    assert!(
        text.contains("state: draft\n") && text.contains("counted: lot\n"),
        "{text}"
    );
}

#[test]
fn a_counted_sheet_with_one_more_mark_is_updated() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    env.write(
        SHEET,
        &env.read(SHEET).replace("state: draft\n", "state: final\n"),
    );
    // a mark of the lot on a flow the project does not have: one more event, the runs unchanged
    env.log(
        "c0ffee77",
        &step(T0 + 9000, "ghost", "nowhere", Some("menu"), "rel", "z9"),
    );
    let o = env.docs(&[]);
    let first = o.out.lines().next().unwrap();
    assert!(
        first.starts_with("docs: run sheet runs/menu.md: written ("),
        "{}",
        o.out
    );
    assert!(env.read(SHEET).contains("events: 6\n"));
}

#[test]
fn close_on_a_lot_that_cannot_name_a_sheet_exits_1() {
    let env = Env::new();
    menu(&env);
    env.log(
        "d00d",
        &step(T0 + 50, "deliver", "design", Some("-x"), "architect", "a1"),
    );
    let o = env.docs(&["--lot", "menu", "--lot=-x", "--close=-x"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)\n\
             docs: run sheet for lot -x: not-written (a lot must start with a letter or a digit to name a sheet)\n\
             docs: index INDEX.md: written (1 document)\n\
             docs: 1 lot has no sheet (a lot must start with a letter or a digit to name a sheet)\n",
            ""
        )
    );
    assert_eq!(env.read(SHEET), MENU_SHEET);
    // the same run without --close is not a failure
    assert_eq!(env.docs(&[]).code, Some(0));
}

#[cfg(unix)]
#[test]
fn close_through_a_symbolic_link_exits_1() {
    let env = Env::new();
    menu(&env);
    env.write("elsewhere.md", "do not touch\n");
    std::fs::create_dir_all(env.root().join("docs/team/runs")).unwrap();
    std::os::unix::fs::symlink("../../../elsewhere.md", env.root().join(SHEET)).unwrap();
    let o = env.docs(&["--close", "menu"]);
    assert_eq!(o.code, Some(1), "{}", o.out);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: not-written (runs/menu.md is a symbolic link; armadai docs does not write through it)"
    );
    assert_eq!(o.err, "");
    assert_eq!(env.read("elsewhere.md"), "do not touch\n");
    assert_eq!(env.docs(&[]).code, Some(0));
}

#[test]
fn a_file_that_is_not_a_run_sheet_is_not_kept_as_closed() {
    let env = Env::new();
    menu(&env);
    env.write(
        SHEET,
        "---\ntype: deliverable\nlot: menu\nstate: final\n---\n\n# Notes\n",
    );
    let o = env.docs(&[]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (hand-written text moved into the free block)"
    );
}

#[test]
fn force_rebuilds_a_closed_sheet() {
    let env = Env::new();
    menu(&env);
    env.docs(&["--close", "menu"]);
    // without --close it comes back open
    let o = env.docs(&["--force"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (2 flows, 3 runs, 5 events)"
    );
    assert_eq!(env.read(SHEET), MENU_SHEET);
    // with --close it is closed again
    let o = env.docs(&["--force", "--close", "menu"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (closed)"
    );
    assert_eq!(env.read(SHEET), closed_menu());
}

#[test]
fn close_refuses_a_guarded_sheet() {
    let env = Env::new();
    menu(&env);
    env.docs(&[]);
    let rich = env.read(SHEET).replace("events: 5\n", "events: 142\n");
    env.write(SHEET, &rich);
    let before = tree(&env);
    let o = env.docs(&["--close", "menu"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "",
            "Error: --close menu: local records hold 5 events, the sheet rests on 142; --force to close it anyway\n"
        )
    );
    assert_eq!(tree(&env), before);
    let o = env.docs(&["--force", "--close", "menu"]);
    assert_eq!(
        o.out.lines().next().unwrap(),
        "docs: run sheet runs/menu.md: written (closed)"
    );
    assert_eq!(env.read(SHEET), closed_menu());
}

#[test]
fn close_refuses_an_rc19_sheet_from_another_machine() {
    let env = Env::new();
    menu(&env);
    let theirs = rc19_sheet().replace("### Session b81d40", "### Session 9e9e9e");
    env.write(SHEET, &theirs);
    let before = tree(&env);
    let o = env.docs(&["--close", "menu"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "",
            "Error: --close menu: sheet written by rc.19 from sessions this machine does not have; --force to close it anyway\n"
        )
    );
    assert_eq!(tree(&env), before);
}

#[test]
fn close_an_unknown_lot_writes_nothing() {
    let env = Env::new();
    menu(&env);
    // `menu` is known and selected, `zz` is not: the whole run is refused
    let o = env.docs(&["--lot", "menu", "--close", "zz"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "",
            "Error: --close zz: no lot of that name in the local records\n"
        )
    );
    assert!(!env.exists("docs"));
    // every unknown id is named, on one line
    let o = env.docs(&["--close", "yy", "--close", "menu", "--close", "zz"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "",
            "Error: --close yy, zz: no lot of that name in the local records\n"
        )
    );
    assert!(!env.exists("docs"));
}

#[test]
fn close_on_an_archived_closed_sheet_exits_0() {
    for header in [
        "state: draft\nclosed: true\n",
        "state: final\n",
        "state: obsolete\n",
    ] {
        let env = Env::new();
        menu(&env);
        let archived = ARCHIVED.replace("state: final\n", header);
        env.write("docs/team/runs/archive/menu.md", &archived);
        let o = env.docs(&["--close", "menu"]);
        assert_eq!(
            (o.code, o.out.lines().next().unwrap()),
            (
                Some(0),
                "docs: run sheet runs/archive/menu.md: kept (archived, already closed)"
            ),
            "{header}"
        );
        assert!(!env.exists(SHEET));
        assert_eq!(env.read("docs/team/runs/archive/menu.md"), archived);
    }
}

#[test]
fn close_on_an_archived_draft_sheet_exits_1() {
    let env = Env::new();
    menu(&env);
    let archived = ARCHIVED.replace("state: final\n", "state: draft\n");
    env.write("docs/team/runs/archive/menu.md", &archived);
    for args in [
        &["--close", "menu"][..],
        &["--check", "--close", "menu"][..],
    ] {
        let o = env.docs(args);
        assert_eq!(
            (o.code, o.out.lines().next().unwrap()),
            (
                Some(1),
                "docs: run sheet runs/archive/menu.md: not-written (archived sheet is not closed: set its state by hand)"
            ),
            "{args:?}"
        );
    }
    assert!(!env.exists(SHEET));
    assert_eq!(env.read("docs/team/runs/archive/menu.md"), archived);
}

#[test]
fn an_archived_sheet_without_close_is_kept_as_before() {
    let env = Env::new();
    menu(&env);
    env.write("docs/team/runs/archive/menu.md", ARCHIVED);
    let o = env.docs(&[]);
    assert_eq!(
        (o.code, o.out.lines().next().unwrap()),
        (
            Some(0),
            "docs: run sheet runs/archive/menu.md: kept (archived)"
        )
    );
    // another lot is closed: the archived one keeps its plain line
    env.log(
        "d00d",
        &step(
            T0 + 50,
            "deliver",
            "design",
            Some("other"),
            "architect",
            "a1",
        ),
    );
    let o = env.docs(&["--lot", "menu", "--close", "other"]);
    assert!(
        o.out
            .lines()
            .any(|l| l == "docs: run sheet runs/archive/menu.md: kept (archived)"),
        "{}",
        o.out
    );
}

#[test]
fn lot_and_close_handle_both() {
    let env = Env::new();
    abc(&env);
    let o = env.docs(&["--lot", "a", "--close", "b"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(0),
            "docs: run sheet runs/a.md: written (1 flow, 1 run, 1 event)\n\
             docs: run sheet runs/b.md: written (closed)\n\
             docs: index INDEX.md: written (2 documents)\n",
            ""
        )
    );
    assert!(!env.exists("docs/team/runs/c.md"));
    assert!(env.read("docs/team/runs/b.md").contains("closed: true\n"));
    assert!(!env.read("docs/team/runs/a.md").contains("closed: true\n"));
    // --close alone handles that lot alone
    let env = Env::new();
    abc(&env);
    // a sheet of a lot with no record here is another lot's: out of the run
    env.write(
        "docs/team/runs/old.md",
        "---\ntype: run\nlot: old\nstate: draft\ngenerated: armadai\n---\n\n# Runs of lot old\n",
    );
    let o = env.docs(&["--close", "b"]);
    assert_eq!(
        o.out,
        "docs: run sheet runs/b.md: written (closed)\ndocs: index INDEX.md: written (2 documents)\n"
    );
}

#[test]
fn index_only_leaves_the_written_sheets_alone() {
    let env = Env::new();
    abc(&env);
    env.docs(&[]);
    // a sheet of a lot this machine has no record of: the orphan sweep would name it
    env.write(
        "docs/team/runs/z.md",
        "---\ntype: run\nlot: z\nstate: draft\ngenerated: armadai\n---\n\n# Runs of lot z\n",
    );
    env.docs(&["--index-only"]);
    let o = env.docs(&["--index-only"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (Some(0), "docs: index INDEX.md: up-to-date\n", "")
    );
}

#[test]
fn a_selection_leaves_out_the_orphans_of_other_lots() {
    let env = Env::new();
    abc(&env);
    env.docs(&[]);
    let sheet = |lot: Option<&str>| {
        let l = lot.map(|l| format!("lot: {l}\n")).unwrap_or_default();
        format!("---\ntype: run\n{l}state: draft\ngenerated: armadai\n---\n\n# Runs\n")
    };
    env.write("docs/team/runs/z.md", &sheet(Some("z")));
    env.write("docs/team/runs/nolot.md", &sheet(None));
    let o = env.docs(&["--lot", "a"]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(0),
            "docs: run sheet runs/a.md: up-to-date\n\
             docs: index INDEX.md: written (5 documents)\n",
            ""
        )
    );
}

#[test]
fn a_malformed_lot_pattern_is_refused() {
    let env = Env::new();
    abc(&env);
    let o = env.docs(&["--lot", "["]);
    assert_eq!(
        (o.code, o.out.as_str(), o.err.as_str()),
        (
            Some(1),
            "",
            "Error: --lot pattern [ is refused: invalid range pattern\n"
        )
    );
    assert!(!env.exists("docs"));
}
