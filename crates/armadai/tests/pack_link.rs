//! `armadai link` and the policy gate on the effective project (pack reference, variables
//! resolved): what lands in the outputs, what stays in `.armadai/`, what the lock decides.
//! The snapshots are written by hand where `pack sync` would put them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;
use serde_json::{Value, json};

const URL: &str = "https://example.com/packs.git";
const C1: &str = "1111111111111111111111111111111111111111";
const C2: &str = "2222222222222222222222222222222222222222";
const REF: &str = "schema_version: 1\npack: { name: demo, source: 'https://example.com/packs.git', version: latest }\n";
const M6: &str = "set by none of ARMADAI_VAR_DATA, .armadai/vars.local.yaml, .armadai/vars.yaml: replaced by an empty value";

fn agent(body: &str) -> String {
    format!("---\ndescription: d\n---\n{body}\n")
}

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        for d in ["project/.git", "config", "home"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        let env = Env { dir };
        for (p, c) in files {
            put(&env.root(), p, c);
        }
        env
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    /// `demo` at `commit` in this machine's cache.
    fn snapshot(&self, commit: &str, files: &[(&str, &str)]) {
        let key = armadai_core::registries::cache_key(URL);
        let dir = self
            .dir
            .path()
            .join("config/registry/packs")
            .join(key)
            .join("demo")
            .join(commit);
        for (p, c) in files {
            put(&dir, p, c);
        }
    }

    fn drop_snapshot(&self, commit: &str) {
        let key = armadai_core::registries::cache_key(URL);
        let dir = self.dir.path().join("config/registry/packs").join(key);
        std::fs::remove_dir_all(dir.join("demo").join(commit)).unwrap();
    }

    fn lock(&self, version: &str, commit: &str) {
        put(
            &self.root(),
            ".armadai/pack.lock",
            &format!(
                "format: 1\npack: demo\nsource: '{URL}'\nresolved:\n  version: {version}\n  commit: '{commit}'\n"
            ),
        );
    }

    fn run(&self, args: &[&str], envs: &[(&str, &str)], stdin: &str) -> Output {
        let mut cmd = Command::cargo_bin("armadai").unwrap();
        // no inherited pack variable may reach the run, whatever its name
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().starts_with("ARMADAI_VAR_") {
                cmd.env_remove(k);
            }
        }
        cmd.current_dir(self.root())
            .env("HOME", self.dir.path().join("home"))
            .env("ARMADAI_CONFIG_DIR", self.dir.path().join("config"))
            .envs(envs.iter().copied())
            .args(args)
            .write_stdin(stdin.to_string())
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str], envs: &[(&str, &str)]) -> String {
        let out = self.run(args, envs, "");
        let (o, e) = (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        );
        assert!(out.status.success(), "{args:?} failed:\n{o}\n{e}");
        o
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap()
    }

    fn outputs(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut t: BTreeMap<PathBuf, Vec<u8>> = tree(&self.root().join(".claude"))
            .into_iter()
            .map(|(p, b)| (Path::new(".claude").join(p), b))
            .collect();
        t.extend(
            tree(&self.root())
                .into_iter()
                .filter(|(p, _)| p == Path::new("CLAUDE.md")),
        );
        t
    }
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// Every file under `dir` with its bytes, keyed relative to `dir`.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd {
            let path = e.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    std::fs::read(&path).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

const VARS_PROJECT: &[(&str, &str)] = &[
    (
        ".armadai/project.yaml",
        "schema_version: 1\ntargets: [claude]\nnative:\n  claude:\n    permissions:\n      additionalDirectories: [\"{{var.data}}\"]\n",
    ),
    (
        ".armadai/agents/a.md",
        "---\ndescription: d\n---\nData: {{var.data}}\n",
    ),
    (
        ".armadai/commands/c.md",
        "---\ndescription: d\n---\nCommand: {{var.data}}\n",
    ),
    (
        ".armadai/skills/s/SKILL.md",
        "---\nname: s\ndescription: d\n---\nSkill: {{var.data}}\n",
    ),
];

#[test]
fn link_writes_resolved_values_only_in_outputs() {
    let mut files = VARS_PROJECT.to_vec();
    files.push((".armadai/vars.yaml", "data: /x/file\n"));
    let env = Env::new(&files);
    let before = tree(&env.root().join(".armadai"));
    env.ok(&["link"], &[("ARMADAI_VAR_DATA", "/x/env")]);

    let settings: Value = serde_json::from_str(&env.read(".claude/settings.json")).unwrap();
    assert_eq!(
        settings["permissions"]["additionalDirectories"],
        json!(["/x/env"])
    );
    let line = |rel: &str, want: &str| {
        assert!(
            env.read(rel).lines().any(|l| l == want),
            "{rel}: {}",
            env.read(rel)
        );
    };
    line(".claude/agents/a.md", "Data: /x/env");
    line(".claude/commands/c.md", "Command: /x/env");
    line(".claude/skills/s/SKILL.md", "Skill: /x/env");

    // the whole of `.armadai/` before and after: link adds only its manifest and
    // .gitignore, and changes nothing it read
    let mut after = tree(&env.root().join(".armadai"));
    let written: Vec<PathBuf> = ["link-manifest.yaml", ".gitignore"]
        .iter()
        .map(|f| {
            after
                .remove(Path::new(f))
                .map(|_| PathBuf::from(f))
                .unwrap()
        })
        .collect();
    assert_eq!(written.len(), 2);
    assert_eq!(after, before);
    // Dimitri, 2026-11-03: the local manifest keeps a resolved value in clear in a
    // managed array (`permissions.additionalDirectories`): accepted and documented.
    // Every other file of `.armadai/` stays free of it.
    for (p, bytes) in tree(&env.root().join(".armadai")) {
        if p != Path::new("link-manifest.yaml") {
            assert!(
                !String::from_utf8_lossy(&bytes).contains("/x/env"),
                "{} holds a resolved value",
                p.display()
            );
        }
    }
}

