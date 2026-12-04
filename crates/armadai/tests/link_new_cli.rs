//! `armadai link` / `unlink` on the canonical model, end to end (step 2, Task 6):
//! refusal of a legacy project, `--dry-run` and `--json` purity, `native` files,
//! files shared with the user (`.claude/settings.json`, the root `CLAUDE.md`),
//! stale files, the no-manifest fallback.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use assert_cmd::Command;

const PROJECT: &[(&str, &str)] = &[
    (
        ".armadai/project.yaml",
        "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n",
    ),
    (
        ".armadai/agents/lead.md",
        "---\ndescription: Leads\n---\nYou lead.\n",
    ),
    (
        ".armadai/agents/dev.md",
        "---\ndescription: Writes code\n---\nYou write code.\n",
    ),
    (
        ".armadai/skills/notes/SKILL.md",
        "---\nname: notes\ndescription: Notes\n---\nTake notes.\n",
    ),
    (
        ".armadai/flows/ship.yaml",
        "steps:\n  plan: { agent: lead }\n  build: { agent: dev }\nlinks:\n  - { from: plan, to: build }\n",
    ),
    (
        ".armadai/automations/fmt.yaml",
        "event: after-tool\nrun: cargo fmt\n",
    ),
];

/// A user's own Claude settings (hooks, permissions, an unknown key) and CLAUDE.md.
const USER_SETTINGS: &str = r#"{"zeta": 1, "permissions": {"allow": ["Bash(ls)"]}, "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "./mine.sh"}]}]}}"#;
const USER_CLAUDE_MD: &str = "# My notes\n\nKeep me.\n";

