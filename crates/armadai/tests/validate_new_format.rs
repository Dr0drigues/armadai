//! `armadai validate` on the new `.armadai/project.yaml` format.

use assert_cmd::Command;
use tempfile::TempDir;

fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (p, c) in files {
        let path = dir.path().join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, c).unwrap();
    }
    dir
}

fn validate(dir: &TempDir, extra: &[&str]) -> assert_cmd::assert::Assert {
    let cfg = tempfile::tempdir().unwrap();
    Command::cargo_bin("armadai")
        .unwrap()
        .env("ARMADAI_CONFIG_DIR", cfg.path())
        .env("NO_COLOR", "1")
        .arg("validate")
        .arg(dir.path())
        .args(extra)
        .assert()
}

const M: (&str, &str) = (".armadai/project.yaml", "schema_version: 1\n");
const DEV: (&str, &str) = (
    ".armadai/agents/dev.md",
    "---\ndescription: dev\n---\nBody\n",
);
const BAD_FLOW: (&str, &str) = (".armadai/flows/f.yaml", "steps:\n  a: { agent: ghost }\n");

#[test]
fn valid_new_project_exits_0() {
    let dir = project(&[M, DEV, (".armadai/flows/f.yaml", "sequence: [dev]\n")]);
    let out = validate(&dir, &[]).success().get_output().stdout.clone();
    assert!(String::from_utf8_lossy(&out).contains("0 error(s), 0 warning(s)"));
}

#[test]
fn invalid_new_project_exits_1_and_prints_position() {
    let dir = project(&[M, BAD_FLOW]);
    let out = validate(&dir, &[])
        .failure()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8_lossy(&out);
    assert!(
        out.contains(".armadai/flows/f.yaml:2:15: error[unknown-agent]"),
        "{out}"
    );
    assert!(out.contains("1 error(s), 0 warning(s)"), "{out}");
}

#[test]
fn warnings_alone_exit_0() {
    let dir = project(&[
        M,
        DEV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: b, to: a }\n",
        ),
    ]);
    let out = validate(&dir, &[]).success().get_output().stdout.clone();
    let out = String::from_utf8_lossy(&out);
    assert!(out.contains("warning[no-entry-step]"), "{out}");
    assert!(out.contains("0 error(s), 1 warning(s)"), "{out}");
}

#[test]
fn json_output_is_pure_json() {
    let dir = project(&[M, BAD_FLOW]);
    let out = validate(&dir, &["--json"])
        .failure()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let v: Vec<serde_json::Value> = serde_json::from_slice(&out).unwrap();
    assert_eq!(v.len(), 1);
    for k in [
        "severity", "code", "file", "path", "line", "column", "message", "hint",
    ] {
        assert!(v[0].get(k).is_some(), "{k} in {}", v[0]);
    }
    assert_eq!(v[0]["code"], "unknown-agent");
    assert_eq!(v[0]["severity"], "error");
    assert_eq!(v[0]["line"], 2);
    assert_eq!(v[0]["column"], 15);
}

#[test]
fn json_of_a_valid_project_is_an_empty_array() {
    let dir = project(&[M, DEV]);
    let out = validate(&dir, &["--json"])
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(String::from_utf8(out).unwrap().trim(), "[]");
}

#[test]
fn a_legacy_project_is_an_error_asking_for_migrate() {
    for args in [&[][..], &["--json"][..]] {
        let dir = project(&[("armadai.yaml", "agents: []\n")]);
        let a = validate(&dir, args).failure();
        let err = String::from_utf8_lossy(&a.get_output().stderr).into_owned();
        assert!(
            err.contains("legacy format, run `armadai migrate`"),
            "{err}"
        );
    }
}

#[test]
fn new_format_never_shows_the_invitation() {
    let dir = project(&[M]);
    let out = validate(&dir, &[]).success().get_output().stdout.clone();
    assert!(!String::from_utf8_lossy(&out).contains("legacy format"));
}