#[test]
fn a_missing_variable_warns_and_renders_empty() {
    let env = Env::new(VARS_PROJECT);
    let text = env.ok(&["link"], &[]);
    let line = format!("claude: var data: approximated ({M6})");
    assert!(text.lines().any(|l| l == line), "{text}");

    let env = Env::new(VARS_PROJECT);
    let json_out = env.ok(&["link", "--json"], &[]);
    let report: Vec<Value> = serde_json::from_str(&json_out).unwrap();
    let got: Vec<&Value> = report
        .iter()
        .filter(|l| l["element"] == "var data")
        .collect();
    assert_eq!(
        got,
        [
            &json!({"target": "claude", "element": "var data", "status": "approximated", "reason": M6})
        ]
    );

    let settings: Value = serde_json::from_str(&env.read(".claude/settings.json")).unwrap();
    assert_eq!(
        settings["permissions"]["additionalDirectories"],
        json!([""])
    );
    for (p, bytes) in env.outputs() {
        assert!(
            !String::from_utf8_lossy(&bytes).contains("{{var."),
            "{} keeps a marker",
            p.display()
        );
    }
}

fn pack_env(files: &[(&str, &str)]) -> Env {
    let mut all = vec![(".armadai/project.yaml", REF)];
    all.extend_from_slice(files);
    Env::new(&all)
}

const PACK_MANIFEST: &str = "schema_version: 1\ntargets: [claude]\n";

#[test]
fn link_reads_the_lock_not_the_range() {
    let env = pack_env(&[]);
    env.snapshot(
        C1,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("agents/one.md", &agent("One")),
        ],
    );
    env.lock("1.0.0", C1);
    let text = env.ok(&["link"], &[]);
    assert!(
        text.lines()
            .any(|l| l == "claude: pack demo: compiled (1.0.0 (111111111111), from the cache)"),
        "{text}"
    );
    let first = env.outputs();
    assert!(first.contains_key(Path::new(".claude/agents/one.md")));

    // a newer version in the cache, range `latest`: the lock still decides
    env.snapshot(
        C2,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("agents/two.md", &agent("Two")),
        ],
    );
    env.ok(&["link"], &[]);
    assert_eq!(env.outputs(), first);
}

#[test]
fn link_without_the_snapshot_names_pack_sync() {
    let env = pack_env(&[]);
    env.snapshot(
        C1,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("agents/one.md", &agent("One")),
        ],
    );
    env.lock("1.0.0", C1);
    env.ok(&["link"], &[]);
    let linked = env.outputs();
    assert!(!linked.is_empty());
    env.drop_snapshot(C1);
    let out = env.run(&["link"], &[], "");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.lines().any(|l| l
            == "Error: pack demo 1.0.0 (111111111111) is not in the local cache: run `armadai pack sync`"),
        "{err}"
    );
    assert_eq!(env.outputs(), linked);
}

#[test]
fn two_machines_compile_the_same_outputs() {
    let machine = || {
        let env = pack_env(&[]);
        env.snapshot(
            C1,
            &[
                ("project.yaml", PACK_MANIFEST),
                ("agents/one.md", &agent("One")),
                (
                    "skills/s/SKILL.md",
                    "---\nname: s\ndescription: d\n---\nS\n",
                ),
            ],
        );
        env.lock("1.0.0", C1);
        env
    };
    let (a, b) = (machine(), machine());
    assert_ne!(a.root(), b.root());
    let ra = a.ok(&["link", "--json"], &[]);
    let rb = b.ok(&["link", "--json"], &[]);
    assert_eq!(ra, rb);
    assert!(!a.outputs().is_empty());
    assert_eq!(a.outputs(), b.outputs());
}

#[test]
fn a_dropped_output_is_removed() {
    let env = pack_env(&[]);
    env.snapshot(
        C1,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("agents/old.md", &agent("Old")),
            ("agents/keep.md", &agent("Keep")),
        ],
    );
    env.snapshot(
        C2,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("agents/keep.md", &agent("Keep")),
        ],
    );
    env.lock("1.0.0", C1);
    env.ok(&["link"], &[]);
    assert!(env.root().join(".claude/agents/old.md").is_file());

    env.lock("1.1.0", C2);
    let text = env.ok(&["link"], &[]);
    assert!(!env.root().join(".claude/agents/old.md").exists());
    assert!(
        text.lines()
            .any(|l| l
                == "claude: stale .claude/agents/old.md: compiled (removed: no longer produced)"),
        "{text}"
    );

    // edited by hand: kept, and said
    env.lock("1.0.0", C1);
    env.ok(&["link"], &[]);
    let old = env.root().join(".claude/agents/old.md");
    std::fs::write(&old, "mine\n").unwrap();
    env.lock("1.1.0", C2);
    let text = env.ok(&["link"], &[]);
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "mine\n");
    assert!(
        text.lines().any(|l| l
            == "claude: stale .claude/agents/old.md: approximated (stale file left in place: edited since link wrote it)"),
        "{text}"
    );
}

#[test]
fn the_gate_reads_the_pack_flows() {
    let env = pack_env(&[]);
    let mut files = vec![(
        "project.yaml",
        "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n",
    )];
    let bodies: Vec<(String, String)> = ["lead", "dev", "qa", "doc"]
        .iter()
        .map(|a| (format!("agents/{a}.md"), agent(a)))
        .collect();
    files.extend(bodies.iter().map(|(p, c)| (p.as_str(), c.as_str())));
    files.push((
        "flows/ship.yaml",
        "steps:\n  build: { agent: dev }\n  test: { agent: qa }\nlinks:\n  - { from: build, to: test }\n",
    ));
    env.snapshot(C1, &files);
    env.lock("1.0.0", C1);
    let payload = |target: &str| {
        json!({
            "cwd": env.root().to_string_lossy(),
            "tool_name": "Agent",
            "agent_type": "",
            "tool_input": {"subagent_type": target, "description": "[ship/build] work"},
        })
        .to_string()
    };
    let gate = |target: &str| {
        let out = env.run(&["__claude-policy-gate"], &[], &payload(target));
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert_eq!(gate("dev"), "");
    let denied: Value = serde_json::from_str(&gate("doc")).unwrap();
    assert_eq!(
        denied,
        json!({"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": "the declared flows allow only [dev, qa] from the main thread; hand the work to one of those, or add `doc` to policy.free_agents in .armadai/project.yaml",
        }})
    );
}

#[test]
fn a_missing_variable_is_reported_for_each_target() {
    let mut files = VARS_PROJECT.to_vec();
    files[0] = (
        ".armadai/project.yaml",
        "schema_version: 1\ntargets: [claude, opencode]\n",
    );
    let env = Env::new(&files);
    let text = env.ok(&["link"], &[]);
    for target in ["claude", "opencode"] {
        let line = format!("{target}: var data: approximated ({M6})");
        assert_eq!(
            text.lines().filter(|l| *l == line).count(),
            1,
            "{target}: {text}"
        );
    }
}

