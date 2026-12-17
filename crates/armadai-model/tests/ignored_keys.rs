use std::path::Path;

use armadai_model::*;
use serde_json::json;

fn write_manifest(text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".armadai")).unwrap();
    std::fs::write(dir.path().join(".armadai/project.yaml"), text).unwrap();
    dir
}

fn warning(key: &str) -> String {
    format!(
        "{key}: this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml"
    )
}

fn ignored(root: &Path) -> Vec<Diagnostic> {
    validate(root)
        .into_iter()
        .filter(|d| d.code.starts_with("ignored-"))
        .collect()
}

#[test]
fn ui_and_herdr_of_any_value_warn_once_each() {
    for (value, key) in [
        ("{ panel: \"yes\", unknown: [1, 2] }", "ui"),
        ("~", "ui"),
        ("7", "ui"),
        ("true", "herdr"),
        ("{ sessions: [{ name: \"-x\", kind: \"nope\" }] }", "herdr"),
        ("text", "herdr"),
    ] {
        let dir = write_manifest(&format!("schema_version: 1\n{key}: {value}\n"));
        let all = validate(dir.path());
        assert!(
            all.iter().all(|d| d.severity == Severity::Warning),
            "{key}: {value}: {all:?}"
        );
        let got: Vec<_> = all
            .iter()
            .map(|d| (d.code, d.severity, d.line, d.message.as_str()))
            .collect();
        assert_eq!(
            got,
            [(
                format!("ignored-{key}-key").as_str(),
                Severity::Warning,
                Some(2),
                warning(key).as_str()
            )],
            "{key}: {value}"
        );
    }
}

#[test]
fn both_keys_each_get_their_own_warning() {
    let dir = write_manifest("schema_version: 1\nui: ~\nherdr: false\n");
    let got: Vec<_> = ignored(dir.path())
        .iter()
        .map(|d| (d.code, d.line))
        .collect();
    assert_eq!(
        got,
        [("ignored-ui-key", Some(2)), ("ignored-herdr-key", Some(3))]
    );
}

#[test]
fn no_ignored_key_warning_without_the_keys() {
    let dir = write_manifest("schema_version: 1\nname: x\n");
    assert_eq!(ignored(dir.path()), []);
}

#[test]
fn the_writer_drops_ui_and_herdr() {
    let with = write_manifest("schema_version: 1\nname: x\nui: ~\nherdr: { sessions: [] }\n");
    let without = write_manifest("schema_version: 1\nname: x\n");
    let render = |dir: &tempfile::TempDir| {
        let out = tempfile::tempdir().unwrap();
        write_project(&load_project(dir.path()).project.unwrap(), out.path()).unwrap();
        std::fs::read_to_string(out.path().join(".armadai/project.yaml")).unwrap()
    };
    assert_eq!(render(&with), "schema_version: 1\nname: x\n");
    assert_eq!(render(&with), render(&without));
}

#[test]
fn a_pack_key_warns_the_same() {
    let merged = pack::merge_manifest_values(
        &json!({"schema_version": 1, "ui": {"panel": true}, "herdr": true}),
        &json!({"schema_version": 1, "name": "x"}),
    );
    let dir = write_manifest(&serde_json::to_string(&merged).unwrap());
    let got: Vec<_> = ignored(dir.path())
        .iter()
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert_eq!(
        got,
        [
            ("ignored-ui-key", warning("ui")),
            ("ignored-herdr-key", warning("herdr")),
        ]
    );
}