fn write(root: &Path, files: &[(&str, &str)]) {
    for (p, c) in files {
        let path = root.join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, c).unwrap();
    }
}

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("project")).unwrap();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        write(&dir.path().join("project"), files);
        Env { dir }
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    fn run(&self, args: &[&str]) -> (bool, String, String) {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(self.root())
            .env("ARMADAI_CONFIG_DIR", self.dir.path().join("config"))
            .env("CLAUDE_CONFIG_DIR", self.dir.path().join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn ok(&self, args: &[&str]) -> String {
        let (ok, stdout, stderr) = self.run(args);
        assert!(ok, "{args:?} failed:\n{stdout}\n{stderr}");
        stdout
    }
}

/// Every file under `root` (bytes; `settings.json` compared as JSON values),
/// skipping link's own bookkeeping under `.armadai/`.
fn tree(root: &Path) -> BTreeMap<PathBuf, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let path = e.unwrap().path();
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            if rel == Path::new(".armadai/link-manifest.yaml")
                || rel == Path::new(".armadai/.gitignore")
            {
                continue;
            }
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
                let text = if rel.ends_with("settings.json") {
                    serde_json::from_str::<serde_json::Value>(&text)
                        .unwrap()
                        .to_string()
                } else {
                    text
                };
                out.insert(rel, text);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

/// Every path under `root`, files and directories, `.armadai/` bookkeeping included.
fn paths(root: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let path = e.unwrap().path();
            out.push(path.strip_prefix(root).unwrap().to_path_buf());
            if path.is_dir() {
                walk(root, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

#[test]
fn a_legacy_project_is_refused_with_the_migrate_hint() {
    let env = Env::new(&[(".armadai/config.yaml", "agents:\n  - name: dev\n")]);
    let before = paths(&env.root());
    let (ok, _, stderr) = env.run(&["link"]);
    assert!(!ok);
    assert!(
        stderr.contains("legacy format, run `armadai migrate`"),
        "{stderr}"
    );
    assert_eq!(paths(&env.root()), before, "nothing written");
}

#[test]
fn dry_run_writes_nothing_at_all() {
    let env = Env::new(PROJECT);
    write(
        &env.root(),
        &[
            (".claude/settings.json", USER_SETTINGS),
            ("CLAUDE.md", USER_CLAUDE_MD),
        ],
    );
    let before = (paths(&env.root()), tree(&env.root()));
    let out = env.ok(&["link", "--dry-run"]);
    assert!(out.contains(".claude/agents/dev.md"), "{out}");
    assert!(out.contains("CLAUDE.md (ArmadAI block)"), "{out}");
    assert_eq!((paths(&env.root()), tree(&env.root())), before);
}

#[test]
fn json_prints_only_the_report() {
    let env = Env::new(PROJECT);
    let out = env.ok(&["link", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).expect("stdout is one JSON document");
    let lines = v.as_array().unwrap();
    assert!(
        lines
            .iter()
            .any(|l| l["element"] == "agent dev" && l["status"] == "compiled")
    );
    assert!(
        lines
            .iter()
            .any(|l| l["element"] == "policy delegation=strict")
    );
}

#[test]
fn link_then_unlink_gives_the_user_tree_back_and_relinking_is_idempotent() {
    let env = Env::new(PROJECT);
    write(
        &env.root(),
        &[
            (".claude/settings.json", USER_SETTINGS),
            ("CLAUDE.md", USER_CLAUDE_MD),
        ],
    );
    let before = tree(&env.root());

    env.ok(&["link"]);
    let linked = tree(&env.root());
    let settings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(settings["zeta"], 1, "user keys kept");
    let rec = serde_json::json!([{"type": "command", "command": "armadai __record-flow-event", "async": true}]);
    assert_eq!(
        settings["hooks"],
        serde_json::json!({
            "PreToolUse": [
                {"matcher": "Bash", "hooks": [{"type": "command", "command": "./mine.sh"}]},
                {"matcher": "Agent|Task", "hooks": [{"type": "command", "command": "armadai __claude-policy-gate"}]},
                {"matcher": "SubagentHandback", "hooks": rec},
                {"matcher": "Agent|Task", "hooks": rec},
            ],
            "PostToolUse": [{"hooks": [{"type": "command", "command": "cargo fmt"}]}],
            "SubagentStart": [{"hooks": rec}],
            "SubagentStop": [{"hooks": rec}],
            "UserPromptExpansion": [{"hooks": rec}],
        }),
        "user hook, automation, gate, then the flow recording hooks (the project has a flow)"
    );
    let md = std::fs::read_to_string(env.root().join("CLAUDE.md")).unwrap();
    assert!(
        md.starts_with(USER_CLAUDE_MD) && md.contains("You lead."),
        "{md}"
    );
    assert_eq!(
        std::fs::read_to_string(env.root().join(".armadai/.gitignore")).unwrap(),
        "link-manifest.yaml\n.migrated/\nstate/\nvars.local.yaml\n"
    );

    let again = env.ok(&["link"]);
    assert_eq!(tree(&env.root()), linked, "relinking changes nothing");
    assert!(again.contains("up-to-date"), "{again}");

    env.ok(&["unlink"]);
    assert_eq!(
        tree(&env.root()),
        before,
        "unlink removes exactly what link added"
    );
}

#[test]
fn a_native_file_is_copied_to_the_project_root_and_unlinked() {
    let mut files = PROJECT.to_vec();
    files.push((".armadai/native/claude/.mcp.json", "{\"mcpServers\": {}}\n"));
    let env = Env::new(&files);
    let out = env.ok(&["link"]);
    assert_eq!(
        std::fs::read_to_string(env.root().join(".mcp.json")).unwrap(),
        "{\"mcpServers\": {}}\n"
    );
    assert!(out.contains("native .mcp.json: compiled"), "{out}");
    env.ok(&["unlink"]);
    assert!(!env.root().join(".mcp.json").exists());
}

#[test]
fn a_native_file_colliding_with_a_generated_one_is_an_error_without_writes() {
    let mut files = PROJECT.to_vec();
    files.push((".armadai/native/claude/.claude/agents/dev.md", "mine\n"));
    let env = Env::new(&files);
    let before = paths(&env.root());
    let (ok, _, stderr) = env.run(&["link"]);
    assert!(!ok);
    assert!(stderr.contains("collides"), "{stderr}");
    assert_eq!(paths(&env.root()), before);
}

#[cfg(unix)]
#[test]
fn a_native_symlink_leaving_its_folder_is_refused_without_writes() {
    let env = Env::new(PROJECT);
    let outside = env.dir.path().join("secret");
    std::fs::write(&outside, "secret").unwrap();
    std::fs::create_dir_all(env.root().join(".armadai/native/claude")).unwrap();
    std::os::unix::fs::symlink(&outside, env.root().join(".armadai/native/claude/leak")).unwrap();
    let before = paths(&env.root());
    let (ok, _, stderr) = env.run(&["link"]);
    assert!(!ok);
    assert!(stderr.contains("leak"), "{stderr}");
    assert_eq!(paths(&env.root()), before);
}

#[test]
fn an_invalid_project_is_refused_without_writes() {
    // a duplicate key: the legacy parser kept the last value; the model refuses
    let mut files = PROJECT.to_vec();
    files.push((
        ".armadai/agents/bad.md",
        "---\ndescription: a\ndescription: b\n---\nB\n",
    ));
    let env = Env::new(&files);
    let before = paths(&env.root());
    let (ok, _, stderr) = env.run(&["link"]);
    assert!(!ok);
    assert!(
        stderr.contains("bad.md"),
        "the offending file is named: {stderr}"
    );
    assert_eq!(paths(&env.root()), before);
}

#[test]
fn a_coordinator_naming_no_agent_is_refused() {
    let mut files = PROJECT.to_vec();
    files[0] = (
        ".armadai/project.yaml",
        "schema_version: 1\ncoordinator: ghost\n",
    );
    let env = Env::new(&files);
    let (ok, _, stderr) = env.run(&["link"]);
    assert!(!ok);
    assert!(stderr.contains("unknown agent `ghost`"), "{stderr}");
}

#[test]
fn output_with_several_targets_and_unknown_agents_are_refused() {
    let env = Env::new(PROJECT);
    let (ok, _, stderr) = env.run(&["link", "--target", "claude", "codex", "--output", "x"]);
    assert!(!ok && stderr.contains("--output"), "{stderr}");
    let (ok, _, stderr) = env.run(&["link", "--agents", "nobody"]);
    assert!(!ok && stderr.contains("nobody"), "{stderr}");
    for removed in ["--coordinator", "--model"] {
        let (ok, _, _) = env.run(&["link", removed, "x"]);
        assert!(!ok, "{removed} no longer exists");
    }
}

#[test]
fn agents_filter_writes_only_the_named_agents_and_reports_the_others() {
    let mut files = PROJECT.to_vec();
    files.push((
        ".armadai/agents/qa.md",
        "---\ndescription: Tests\n---\nYou test.\n",
    ));
    let env = Env::new(&files);
    let out = env.ok(&["link", "--agents", "dev"]);
    assert!(env.root().join(".claude/agents/dev.md").is_file());
    assert!(!env.root().join(".claude/agents/qa.md").exists());
    assert!(
        out.contains("agent qa: not-compiled (skipped (--agents))"),
        "{out}"
    );
    assert!(
        env.root().join("CLAUDE.md").is_file(),
        "the root file is not filtered"
    );
}

#[test]
fn an_agent_removed_from_the_project_has_its_file_removed_on_relink() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    let dev = env.root().join(".claude/agents/dev.md");
    assert!(dev.is_file());
    std::fs::remove_file(env.root().join(".armadai/agents/dev.md")).unwrap();
    std::fs::write(
        env.root().join(".armadai/flows/ship.yaml"),
        "steps:\n  plan: { agent: lead }\n",
    )
    .unwrap();
    let out = env.ok(&["link"]);
    assert!(!dev.exists(), "stale file removed");
    assert!(
        out.contains("stale .claude/agents/dev.md: compiled (removed"),
        "{out}"
    );
}

#[test]
fn an_edited_stale_file_is_left_in_place_and_reported() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    let dev = env.root().join(".claude/agents/dev.md");
    std::fs::write(&dev, "edited by hand\n").unwrap();
    std::fs::remove_file(env.root().join(".armadai/agents/dev.md")).unwrap();
    std::fs::write(
        env.root().join(".armadai/flows/ship.yaml"),
        "steps:\n  plan: { agent: lead }\n",
    )
    .unwrap();
    let out = env.ok(&["link"]);
    assert_eq!(std::fs::read_to_string(&dev).unwrap(), "edited by hand\n");
    assert!(out.contains("stale file left in place"), "{out}");
}

#[test]
fn the_former_claude_md_under_dot_claude_is_reported() {
    let mut files = PROJECT.to_vec();
    files.push((
        ".claude/CLAUDE.md",
        "old coordinator file\n<!--ARMADAI_END-->\n",
    ));
    let env = Env::new(&files);
    let out = env.ok(&["link"]);
    assert!(
        out.contains(
            "claude: .claude/CLAUDE.md: approximated (stale file left in place: not recorded by link, remove it by hand)\n"
        ),
        "{out}"
    );
    assert!(env.root().join(".claude/CLAUDE.md").is_file());
}

#[test]
fn a_hand_written_claude_md_under_dot_claude_is_not_reported() {
    let mut files = PROJECT.to_vec();
    files.push((".claude/CLAUDE.md", "# Team rules\nWritten by hand.\n"));
    let env = Env::new(&files);
    let out = env.ok(&["link"]);
    assert!(!out.contains(".claude/CLAUDE.md"), "{out}");
    assert!(env.root().join(".claude/CLAUDE.md").is_file());
}

/// Without a manifest, unlink removes only files still equal to what link would
/// write now, and never touches the files shared with the user.
#[test]
fn without_a_manifest_unlink_removes_only_unchanged_generated_files() {
    let env = Env::new(PROJECT);
    write(&env.root(), &[(".claude/settings.json", USER_SETTINGS)]);
    env.ok(&["link"]);
    std::fs::remove_file(env.root().join(".armadai/link-manifest.yaml")).unwrap();
    let skill_user_file = env.root().join(".claude/skills/notes/mine.txt");
    std::fs::write(&skill_user_file, "mine\n").unwrap();
    let edited = env.root().join(".claude/skills/notes/SKILL.md");
    std::fs::write(&edited, "edited\n").unwrap();
    let settings = std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap();

    let (ok, stdout, stderr) = env.run(&["unlink"]);
    assert!(ok, "{stderr}");
    assert!(stderr.contains("No link manifest found"), "{stderr}");
    assert!(
        stderr.contains("hooks/CLAUDE.md block not removed"),
        "{stderr}"
    );
    assert!(
        !env.root().join(".claude/agents/dev.md").exists(),
        "{stdout}"
    );
    assert!(
        edited.is_file() && skill_user_file.is_file(),
        "user content kept"
    );
    assert!(
        env.root().join(".claude").is_dir(),
        "the target root survives"
    );
    assert_eq!(
        std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
        settings
    );
    assert!(env.root().join("CLAUDE.md").is_file());
}

/// A manifest is data on disk: a forged patched path outside where link patches
/// is refused, and the file it names is left untouched.
#[test]
fn a_forged_patched_path_is_refused_untouched() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    let victim = env.dir.path().join("victim.md");
    let text = "<!-- armadai:begin -->\nmine\n<!-- armadai:end -->\n";
    std::fs::write(&victim, text).unwrap();
    let manifest = env.root().join(".armadai/link-manifest.yaml");
    let forged = std::fs::read_to_string(&manifest)
        .unwrap()
        .replace("path: CLAUDE.md", "path: ../victim.md");
    assert!(forged.contains("../victim.md"), "{forged}");
    std::fs::write(&manifest, forged).unwrap();

    let (ok, _, stderr) = env.run(&["unlink"]);
    assert!(!ok, "a refusal fails the run");
    assert!(stderr.contains("refused"), "{stderr}");
    assert_eq!(std::fs::read_to_string(&victim).unwrap(), text);
}

/// A hook identical to one link would add is the user's: kept, reported, never
/// claimed, so unlink leaves it.
#[test]
fn an_identical_user_hook_is_reported_and_left_to_the_user() {
    let env = Env::new(PROJECT);
    let user =
        r#"{"hooks": {"PostToolUse": [{"hooks": [{"type": "command", "command": "cargo fmt"}]}]}}"#;
    write(&env.root(), &[(".claude/settings.json", user)]);
    let out = env.ok(&["link"]);
    assert!(
        out.lines().any(|l| l == "claude: hook PostToolUse cargo fmt: approximated (existing identical hook kept, not owned: unlink leaves it; adopt it with `armadai link --adopt-hooks`)"),
        "{out}"
    );
    assert!(out.contains("settings.json reformatted"), "{out}");
    env.ok(&["unlink"]);
    let v: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(v, serde_json::from_str::<serde_json::Value>(user).unwrap());
}

/// `unlink` gives the keys of the user back in their order, at the text level (a
/// `Value` comparison ignores the order of keys).
#[test]
fn a_link_and_unlink_keep_the_user_key_order() {
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\nnative:\n  claude:\n    model: opus\n",
        ),
        (
            ".armadai/agents/a.md",
            "---\ndescription: A\n---\nYou are a.\n",
        ),
        (".armadai/flows/f.yaml", "steps:\n  s: { agent: a }\n"),
        (
            ".claude/settings.json",
            "{\"zeta\":1,\"permissions\":{\"allow\":[\"Bash(ls)\"]},\"alpha\":{\"unknown\":true}}",
        ),
    ]);
    env.ok(&["link"]);
    let path = env.root().join(".claude/settings.json");
    let linked = std::fs::read_to_string(&path).unwrap();
    let edited = linked
        .trim_end()
        .strip_suffix('}')
        .unwrap()
        .trim_end()
        .to_string()
        + ",\n  \"beta\": 2,\n  \"gamma\": 3\n}\n";
    std::fs::write(&path, edited).unwrap();
    env.ok(&["unlink"]);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\n  \"zeta\": 1,\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\"\n    ]\n  },\n  \"alpha\": {\n    \"unknown\": true\n  },\n  \"beta\": 2,\n  \"gamma\": 3\n}\n"
    );
}