#[test]
fn the_gate_refuses_when_the_pack_view_cannot_be_opened() {
    let env = pack_env(&[]);
    env.snapshot(
        C1,
        &[
            (
                "project.yaml",
                "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n",
            ),
            ("agents/lead.md", &agent("lead")),
            ("agents/dev.md", &agent("dev")),
            (
                "flows/ship.yaml",
                "steps:\n  build: { agent: dev }\nlinks: []\n",
            ),
        ],
    );
    env.lock("1.0.0", C1);
    env.ok(&["link"], &[]);
    env.drop_snapshot(C1);
    let payload = json!({
        "cwd": env.root().to_string_lossy(),
        "tool_name": "Agent",
        "agent_type": "",
        "tool_input": {"subagent_type": "dev"},
    })
    .to_string();
    let out = env.run(&["__claude-policy-gate"], &[], &payload);
    assert!(out.status.success());
    let got: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        got,
        json!({"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": "the project's pack cannot be read, so the delegation policy cannot be checked: pack demo 1.0.0 (111111111111) is not in the local cache: run `armadai pack sync`",
        }})
    );
}

// Pack variables in the keys of `native` and in the `vars:` of template instances.

const KEYS_MANIFEST: &str = "schema_version: 1\ntargets: [claude, opencode]\nnative:\n  claude:\n    env:\n      \"{{var.data-dir}}/x\": \"1\"\n  opencode:\n    permission:\n      external_directory:\n        \"{{var.data-dir}}/**\": allow\n";
const E2: &str = "Error: project.yaml: under native, the key \"{{var.data-dir}}/x\" uses variable data-dir, which is empty or set by none of ARMADAI_VAR_DATA_DIR, .armadai/vars.local.yaml, .armadai/vars.yaml: a key never takes an empty value";

fn keys_env(extra: &[(&str, &str)]) -> Env {
    let mut files = vec![(".armadai/project.yaml", KEYS_MANIFEST)];
    files.extend_from_slice(extra);
    Env::new(&files)
}

fn whole(env: &Env) -> BTreeMap<PathBuf, Vec<u8>> {
    tree(&env.root())
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn opencode_key(env: &Env) -> Value {
    let v: Value = serde_json::from_str(&env.read("opencode.json")).unwrap();
    v["permission"]["external_directory"].clone()
}

#[test]
fn a_variable_in_a_native_key_is_rendered_by_priority() {
    // distinct values per layer: env > vars.local.yaml > vars.yaml
    let layers = [
        (&[][..], "/srv/shared"),
        (
            &[(".armadai/vars.local.yaml", "data-dir: /srv/local\n")][..],
            "/srv/local",
        ),
    ];
    for (local, want) in layers {
        let mut files = vec![(".armadai/vars.yaml", "data-dir: /srv/shared\n")];
        files.extend_from_slice(local);
        let env = keys_env(&files);
        env.ok(&["link"], &[]);
        assert_eq!(opencode_key(&env), json!({ format!("{want}/**"): "allow" }));
        let settings: Value = serde_json::from_str(&env.read(".claude/settings.json")).unwrap();
        assert_eq!(settings["env"], json!({ format!("{want}/x"): "1" }));
        for f in ["opencode.json", ".claude/settings.json"] {
            assert!(!env.read(f).contains("{{"), "{f}");
        }
    }
    let env = keys_env(&[
        (".armadai/vars.yaml", "data-dir: /srv/shared\n"),
        (".armadai/vars.local.yaml", "data-dir: /srv/local\n"),
    ]);
    env.ok(&["link"], &[("ARMADAI_VAR_DATA_DIR", "/srv/env")]);
    assert_eq!(opencode_key(&env), json!({"/srv/env/**": "allow"}));
    let settings: Value = serde_json::from_str(&env.read(".claude/settings.json")).unwrap();
    assert_eq!(settings["env"], json!({"/srv/env/x": "1"}));
}

#[test]
fn two_native_keys_rendering_the_same_text_stop_link_before_any_write() {
    let manifest = |extra: &str| {
        format!(
            "schema_version: 1\ntargets: [opencode]\nnative:\n  opencode:\n    permission:\n      external_directory:\n        \"{{{{var.a}}}}/**\": allow\n{extra}"
        )
    };
    let env = Env::new(&[
        (".armadai/project.yaml", &manifest("")),
        (".armadai/vars.yaml", "a: /srv/data\n"),
    ]);
    env.ok(&["link"], &[]);
    assert_eq!(opencode_key(&env), json!({"/srv/data/**": "allow"}));

    put(
        &env.root(),
        ".armadai/project.yaml",
        &manifest("        \"/srv/data/**\": deny\n"),
    );
    let before = whole(&env);
    let out = env.run(&["link"], &[], "");
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.lines().any(|l| l
            == "Error: project.yaml: under native, the keys \"{{var.a}}/**\" and \"/srv/data/**\" both render as \"/srv/data/**\""),
        "{err}"
    );
    // opencode.json and the manifest are byte-identical: nothing was written
    let mut after = whole(&env);
    let project = PathBuf::from(".armadai/project.yaml");
    assert_ne!(after.remove(&project), None);
    let mut before = before;
    before.remove(&project);
    assert_eq!(after, before);
}

