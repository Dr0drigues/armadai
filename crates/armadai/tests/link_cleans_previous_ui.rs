//! What a project linked by the version before #626 (`ui.panel`, `ui.flow_band`,
//! `ui.status_line`, `ui.subagent_status_line`, a strict gate, a grant level, a flow) gets
//! from `link` and `unlink` now that nothing writes the `armadai-ui` plugin or the
//! `statusLine` any more. The fixture `tests/fixtures/linked-before-clean/` was written by
//! master 5a4ecd3 (`armadai link --target claude`): `before/` is the project before that
//! link, `linked/` after it, `settings-without-ui.json` what that version wrote for the same
//! project without the `ui` keys. `armadai/` stands for `.armadai/` there, whose own
//! `.gitignore` would hide the manifest.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/linked-before-clean")
        .join(name)
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_str().unwrap().to_string();
        // `armadai/` of the fixture is the project's `.armadai/`
        let name = if name == "armadai" {
            ".armadai".to_string()
        } else {
            name
        };
        if p.is_dir() {
            copy_tree(&p, &to.join(name));
        } else {
            std::fs::copy(&p, to.join(name)).unwrap();
        }
    }
}

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    /// A copy of `before/` or `linked/`.
    fn new(which: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        for d in ["home", "config", "claude"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        copy_tree(&fixture(which), &dir.path().join("project"));
        Env { dir }
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(self.root())
            .env("HOME", self.dir.path().join("home"))
            .env("ARMADAI_CONFIG_DIR", self.dir.path().join("config"))
            .env("CLAUDE_CONFIG_DIR", self.dir.path().join("claude"))
            .args(args)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }

    fn settings(&self) -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(self.root().join(".claude/settings.json")).unwrap(),
        )
        .unwrap()
    }

    /// Every file under the project, relative, with its bytes (settings.json is compared
    /// as a value: link rewrites it indented).
    fn files(&self) -> Vec<(PathBuf, String)> {
        let mut out = Vec::new();
        walk(&self.root(), &self.root(), &mut out);
        out.sort();
        out
    }
}

fn walk(root: &Path, at: &Path, out: &mut Vec<(PathBuf, String)>) {
    for e in std::fs::read_dir(at).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(root, &p, out);
        } else {
            let rel = p.strip_prefix(root).unwrap().to_path_buf();
            let text = std::fs::read_to_string(&p).unwrap();
            out.push((rel, text));
        }
    }
}

fn stale_lines(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .filter(|l| l.starts_with("claude: stale "))
        .collect()
}

const PLUGIN_FILES: [&str; 6] = [
    ".claude-plugin/marketplace.json",
    ".claude-plugin/plugin.json",
    "hooks/hooks.json",
    "hooks/register.js",
    "panel.json",
    "settings.json",
];