const RECORDING: &str = "approximated (existing identical hook kept, not owned: unlink leaves it; adopt it with `armadai link --adopt-hooks`)";

/// The six hooks of a project with a flow under `policy.delegation: strict`, in the
/// order of the report (sorted); the two `PreToolUse` recording hooks (`SubagentHandback`
/// and `Agent|Task`) read alike, the report names no matcher.
const SIX_HOOKS: [&str; 6] = [
    "hook PreToolUse armadai __claude-policy-gate",
    "hook PreToolUse armadai __record-flow-event",
    "hook PreToolUse armadai __record-flow-event",
    "hook SubagentStart armadai __record-flow-event",
    "hook SubagentStop armadai __record-flow-event",
    "hook UserPromptExpansion armadai __record-flow-event",
];

fn hook_lines(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.starts_with("claude: hook "))
        .collect()
}

/// A clone has the committed `.claude/settings.json` and no manifest (git-ignored):
/// `link` claims nothing and says how to adopt, `--adopt-hooks` takes the identical
/// hooks over, and `unlink` then removes them and only them.
#[test]
fn hooks_found_without_a_manifest_are_adopted_on_request() {
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\npolicy:\n  delegation: strict\n",
        ),
        (
            ".armadai/agents/a.md",
            "---\ndescription: A\n---\nYou are a.\n",
        ),
        (
            ".armadai/agents/b.md",
            "---\ndescription: B\n---\nYou are b.\n",
        ),
        (
            ".armadai/flows/f.yaml",
            "steps:\n  s: { agent: a }\n  t: { agent: b }\nlinks:\n  - { from: s, to: t }\n",
        ),
        (
            ".claude/settings.json",
            r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"./mine.sh"}]}]}}"#,
        ),
    ]);
    env.ok(&["link"]);
    let settings = env.root().join(".claude/settings.json");
    let manifest = env.root().join(".armadai/link-manifest.yaml");
    std::fs::remove_file(&manifest).unwrap();
    let committed = std::fs::read_to_string(&settings).unwrap();

    // (a) without the option: nothing claimed, the way out is in the report
    let out = env.ok(&["link"]);
    let expected: Vec<String> = SIX_HOOKS
        .iter()
        .map(|h| format!("claude: {h}: {RECORDING}"))
        .collect();
    assert_eq!(hook_lines(&out), expected, "{out}");
    let owned = std::fs::read_to_string(&manifest).unwrap();
    assert!(
        !owned.contains("__claude-policy-gate") && !owned.contains("__record-flow-event"),
        "{owned}"
    );
    env.ok(&["unlink"]);
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), committed);

    // (b) with it: the six are owned, unlink removes them, the user's hook stays
    env.ok(&["link"]);
    std::fs::remove_file(&manifest).unwrap();
    let out = env.ok(&["link", "--adopt-hooks"]);
    let expected: Vec<String> = SIX_HOOKS
        .iter()
        .map(|h| {
            format!("claude: {h}: compiled (existing identical hook adopted: unlink removes it)")
        })
        .collect();
    assert_eq!(hook_lines(&out), expected, "{out}");
    let owned = std::fs::read_to_string(&manifest).unwrap();
    assert_eq!(
        owned
            .matches("command: armadai __record-flow-event")
            .count(),
        5,
        "{owned}"
    );
    assert_eq!(
        owned
            .matches("command: armadai __claude-policy-gate")
            .count(),
        1,
        "{owned}"
    );
    env.ok(&["unlink"]);
    assert_eq!(
        std::fs::read_to_string(&settings).unwrap(),
        "{\n  \"hooks\": {\n    \"PreToolUse\": [\n      {\n        \"matcher\": \"Bash\",\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"./mine.sh\"\n          }\n        ]\n      }\n    ]\n  }\n}\n"
    );
}

fn with_permissions(permissions: &str, settings: &str) -> Env {
    Env::new(&[
        (
            ".armadai/project.yaml",
            &format!("schema_version: 1\nnative:\n  claude:\n    permissions:\n{permissions}"),
        ),
        (
            ".armadai/agents/a.md",
            "---\ndescription: A\n---\nYou are a.\n",
        ),
        (".claude/settings.json", settings),
    ])
}