#[test]
fn an_empty_or_unset_variable_in_a_native_key_stops_link_before_any_write() {
    // a first good link, so that "nothing written" is a comparison with real outputs
    let env = keys_env(&[(".armadai/vars.yaml", "data-dir: /srv/shared\n")]);
    env.ok(&["link"], &[]);
    let before = whole(&env);
    let cases: [(&str, Option<&str>, &str); 3] = [
        ("unset", None, ""),
        ("empty in vars.yaml", None, "data-dir: ''\n"),
        (
            "empty in the environment",
            Some(""),
            "data-dir: /srv/shared\n",
        ),
    ];
    for (name, envv, vars) in cases {
        put(&env.root(), ".armadai/vars.yaml", vars);
        let envs: Vec<(&str, &str)> = envv
            .map(|v| ("ARMADAI_VAR_DATA_DIR", v))
            .into_iter()
            .collect();
        let out = env.run(&["link"], &envs, "");
        assert_eq!(out.status.code(), Some(1), "{name}");
        let err = stderr(&out);
        assert!(err.lines().any(|l| l == E2), "{name}: {err}");
        let mut after = whole(&env);
        let mut want = before.clone();
        after.remove(Path::new(".armadai/vars.yaml"));
        want.remove(Path::new(".armadai/vars.yaml"));
        assert_eq!(after, want, "{name}");
    }

    // the same variable in a value, not a key: link succeeds with an empty value
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [claude]\nnative:\n  claude:\n    permissions:\n      additionalDirectories: [\"{{var.data-dir}}\"]\n",
        ),
        (".armadai/vars.yaml", "data-dir: ''\n"),
    ]);
    env.ok(&["link"], &[]);
    let settings: Value = serde_json::from_str(&env.read(".claude/settings.json")).unwrap();
    assert_eq!(
        settings["permissions"]["additionalDirectories"],
        json!([""])
    );
    std::fs::remove_file(env.root().join(".armadai/vars.yaml")).unwrap();
    let text = env.ok(&["link"], &[]);
    let line = "claude: var data-dir: approximated (set by none of ARMADAI_VAR_DATA_DIR, .armadai/vars.local.yaml, .armadai/vars.yaml: replaced by an empty value)";
    assert!(text.lines().any(|l| l == line), "{text}");
}

#[test]
fn a_native_key_with_a_dot_after_rendering_names_the_rendered_key() {
    // R3: the refusal is the OpenCode adapter's, on the rendered key
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [opencode]\nnative:\n  opencode:\n    \"{{var.k}}\": 1\n",
        ),
        (".armadai/vars.yaml", "k: a.b\n"),
    ]);
    let before = whole(&env);
    let out = env.run(&["link"], &[], "");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).lines().any(|l| l
            == "Error: native.opencode key `a.b` contains a `.`: armadai cannot own it in opencode.json"),
        "{}",
        stderr(&out)
    );
    assert_eq!(whole(&env), before);
}

const TEMPLATE: &str = "---\ndescription: d\n---\nIn {{dir}}\n";

fn instance_env(vars_block: &str, shared: &str) -> Env {
    Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [claude]\n",
        ),
        (".armadai/templates/t.md", TEMPLATE),
        (
            ".armadai/agents/r.md",
            &format!("---\nfrom: t\n{vars_block}---\nbody\n"),
        ),
        (".armadai/vars.yaml", shared),
    ])
}

#[test]
fn an_instance_gets_rendered_vars_and_its_source_stays_unchanged() {
    for (value, yaml, want) in [
        ("/srv/data", "data-dir: /srv/data\n", "In /srv/data"),
        ("a: b # c", "data-dir: 'a: b # c'\n", "In a: b # c"),
    ] {
        let env = instance_env("vars:\n  dir: \"{{var.data-dir}}\"\n", yaml);
        let src = env.read(".armadai/agents/r.md");
        env.ok(&["link"], &[]);
        let out = env.read(".claude/agents/r.md");
        assert!(out.lines().any(|l| l == want), "{value}: {out}");
        assert!(!out.contains("{{"), "{out}");
        assert_eq!(env.read(".armadai/agents/r.md"), src);
    }
}

#[test]
fn a_nested_or_list_value_in_instance_vars_is_refused_before_any_write() {
    for (block, kind) in [
        ("vars:\n  dir:\n    x: \"{{var.data-dir}}\"\n", "map"),
        ("vars:\n  dir:\n    - \"{{var.data-dir}}\"\n", "sequence"),
    ] {
        let env = instance_env(block, "data-dir: /srv/data\n");
        let before = whole(&env);
        let out = env.run(&["link"], &[], "");
        assert_eq!(out.status.code(), Some(1), "{block}");
        let err = stderr(&out);
        // the diagnostic line from the file name on (the root is a temp dir)
        let diag: Vec<&str> = err
            .lines()
            .filter_map(|l| l.find("agents/r.md:").map(|i| &l[i..]))
            .collect();
        assert_eq!(
            diag,
            [format!(
                "agents/r.md:3:1: error[invalid-yaml]: invalid type: {kind}, expected a string"
            )],
            "{err}"
        );
        assert!(
            err.lines()
                .any(|l| l == "Error: the project is invalid; nothing was written"),
            "{err}"
        );
        assert_eq!(whole(&env), before, "{block}");
    }
}

#[test]
fn validate_keeps_pack_variables_literal_and_reports_no_error() {
    let env = Env::new(&[
        (".armadai/project.yaml", KEYS_MANIFEST),
        (".armadai/templates/t.md", TEMPLATE),
        (
            ".armadai/agents/r.md",
            "---\nfrom: t\nvars:\n  dir: \"{{var.data-dir}}\"\n---\nbody\n",
        ),
    ]);
    let out = env.run(&["validate"], &[], "");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{text}{}", stderr(&out));
    assert_eq!(text, "0 error(s), 0 warning(s)\n");
}

// Standards packs: the report of `link`, the stop on a clash or an unlocked entry, `unlink`.

const C3: &str = "3333333333333333333333333333333333333333";
const TEAM_REF: &str =
    "pack: { name: demo, source: 'https://example.com/packs.git', version: latest }\n";
const STD_REFS: &str = "standards:\n  - { name: std-a, source: 'https://example.com/packs.git', version: latest }\n  - { name: std-b, source: 'https://example.com/packs.git', version: latest }\n";
const DEV: &str = "---\ndescription: d\nslots: [code-standards, empty-slot]\n---\nDev\n";

fn std_pack(name: &str) -> String {
    format!("format: 1\nname: {name}\nkind: standards\ndescription: d\n")
}

fn slot_skill(id: &str, slots: &str) -> String {
    format!(
        "---\nname: {id}\ndescription: d {id}\nmetadata:\n  armadai-slot: {slots}\n---\nbody of {id}\n"
    )
}

impl Env {
    /// The standards pack `name` at `commit` in this machine's cache.
    fn std_snapshot(&self, name: &str, commit: &str, skills: &[(&str, &str)]) {
        let key = armadai_core::registries::cache_key(URL);
        let dir = (self.dir.path().join("config/registry/packs"))
            .join(key)
            .join(name)
            .join(commit);
        put(&dir, "pack.yaml", &std_pack(name));
        for (id, slots) in skills {
            put(
                &dir,
                &format!("skills/{id}/SKILL.md"),
                &slot_skill(id, slots),
            );
        }
    }

