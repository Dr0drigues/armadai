//! `link` and `unlink` show the `ignored-ui-key` / `ignored-herdr-key` warnings on stderr,
//! once each, and `link` writes nothing for those keys.

use assert_cmd::Command;

const PACK_YAML: &str = "schema_version: 1\ncoordinator: lead\npack:\n  name: demo\n  source: https://example.com/packs.git\n  version: '1.0.0'\nui: { panel: true }\nherdr: { sessions: [] }\n";

const YAML: &str =
    "schema_version: 1\ncoordinator: lead\nui: { panel: true }\nherdr: { sessions: [] }\n";

fn run(sub: &str) -> (std::path::PathBuf, tempfile::TempDir, String) {
    run_with(sub, YAML)
}

fn run_with(sub: &str, yaml: &str) -> (std::path::PathBuf, tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    std::fs::create_dir_all(root.join(".armadai/agents")).unwrap();
    std::fs::create_dir_all(dir.path().join("home")).unwrap();
    std::fs::write(root.join(".armadai/project.yaml"), yaml).unwrap();
    std::fs::write(
        root.join(".armadai/agents/lead.md"),
        "---\ndescription: Leads\n---\nYou lead.\n",
    )
    .unwrap();
    let root = root.canonicalize().unwrap();
    let go = |sub: &str| {
        Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(&root)
            .env("HOME", dir.path().join("home"))
            .env("ARMADAI_CONFIG_DIR", dir.path().join("config"))
            .env("CLAUDE_CONFIG_DIR", dir.path().join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .args([sub, "--target", "claude"])
            .output()
            .unwrap()
    };
    if sub == "unlink" && yaml == YAML {
        assert!(go("link").status.success());
    }
    let out = go(sub);
    assert!(out.status.success(), "{out:?}");
    (root, dir, String::from_utf8_lossy(&out.stderr).into_owned())
}

fn want(root: &std::path::Path, ui: usize, herdr: usize) -> Vec<String> {
    let f = root.join(".armadai/project.yaml");
    let tail = "this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml";
    vec![
        format!(
            "{}:{ui}:1: warning[ignored-ui-key]: ui: {tail}",
            f.display()
        ),
        format!(
            "{}:{herdr}:1: warning[ignored-herdr-key]: herdr: {tail}",
            f.display()
        ),
    ]
}

fn warning_lines(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter(|l| l.contains("warning["))
        .map(str::to_string)
        .collect()
}

#[test]
fn link_prints_the_ignored_key_warnings() {
    let (root, _d, err) = run("link");
    assert_eq!(warning_lines(&err), want(&root, 3, 4), "{err}");
    assert!(!root.join(".armadai/plugins").exists());
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).unwrap_or_default();
    for k in ["statusLine", "enabledPlugins", "extraKnownMarketplaces"] {
        assert!(!settings.contains(k), "{k}: {settings}");
    }
    let md = std::fs::read_to_string(root.join("CLAUDE.md")).unwrap_or_default();
    assert!(!md.contains("hc send") && !md.contains("hc run"), "{md}");
}

#[test]
fn unlink_prints_the_ignored_key_warnings() {
    let (root, _d, err) = run("unlink");
    assert_eq!(warning_lines(&err), want(&root, 3, 4), "{err}");
}

#[test]
fn unlink_prints_the_ignored_key_warnings_when_the_pack_is_unreadable() {
    let (root, _d, err) = run_with("unlink", PACK_YAML);
    assert!(err.contains("pack.lock"), "{err}");
    assert_eq!(warning_lines(&err), want(&root, 7, 8), "{err}");
}

/// `unlink` never showed the permission-level warnings (`grant-*`): only the two ignored
/// keys, even when the project has a broad rule.
#[test]
fn unlink_shows_no_grant_warning_but_still_the_ignored_keys() {
    let yaml = "schema_version: 1\ncoordinator: lead\npolicy:\n  grants:\n    wide:\n      allow: [\"Bash(*)\"]\nui: { panel: true }\nherdr: { sessions: [] }\n";
    let (root, _d, err) = run_with("unlink", yaml);
    assert!(!err.contains("grant-"), "{err}");
    assert_eq!(warning_lines(&err), want(&root, 7, 8), "{err}");
}

/// Same through the unreadable-pack branch: no `grant-*` line, the two ignored keys only.
#[test]
fn unlink_shows_no_grant_warning_when_the_pack_is_unreadable() {
    let yaml = "schema_version: 1\ncoordinator: lead\npack:\n  name: demo\n  source: https://example.com/packs.git\n  version: '1.0.0'\npolicy:\n  grants:\n    wide:\n      allow: [\"Bash(*)\"]\nui: { panel: true }\nherdr: { sessions: [] }\n";
    let (root, _d, err) = run_with("unlink", yaml);
    assert!(err.contains("pack.lock"), "{err}");
    assert!(!err.contains("grant-"), "{err}");
    assert_eq!(warning_lines(&err), want(&root, 11, 12), "{err}");
}