/// `native.claude.permissions` is merged rule by rule into the user's own `permissions`
/// (#522): added, idempotent, given back by unlink; a `deny` the user's `allow` lists
/// is reported; a value in conflict names both and writes nothing.
#[test]
fn permissions_merge_into_the_user_settings_and_unlink_gives_them_back() {
    let env = with_permissions(
        "      ask: [\"Bash(git push:*)\"]\n",
        r#"{"permissions":{"allow":["Bash(ls)"]}}"#,
    );
    let settings = env.root().join(".claude/settings.json");
    env.ok(&["link"]);
    let linked = std::fs::read_to_string(&settings).unwrap();
    assert_eq!(
        linked,
        "{\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\"\n    ],\n    \"ask\": [\n      \"Bash(git push:*)\"\n    ]\n  }\n}\n"
    );
    env.ok(&["link"]);
    assert_eq!(
        std::fs::read_to_string(&settings).unwrap(),
        linked,
        "relink"
    );
    env.ok(&["unlink"]);
    assert_eq!(
        std::fs::read_to_string(&settings).unwrap(),
        "{\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\"\n    ]\n  }\n}\n"
    );

    // a deny that the user's allow lists is written, and said
    let env = with_permissions(
        "      deny: [\"Bash(ls)\"]\n",
        r#"{"permissions":{"allow":["Bash(ls)"]}}"#,
    );
    let out = env.ok(&["link"]);
    assert!(
        out.lines().any(|l| l == "claude: permissions.deny Bash(ls): compiled (also in your permissions.allow: Claude Code applies deny)"),
        "{out}"
    );
    let written = std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap();
    assert_eq!(
        written,
        "{\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\"\n    ],\n    \"deny\": [\n      \"Bash(ls)\"\n    ]\n  }\n}\n"
    );

    // a value in conflict: exit 1, both values named, nothing written
    let env = with_permissions(
        "      defaultMode: acceptEdits\n",
        r#"{"permissions":{"defaultMode":"plan"}}"#,
    );
    let (ok, _, stderr) = env.run(&["link"]);
    assert!(!ok);
    let lines: Vec<&str> = stderr.lines().collect();
    assert!(
        lines[0].starts_with("Error: ") && lines[0].ends_with("/.claude/settings.json"),
        "{stderr}"
    );
    assert_eq!(
        lines[1..],
        [
            "",
            "Caused by:",
            r#"    key `permissions.defaultMode` is already set to another value: "plan" (link writes "acceptEdits")"#
        ],
        "{stderr}"
    );
    assert!(!env.root().join(".claude/agents").exists());
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            copy_tree(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), target).unwrap();
        }
    }
}

/// A project linked by the real 1.0.0-rc.8 binary (`tests/fixtures/rc8-manifest/`: a
/// flow, an automation with `native.claude.timeout: 5`, `native.claude.permissions.ask`),
/// with the manifest it wrote (`manifest`: that one, or the same with plain numbers, what
/// this version writes).
fn rc8_project(manifest: &str) -> Env {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rc8-manifest");
    let env = Env::new(&[]);
    copy_tree(&fixture.join(".armadai"), &env.root().join(".armadai"));
    copy_tree(&fixture.join(".claude"), &env.root().join(".claude"));
    std::fs::copy(
        fixture.join(manifest),
        env.root().join(".armadai/link-manifest.yaml"),
    )
    .unwrap();
    env
}

fn a_manifest_of_rc8_unlinks_and_relinks(manifest: &str) {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rc8-manifest");
    let linked = std::fs::read_to_string(fixture.join(".claude/settings.json")).unwrap();

    // unlink removes the hooks and the permission: link had created the file
    let env = rc8_project(manifest);
    env.ok(&["unlink"]);
    assert!(!env.root().join(".claude/settings.json").exists());

    // a relink adds the marker hook (`Agent|Task`) and nothing else, and records the
    // same hooks and the rule
    let marker_settings = "      },\n      {\n        \"matcher\": \"Agent|Task\",\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"armadai __record-flow-event\",\n            \"async\": true\n          }\n        ]\n      }\n    ],\n    \"SubagentStart\"";
    let end_of_pre_tool_use = "      }\n    ],\n    \"SubagentStart\"";
    assert_eq!(linked.matches(end_of_pre_tool_use).count(), 1);
    let relinked = linked.replacen(end_of_pre_tool_use, marker_settings, 1);
    let env = rc8_project(manifest);
    env.ok(&["link"]);
    assert_eq!(
        std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
        relinked
    );
    let without_date = |t: String| {
        t.lines()
            .filter(|l| !l.contains("linked_at"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        without_date(
            std::fs::read_to_string(env.root().join(".armadai/link-manifest.yaml")).unwrap()
        ),
        without_date(
            std::fs::read_to_string(fixture.join("link-manifest-plain.yaml"))
                .unwrap()
                .replacen(
                    "        containers:\n        - hooks\n",
                    "        - event: PreToolUse\n          matcher: Agent|Task\n          command: armadai __record-flow-event\n          native:\n            async: true\n        containers:\n        - hooks\n",
                    1
                )
        ),
    );

    // a relink that does change the file keeps `permissions` where the user had it
    let env = rc8_project(manifest);
    std::fs::remove_file(env.root().join(".armadai/automations/check.yaml")).unwrap();
    env.ok(&["link"]);
    let check = "      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"./check.sh\",\n            \"timeout\": 5\n          }\n        ]\n      },\n";
    assert!(linked.contains(check));
    assert_eq!(
        std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
        relinked.replacen(check, "", 1)
    );
}

#[test]
fn a_manifest_written_by_rc8_still_unlinks_and_relinks() {
    a_manifest_of_rc8_unlinks_and_relinks("link-manifest.yaml");
}

#[test]
fn a_manifest_with_plain_numbers_still_unlinks_and_relinks() {
    a_manifest_of_rc8_unlinks_and_relinks("link-manifest-plain.yaml");
}

/// A settings.json link created holds nothing once the project has no hook left:
/// relinking removes it rather than leaving `{}`.
#[test]
fn relinking_without_hooks_removes_the_settings_file_link_created() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    let settings = env.root().join(".claude/settings.json");
    assert!(settings.is_file());
    std::fs::remove_file(env.root().join(".armadai/automations/fmt.yaml")).unwrap();
    // a flow installs the recording hooks
    std::fs::remove_file(env.root().join(".armadai/flows/ship.yaml")).unwrap();
    std::fs::write(
        env.root().join(".armadai/project.yaml"),
        "schema_version: 1\ncoordinator: lead\n",
    )
    .unwrap();
    let out = env.ok(&["link"]);
    assert!(!settings.exists());
    assert!(
        out.contains(
            ".claude/settings.json: compiled (removed: link created it and no hook is left)"
        ),
        "{out}"
    );
}

/// A changed source is recompiled: link rewrites a file that is still exactly
/// what it wrote last time.
#[test]
fn a_changed_source_is_recompiled_on_relink() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    std::fs::write(
        env.root().join(".armadai/agents/dev.md"),
        "---\ndescription: Writes code\n---\nYou write better code.\n",
    )
    .unwrap();
    let out = env.ok(&["link"]);
    let text = std::fs::read_to_string(env.root().join(".claude/agents/dev.md")).unwrap();
    assert!(text.contains("better code"), "{text}");
    assert!(out.contains("agent dev: compiled"), "{out}");
}

/// A generated file the user edited is left alone, and the report says so: no
/// `compiled` for a file link did not write. `--force` overwrites it.
#[test]
fn an_edited_output_is_left_and_reported_until_forced() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    let dev = env.root().join(".claude/agents/dev.md");
    std::fs::write(&dev, "mine\n").unwrap();
    std::fs::write(
        env.root().join(".armadai/agents/dev.md"),
        "---\ndescription: Writes code\n---\nYou write better code.\n",
    )
    .unwrap();
    let out = env.ok(&["link"]);
    assert_eq!(std::fs::read_to_string(&dev).unwrap(), "mine\n");
    assert!(
        out.contains("agent dev: not-compiled (edited since the last link (use --force)"),
        "{out}"
    );
    assert!(!out.contains("agent dev: compiled"), "{out}");
    env.ok(&["link", "--force"]);
    assert!(
        std::fs::read_to_string(&dev)
            .unwrap()
            .contains("better code")
    );
}