    /// The committed lock: `team` (a `pack:` entry) then `std-a` 1.0.0 at `C1` and `std-b`
    /// 2.0.0 at `C2`.
    fn std_lock(&self, team: bool) {
        let team = if team {
            format!("pack: demo\nsource: '{URL}'\nresolved:\n  version: 3.0.0\n  commit: '{C3}'\n")
        } else {
            String::new()
        };
        let entry = |n: &str, v: &str, c: &str| {
            format!(
                "- pack: {n}\n  source: '{URL}'\n  resolved:\n    version: {v}\n    commit: '{c}'\n"
            )
        };
        put(
            &self.root(),
            ".armadai/pack.lock",
            &format!(
                "format: 1\n{team}standards:\n{}{}",
                entry("std-a", "1.0.0", C1),
                entry("std-b", "2.0.0", C2)
            ),
        );
    }
}

/// `dev` declares `code-standards` and the empty `empty-slot`; `std-a` and `std-b` are
/// locked. `a_skills` / `b_skills` are the (id, slots) of each pack.
fn std_env(a_skills: &[(&str, &str)], b_skills: &[(&str, &str)]) -> Env {
    let manifest = format!("schema_version: 1\ntargets: [claude]\n{STD_REFS}");
    let env = Env::new(&[
        (".armadai/project.yaml", &manifest),
        (".armadai/agents/dev.md", DEV),
    ]);
    env.std_snapshot("std-a", C1, a_skills);
    env.std_snapshot("std-b", C2, b_skills);
    env.std_lock(false);
    env
}

fn has_line(text: &str, line: &str) {
    assert!(
        text.lines().any(|l| l == line),
        "no line {line:?} in\n{text}"
    );
}

#[test]
fn link_reports_each_standards_pack() {
    let env = std_env(
        &[("a-rule", "code-standards")],
        &[("b-rule", "code-standards")],
    );
    let text = env.ok(&["link"], &[]);
    has_line(
        &text,
        "claude: standards std-a: compiled (1.0.0 (111111111111), from the cache)",
    );
    has_line(
        &text,
        "claude: standards std-b: compiled (2.0.0 (222222222222), from the cache)",
    );
}

#[test]
fn two_standards_fill_one_slot_and_are_named() {
    // the id order (a-rule, b-rule) is the reverse of the pack order (std-b, std-a)
    let env = std_env(
        &[("b-rule", "code-standards")],
        &[("a-rule", "code-standards")],
    );
    let text = env.ok(&["link"], &[]);
    has_line(
        &text,
        "claude: agent dev slot code-standards: compiled (a-rule from std-b, b-rule from std-a)",
    );
    has_line(
        &text,
        "claude: agent dev slot empty-slot: not-compiled (no skill fills it)",
    );
    let agent = env.read(".claude/agents/dev.md");
    assert!(
        agent
            .lines()
            .collect::<Vec<_>>()
            .windows(3)
            .any(|w| w == ["skills:", "- a-rule", "- b-rule"]),
        "{agent}"
    );
}

#[test]
fn the_slot_line_of_a_team_pack_skill_is_unchanged() {
    let manifest = format!("schema_version: 1\ntargets: [claude]\n{TEAM_REF}{STD_REFS}");
    let env = Env::new(&[
        (".armadai/project.yaml", &manifest),
        (
            ".armadai/agents/dev.md",
            "---\ndescription: d\nslots: [team-slot, code-standards]\n---\nDev\n",
        ),
        (
            ".armadai/skills/mine/SKILL.md",
            &slot_skill("mine", "team-slot"),
        ),
    ]);
    env.snapshot(
        C3,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("skills/t-rule/SKILL.md", &slot_skill("t-rule", "team-slot")),
        ],
    );
    env.std_snapshot("std-a", C1, &[("a-rule", "code-standards")]);
    env.std_snapshot("std-b", C2, &[]);
    env.std_lock(true);
    let text = env.ok(&["link"], &[]);
    // the team pack's and the project's skills stand alone, the standards one is named
    has_line(
        &text,
        "claude: agent dev slot team-slot: compiled (mine, t-rule)",
    );
    has_line(
        &text,
        "claude: agent dev slot code-standards: compiled (a-rule from std-a)",
    );
}

#[test]
fn an_undeclared_slot_of_a_standards_skill_is_reported() {
    // the first slot is declared, the next two are not
    let env = std_env(&[("a-rule", "code-standards, lonely, other")], &[]);
    let text = env.ok(&["link"], &[]);
    has_line(
        &text,
        "claude: standards std-a skill a-rule: not-compiled (no agent declares slot lonely)",
    );
    has_line(
        &text,
        "claude: standards std-a skill a-rule: not-compiled (no agent declares slot other)",
    );
    has_line(
        &text,
        "claude: agent dev slot empty-slot: not-compiled (no skill fills it)",
    );
    assert_eq!(
        text.lines()
            .filter(|l| l.contains("standards std-a skill"))
            .count(),
        2,
        "{text}"
    );
}

#[test]
fn a_clash_stops_link_before_writing() {
    let env = std_env(&[("dup", "code-standards")], &[("dup", "code-standards")]);
    let out = env.run(&["link"], &[], "");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.lines().any(|l| l.ends_with(
            "error[duplicate-standards-skill]: skill dup comes from both standards std-a and standards std-b"
        )),
        "{err}"
    );
    assert!(!env.root().join(".claude").exists());
    // the project's own folder lifts it, and its skill is the one compiled
    put(
        &env.root(),
        ".armadai/skills/dup/SKILL.md",
        &slot_skill("dup", "code-standards"),
    );
    env.ok(&["link"], &[]);
    assert_eq!(
        env.read(".claude/skills/dup/SKILL.md"),
        slot_skill("dup", "code-standards")
    );
}

#[test]
fn link_without_the_standards_snapshot_stops() {
    let env = std_env(&[("a-rule", "code-standards")], &[]);
    let key = armadai_core::registries::cache_key(URL);
    std::fs::remove_dir_all(
        env.dir
            .path()
            .join("config/registry/packs")
            .join(key)
            .join("std-a")
            .join(C1),
    )
    .unwrap();
    let out = env.run(&["link"], &[], "");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.lines().any(|l| l
            == "Error: standards std-a 1.0.0 (111111111111) is not in the local cache: run `armadai pack sync`"),
        "{err}"
    );
    assert!(!env.root().join(".claude").exists());
}

