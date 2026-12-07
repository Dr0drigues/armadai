//! The contract the Herdr mod reads: `contracts/herdr-armadai/contract.json`
//! and the example of `armadai flow status --json`. The files are read at run
//! time (never `include_str!` from outside the crate, which must stay
//! publishable). Regenerate the example with `UPDATE_GOLDEN=1` only when the
//! document deliberately changes.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn contract_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/herdr-armadai")
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/herdr-contract")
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

fn contract() -> Value {
    let text = std::fs::read_to_string(contract_dir().join("contract.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// `armadai <args>` in `cwd`, with a throwaway `HOME`, config and Claude dir.
fn run(cwd: &Path, scratch: &Path, args: &[String]) -> std::process::Output {
    Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(cwd)
        .env("HOME", scratch)
        .env("ARMADAI_CONFIG_DIR", scratch.join("config"))
        .env("CLAUDE_CONFIG_DIR", scratch.join("claude"))
        .env("NO_COLOR", "1")
        .args(args)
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

/// The contract's `flow_status.args` plus `--session s1`, on the fixture.
fn flow_status_stdout() -> String {
    let scratch = tempfile::tempdir().unwrap();
    let root = project(scratch.path());
    let mut args: Vec<String> = contract()["flow_status"]["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap().to_string())
        .collect();
    args.extend(["--session".into(), "s1".into()]);
    let out = run(&root, scratch.path(), &args);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// Every value `path` (`a.b`, `a[].b`) reaches in `doc`; `None` stands for a
/// missing key, so that a renamed key is seen rather than skipped.
fn values<'a>(doc: &'a Value, path: &str) -> Vec<Option<&'a Value>> {
    let mut found = vec![Some(doc)];
    for part in path.split('.') {
        let (key, each) = match part.strip_suffix("[]") {
            Some(k) => (k, true),
            None => (part, false),
        };
        found = found
            .into_iter()
            .flat_map(|v| {
                // A null parent has no children; its own type is checked on its path.
                if matches!(v, Some(Value::Null)) {
                    return vec![];
                }
                let child = v.and_then(|v| v.get(key));
                match (child, each) {
                    (Some(Value::Array(items)), true) => items.iter().map(Some).collect(),
                    (Some(Value::Null), _) | (None, _) if each => vec![None],
                    (c, _) => vec![c],
                }
            })
            .collect();
    }
    found
}

#[test]
fn a_null_parent_has_no_child_values_and_a_renamed_key_is_missing() {
    let doc = serde_json::json!({ "session": null, "runs": [{ "flow": "f" }] });
    assert!(values(&doc, "session.last_event_at").is_empty());
    assert_eq!(values(&doc, "runs[].flow"), vec![Some(&Value::from("f"))]);
    assert_eq!(values(&doc, "runs[].lot"), vec![None]);
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[test]
fn every_contract_key_is_in_the_document_with_its_type() {
    let doc: Value = serde_json::from_str(&flow_status_stdout()).unwrap();
    let keys = contract()["flow_status"]["keys"].clone();
    for (path, union) in keys.as_object().unwrap() {
        let allowed: Vec<&str> = union.as_str().unwrap().split('|').collect();
        let found = values(&doc, path);
        assert!(!found.is_empty(), "{path}: the fixture reaches no value");
        for v in found {
            let v = v.unwrap_or_else(|| panic!("{path}: key missing from the document"));
            assert!(
                allowed.contains(&type_name(v)),
                "{path}: {} is not one of {allowed:?}",
                type_name(v)
            );
        }
    }
    assert_eq!(doc["schema"], contract()["flow_status"]["schema"]);
}

#[test]
fn the_example_is_the_document_of_the_fixture() {
    let rendered = flow_status_stdout();
    let doc: Value = serde_json::from_str(&rendered).unwrap();
    let golden = contract_dir().join("flow-status.example.json");
    if std::env::var("UPDATE_GOLDEN").is_ok_and(|v| !v.is_empty() && v != "0") {
        let mut text = serde_json::to_string_pretty(&doc).unwrap();
        text.push('\n');
        std::fs::write(&golden, text).unwrap();
        return;
    }
    let expected: Value =
        serde_json::from_str(&std::fs::read_to_string(&golden).unwrap_or_else(|_| {
            panic!(
                "missing {} : generate it with UPDATE_GOLDEN=1",
                golden.display()
            )
        }))
        .unwrap();
    assert_eq!(
        doc, expected,
        "regenerate with UPDATE_GOLDEN=1 if deliberate"
    );
}

#[test]
fn outside_a_project_flow_status_json_exits_with_the_contract_code() {
    let scratch = tempfile::tempdir().unwrap();
    let empty = scratch.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let args: Vec<String> = contract()["flow_status"]["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap().to_string())
        .collect();
    let out = run(&empty, scratch.path(), &args);
    let expected = contract()["flow_status"]["exit_code_outside_project"]
        .as_i64()
        .unwrap();
    assert_eq!(out.status.code(), Some(expected as i32), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}

#[test]
fn the_contract_is_versioned_and_names_its_files() {
    let c = contract();
    assert_eq!(c["contract"], "armadai.herdr-contract/1");
    assert_eq!(c["license"], "MIT");
    assert_eq!(
        c["provenance"],
        format!("armadai {}", env!("CARGO_PKG_VERSION"))
    );
    let mut listed: Vec<&str> = c["files"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    listed.sort();
    let mut on_disk: Vec<String> = std::fs::read_dir(contract_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    on_disk.sort();
    assert_eq!(listed, on_disk);
}

#[test]
fn the_example_holds_nothing_private() {
    let mut files = vec![contract_dir().join("flow-status.example.json")];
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