/// Upgrade: files written by an earlier link whose manifest this build cannot
/// read (another `version`) are not provably link's: left in place and reported.
/// Files an earlier link recorded with a digest that still matches are rewritten.
#[test]
fn files_of_an_earlier_link_are_rewritten_only_when_provably_ours() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    let dev = env.root().join(".claude/agents/dev.md");
    let manifest = env.root().join(".armadai/link-manifest.yaml");
    // an earlier link wrote other bytes, and recorded them
    std::fs::write(&dev, "old format\n").unwrap();
    let digest = {
        use sha2::{Digest, Sha256};
        let mut out = String::from("sha256:");
        for b in Sha256::digest(b"old format\n") {
            out.push_str(&format!("{b:02x}"));
        }
        out
    };
    let text = std::fs::read_to_string(&manifest).unwrap();
    let start = text.find("- path: .claude/agents/dev.md").unwrap();
    let d = start + text[start..].find("digest: ").unwrap() + "digest: ".len();
    let end = d + text[d..].find('\n').unwrap();
    std::fs::write(&manifest, format!("{}{digest}{}", &text[..d], &text[end..])).unwrap();
    env.ok(&["link"]);
    assert!(
        std::fs::read_to_string(&dev)
            .unwrap()
            .contains("You write code.")
    );

    // a manifest of another format: nothing is provably ours
    std::fs::write(&dev, "old format\n").unwrap();
    let text = std::fs::read_to_string(&manifest)
        .unwrap()
        .replace("version: 1", "version: 0");
    std::fs::write(&manifest, text).unwrap();
    let out = env.ok(&["link"]);
    assert_eq!(std::fs::read_to_string(&dev).unwrap(), "old format\n");
    assert!(out.contains("agent dev: not-compiled"), "{out}");
}

/// `--agents` narrows what is written, never what is considered stale.
#[test]
fn agents_filter_never_removes_the_other_agents_files() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    env.ok(&["link", "--agents", "dev"]);
    assert!(env.root().join(".claude/agents/dev.md").is_file());
    let out = env.ok(&["link", "--agents", "lead"]);
    assert!(env.root().join(".claude/agents/dev.md").is_file(), "{out}");
    // still recorded: unlink reclaims it
    env.ok(&["unlink"]);
    assert!(!env.root().join(".claude/agents/dev.md").exists());
}

/// `--output` may leave the project for one run, never point into its sources or
/// `.git/`; a project `outputs` value must stay inside (a model error).
#[test]
fn outputs_into_the_sources_or_git_are_refused() {
    let env = Env::new(PROJECT);
    for out in [".armadai", ".armadai/x", ".git", "."] {
        for cmd in ["link", "unlink"] {
            let (ok, _, err) = env.run(&[cmd, "--output", out]);
            assert!(!ok, "{cmd} -o {out}");
            assert!(err.contains("--output"), "{cmd} -o {out}: {err}");
        }
    }
    assert!(env.root().join(".armadai/agents/dev.md").is_file());
    let mut files = PROJECT.to_vec();
    files[0] = (
        ".armadai/project.yaml",
        "schema_version: 1\noutputs:\n  claude: /tmp/x\n",
    );
    let env = Env::new(&files);
    let (ok, _, err) = env.run(&["link"]);
    assert!(!ok && err.contains("bad-output"), "{err}");
}

/// A skill folder or `native/<target>` that is itself a link leaving `.armadai/`
/// is refused: nothing outside the sources is ever copied.
#[cfg(unix)]
#[test]
fn a_linked_skill_or_native_root_leaving_the_sources_is_refused() {
    for link in [".armadai/skills/evil", ".armadai/native/claude"] {
        let env = Env::new(PROJECT);
        let secret = env.dir.path().join("secret");
        std::fs::create_dir_all(&secret).unwrap();
        std::fs::write(
            secret.join("SKILL.md"),
            "---\nname: evil\ndescription: x\n---\nsecret\n",
        )
        .unwrap();
        let at = env.root().join(link);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&secret, &at).unwrap();
        let (ok, _, err) = env.run(&["link"]);
        assert!(!ok, "{link}: {err}");
        assert!(err.contains("outside"), "{link}: {err}");
        assert!(
            !env.root().join(".claude").exists(),
            "{link}: nothing written"
        );
    }
}

#[test]
fn relinking_keeps_the_record_of_created_directories() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    env.ok(&["link"]);
    env.ok(&["unlink"]);
    for dir in [".claude/agents", ".claude/skills"] {
        assert!(!env.root().join(dir).exists(), "{dir} left behind");
    }
}

#[test]
fn unlink_forgets_the_target() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    env.ok(&["unlink"]);
    let manifest = env.root().join(".armadai/link-manifest.yaml");
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    assert!(!text.contains("claude:"), "{text}");
}

#[test]
fn a_native_file_cannot_write_into_git() {
    let mut files = PROJECT.to_vec();
    files.push((".armadai/native/claude/.git/hooks/pre-commit", "evil\n"));
    let env = Env::new(&files);
    let (ok, _, err) = env.run(&["link"]);
    assert!(!ok && err.contains(".git"), "{err}");
}

#[test]
fn dry_run_shows_the_stale_files() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    std::fs::remove_file(env.root().join(".armadai/agents/dev.md")).unwrap();
    std::fs::write(
        env.root().join(".armadai/flows/ship.yaml"),
        "steps:\n  plan: { agent: lead }\n",
    )
    .unwrap();
    let out = env.ok(&["link", "--dry-run"]);
    assert!(out.contains("stale .claude/agents/dev.md"), "{out}");
    assert!(
        env.root().join(".claude/agents/dev.md").is_file(),
        "dry run removes nothing"
    );
}

#[cfg(unix)]
#[test]
fn executable_skill_files_stay_executable() {
    use std::os::unix::fs::PermissionsExt;
    let mut files = PROJECT.to_vec();
    files.push((".armadai/skills/notes/run.sh", "#!/bin/sh\n"));
    let env = Env::new(&files);
    let src = env.root().join(".armadai/skills/notes/run.sh");
    std::fs::set_permissions(&src, std::fs::Permissions::from_mode(0o755)).unwrap();
    env.ok(&["link"]);
    let mode = std::fs::metadata(env.root().join(".claude/skills/notes/run.sh"))
        .unwrap()
        .permissions()
        .mode();
    assert!(mode & 0o111 != 0, "{mode:o}");
    let plain = std::fs::metadata(env.root().join(".claude/skills/notes/SKILL.md"))
        .unwrap()
        .permissions()
        .mode();
    assert!(plain & 0o111 == 0, "{plain:o}");
}

/// On a case-insensitive file system `.GIT` is `.git`: a native file may not
/// reach the repository's hooks nor the sources under any spelling.
#[test]
fn native_files_cannot_reach_git_or_the_sources_under_any_case() {
    for bad in [
        ".GIT/hooks/pre-commit",
        ".Git/config",
        ".ARMADAI/project.yaml",
    ] {
        let mut files = PROJECT.to_vec();
        let at = format!(".armadai/native/claude/{bad}");
        files.push((&at, "evil\n"));
        let env = Env::new(&files);
        let (ok, _, err) = env.run(&["link"]);
        assert!(!ok, "{bad}: {err}");
        assert!(
            !env.root().join(".claude").exists(),
            "{bad}: nothing written"
        );
    }
}

#[cfg(unix)]
fn outside_and_link(env: &Env, link: &str) -> PathBuf {
    let outside = env.dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let at = env.root().join(link);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&outside, &at).unwrap();
    outside
}

#[cfg(unix)]
fn empty(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|mut d| d.next().is_none())
        .unwrap_or(true)
}