#[test]
fn unlink_after_a_link_with_standards_restores_the_tree() {
    let env = std_env(
        &[("a-rule", "code-standards")],
        &[("b-rule", "code-standards")],
    );
    let before = tree(&env.root());
    env.ok(&["link"], &[]);
    assert!(env.root().join(".claude/skills/a-rule/SKILL.md").exists());
    assert!(env.root().join(".claude/skills/b-rule/SKILL.md").exists());
    env.ok(&["unlink"], &[]);
    let mut after = tree(&env.root());
    // left on purpose: it keeps the link manifest out of git
    after.remove(Path::new(".armadai/.gitignore"));
    assert_eq!(after, before);
}

// `list`, `inspect` and `skills` name the standards pack of a skill that fills a slot.

/// `std-a` holds `a-rule`, the project its own `own`; both fill `code-standards`.
fn std_env_with_an_own_skill() -> Env {
    let env = std_env(&[("a-rule", "code-standards")], &[]);
    put(
        &env.root(),
        ".armadai/skills/own/SKILL.md",
        &slot_skill("own", "code-standards"),
    );
    env
}

#[test]
fn list_names_the_standards_pack_of_a_slot_skill() {
    let env = std_env_with_an_own_skill();
    let out = env.ok(&["list"], &[]);
    has_line(&out, "  code-standards: a-rule from std-a, own");
    has_line(&out, "  empty-slot: (none)");
}

#[test]
fn inspect_names_the_standards_pack_of_a_slot_skill() {
    let env = std_env_with_an_own_skill();
    let out = env.ok(&["inspect", "dev"], &[]);
    has_line(
        &out,
        "  Slots:        code-standards: a-rule from std-a, own",
    );
    has_line(&out, "                empty-slot: (none)");
}

#[test]
fn skills_lists_a_standards_skill_with_its_pack() {
    let env = std_env_with_an_own_skill();
    let out = env.ok(&["skills", "show", "a-rule"], &[]);
    has_line(&out, "Source: standards std-a, skills/a-rule");
    // the project's own skill is its own file
    let own = env.ok(&["skills", "show", "own"], &[]);
    assert!(
        !own.lines().any(|l| l.starts_with("Source: standards")),
        "{own}"
    );
}

const S9_TAIL: &str = "left as is: only the native key of project.yaml, agents, templates, commands and SKILL.md are rendered; write \\{{ for a literal";

fn file_lines(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.contains(": file ")).collect()
}

fn with_outside(extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    let mut files = VARS_PROJECT.to_vec();
    files.extend_from_slice(extra);
    files
}

#[test]
fn a_variable_outside_the_rendered_files_is_reported_per_file() {
    let env = Env::new(&with_outside(&[
        (".armadai/skills/s/scripts/run.sh", "echo {{var.x}}\n"),
        (".armadai/native/claude/x.json", "{\"k\": \"{{var.x}}\"}\n"),
    ]));
    let text = env.ok(&["link", "--target", "claude"], &[]);
    let want = [
        format!("claude: file native/claude/x.json: approximated ({{{{var.x}}}} {S9_TAIL})"),
        format!("claude: file skills/s/scripts/run.sh: approximated ({{{{var.x}}}} {S9_TAIL})"),
    ];
    assert_eq!(file_lines(&text), want, "{text}");
    assert_eq!(
        env.read(".claude/skills/s/scripts/run.sh"),
        "echo {{var.x}}\n"
    );
    assert_eq!(env.read("x.json"), "{\"k\": \"{{var.x}}\"}\n");

    let env = Env::new(&with_outside(&[(
        ".armadai/skills/s/scripts/run.sh",
        "echo {{var.x}} {{ var.y }}\n",
    )]));
    let json_out = env.ok(&["link", "--target", "claude", "--json"], &[]);
    let report: Vec<Value> = serde_json::from_str(&json_out).unwrap();
    let got: Vec<&Value> = report
        .iter()
        .filter(|l| l["element"].as_str().unwrap().starts_with("file "))
        .collect();
    let reason = format!("{{{{var.x}}}}, {{{{var.y}}}} {S9_TAIL}");
    assert_eq!(
        got,
        [
            &json!({"target": "claude", "element": "file skills/s/scripts/run.sh", "status": "approximated", "reason": reason})
        ]
    );
}

#[test]
fn an_escaped_or_agent_placeholder_is_not_reported() {
    let env = Env::new(&with_outside(&[
        (
            ".armadai/skills/s/scripts/run.sh",
            "echo \\{{var.x}} {{name}}\n",
        ),
        (
            ".armadai/native/claude/x.json",
            "{\"k\": \"\\{{var.x}}\"}\n",
        ),
    ]));
    let text = env.ok(&["link", "--target", "claude"], &[]);
    assert_eq!(file_lines(&text), Vec::<&str>::new(), "{text}");
}

#[test]
fn a_project_without_variables_gets_no_line() {
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [claude]\n",
        ),
        (".armadai/agents/a.md", "---\ndescription: d\n---\nPlain\n"),
        (
            ".armadai/skills/s/SKILL.md",
            "---\nname: s\ndescription: d\n---\nS\n",
        ),
        (".armadai/skills/s/scripts/run.sh", "echo {{var.x}}\n"),
        (".armadai/native/claude/x.json", "{\"k\": \"{{var.x}}\"}\n"),
    ]);
    let text = env.ok(&["link", "--target", "claude"], &[]);
    assert_eq!(file_lines(&text), Vec::<&str>::new(), "{text}");
    assert_eq!(
        env.read(".claude/skills/s/scripts/run.sh"),
        "echo {{var.x}}\n"
    );
}

#[test]
fn vars_yaml_alone_makes_a_project_use_variables() {
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [claude]\n",
        ),
        (".armadai/agents/a.md", "---\ndescription: d\n---\nPlain\n"),
        (
            ".armadai/skills/s/SKILL.md",
            "---\nname: s\ndescription: d\n---\nS\n",
        ),
        (".armadai/skills/s/scripts/run.sh", "echo {{var.x}}\n"),
        (".armadai/vars.yaml", "other: v\n"),
    ]);
    let text = env.ok(&["link", "--target", "claude"], &[]);
    let want = [format!(
        "claude: file skills/s/scripts/run.sh: approximated ({{{{var.x}}}} {S9_TAIL})"
    )];
    assert_eq!(file_lines(&text), want, "{text}");
}