#[test]
fn relink_removes_what_the_previous_version_wrote() {
    let env = Env::new("linked");
    let before = env.settings();
    assert!(
        before.get("statusLine").is_some(),
        "the fixture must carry a statusLine"
    );
    let (code, stdout) = env.run(&["link", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");

    assert!(!env.root().join(".armadai/plugins").exists());
    // whole document: the user's `model` and `Stop` hook, the gate, the recording hooks,
    // the grant hook and the three guard rules stay, the three ui keys go
    assert_eq!(
        std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
        std::fs::read_to_string(fixture("settings-without-ui.json")).unwrap()
    );
    let mut want: Vec<String> = PLUGIN_FILES
        .iter()
        .map(|f| format!("claude: stale .armadai/plugins/armadai-ui/{f}: compiled (removed: no longer produced)"))
        .collect();
    want.sort();
    assert_eq!(stale_lines(&stdout), want);
    let manifest = std::fs::read_to_string(env.root().join(".armadai/link-manifest.yaml")).unwrap();
    assert!(manifest.starts_with("version: 1\n"), "{manifest}");
    assert!(!manifest.contains("kind: plugin"), "{manifest}");
}

#[test]
fn unlink_alone_leaves_a_never_linked_project() {
    let env = Env::new("linked");
    let (code, stdout) = env.run(&["unlink", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");
    let initial = Env::new("before");
    let files = |e: &Env| -> BTreeSet<PathBuf> { e.files().into_iter().map(|(p, _)| p).collect() };
    assert_eq!(files(&env), files(&initial));
    for ((p, got), (_, want)) in env.files().into_iter().zip(initial.files()) {
        if p.ends_with("settings.json") {
            continue;
        }
        assert_eq!(got, want, "{}", p.display());
    }
    assert_eq!(env.settings(), initial.settings());
    assert!(!env.root().join(".armadai/plugins").exists());
}

#[test]
fn edited_plugin_file_and_status_line_stay() {
    let env = Env::new("linked");
    let panel = env.root().join(".armadai/plugins/armadai-ui/panel.json");
    let mut text = std::fs::read_to_string(&panel).unwrap();
    text.push('\n');
    std::fs::write(&panel, &text).unwrap();
    let mut settings = env.settings();
    settings["statusLine"]["command"] = Value::String("my-own-bar.sh".into());
    let path = env.root().join(".claude/settings.json");
    std::fs::write(&path, serde_json::to_string_pretty(&settings).unwrap()).unwrap();

    let (code, stdout) = env.run(&["link", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");

    assert_eq!(
        std::fs::read_to_string(&panel).unwrap(),
        text,
        "the edited file stays as it is"
    );
    let left: Vec<PathBuf> = env
        .files()
        .into_iter()
        .map(|(p, _)| p)
        .filter(|p| p.starts_with(".armadai/plugins"))
        .collect();
    assert_eq!(
        left,
        [PathBuf::from(".armadai/plugins/armadai-ui/panel.json")]
    );
    let kept = "claude: stale .armadai/plugins/armadai-ui/panel.json: approximated (stale file left in place: edited since link wrote it)";
    assert_eq!(stdout.lines().filter(|l| *l == kept).count(), 1, "{stdout}");
    let bar = "claude: stale statusLine in .claude/settings.json: approximated (left in place: edited since link wrote it)";
    assert_eq!(stdout.lines().filter(|l| *l == bar).count(), 1, "{stdout}");
    // the edited bar stays whole; the plugin keys, still as link wrote them, go
    let after = env.settings();
    assert_eq!(after["statusLine"], settings["statusLine"]);
    assert!(after.get("enabledPlugins").is_none() && after.get("extraKnownMarketplaces").is_none());
}

#[test]
fn the_previous_manifest_is_read() {
    // `unlink` reads the manifest the previous version wrote, plugin entries included: its
    // output names each of their files as deleted, which a fallback to the compiled plan
    // (no plugin any more) could not do
    let env = Env::new("linked");
    let (code, stdout) = env.run(&["unlink", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");
    for f in PLUGIN_FILES {
        let line = format!(".armadai/plugins/armadai-ui/{f}");
        assert!(
            stdout
                .lines()
                .any(|l| l.starts_with("  deleted ") && l.ends_with(&line)),
            "{line} not deleted:\n{stdout}"
        );
    }
    let want = "Unlinked 'claude': 7 deleted, 0 kept, 0 already absent.";
    assert_eq!(stdout.lines().filter(|l| *l == want).count(), 1, "{stdout}");
}

#[test]
fn opencode_and_legacy_report_no_ui_or_herdr_line() {
    let env = Env::new("before");
    let yaml = env.root().join(".armadai/project.yaml");
    let mut text = std::fs::read_to_string(&yaml).unwrap();
    text.push_str("herdr: true\n");
    std::fs::write(&yaml, text).unwrap();
    for target in ["opencode", "codex", "copilot"] {
        let (code, stdout) = env.run(&["link", "--target", target]);
        assert_eq!(code, Some(0), "{target}: {stdout}");
        let report = stdout.split_once("Conformance report:\n").unwrap().1;
        let bad: Vec<&str> = report
            .lines()
            .filter(|l| {
                l.split_once(": ")
                    .is_some_and(|(_, e)| e.starts_with("ui") || e.starts_with("herdr"))
            })
            .collect();
        assert!(bad.is_empty(), "{target}: {bad:?}");
    }
}

#[test]
fn an_edited_native_key_left_in_place_is_not_reported_as_the_status_line() {
    let env = Env::new("before");
    let yaml = env.root().join(".armadai/project.yaml");
    let original = std::fs::read_to_string(&yaml).unwrap();
    std::fs::write(
        &yaml,
        format!("{original}native:\n  claude:\n    cleanupPeriodDays: 5\n"),
    )
    .unwrap();
    let (code, stdout) = env.run(&["link", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");
    assert_eq!(env.settings()["cleanupPeriodDays"], 5);

    // the user edits the value, then the key leaves project.yaml
    let path = env.root().join(".claude/settings.json");
    let mut settings = env.settings();
    settings["cleanupPeriodDays"] = Value::from(9);
    std::fs::write(&path, serde_json::to_string_pretty(&settings).unwrap()).unwrap();
    std::fs::write(&yaml, original).unwrap();
    let (code, stdout) = env.run(&["link", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");

    assert_eq!(
        env.settings()["cleanupPeriodDays"],
        9,
        "the edited value stays"
    );
    let named: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("claude: stale "))
        .collect();
    assert_eq!(named, Vec::<&str>::new(), "{stdout}");
}

const BAR_LINE: &str = "claude: stale statusLine in .claude/settings.json: approximated (left in place: edited since link wrote it)";

#[test]
fn unlink_names_an_edited_status_line_it_leaves_and_only_then() {
    let count = |stdout: &str| stdout.lines().filter(|l| *l == BAR_LINE).count();
    // edited: kept, and named once
    let env = Env::new("linked");
    let mut settings = env.settings();
    settings["statusLine"]["command"] = Value::String("my-own-bar.sh".into());
    let path = env.root().join(".claude/settings.json");
    std::fs::write(&path, serde_json::to_string_pretty(&settings).unwrap()).unwrap();
    let (code, stdout) = env.run(&["unlink", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");
    assert_eq!(env.settings()["statusLine"], settings["statusLine"]);
    assert_eq!(count(&stdout), 1, "{stdout}");
    // untouched: removed, not named
    let env = Env::new("linked");
    let (code, stdout) = env.run(&["unlink", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");
    assert!(env.settings().get("statusLine").is_none());
    assert_eq!(count(&stdout), 0, "{stdout}");
    // another owned key edited, the bar untouched: that key stays, no line about the bar
    let env = Env::new("linked");
    let manifest = env.root().join(".armadai/link-manifest.yaml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    let with_key = text.replacen(
        "        keys:\n",
        "        keys:\n          cleanupPeriodDays: 5\n",
        1,
    );
    assert_ne!(with_key, text, "the fixture manifest has a keys: block");
    std::fs::write(&manifest, with_key).unwrap();
    let mut settings = env.settings();
    settings["cleanupPeriodDays"] = Value::from(9);
    let path = env.root().join(".claude/settings.json");
    std::fs::write(&path, serde_json::to_string_pretty(&settings).unwrap()).unwrap();
    let (code, stdout) = env.run(&["unlink", "--target", "claude"]);
    assert_eq!(code, Some(0), "{stdout}");
    assert_eq!(
        env.settings()["cleanupPeriodDays"],
        9,
        "the edited key stays"
    );
    assert!(env.settings().get("statusLine").is_none());
    assert_eq!(count(&stdout), 0, "{stdout}");
}

#[test]
fn unlink_dry_run_announces_an_edited_status_line_only_then_and_changes_nothing() {
    let count = |stdout: &str| stdout.lines().filter(|l| *l == BAR_LINE).count();
    let dry = |env: &Env| {
        let before = env.files();
        let (code, stdout) = env.run(&["unlink", "--target", "claude", "--dry-run"]);
        assert_eq!(code, Some(0), "{stdout}");
        assert_eq!(env.files(), before, "a dry run changes nothing on disk");
        stdout
    };
    let write_settings = |env: &Env, settings: &Value| {
        let path = env.root().join(".claude/settings.json");
        std::fs::write(path, serde_json::to_string_pretty(settings).unwrap()).unwrap();
    };
    // edited bar: named once
    let env = Env::new("linked");
    let mut settings = env.settings();
    settings["statusLine"]["command"] = Value::String("my-own-bar.sh".into());
    write_settings(&env, &settings);
    assert_eq!(count(&dry(&env)), 1);
    // untouched bar: not named
    let env = Env::new("linked");
    assert_eq!(count(&dry(&env)), 0);
    // another owned key edited, the bar untouched: not named
    let env = Env::new("linked");
    let manifest = env.root().join(".armadai/link-manifest.yaml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    let with_key = text.replacen(
        "        keys:\n",
        "        keys:\n          cleanupPeriodDays: 5\n",
        1,
    );
    assert_ne!(with_key, text);
    std::fs::write(&manifest, with_key).unwrap();
    let mut settings = env.settings();
    settings["cleanupPeriodDays"] = Value::from(9);
    write_settings(&env, &settings);
    assert_eq!(count(&dry(&env)), 0);
}

#[test]
fn link_names_an_edited_status_line_it_keeps_when_no_armadai_hook_remains() {
    let count = |stdout: &str| stdout.lines().filter(|l| *l == BAR_LINE).count();
    let relink = |edit: bool| {
        let env = Env::new("linked");
        // no coordinator, no policy, no flow: no ArmadAI hook or key is left to merge
        std::fs::remove_dir_all(env.root().join(".armadai/flows")).unwrap();
        std::fs::write(
            env.root().join(".armadai/project.yaml"),
            "schema_version: 1\n",
        )
        .unwrap();
        let mut settings = env.settings();
        if edit {
            settings["statusLine"]["command"] = Value::String("my-own-bar.sh".into());
            let path = env.root().join(".claude/settings.json");
            std::fs::write(path, serde_json::to_string_pretty(&settings).unwrap()).unwrap();
        }
        let (code, stdout) = env.run(&["link", "--target", "claude"]);
        assert_eq!(code, Some(0), "{stdout}");
        (env, settings, stdout)
    };
    let (env, settings, stdout) = relink(true);
    assert_eq!(env.settings()["statusLine"], settings["statusLine"]);
    assert_eq!(count(&stdout), 1, "{stdout}");
    let (env, _, stdout) = relink(false);
    assert!(env.settings().get("statusLine").is_none());
    assert_eq!(count(&stdout), 0, "{stdout}");
}