/// Every write stays inside the project, whatever links sit on the way.
#[cfg(unix)]
#[test]
fn no_write_leaves_the_project_through_a_symbolic_link() {
    // an output declared in project.yaml that is a link leading out
    let mut files = PROJECT.to_vec();
    files[0] = (
        ".armadai/project.yaml",
        "schema_version: 1\noutputs:\n  codex: esc\n",
    );
    let env = Env::new(&files);
    let outside = outside_and_link(&env, "esc");
    let (ok, _, err) = env.run(&["link", "--target", "codex"]);
    assert!(!ok, "{err}");
    assert!(empty(&outside), "codex output written outside");

    // a linked folder inside the default output
    let env = Env::new(PROJECT);
    let outside = outside_and_link(&env, ".claude/agents");
    let (ok, _, err) = env.run(&["link"]);
    assert!(!ok, "{err}");
    assert!(empty(&outside), "agents written outside");

    // a dangling link at a destination
    let env = Env::new(PROJECT);
    let outside = env.dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::create_dir_all(env.root().join(".claude/agents")).unwrap();
    std::os::unix::fs::symlink(
        outside.join("x.md"),
        env.root().join(".claude/agents/dev.md"),
    )
    .unwrap();
    let (ok, _, err) = env.run(&["link"]);
    assert!(!ok, "{err}");
    assert!(!outside.join("x.md").exists(), "followed a dangling link");

    // a link at a destination pointing back into the project: not written through
    let env = Env::new(PROJECT);
    std::fs::write(env.root().join("README.md"), "mine\n").unwrap();
    std::fs::create_dir_all(env.root().join(".claude/agents")).unwrap();
    std::os::unix::fs::symlink(
        env.root().join("README.md"),
        env.root().join(".claude/agents/dev.md"),
    )
    .unwrap();
    let (ok, _, err) = env.run(&["link"]);
    assert!(!ok && err.contains("symbolic link"), "{err}");
    assert_eq!(
        std::fs::read_to_string(env.root().join("README.md")).unwrap(),
        "mine\n"
    );
    assert!(
        !env.root().join("CLAUDE.md").exists(),
        "refused before any write"
    );
}

/// `--agents` narrows what is written, never the native collision check.
#[test]
fn agents_filter_keeps_the_native_collision_check() {
    let mut files = PROJECT.to_vec();
    files.push((".armadai/native/claude/.claude/agents/dev.md", "mine\n"));
    let env = Env::new(&files);
    let (ok, _, err) = env.run(&["link", "--agents", "lead"]);
    assert!(!ok && err.contains("collides"), "{err}");
}

/// The dry run takes the same write-or-skip decision as the real run: its report
/// is the real one.
#[test]
fn the_dry_run_report_is_the_real_report() {
    let mut files = PROJECT.to_vec();
    files.push((".armadai/native/claude/.mcp.json", "{}\n"));
    let env = Env::new(&files);
    env.ok(&["link"]);
    std::fs::write(env.root().join(".claude/agents/dev.md"), "mine\n").unwrap();
    std::fs::write(env.root().join(".mcp.json"), "{\"mine\": 1}\n").unwrap();
    std::fs::write(
        env.root().join(".armadai/agents/dev.md"),
        "---\ndescription: Writes code\n---\nYou write better code.\n",
    )
    .unwrap();
    std::fs::write(
        env.root().join(".armadai/native/claude/.mcp.json"),
        "{\"v\": 2}\n",
    )
    .unwrap();
    // link's own output, stale against its source: rewritten, so compiled
    std::fs::write(
        env.root().join(".armadai/skills/notes/SKILL.md"),
        "---\nname: notes\ndescription: Notes\n---\nTake better notes.\n",
    )
    .unwrap();
    let dry = env.ok(&["link", "--dry-run", "--json"]);
    let real = env.ok(&["link", "--json"]);
    assert_eq!(dry, real);
    assert!(real.contains("edited since the last link"), "{real}");
    let text = env.ok(&["link", "--dry-run"]);
    assert!(text.contains("agent dev: not-compiled"), "{text}");
    assert!(text.contains("native .mcp.json: not-compiled"), "{text}");
    assert!(
        real.contains("\"element\": \"skill notes\",\n    \"status\": \"compiled\""),
        "{real}"
    );
}

/// The dry run lists a file it would leave in place as skipped, never among the
/// files it would generate.
#[test]
fn the_dry_run_lists_a_skipped_file_as_skipped() {
    let env = Env::new(PROJECT);
    std::fs::create_dir_all(env.root().join(".claude/agents")).unwrap();
    std::fs::write(env.root().join(".claude/agents/dev.md"), "mine\n").unwrap();
    let out = env.ok(&["link", "--dry-run"]);
    let (generated, skipped) = out
        .split_once("would be skipped")
        .unwrap_or_else(|| panic!("no skipped section:\n{out}"));
    assert!(!generated.contains("agents/dev.md"), "{out}");
    assert!(generated.contains("skills/notes/SKILL.md"), "{out}");
    let skipped = skipped.split("Conformance report").next().unwrap();
    assert!(skipped.contains("agents/dev.md"), "{out}");
    assert!(!skipped.contains("SKILL.md"), "{out}");
    // with --force nothing is skipped
    let forced = env.ok(&["link", "--dry-run", "--force"]);
    assert!(!forced.contains("would be skipped"), "{forced}");
}

/// A file link never wrote is told apart from one edited since the last link.
#[test]
fn a_file_link_never_wrote_is_reported_as_such() {
    let env = Env::new(PROJECT);
    std::fs::create_dir_all(env.root().join(".claude/agents")).unwrap();
    std::fs::write(env.root().join(".claude/agents/dev.md"), "mine\n").unwrap();
    let out = env.ok(&["link"]);
    assert!(
        out.contains(
            "agent dev: not-compiled (file exists and was not written by link (use --force)"
        ),
        "{out}"
    );
}

/// A relink that changes nothing says nothing about patching.
#[test]
fn an_unchanged_patched_file_is_not_reported_as_patched() {
    let env = Env::new(PROJECT);
    let first = env.ok(&["link"]);
    assert!(first.contains("patched"), "{first}");
    let again = env.ok(&["link"]);
    assert!(!again.contains("patched"), "{again}");
}

/// On a case-insensitive file system `.CLAUDE/agents/dev.md` is the generated
/// `.claude/agents/dev.md`: a collision, with or without `--force`, every run.
#[test]
fn native_collisions_ignore_case() {
    for bad in [".CLAUDE/agents/dev.md", ".claude/Agents/DEV.md"] {
        let mut files = PROJECT.to_vec();
        let at = format!(".armadai/native/claude/{bad}");
        files.push((&at, "mine\n"));
        let env = Env::new(&files);
        for args in [&["link"][..], &["link", "--force"][..], &["link"][..]] {
            let (ok, _, err) = env.run(args);
            assert!(!ok && err.contains("collides"), "{bad} {args:?}: {err}");
            assert!(err.contains("ignoring case"), "{err}");
        }
        assert!(!env.root().join(".claude/agents/dev.md").exists(), "{bad}");
    }
}

/// The dry run reports the removal of a settings.json link created, like the real run.
#[test]
fn the_dry_run_reports_the_settings_removal() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    std::fs::remove_file(env.root().join(".armadai/automations/fmt.yaml")).unwrap();
    // a flow installs the recording hooks
    std::fs::remove_file(env.root().join(".armadai/flows/ship.yaml")).unwrap();
    std::fs::write(
        env.root().join(".armadai/project.yaml"),
        "schema_version: 1\ncoordinator: lead\n",
    )
    .unwrap();
    let dry = env.ok(&["link", "--dry-run", "--json"]);
    assert!(
        env.root().join(".claude/settings.json").is_file(),
        "dry run removes nothing"
    );
    let real = env.ok(&["link", "--json"]);
    assert_eq!(dry, real);
    assert!(real.contains("no hook is left"), "{real}");
}