#[test]
fn opencode_reports_a_skill_file_and_a_flow_too() {
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [opencode]\n",
        ),
        (
            ".armadai/agents/a.md",
            "---\ndescription: d\n---\n{{var.d}}\n",
        ),
        (
            ".armadai/skills/s/SKILL.md",
            "---\nname: s\ndescription: d\n---\nS\n",
        ),
        (".armadai/skills/s/notes.txt", "{{var.x}}\n"),
        (
            ".armadai/flows/f.yaml",
            "description: '{{var.y}}'\nsteps:\n  one: { agent: a }\n",
        ),
    ]);
    let text = env.ok(&["link", "--target", "opencode"], &[]);
    let want = [
        format!("opencode: file flows/f.yaml: approximated ({{{{var.y}}}} {S9_TAIL})"),
        format!("opencode: file skills/s/notes.txt: approximated ({{{{var.x}}}} {S9_TAIL})"),
    ];
    assert_eq!(file_lines(&text), want, "{text}");
}

#[test]
fn claude_reports_a_flow_and_an_automation_with_a_variable() {
    let env = Env::new(&with_outside(&[
        (
            ".armadai/flows/f.yaml",
            "description: '{{var.f}}'\nsteps:\n  one: { agent: a }\n",
        ),
        (
            ".armadai/automations/a.yaml",
            "event: after-tool\nrun: echo {{var.g}}\n",
        ),
    ]));
    let text = env.ok(&["link", "--target", "claude"], &[]);
    let want = [
        format!("claude: file automations/a.yaml: approximated ({{{{var.g}}}} {S9_TAIL})"),
        format!("claude: file flows/f.yaml: approximated ({{{{var.f}}}} {S9_TAIL})"),
    ];
    assert_eq!(file_lines(&text), want, "{text}");
}

#[test]
fn vars_yaml_alone_makes_a_pack_project_use_variables() {
    let env = pack_env(&[(".armadai/vars.yaml", "other: v\n")]);
    env.snapshot(
        C1,
        &[
            ("project.yaml", PACK_MANIFEST),
            ("agents/one.md", &agent("One")),
            (
                "skills/s/SKILL.md",
                "---\nname: s\ndescription: d\n---\nS\n",
            ),
            ("skills/s/run.sh", "echo {{var.x}}\n"),
        ],
    );
    env.lock("1.0.0", C1);
    let text = env.ok(&["link", "--target", "claude"], &[]);
    let want = [format!(
        "claude: file skills/s/run.sh: approximated ({{{{var.x}}}} {S9_TAIL})"
    )];
    assert_eq!(file_lines(&text), want, "{text}");
}

// A cache left under the key rc.15 gave a URL with an uppercase letter (#492).

const URL_UP: &str = "https://example.com/Org/packs.git";
/// A fragment: rc.15 kept it in the folder name, the current key does not.
const URL_FRAG: &str = "https://example.com/packs.tar.gz#frag";

/// A project referencing `demo` from `url`, locked at `C1`, with the snapshot of `C1`
/// under `key` in this machine's cache.
fn upper_env(url: &str, key: &str) -> Env {
    let env = Env::new(&[
        (
            ".armadai/project.yaml",
            &format!(
                "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\npack: {{ name: demo, source: '{url}', version: latest }}\n"
            ),
        ),
        (
            ".armadai/pack.lock",
            &format!(
                "format: 1\npack: demo\nsource: '{url}'\nresolved:\n  version: 1.0.0\n  commit: '{C1}'\n"
            ),
        ),
    ]);
    let dir = env
        .dir
        .path()
        .join("config/registry/packs")
        .join(key)
        .join("demo")
        .join(C1);
    for (p, c) in [
        (
            "project.yaml",
            "schema_version: 1\ntargets: [claude]\n".to_string(),
        ),
        ("agents/lead.md", agent("lead")),
        ("agents/dev.md", agent("dev")),
        (
            "flows/ship.yaml",
            "steps:\n  build: { agent: dev }\nlinks: []\n".to_string(),
        ),
    ] {
        put(&dir, p, &c);
    }
    env
}

#[test]
fn link_and_the_gate_read_a_snapshot_left_under_the_rc15_key() {
    for url in [URL_UP, URL_FRAG] {
        read_the_rc15_key(url);
    }
}

fn read_the_rc15_key(url: &str) {
    let old = armadai_core::registries::cache_key_rc15(url).unwrap();
    let new = armadai_core::registries::cache_key(url);
    assert_ne!(old.to_lowercase(), new.to_lowercase());
    let env = upper_env(url, &old);
    let registry = env.dir.path().join("config/registry");
    let before = tree(&registry);

    // (1) link compiles from the old folder: same outputs as with the current key
    let text = env.ok(&["link", "--target", "claude"], &[]);
    assert!(
        text.lines()
            .any(|l| l == "claude: pack demo: compiled (1.0.0 (111111111111), from the cache)"),
        "{text}"
    );
    let baseline = upper_env(url, &new);
    baseline.ok(&["link", "--target", "claude"], &[]);
    let linked = env.outputs();
    assert!(linked.contains_key(Path::new(".claude/agents/dev.md")));
    assert_eq!(linked, baseline.outputs());

    // (2) the gate allows what the pack's flow allows
    let payload = json!({
        "cwd": env.root().to_string_lossy(),
        "tool_name": "Agent",
        "agent_type": "",
        "tool_input": {"subagent_type": "dev", "description": "[ship/build] work"},
    })
    .to_string();
    let out = env.run(&["__claude-policy-gate"], &[], &payload);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");

    // (3) nothing was written in the cache, and the current key was not created
    assert_eq!(tree(&registry), before);
    assert!(!registry.join("packs").join(&new).exists());
}

// The folder name rc.15 gave a source with a fragment holds its token: no message shows it.

const TOKEN: &str = "Tok3nSecret99";

/// A project locked on `C1` of a source with a token in its fragment, whose cache is under
/// the rc.15 key only. Returns the env and the current key's snapshot path.
fn token_env(files: &[(&str, &str)]) -> (Env, PathBuf) {
    token_env_of(false, files)
}

