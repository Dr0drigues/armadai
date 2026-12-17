//! `armadai flow status --json` on a fixed project: the document is compared with
//! `tests/golden/flow-status/json.example.json`. Regenerate it with `UPDATE_GOLDEN=1` only
//! when the document deliberately changes.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn golden() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/flow-status/json.example.json")
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flow-status-json")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// `armadai flow status --json` in `cwd`, with a throwaway `HOME`, config and Claude dir.
fn run(cwd: &Path, scratch: &Path, extra: &[&str]) -> std::process::Output {
    Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(cwd)
        .env("HOME", scratch)
        .env("ARMADAI_CONFIG_DIR", scratch.join("config"))
        .env("CLAUDE_CONFIG_DIR", scratch.join("claude"))
        .env("NO_COLOR", "1")
        .args(["flow", "status", "--json"])
        .args(extra)
        .timeout(std::time::Duration::from_secs(20))
        .output()
        .unwrap()
}

/// The fixture project with session `s1` in place; returns its root.
fn project(scratch: &Path) -> PathBuf {
    let root = scratch.join("project");
    copy_dir(&fixture().join("project"), &root);
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let logs = root.join(".armadai/state/claude");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::copy(fixture().join("log.jsonl"), logs.join("s1.jsonl")).unwrap();
    root
}

fn flow_status_stdout() -> String {
    let scratch = tempfile::tempdir().unwrap();
    let root = project(scratch.path());
    let out = run(&root, scratch.path(), &["--session", "s1"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_example_is_the_document_of_the_fixture() {
    let doc: Value = serde_json::from_str(&flow_status_stdout()).unwrap();
    if std::env::var("UPDATE_GOLDEN").is_ok_and(|v| !v.is_empty() && v != "0") {
        let mut text = serde_json::to_string_pretty(&doc).unwrap();
        text.push('\n');
        std::fs::write(golden(), text).unwrap();
        return;
    }
    let expected: Value =
        serde_json::from_str(&std::fs::read_to_string(golden()).unwrap_or_else(|_| {
            panic!(
                "missing {} : generate it with UPDATE_GOLDEN=1",
                golden().display()
            )
        }))
        .unwrap();
    assert_eq!(
        doc, expected,
        "regenerate with UPDATE_GOLDEN=1 if deliberate"
    );
}

#[test]
fn outside_a_project_flow_status_json_exits_with_its_code() {
    let scratch = tempfile::tempdir().unwrap();
    let empty = scratch.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let out = run(&empty, scratch.path(), &[]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}

#[test]
fn the_example_holds_nothing_private() {
    let mut files = vec![golden()];
    let mut stack = vec![fixture()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                files.push(p);
            }
        }
    }
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for bad in ["/Users/", "/home/", "@"] {
            assert!(!text.contains(bad), "{}: holds {bad:?}", f.display());
        }
    }
}