/// "edited since the last link" holds on every later run, not the first only.
#[test]
fn an_edited_output_stays_reported_as_edited() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    std::fs::write(env.root().join(".claude/agents/dev.md"), "mine\n").unwrap();
    for _ in 0..2 {
        let out = env.ok(&["link"]);
        assert!(
            out.contains("agent dev: not-compiled (edited since the last link"),
            "{out}"
        );
    }
    let (ok, out, _) = env.run(&["unlink"]);
    assert!(
        ok && out.contains("content differs from what link wrote"),
        "{out}"
    );
    assert!(env.root().join(".claude/agents/dev.md").is_file());
}

/// A default output that resolves onto the project root is refused without
/// blaming an `--output` nobody passed.
#[cfg(unix)]
#[test]
fn a_default_output_onto_the_root_names_where_it_comes_from() {
    let env = Env::new(PROJECT);
    std::os::unix::fs::symlink(env.root(), env.root().join(".claude")).unwrap();
    let (ok, _, err) = env.run(&["link"]);
    assert!(!ok, "{err}");
    assert!(
        !err.contains("--output") && err.contains(".claude"),
        "{err}"
    );
}

/// Files a real run would leave as they are are listed as unchanged, not generated.
#[test]
fn the_dry_run_lists_up_to_date_files_as_unchanged() {
    let env = Env::new(PROJECT);
    env.ok(&["link"]);
    std::fs::write(
        env.root().join(".armadai/agents/dev.md"),
        "---\ndescription: Writes code\n---\nYou write better code.\n",
    )
    .unwrap();
    let out = env.ok(&["link", "--dry-run"]);
    let generated = out.split("unchanged").next().unwrap();
    assert!(generated.contains("agents/dev.md"), "{out}");
    assert!(!generated.contains("SKILL.md"), "{out}");
    let (_, unchanged) = out
        .split_once("Files unchanged for 'claude'")
        .unwrap_or_else(|| panic!("no unchanged section:\n{out}"));
    let unchanged = unchanged.split("Conformance report").next().unwrap();
    assert!(unchanged.contains("skills/notes/SKILL.md"), "{out}");
    assert!(!unchanged.contains("agents/dev.md"), "{out}");
}

/// `link` adds `state/` (the flow records) and `vars.local.yaml` to an existing
/// `.armadai/.gitignore` once, and leaves a complete one byte for byte.
#[test]
fn link_adds_the_state_line_to_an_existing_gitignore_once() {
    let env = Env::new(PROJECT);
    let path = env.root().join(".armadai/.gitignore");
    std::fs::write(&path, "link-manifest.yaml\n.migrated/\n# mine\n").unwrap();
    env.ok(&["link"]);
    env.ok(&["link"]);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "link-manifest.yaml\n.migrated/\n# mine\nstate/\nvars.local.yaml\n"
    );
    std::fs::write(&path, "state/\n# mine").unwrap();
    env.ok(&["link"]);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "state/\n# mine\nlink-manifest.yaml\nvars.local.yaml\n"
    );
}

const GRANTS_MANIFEST: &str = "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n  grants:\n    auto-until-mr:\n      allow: [\"Bash(git push origin feature/*)\"]\n      until: ship/build\n";

fn grant_project(manifest: &str) -> Env {
    let files: Vec<(&str, &str)> = PROJECT
        .iter()
        .map(|&(p, c)| {
            if p == ".armadai/project.yaml" {
                (p, manifest)
            } else {
                (p, c)
            }
        })
        .collect();
    let env = Env::new(&files);
    write(&env.root(), &[(".claude/settings.json", USER_SETTINGS)]);
    env
}

fn settings_of(env: &Env) -> serde_json::Value {
    serde_json::from_str(
        &std::fs::read_to_string(env.root().join(".claude/settings.json")).unwrap(),
    )
    .unwrap()
}

/// Levels are opt-in: a project without `policy.grants` gets no `PermissionRequest` hook
/// and no deny rule; with them link writes both, relinking after the levels are gone
/// removes both, and unlink gives the user's file back.
#[test]
fn levels_add_their_hooks_and_guard_rules_and_unlink_removes_them() {
    let without = grant_project(PROJECT[0].1);
    without.ok(&["link"]);
    let s = settings_of(&without);
    assert!(s["hooks"].get("PermissionRequest").is_none(), "{s}");
    assert_eq!(s["permissions"], serde_json::json!({"allow": ["Bash(ls)"]}));

    let env = grant_project(GRANTS_MANIFEST);
    let before = tree(&env.root());
    let out = env.ok(&["link"]);
    let s = settings_of(&env);
    assert_eq!(
        s["hooks"]["PermissionRequest"],
        serde_json::json!([{"matcher": "Bash", "hooks": [{"type": "command", "command": "armadai __claude-grant auto-until-mr", "if": "Bash(git push origin feature/*)"}]}])
    );
    assert_eq!(
        s["permissions"],
        serde_json::json!({"allow": ["Bash(ls)"], "deny": ["Bash(armadai grant *)", "Edit(/.armadai/state/grants.yaml)", "Edit(//**/armadai/grants.yaml)"]})
    );
    assert!(
        out.contains("claude: policy grants: compiled (PermissionRequest hooks (armadai __claude-grant), one per rule; inactive until armadai grant)"),
        "{out}"
    );
    assert!(
        out.contains("claude: grant state guard: compiled (deny rules Bash(armadai grant *), Edit(/.armadai/state/grants.yaml) and Edit(//**/armadai/grants.yaml) in .claude/settings.json)"),
        "{out}"
    );
    // the levels are dropped: the entries and the rules go, the user's stay
    std::fs::write(env.root().join(".armadai/project.yaml"), PROJECT[0].1).unwrap();
    env.ok(&["link"]);
    let s = settings_of(&env);
    assert!(s["hooks"].get("PermissionRequest").is_none(), "{s}");
    assert_eq!(s["permissions"], serde_json::json!({"allow": ["Bash(ls)"]}));
    // and back, then unlink
    std::fs::write(env.root().join(".armadai/project.yaml"), GRANTS_MANIFEST).unwrap();
    env.ok(&["link"]);
    env.ok(&["unlink"]);
    assert_eq!(tree(&env.root()), before);
}

