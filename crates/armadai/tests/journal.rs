//! `armadai journal add|show` end to end: two checkouts of one repository, the lines
//! printed, the refusals, and two processes appending to one file.

use std::path::{Path, PathBuf};

use assert_cmd::Command;

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    /// `main/` is the main checkout, `wt/` a linked worktree of it; both hold a project.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let main = dir.path().join("main");
        let wt = dir.path().join("wt");
        std::fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}\n", main.join(".git/worktrees/wt").display()),
        )
        .unwrap();
        for d in [&main, &wt] {
            std::fs::create_dir_all(d.join(".armadai")).unwrap();
            std::fs::write(d.join(".armadai/project.yaml"), "schema_version: 1\n").unwrap();
        }
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        Env { dir }
    }

    fn main(&self) -> PathBuf {
        self.dir.path().join("main")
    }

    fn wt(&self) -> PathBuf {
        self.dir.path().join("wt")
    }

    fn cmd(&self, at: &Path) -> Command {
        let mut c = Command::cargo_bin("armadai").unwrap();
        c.current_dir(at)
            .env("ARMADAI_CONFIG_DIR", self.dir.path().join("config"))
            .env("HOME", self.dir.path())
            .env("CLAUDE_CONFIG_DIR", self.dir.path().join("config"))
            .env("NO_COLOR", "1")
            // a zone that is not UTC, so that a time shown in UTC is told from a local one
            .env("TZ", "Europe/Paris")
            .timeout(std::time::Duration::from_secs(60));
        c
    }

    fn run(&self, at: &Path, args: &[&str]) -> (Option<i32>, String, String) {
        let out = self.cmd(at).args(args).output().unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

fn local(ts: u64) -> String {
    jiff::Timestamp::from_second(ts as i64)
        .unwrap()
        .to_zoned_datetime(jiff::tz::TimeZone::get("Europe/Paris").unwrap())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

#[test]
fn an_entry_written_in_a_worktree_is_read_from_the_main_checkout() {
    let e = Env::new();
    let r = e.run(
        &e.wt(),
        &[
            "journal",
            "add",
            "--lot",
            "menu",
            "--kind",
            "decision",
            "--by",
            "lead",
            "Keep 1.3.0",
        ],
    );
    assert_eq!(
        r,
        (
            Some(0),
            "added to the journal of lot menu\n".into(),
            String::new()
        )
    );
    let file = e.main().join(".armadai/state/journal-menu.jsonl");
    assert!(
        !e.wt().join(".armadai/state").exists(),
        "the worktree gets no state/"
    );
    let written = std::fs::read_to_string(&file).unwrap();
    let v: serde_json::Value = serde_json::from_str(written.trim_end()).unwrap();
    let ts = v["ts"].as_u64().unwrap();
    assert_eq!(
        written,
        format!(
            "{{\"schema\":\"armadai.journal/1\",\"ts\":{ts},\"kind\":\"decision\",\"lot\":\"menu\",\"by\":\"lead\",\"text\":\"Keep 1.3.0\"}}\n"
        )
    );

    let r = e.run(&e.main(), &["journal", "show", "--lot", "menu"]);
    assert_eq!(
        r,
        (
            Some(0),
            format!("{}  menu  decision  lead  Keep 1.3.0\n", local(ts)),
            String::new()
        )
    );
    let r = e.run(&e.main(), &["journal", "show", "--lot", "menu", "--json"]);
    assert_eq!(
        r,
        (
            Some(0),
            format!(
                "{{\"schema\":\"armadai.journal/1\",\"entries\":[{}]}}\n",
                written.trim_end()
            ),
            String::new()
        )
    );
}

#[test]
fn an_entry_without_a_lot_shows_as_all_and_with_every_lot() {
    let e = Env::new();
    let r = e.run(
        &e.main(),
        &["journal", "add", "--kind", "state", "hold for all"],
    );
    assert_eq!(r.1, "added to the journal of every lot\n");
    let written = std::fs::read_to_string(e.main().join(".armadai/state/journal.jsonl")).unwrap();
    let ts = serde_json::from_str::<serde_json::Value>(written.trim_end()).unwrap()["ts"]
        .as_u64()
        .unwrap();
    let r = e.run(&e.main(), &["journal", "show", "--lot", "menu"]);
    assert_eq!(
        r,
        (
            Some(0),
            format!("{}  (all)  state     -  hold for all\n", local(ts)),
            String::new()
        )
    );
}

#[test]
fn an_unknown_kind_is_refused_by_clap_with_the_list_and_nothing_is_written() {
    let e = Env::new();
    let (code, _, err) = e.run(&e.main(), &["journal", "add", "--kind", "other", "x"]);
    assert_ne!(code, Some(0));
    assert!(
        err.contains("[possible values: decision, state, note, lesson]"),
        "{err}"
    );
    assert!(!e.main().join(".armadai/state").exists());
}

#[test]
fn add_and_show_a_lesson() {
    let e = Env::new();
    let (code, _, _) = e.run(
        &e.main(),
        &[
            "journal",
            "add",
            "--lot",
            "menu",
            "--kind",
            "lesson",
            "--by",
            "lead",
            "keep it short",
        ],
    );
    assert_eq!(code, Some(0));
    e.run(
        &e.main(),
        &[
            "journal", "add", "--lot", "menu", "--kind", "decision", "other",
        ],
    );
    let (code, out, _) = e.run(
        &e.main(),
        &["journal", "show", "--kind", "lesson", "--json"],
    );
    assert_eq!(code, Some(0));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let entries = v["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "{out}");
    assert_eq!(entries[0]["kind"], "lesson");
    assert_eq!(entries[0]["text"], "keep it short");
    let (_, out, _) = e.run(
        &e.main(),
        &["journal", "show", "--kind", "decision", "--json"],
    );
    assert!(!out.contains("keep it short"), "{out}");
}

#[test]
fn help_lists_lesson() {
    let e = Env::new();
    let (code, out, _) = e.run(&e.main(), &["journal", "add", "--help"]);
    assert_eq!(code, Some(0));
    assert!(
        out.contains("[possible values: decision, state, note, lesson]"),
        "{out}"
    );
}

#[test]
fn an_empty_journal_prints_nothing_and_succeeds() {
    let e = Env::new();
    assert_eq!(
        e.run(&e.main(), &["journal", "show"]),
        (Some(0), String::new(), String::new())
    );
}

#[test]
fn a_refused_lot_exits_non_zero_with_the_rule() {
    let e = Env::new();
    let (code, out, err) = e.run(&e.main(), &["journal", "add", "--lot", "a_b", "x"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(
        err.contains("lot a_b cannot name a journal: 1 to 40 letters, digits, . or -, starting with a letter or a digit"),
        "{err}"
    );
}

#[test]
fn a_line_written_by_the_first_version_is_read_back_unchanged() {
    let e = Env::new();
    let fixture = include_str!("fixtures/journal/v1.jsonl");
    let state = e.main().join(".armadai/state");
    std::fs::create_dir_all(&state).unwrap();
    let mut lines = fixture.lines();
    std::fs::write(
        state.join("journal-menu.jsonl"),
        format!("{}\n", lines.next().unwrap()),
    )
    .unwrap();
    std::fs::write(
        state.join("journal.jsonl"),
        format!("{}\n", lines.next().unwrap()),
    )
    .unwrap();
    let (code, out, _) = e.run(&e.main(), &["journal", "show", "--json"]);
    assert_eq!(code, Some(0));
    let want: Vec<String> = fixture.lines().map(String::from).collect();
    assert_eq!(
        out,
        format!(
            "{{\"schema\":\"armadai.journal/1\",\"entries\":[{}]}}\n",
            want.join(",")
        )
    );
}

#[test]
fn the_fixtures_hold_nothing_private() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/journal");
    let mut seen = 0;
    for f in std::fs::read_dir(dir).unwrap().flatten() {
        let s = std::fs::read_to_string(f.path()).unwrap();
        for bad in ["/Users/", "/home/"] {
            assert!(!s.contains(bad), "{} holds {bad}", f.path().display());
        }
        seen += 1;
    }
    assert!(seen > 0);
}

/// Two processes appending 50 lines each to one lot, five times: no line is cut or mixed.
#[test]
fn two_processes_appending_leave_every_line_whole() {
    let e = Env::new();
    // about 3.9 KB (3-byte characters, under the 4096 bound): a line that crosses a page of the
    // page cache, where Linux shows a half-written line to a reader of the last byte
    let text = "€".repeat(1300);
    let file = e.main().join(".armadai/state/journal-menu.jsonl");
    for pass in 0..5 {
        let _ = std::fs::remove_file(&file);
        std::thread::scope(|s| {
            for who in ["p", "q"] {
                let (e, text) = (&e, &text);
                s.spawn(move || {
                    for i in 0..50 {
                        let t = format!("{who}{i} {text}");
                        let r = e.run(&e.main(), &["journal", "add", "--lot", "menu", &t]);
                        assert_eq!(r.0, Some(0), "{r:?}");
                    }
                });
            }
        });
        let body = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<_> = body.lines().collect();
        assert_eq!(lines.len(), 100, "pass {pass}");
        for l in &lines {
            let v: serde_json::Value = serde_json::from_str(l)
                .unwrap_or_else(|err| panic!("pass {pass}: not JSON ({err}): {l:.80}"));
            assert!(v["text"].as_str().unwrap().ends_with(&text), "pass {pass}");
        }
    }
}

fn line(ts: u64, kind: &str, lot: Option<&str>, by: Option<&str>, text: &str) -> String {
    let mut v = serde_json::json!({"schema": "armadai.journal/1", "ts": ts, "kind": kind});
    if let Some(l) = lot {
        v["lot"] = l.into();
    }
    if let Some(b) = by {
        v["by"] = b.into();
    }
    v["text"] = text.into();
    format!("{v}\n")
}

#[test]
fn the_lot_and_author_columns_are_as_wide_as_their_longest_value() {
    let e = Env::new();
    let state = e.main().join(".armadai/state");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(
        state.join("journal-long-lot.jsonl"),
        line(
            1763000000,
            "decision",
            Some("long-lot"),
            Some("reviewer"),
            "one",
        ),
    )
    .unwrap();
    std::fs::write(
        state.join("journal-a.jsonl"),
        line(1763000100, "state", Some("a"), None, "two"),
    )
    .unwrap();
    let (code, out, err) = e.run(&e.main(), &["journal", "show"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert_eq!(
        out,
        format!(
            "{}  long-lot  decision  reviewer  one\n{}  a         state     -         two\n",
            local(1763000000),
            local(1763000100)
        )
    );
}

#[test]
fn skipped_lines_are_counted_on_stderr_per_file_and_a_future_version_is_one_of_them() {
    let e = Env::new();
    let state = e.main().join(".armadai/state");
    std::fs::create_dir_all(&state).unwrap();
    let future = line(5, "note", None, None, "later").replace("journal/1", "journal/2");
    std::fs::write(
        state.join("journal.jsonl"),
        format!("not json\n{future}{}", line(6, "note", None, None, "kept")),
    )
    .unwrap();
    let (code, out, err) = e.run(&e.main(), &["journal", "show"]);
    assert_eq!(code, Some(0));
    assert_eq!(err, "journal.jsonl: 2 unreadable lines skipped\n");
    assert_eq!(out, format!("{}  (all)  note      -  kept\n", local(6)));
}

#[cfg(unix)]
#[test]
fn show_refuses_a_linked_journal_file_with_a_non_zero_code() {
    let e = Env::new();
    let state = e.main().join(".armadai/state");
    std::fs::create_dir_all(&state).unwrap();
    let target = e.dir.path().join("elsewhere.jsonl");
    std::fs::write(&target, line(1, "note", None, None, "x")).unwrap();
    std::os::unix::fs::symlink(&target, state.join("journal.jsonl")).unwrap();
    let (code, out, err) = e.run(&e.main(), &["journal", "show"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(
        err.contains("is a symbolic link; the journal is not read through it"),
        "{err}"
    );
}

#[test]
fn a_project_in_a_subfolder_writes_to_its_own_main_checkout_folder() {
    let e = Env::new();
    for d in [e.main(), e.wt()] {
        std::fs::create_dir_all(d.join("sub/.armadai")).unwrap();
        std::fs::write(d.join("sub/.armadai/project.yaml"), "schema_version: 1\n").unwrap();
    }
    let r = e.run(
        &e.wt().join("sub"),
        &["journal", "add", "--lot", "menu", "x"],
    );
    assert_eq!(r.0, Some(0), "{r:?}");
    assert!(
        e.main()
            .join("sub/.armadai/state/journal-menu.jsonl")
            .is_file()
    );
    assert!(!e.main().join(".armadai/state").exists());
}

/// `c/` holds the real `.armadai` naming `../lot-journal`; `a/x/wa` and `wb` are two worktrees
/// at different depths whose `.armadai` links to it; the main checkout has no project.
fn shared_site(e: &Env) -> (PathBuf, PathBuf, PathBuf) {
    let root = e.dir.path();
    let (c, wa, wb) = (root.join("c"), root.join("a/x/wa"), root.join("wb"));
    std::fs::create_dir_all(c.join(".armadai")).unwrap();
    std::fs::write(
        c.join(".armadai/project.yaml"),
        "schema_version: 1\nsessions:\n  journal_dir: ../lot-journal\n",
    )
    .unwrap();
    for w in [&wa, &wb] {
        std::fs::create_dir_all(w).unwrap();
        std::os::unix::fs::symlink(c.join(".armadai"), w.join(".armadai")).unwrap();
    }
    (c, wa, wb)
}

#[test]
fn journal_dir_is_shared_by_worktrees_of_different_depths() {
    let e = Env::new();
    let (_c, wa, wb) = shared_site(&e);
    let j = e.dir.path().join("lot-journal");
    std::fs::create_dir_all(&j).unwrap();
    let (code, ..) = e.run(&wa, &["journal", "add", "--lot", "l", "from-a"]);
    assert_eq!(code, Some(0));
    let (code, out, _) = e.run(&wb, &["journal", "show", "--lot", "l"]);
    assert_eq!(code, Some(0));
    assert!(out.ends_with("  from-a\n"), "{out}");
    assert!(j.join("journal-l.jsonl").is_file());
    assert!(!wa.join(".armadai/state").exists());
}

#[test]
fn a_missing_journal_dir_fails_with_the_next_step_and_writes_nothing() {
    let e = Env::new();
    let (_c, wa, _wb) = shared_site(&e);
    let (code, out, err) = e.run(&wa, &["journal", "add", "x"]);
    assert_eq!(code, Some(1));
    assert_eq!(out, "");
    let want = format!(
        "sessions.journal_dir leads to {}, which does not exist; create it, or fix the path in .armadai/project.yaml",
        std::fs::canonicalize(e.dir.path())
            .unwrap()
            .join("c/../lot-journal")
            .display()
    );
    assert_eq!(err.trim_end(), format!("Error: {want}"));
    assert!(!e.dir.path().join("lot-journal").exists());
}

#[test]
fn journal_add_refuses_a_gitdir_that_leads_nowhere() {
    let e = Env::new();
    // the worktree's git dir is gone: nothing says which main checkout keeps the journal
    std::fs::remove_dir(e.main().join(".git/worktrees/wt")).unwrap();
    let want = format!(
        "Error: journal refused: {}/.git does not lead to a git directory, where this checkout keeps its journal; repair it (git worktree repair) and run the command again\n",
        e.wt().canonicalize().unwrap().display()
    );
    for args in [&["journal", "add", "x"][..], &["journal", "show"][..]] {
        let (code, out, err) = e.run(&e.wt(), args);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (Some(1), "", want.as_str())
        );
    }
    assert!(!e.main().join(".armadai/state").exists());
    assert!(!e.wt().join(".armadai/state").exists());
}

#[cfg(unix)]
#[test]
fn a_named_journal_dir_is_refused_too_under_a_gitdir_that_leads_nowhere() {
    let e = Env::new();
    // the worktree shares the main checkout's `.armadai`, which names a folder
    let named = e.main().join("jdir");
    std::fs::create_dir_all(&named).unwrap();
    std::fs::write(
        e.main().join(".armadai/project.yaml"),
        "schema_version: 1\nsessions:\n  journal_dir: jdir\n",
    )
    .unwrap();
    std::fs::remove_dir_all(e.wt().join(".armadai")).unwrap();
    std::os::unix::fs::symlink(e.main().join(".armadai"), e.wt().join(".armadai")).unwrap();
    std::fs::remove_dir(e.main().join(".git/worktrees/wt")).unwrap();
    let want = format!(
        "Error: journal refused: {}/.git does not lead to a git directory, where this checkout keeps its journal; repair it (git worktree repair) and run the command again\n",
        e.wt().canonicalize().unwrap().display()
    );
    for args in [
        &["journal", "add", "--lot", "x", "hello"][..],
        &["journal", "show"][..],
    ] {
        let (code, out, err) = e.run(&e.wt(), args);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (Some(1), "", want.as_str()),
            "{args:?}"
        );
    }
    assert_eq!(std::fs::read_dir(&named).unwrap().count(), 0);
    assert!(!e.main().join(".armadai/state").exists());
}