/// The pack path `validate --help` shows as an example exists and validates,
/// run from the repository root as the example implies.
#[test]
fn the_help_example_pack_validates() {
    let help = Command::cargo_bin("armadai")
        .unwrap()
        .args(["validate", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8_lossy(&help.stdout).into_owned();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let examples: Vec<&str> = help
        .lines()
        .filter_map(|l| l.trim().strip_prefix("armadai validate "))
        .filter(|p| !p.starts_with('/'))
        .collect();
    assert!(!examples.is_empty(), "{help}");
    for path in examples {
        let cfg = tempfile::tempdir().unwrap();
        Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(&root)
            .env("ARMADAI_CONFIG_DIR", cfg.path())
            .args(["validate", path])
            .assert()
            .success();
    }
}

#[test]
fn a_skill_path_missing_from_its_folder_is_one_warning() {
    let dir = project(&[
        M,
        DEV,
        (
            ".armadai/skills/s/SKILL.md",
            "---\nname: s\ndescription: A skill\n---\nRun scripts/run.sh then scripts/missing.sh\n",
        ),
        (".armadai/skills/s/scripts/run.sh", "#!/bin/sh\n"),
    ]);
    let out = validate(&dir, &[]).success().get_output().stdout.clone();
    let out = String::from_utf8_lossy(&out).replace(&dir.path().display().to_string(), "<root>");
    assert_eq!(
        out,
        "<root>/.armadai/skills/s/SKILL.md:5:25: warning[skill-missing-path]: `scripts/missing.sh` is named here but is not in the skill folder\n  hint: add it to .armadai/skills/s/, or correct the path\n0 error(s), 1 warning(s)\n"
    );
}

const IGNORED_KEYS: &str = "schema_version: 1\nui: { status_line: maybe }\nherdr: true\n";

#[test]
fn ui_and_herdr_keys_warn_and_exit_0_with_the_exact_lines() {
    let dir = project(&[(".armadai/project.yaml", IGNORED_KEYS)]);
    let out = validate(&dir, &[]).success().get_output().stdout.clone();
    let out = String::from_utf8_lossy(&out);
    let root = dir.path().display();
    let tail = "this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml";
    let want = [
        format!("{root}/.armadai/project.yaml:2:1: warning[ignored-ui-key]: ui: {tail}"),
        format!("{root}/.armadai/project.yaml:3:1: warning[ignored-herdr-key]: herdr: {tail}"),
        "0 error(s), 2 warning(s)".to_string(),
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

#[test]
fn ui_and_herdr_keys_in_json_are_exactly_two_warnings() {
    let dir = project(&[(".armadai/project.yaml", IGNORED_KEYS)]);
    let out = validate(&dir, &["--json"])
        .success()
        .get_output()
        .stdout
        .clone();
    let v: Vec<serde_json::Value> = serde_json::from_slice(&out).unwrap();
    let tail = "this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml";
    let got: Vec<_> = v
        .iter()
        .map(|d| {
            (
                d["severity"].as_str(),
                d["code"].as_str(),
                d["message"].as_str().map(String::from),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (
                Some("warning"),
                Some("ignored-ui-key"),
                Some(format!("ui: {tail}"))
            ),
            (
                Some("warning"),
                Some("ignored-herdr-key"),
                Some(format!("herdr: {tail}"))
            ),
        ]
    );
}

#[test]
fn validate_refuses_a_registries_key_in_project_yaml() {
    // Project registries were dropped on purpose (#479): they live in the user's registries.yaml.
    let dir = project(&[(
        ".armadai/project.yaml",
        "schema_version: 1\nregistries:\n  starters:\n    - https://example.com/s.git\n",
    )]);
    let out = validate(&dir, &[])
        .failure()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8_lossy(&out);
    let line = format!(
        "{}/.armadai/project.yaml:2:1: error[invalid-yaml]: unknown field `registries`, expected one of `schema_version`, `name`, `pack`, `standards`, `targets`, `outputs`, `coordinator`, `policy`, `native`, `ui`, `sessions`, `docs`, `herdr`",
        dir.path().display()
    );
    assert!(out.lines().any(|l| l == line), "{out}");
    assert!(
        out.lines().any(|l| l == "1 error(s), 0 warning(s)"),
        "{out}"
    );
}