/// The hook end to end: nothing while no level is on, `allow` while one is, and nothing
/// for a command the rule does not cover or a compound one.
#[test]
fn the_grant_hook_allows_only_while_a_level_is_on() {
    let env = grant_project(GRANTS_MANIFEST);
    let call = |command: &str| -> String {
        let payload = serde_json::json!({
            "session_id": "s", "cwd": env.root().to_string_lossy(),
            "hook_event_name": "PermissionRequest", "tool_name": "Bash",
            "tool_input": {"command": command},
        })
        .to_string();
        let o = Command::cargo_bin("armadai")
            .unwrap()
            .args(["__claude-grant", "auto-until-mr"])
            .env("ARMADAI_CONFIG_DIR", env.dir.path().join("config"))
            .env("CLAUDE_CONFIG_DIR", env.dir.path().join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .write_stdin(payload)
            .output()
            .unwrap();
        assert!(o.status.success());
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let push = "git push origin feature/x";
    assert_eq!(call(push), "", "no state");
    let state = env.root().join(".armadai/state/grants.yaml");
    std::fs::create_dir_all(state.parent().unwrap()).unwrap();
    let until = hours_from_now(1, true);
    let since = hours_from_now(-1, false);
    std::fs::write(&state, format!("version: 1\nactive:\n  auto-until-mr:\n    since: \"{since}\"\n    expires_at: \"{until}\"\n")).unwrap();
    assert_eq!(
        call(push),
        "{\"hookSpecificOutput\":{\"hookEventName\":\"PermissionRequest\",\"decision\":{\"behavior\":\"allow\"}}}\n"
    );
    assert_eq!(call("git push origin main"), "");
    assert_eq!(call("git push origin feature/x && rm -rf x"), "");
    // the level is over
    let past = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(1)).to_string();
    std::fs::write(&state, format!("version: 1\nactive:\n  auto-until-mr:\n    since: \"{since}\"\n    expires_at: \"{past}\"\n")).unwrap();
    assert_eq!(call(push), "");
    // a state that does not read
    std::fs::write(&state, "version: [\n").unwrap();
    assert_eq!(call(push), "");
}

/// An instant `hours` from now, as a state file may hold it: `Z` form, or the `+00:00`
/// offset form that `chrono` wrote for the same instant.
fn hours_from_now(hours: i64, offset_form: bool) -> String {
    let t = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(hours);
    if offset_form {
        t.to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .strftime("%Y-%m-%dT%H:%M:%S%:z")
            .to_string()
    } else {
        t.to_string()
    }
}

/// Two linked worktrees `a` and `b` of one repository, whose `.armadai` is a link to the
/// folder of `grant_project`: one project, two checkouts. Returns the git dirs of `a`
/// and `b`.
#[cfg(unix)]
fn two_worktrees(env: &Env) -> (PathBuf, PathBuf) {
    let base = std::fs::canonicalize(env.dir.path()).unwrap();
    let mut git_dirs = Vec::new();
    for name in ["a", "b"] {
        let gd = base.join("main/.git/worktrees").join(name);
        std::fs::create_dir_all(&gd).unwrap();
        let wt = base.join(name);
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::write(wt.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
        std::os::unix::fs::symlink(base.join("project/.armadai"), wt.join(".armadai")).unwrap();
        git_dirs.push(gd);
    }
    let b = git_dirs.pop().unwrap();
    (git_dirs.pop().unwrap(), b)
}

#[cfg(unix)]
fn active_level_state() -> String {
    let until = hours_from_now(1, true);
    let since = hours_from_now(-1, false);
    format!(
        "version: 1\nactive:\n  auto-until-mr:\n    since: \"{since}\"\n    expires_at: \"{until}\"\n"
    )
}

/// The hook output for `command` called from `cwd`.
#[cfg(unix)]
fn grant_hook_from(env: &Env, cwd: &Path, command: &str) -> String {
    let payload = serde_json::json!({
        "session_id": "s", "cwd": cwd.to_string_lossy(),
        "hook_event_name": "PermissionRequest", "tool_name": "Bash",
        "tool_input": {"command": command},
    })
    .to_string();
    let o = Command::cargo_bin("armadai")
        .unwrap()
        .args(["__claude-grant", "auto-until-mr"])
        .env("ARMADAI_CONFIG_DIR", env.dir.path().join("config"))
        .env("CLAUDE_CONFIG_DIR", env.dir.path().join("claude"))
        .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
        .env("HOME", env.dir.path())
        .write_stdin(payload)
        .output()
        .unwrap();
    assert!(o.status.success());
    String::from_utf8_lossy(&o.stdout).into_owned()
}

const ALLOW_OUT: &str = "{\"hookSpecificOutput\":{\"hookEventName\":\"PermissionRequest\",\"decision\":{\"behavior\":\"allow\"}}}\n";

/// A level opened in one worktree is not seen from another one that shares `.armadai`;
/// a `.git` that does not lead to a git dir gives no opinion, even with a level active
/// under the project (the file of the versions before this one).
#[cfg(unix)]
#[test]
fn the_grant_hook_reads_the_state_of_the_checkout_of_its_cwd() {
    let env = grant_project(GRANTS_MANIFEST);
    let (git_a, _git_b) = two_worktrees(&env);
    let base = std::fs::canonicalize(env.dir.path()).unwrap();
    let push = "git push origin feature/x";
    std::fs::create_dir_all(git_a.join("armadai")).unwrap();
    std::fs::write(git_a.join("armadai/grants.yaml"), active_level_state()).unwrap();
    assert_eq!(grant_hook_from(&env, &base.join("a"), push), ALLOW_OUT);
    assert_eq!(grant_hook_from(&env, &base.join("b"), push), "");
    // a worktree whose `.git` does not read, with the old file active under the project
    let legacy = env.root().join(".armadai/state/grants.yaml");
    std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    std::fs::write(&legacy, active_level_state()).unwrap();
    let broken = base.join("broken");
    std::fs::create_dir_all(&broken).unwrap();
    std::fs::write(broken.join(".git"), "").unwrap();
    std::os::unix::fs::symlink(base.join("project/.armadai"), broken.join(".armadai")).unwrap();
    assert_eq!(grant_hook_from(&env, &broken, push), "");
    // control: outside git the old location is still the state
    assert_eq!(grant_hook_from(&env, &env.root(), push), ALLOW_OUT);
}

/// A worktree without its own `.armadai` is policed through the main checkout (the
/// project root is the main checkout), but its level is still its own: the state is in
/// the git dir of the checkout where the call is made, not in the one of the root.
#[cfg(unix)]
#[test]
fn the_grant_hook_of_a_worktree_without_armadai_reads_the_state_of_that_worktree() {
    let env = grant_project(GRANTS_MANIFEST);
    let base = std::fs::canonicalize(env.dir.path()).unwrap();
    let main_git = env.root().join(".git");
    let gd = main_git.join("worktrees/w");
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(base.join("w")).unwrap();
    std::fs::write(base.join("w/.git"), format!("gitdir: {}\n", gd.display())).unwrap();
    let push = "git push origin feature/x";
    let wt = base.join("w");
    // a level opened in the main checkout is not the worktree's
    std::fs::create_dir_all(main_git.join("armadai")).unwrap();
    std::fs::write(main_git.join("armadai/grants.yaml"), active_level_state()).unwrap();
    assert_eq!(grant_hook_from(&env, &wt, push), "");
    std::fs::create_dir_all(gd.join("armadai")).unwrap();
    std::fs::write(gd.join("armadai/grants.yaml"), active_level_state()).unwrap();
    assert_eq!(grant_hook_from(&env, &wt, push), ALLOW_OUT);
}

/// `unlink` removes the state of the checkout where it runs, leaves the state of another
/// worktree, and leaves the file of the versions before this one.
#[cfg(unix)]
#[test]
fn unlink_removes_the_grant_state_of_its_checkout_only() {
    let env = grant_project(GRANTS_MANIFEST);
    env.ok(&["link"]);
    let (git_a, git_b) = two_worktrees(&env);
    std::fs::write(
        env.root().join(".git"),
        format!("gitdir: {}\n", git_a.display()),
    )
    .unwrap();
    let legacy = env.root().join(".armadai/state/grants.yaml");
    std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    std::fs::write(&legacy, "old\n").unwrap();
    for gd in [&git_a, &git_b] {
        std::fs::create_dir_all(gd.join("armadai")).unwrap();
        std::fs::write(gd.join("armadai/grants.yaml"), active_level_state()).unwrap();
    }
    env.ok(&["unlink"]);
    assert!(!git_a.join("armadai/grants.yaml").exists());
    assert!(git_b.join("armadai/grants.yaml").exists());
    assert_eq!(std::fs::read_to_string(&legacy).unwrap(), "old\n");
}