/// [`token_env`], the pack referenced under `standards:` when `standards` is set.
fn token_env_of(standards: bool, files: &[(&str, &str)]) -> (Env, PathBuf) {
    let real = format!("https://example.com/p.tar.gz#{TOKEN}");
    let shown = "https://example.com/p.tar.gz#***";
    let (project, lock) = if standards {
        (
            format!(
                "schema_version: 1\nstandards:\n  - {{ name: demo, source: '{shown}', version: latest }}\n"
            ),
            format!(
                "format: 1\nstandards:\n- pack: demo\n  source: '{shown}'\n  resolved:\n    version: 1.0.0\n    commit: '{C1}'\n"
            ),
        )
    } else {
        (
            format!(
                "schema_version: 1\npack: {{ name: demo, source: '{shown}', version: latest }}\n"
            ),
            format!(
                "format: 1\npack: demo\nsource: '{shown}'\nresolved:\n  version: 1.0.0\n  commit: '{C1}'\n"
            ),
        )
    };
    let env = Env::new(&[
        (".armadai/project.yaml", &project),
        (".armadai/pack.lock", &lock),
    ]);
    put(
        &env.dir.path().join("config"),
        "registries.yaml",
        &format!("starters:\n  - url: '{real}'\n"),
    );
    let old = armadai_core::registries::cache_key_rc15(&real).unwrap();
    assert!(old.contains(TOKEN));
    let packs = env.dir.path().join("config/registry/packs");
    let dir = packs.join(&old).join("demo").join(C1);
    for (p, c) in files {
        put(&dir, p, c);
    }
    put(
        &packs.join(&old),
        "versions.yaml",
        "format: [not a version file\n",
    );
    let current = packs
        .join(armadai_core::registries::cache_key(&real))
        .join("demo")
        .join(C1);
    (env, current)
}

fn both(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn no_message_shows_the_fragment_token_of_the_rc15_folder_name() {
    let (env, current) = token_env(&[
        ("pack.yaml", "name: demo\n"),
        ("project.yaml", PACK_MANIFEST),
        ("agents/one.md", &agent("One")),
        (
            "skills/s/SKILL.md",
            "---\nname: s\ndescription: d\n---\nS\n",
        ),
        ("skills/s/scripts/run.sh", "echo hi\n"),
    ]);
    for args in [
        &["link"][..],
        &["pack", "status"][..],
        &["list"][..],
        &["skills", "show", "s"][..],
    ] {
        let out = env.run(args, &[], "");
        let text = both(&out);
        assert!(
            !text.to_lowercase().contains(&TOKEN.to_lowercase()),
            "{args:?}: {text}"
        );
        if args[0] == "link" {
            assert!(out.status.success(), "{text}");
            // the unreadable versions.yaml is named under the current key
            let warn = format!(
                "  warn: {} is not readable: ",
                current
                    .parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("versions.yaml")
                    .display()
            );
            assert!(text.lines().any(|l| l.starts_with(&warn)), "{text}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_link_in_a_snapshot_under_the_rc15_folder_is_refused_without_its_token() {
    let (env, current) = token_env(&[("project.yaml", PACK_MANIFEST)]);
    let old_dir = env
        .dir
        .path()
        .join("config/registry/packs")
        .join(
            armadai_core::registries::cache_key_rc15(&format!(
                "https://example.com/p.tar.gz#{TOKEN}"
            ))
            .unwrap(),
        )
        .join("demo")
        .join(C1);
    std::fs::create_dir_all(old_dir.join("agents")).unwrap();
    std::os::unix::fs::symlink("/etc/hosts", old_dir.join("agents/evil.md")).unwrap();
    let out = env.run(&["link"], &[], "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        !both(&out).to_lowercase().contains(&TOKEN.to_lowercase()),
        "{err}"
    );
    let line = format!(
        "Error: the pack holds a symbolic link, refused: {}",
        current.join("agents/evil.md").display()
    );
    assert!(err.lines().any(|l| l == line), "{err}");
}

#[cfg(unix)]
#[test]
fn pack_test_names_the_current_key_never_the_rc15_folder() {
    let (env, current) = token_env(&[
        (
            "pack.yaml",
            "name: demo\ndescription: d\nformat: 1\ntests:\n  - \"t.sh\"\n",
        ),
        ("t.sh", "exit 0\n"),
    ]);
    let real = format!("https://example.com/p.tar.gz#{TOKEN}");
    let old_dir = env
        .dir
        .path()
        .join("config/registry/packs")
        .join(armadai_core::registries::cache_key_rc15(&real).unwrap())
        .join("demo")
        .join(C1);
    std::os::unix::fs::symlink("/etc/hosts", old_dir.join("evil.md")).unwrap();
    let out = env.run(&["pack", "test"], &[], "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        !both(&out).to_lowercase().contains(&TOKEN.to_lowercase()),
        "{err}"
    );
    let line = format!(
        "Error: the pack holds a symbolic link, refused: {}",
        current.join("evil.md").display()
    );
    assert!(err.lines().any(|l| l == line), "{err}");
}

#[cfg(unix)]
#[test]
fn a_standards_pack_under_the_rc15_folder_is_refused_without_its_token() {
    // a link in the snapshot (native_pack::files)
    let (env, current) = token_env_of(true, &[("pack.yaml", &std_pack("demo"))]);
    let real = format!("https://example.com/p.tar.gz#{TOKEN}");
    let old_dir = env
        .dir
        .path()
        .join("config/registry/packs")
        .join(armadai_core::registries::cache_key_rc15(&real).unwrap())
        .join("demo")
        .join(C1);
    std::os::unix::fs::symlink("/etc/hosts", old_dir.join("evil.md")).unwrap();
    let out = env.run(&["link"], &[], "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        !both(&out).to_lowercase().contains(&TOKEN.to_lowercase()),
        "{err}"
    );
    let line = format!(
        "Error: the pack holds a symbolic link, refused: {}",
        current.join("evil.md").display()
    );
    assert!(err.lines().any(|l| l == line), "{err}");

    // no pack.yaml in the snapshot (StarterPack::load)
    let (env, current) = token_env_of(true, &[("skills/s/SKILL.md", &slot_skill("s", "x"))]);
    let out = env.run(&["link"], &[], "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        !both(&out).to_lowercase().contains(&TOKEN.to_lowercase()),
        "{err}"
    );
    let line = format!(
        "Error: standards demo: No pack.yaml found in {}",
        current.display()
    );
    assert!(err.lines().any(|l| l == line), "{err}");
}
