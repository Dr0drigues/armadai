//! Golden snapshots of what `armadai link` writes for the four targets from a
//! canonical project (step 2): the generated tree (plus the root `CLAUDE.md` for
//! Claude) and the conformance report. Regenerate with
//! `UPDATE_GOLDEN=1 cargo test -p armadai --test link_golden` ONLY when a PR
//! deliberately changes link output, and say so in the PR body.

#[cfg(test)]
mod tests {
    use assert_cmd::Command;
    use std::path::{Path, PathBuf};

    /// (target, directory the linker writes into)
    const TARGETS: &[(&str, &str)] = &[
        ("claude", ".claude"),
        ("codex", ".codex"),
        ("copilot", ".github"),
        ("opencode", ".opencode"),
    ];

    /// A canonical project exercising every element the Claude adapter compiles.
    const FILES: &[(&str, &str)] = &[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n  free_agents: [Explore]\n",
        ),
        (
            ".armadai/agents/lead.md",
            "---\ndescription: Coordinates the team\ntier: max\n---\nLEAD_SYSTEM_MARKER — you coordinate the team.\n\n## Instructions\n\nLEAD_INSTRUCTIONS_MARKER — delegate, then synthesize.\n",
        ),
        (
            ".armadai/agents/dev.md",
            "---\ndescription: 'Writes code: \"small\" functions'\ntier: pro\ntemperature: 0.9\ntags: [dev]\nskills: [review]\ncapabilities:\n  shell: ask\n  web: deny\n---\nDEV_SYSTEM_MARKER — you write the code.\n\n### Style\n\nDEV_SUBSECTION_MARKER — small functions.\n",
        ),
        (
            ".armadai/skills/review/SKILL.md",
            "---\nname: review\ndescription: Review checklist\n---\nREVIEW_MARKER\n",
        ),
        (
            ".armadai/flows/ship.yaml",
            "steps:\n  build: { agent: dev, states: [blocked] }\n  plan: { agent: lead }\nlinks:\n  - { from: plan, to: build }\n  - { from: build, to: plan, when: blocked }\n",
        ),
        (
            ".armadai/automations/fmt.yaml",
            "event: after-tool\nrun: cargo fmt\nnative:\n  claude:\n    matcher: Edit|Write\n",
        ),
    ];

    fn isolated_config(dir: &Path) -> PathBuf {
        let config = dir.join("config");
        std::fs::create_dir_all(&config).unwrap();
        config
    }

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        for (p, c) in FILES {
            let path = root.join(p);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, c).unwrap();
        }
        dir
    }

    /// Every file under `dir`, sorted by relative path, rendered as
    /// `=== <path> ===\n<content>\n`. The absolute project root is replaced by
    /// `<ROOT>` so the snapshot does not depend on the temp directory.
    fn render_tree(root: &Path, dir: &Path) -> String {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        walk(dir, &mut files);
        files.sort();
        let root_str = root.display().to_string();
        let mut rendered = String::new();
        for file in files {
            let rel = file.strip_prefix(root).unwrap().display().to_string();
            let content = std::fs::read_to_string(&file)
                .unwrap_or_else(|e| panic!("reading {}: {e}", file.display()))
                .replace(&root_str, "<ROOT>");
            rendered.push_str(&format!("=== {rel} ===\n{content}\n"));
        }
        rendered
    }

    fn golden_path(target: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden/link")
            .join(format!("{target}.txt"))
    }

    #[test]
    fn link_output_is_byte_identical_to_the_golden_snapshots() {
        for (target, out_dir) in TARGETS {
            let dir = project();
            let root = dir.path().join("project");

            let mut cmd = Command::cargo_bin("armadai").unwrap();
            cmd.current_dir(&root)
                .env("ARMADAI_CONFIG_DIR", isolated_config(dir.path()))
                .env("CLAUDE_CONFIG_DIR", dir.path().join("claude"))
                .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
                .args(["link", "--target", target]);
            let output = cmd.output().unwrap();
            assert!(
                output.status.success(),
                "link --target {target} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );

            let produced = root.join(out_dir);
            assert!(
                produced.is_dir(),
                "target {target}: {} was not created",
                produced.display()
            );
            let mut rendered = render_tree(&root, &produced);
            // the shared root file link patches
            let shared = match *target {
                "claude" => Some("CLAUDE.md"),
                "opencode" => Some("opencode.json"),
                _ => None,
            };
            if let Some(f) = shared {
                let text = std::fs::read_to_string(root.join(f)).unwrap();
                rendered = format!("=== {f} ===\n{text}\n{rendered}");
            }
            let stdout = String::from_utf8_lossy(&output.stdout);
            let report = stdout
                .split_once("Conformance report:\n")
                .expect("link prints its conformance report")
                .1;
            rendered.push_str(&format!("=== report ===\n{report}"));
            // Guards against a vacuous snapshot: both markers must be present
            // (the coordinator lives in CLAUDE.md for claude, in the root file elsewhere).
            assert!(
                rendered.contains("DEV_SYSTEM_MARKER"),
                "target {target}: the dev agent did not reach the output:\n{rendered}"
            );
            assert!(
                rendered.contains("LEAD_SYSTEM_MARKER"),
                "target {target}: the coordinator did not reach the output:\n{rendered}"
            );

            // The response-marker protocol was removed: no target may write
            // an `ARMADAI_` marker into the generated files again.
            assert!(
                !rendered.contains("ARMADAI_"),
                "target {target}: the output contains an ARMADAI_ marker:\n{rendered}"
            );

            check_golden(target, &rendered);
        }
    }

    /// The Claude project of the first snapshot with `ui.status_line: true` and
    /// `ui.subagent_status_line: true`: the same tree plus the `statusLine` and the
    /// plugin keys of `.claude/settings.json`, the plugin folder, and the report lines.
    #[test]
    fn the_ui_status_line_matches_its_golden() {
        ui_golden(
            "ui:\n  status_line: true\n  subagent_status_line: true\n",
            "claude-ui",
            &[
                "\"statusLine\"",
                "=== .armadai/plugins/armadai-ui/settings.json",
            ],
        );
    }

    /// The same project with `ui.panel: true` and `ui.documents`: the plugin with the
    /// mod (`hooks/hooks.json`, `hooks/register.js`, `panel.json`) and its report line.
    #[test]
    fn the_ui_panel_matches_its_golden() {
        ui_golden(
            "ui:\n  panel: true\n  documents: [docs, notes/specs]\n",
            "claude-ui-panel",
            &["=== .armadai/plugins/armadai-ui/hooks/register.js"],
        );
    }

    /// The same project with `sessions.journal: true` and the agent `dev` declaring
    /// `journal: write`: the `### Journal` section of `CLAUDE.md`, the `## Journal` end of
    /// `dev`'s file (T16 and T16w) and the report lines.
    #[test]
    fn the_journal_matches_its_golden() {
        ui_golden_with(
            "sessions:\n  journal: true\n",
            Some(("dev", "journal: write\n")),
            "",
            "claude-journal",
            &["### Journal", "## Journal", "agent dev journal: compiled"],
        );
    }

    const SESSION_LINK: &str =
        "session_link:\n  to: chantier\n  when: \"a question about the scope of the lot\"\n";

    /// The same project with a `session_link` on its flow `ship`: the `### Sessions` section of
    /// `CLAUDE.md` and the report line.
    #[test]
    fn the_session_link_matches_its_golden() {
        ui_golden_with(
            "",
            None,
            SESSION_LINK,
            "claude-session-link",
            &["### Sessions", "flow ship session link: approximated"],
        );
    }

    /// `sessions.journal: true` with a `session_link`: the whole block, so the two texts and
    /// the clause that records the answer are fixed together.
    #[test]
    fn the_journal_with_a_session_link_matches_its_golden() {
        ui_golden_with(
            "sessions:\n  journal: true\n",
            None,
            SESSION_LINK,
            "claude-journal-session-link",
            &["### Journal", "### Sessions", "its answer is recorded with"],
        );
    }

    /// `link` writes nothing but the guidance: `.claude/settings.json` is the same bytes
    /// with and without a `session_link` (no `crossSessionInbound`, no rule on the
    /// messaging tools).
    #[test]
    fn a_session_link_changes_nothing_in_settings_json() {
        let settings = |flow_extra: &str| {
            let (dir, output) = link_claude("", None, flow_extra);
            assert!(output.status.success());
            std::fs::read_to_string(dir.path().join("project/.claude/settings.json")).unwrap()
        };
        let with = settings(SESSION_LINK);
        assert_eq!(with, settings(""));
        for key in ["crossSessionInbound", "SendMessage", "ListAgents"] {
            assert!(!with.contains(key), "{key}");
        }
    }

    /// `herdr: true` with a `session_link`: the `hc send` instruction of `CLAUDE.md` and the
    /// report line are fixed by the golden.
    #[test]
    fn the_herdr_session_link_matches_its_golden() {
        ui_golden_with(
            "herdr: true\n",
            None,
            SESSION_LINK,
            "claude-herdr-session-link",
            &[
                "hc send --wait --timeout 120 chantier",
                "never use `--force`",
            ],
        );
    }

    /// `herdr: true`: the `### Long commands (Herdr)` paragraph and its report line.
    #[test]
    fn the_herdr_long_commands_section_matches_its_golden() {
        ui_golden(
            "herdr: true\n",
            "claude-herdr-long-commands",
            &["### Long commands (Herdr)", "armadai.job=<short name>"],
        );
    }

    /// The same with `sessions.journal: true`: the sentence that records the answer.
    #[test]
    fn the_herdr_session_link_with_journal_matches_its_golden() {
        ui_golden_with(
            "herdr: true\nsessions:\n  journal: true\n",
            None,
            SESSION_LINK,
            "claude-herdr-journal-session-link",
            &["### Journal", "Its answer is recorded with"],
        );
    }

    const PWN: &str = "x; touch $HOME/pwned";

    /// Four flows under `herdr: true`: a Herdr address, a name with a space, a shell
    /// injection and an option-like `--force`. Only the first gets `hc send`; the others are the paragraph they get without
    /// `herdr`, and the report says what was written.
    #[test]
    fn herdr_non_address_keeps_send_message() {
        let write = |dir: &Path, herdr: bool| {
            let root = dir.join("project");
            for (id, to) in [
                ("a", "chantier"),
                ("b", "Chantier Un"),
                ("c", PWN),
                ("d", "--force"),
            ] {
                std::fs::write(
                    root.join(format!(".armadai/flows/{id}.yaml")),
                    format!(
                        "steps:\n  build: {{ agent: dev }}\n  plan: {{ agent: lead }}\nlinks:\n  - {{ from: plan, to: build }}\nsession_link:\n  to: \"{to}\"\n  when: \"a question {id}\"\n"
                    ),
                )
                .unwrap();
            }
            std::fs::write(
                root.join(".armadai/project.yaml"),
                format!(
                    "schema_version: 1\ncoordinator: lead\n{}",
                    if herdr { "herdr: true\n" } else { "" }
                ),
            )
            .unwrap();
        };
        let paragraphs = |dir: &Path| -> Vec<String> {
            link_all(dir, None, None);
            let md = std::fs::read_to_string(dir.join("project/CLAUDE.md")).unwrap();
            md.lines()
                .filter(|l| l.starts_with("Flow `"))
                .map(String::from)
                .collect()
        };
        let plain = project();
        write(plain.path(), false);
        let without = paragraphs(plain.path());
        let dir = project();
        write(dir.path(), true);
        let out = link_all(dir.path(), None, None);
        let with = paragraphs(dir.path());
        assert_eq!((with.len(), without.len()), (4, 4));
        assert!(with[0].contains("`hc send --wait --timeout 120 chantier"));
        assert_eq!(with[1], without[1]);
        assert_eq!(with[2], without[2]);
        assert_eq!(with[3], without[3]);
        let md = std::fs::read_to_string(dir.path().join("project/CLAUDE.md")).unwrap();
        let hc: Vec<&str> = md.lines().filter(|l| l.contains("hc send")).collect();
        assert_eq!(hc, [with[0].as_str()]);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let got: Vec<&str> = stdout
            .lines()
            .filter(|l| l.starts_with("claude: flow ") && l.contains("session link"))
            .collect();
        let plain_reason = "instructions in CLAUDE.md; Claude Code decides whether to send";
        assert_eq!(
            got,
            [
                "claude: flow a session link: approximated (instructions in CLAUDE.md: hc send in a Herdr terminal, else SendMessage; Claude Code decides whether to send)".to_string(),
                format!("claude: flow b session link: approximated ({plain_reason})"),
                format!("claude: flow c session link: approximated ({plain_reason})"),
                format!("claude: flow d session link: approximated ({plain_reason})"),
            ],
            "{stdout}"
        );
        let rendered = format!("=== CLAUDE.md ===\n{md}");
        check_golden("claude-herdr-non-address", &rendered);
    }

    /// `herdr` adds nothing to `settings.json` nor to the link manifest.
    #[test]
    fn herdr_changes_nothing_in_settings_json_and_manifest() {
        let read = |ui: &str| {
            let (dir, _) = link_claude(ui, None, SESSION_LINK);
            let root = dir.path().join("project");
            (
                std::fs::read_to_string(root.join(".claude/settings.json")).unwrap(),
                // `linked_at` is the wall clock to the second: the only line that may differ.
                std::fs::read_to_string(root.join(".armadai/link-manifest.yaml"))
                    .unwrap()
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("linked_at:"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        };
        assert_eq!(read("herdr: true\n"), read(""));
    }

    fn link_all(
        dir: &Path,
        path_env: Option<&str>,
        terminal: Option<&str>,
    ) -> std::process::Output {
        let mut cmd = Command::cargo_bin("armadai").unwrap();
        cmd.current_dir(dir.join("project"))
            .env("ARMADAI_CONFIG_DIR", isolated_config(dir))
            .env("CLAUDE_CONFIG_DIR", dir.join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .env("HOME", dir)
            .args(["link", "--target", "claude", "opencode", "codex", "copilot"]);
        if let Some(p) = path_env {
            cmd.env("PATH", p);
        }
        if let Some(t) = terminal {
            cmd.env("HC_TERMINAL_ID", t);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn herdr_project(herdr: &str) -> tempfile::TempDir {
        let dir = project();
        let root = dir.path().join("project");
        let flow = root.join(".armadai/flows/ship.yaml");
        let text = std::fs::read_to_string(&flow).unwrap();
        std::fs::write(&flow, format!("{text}{SESSION_LINK}")).unwrap();
        std::fs::write(
            root.join(".armadai/project.yaml"),
            format!("schema_version: 1\ncoordinator: lead\n{herdr}"),
        )
        .unwrap();
        dir
    }

    /// Exact report lines: the Claude reason under `herdr`, the three other targets keep theirs.
    #[test]
    fn herdr_session_link_report_lines() {
        let dir = herdr_project("herdr: true\n");
        let out = link_all(dir.path(), None, None);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let got: Vec<&str> = stdout
            .lines()
            .filter(|l| l.contains("flow ship session link"))
            .collect();
        assert_eq!(
            got,
            [
                "claude: flow ship session link: approximated (instructions in CLAUDE.md: hc send in a Herdr terminal, else SendMessage; Claude Code decides whether to send)",
                "codex: flow ship session link: not-compiled (Claude Code only)",
                "copilot: flow ship session link: not-compiled (Claude Code only)",
                "opencode: flow ship session link: not-compiled (Claude Code only)",
            ],
            "{stdout}"
        );
    }

    /// Exact report lines of the long commands instruction: Claude approximated, the three
    /// other targets `not-compiled`; and no line at all without `herdr`.
    #[test]
    fn herdr_long_commands_report_lines() {
        let lines = |herdr: &str| {
            let dir = herdr_project(herdr);
            let out = link_all(dir.path(), None, None);
            let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
            stdout
                .lines()
                .filter(|l| l.contains("herdr long commands"))
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            lines("herdr: true\n"),
            [
                "claude: herdr long commands: approximated (instructions in CLAUDE.md: hc run in a Herdr terminal, else Bash; Claude Code decides whether to follow)",
                "codex: herdr long commands: not-compiled (Claude Code only)",
                "copilot: herdr long commands: not-compiled (Claude Code only)",
                "opencode: herdr long commands: not-compiled (Claude Code only)",
            ]
        );
        assert_eq!(lines(""), Vec::<String>::new());
    }

    /// `link` never runs `hc` nor `herdr-app`, even with both on `PATH` and a terminal id set.
    #[test]
    fn link_never_calls_herdr_tools() {
        use std::os::unix::fs::PermissionsExt;
        let dir = herdr_project("herdr:\n  sessions:\n    - { name: chantier, kind: claude }\n");
        let bin = dir.path().join("fakebin");
        std::fs::create_dir_all(&bin).unwrap();
        let log = dir.path().join("calls.log");
        for tool in ["hc", "herdr-app"] {
            let f = bin.join(tool);
            std::fs::write(
                &f,
                format!(
                    "#!/bin/sh\nprintf '%s\\0' \"$0\" \"$@\" >> '{}'\n",
                    log.display()
                ),
            )
            .unwrap();
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        link_all(dir.path(), Some(&path), Some("t7"));
        assert!(!log.exists(), "a fake tool was called");
    }

    fn ui_golden(ui: &str, golden: &str, present: &[&str]) {
        ui_golden_with(ui, None, "", golden, present);
    }

    /// `agent_key`: a frontmatter line added to that agent's file; `flow_extra`: text
    /// appended to the flow `ship`.
    fn link_claude(
        ui: &str,
        agent_key: Option<(&str, &str)>,
        flow_extra: &str,
    ) -> (tempfile::TempDir, std::process::Output) {
        let dir = project();
        let root = dir.path().join("project");
        if let Some((id, line)) = agent_key {
            let path = root.join(format!(".armadai/agents/{id}.md"));
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&path, text.replacen("---\n", &format!("---\n{line}"), 1)).unwrap();
        }
        let flow = root.join(".armadai/flows/ship.yaml");
        let text = std::fs::read_to_string(&flow).unwrap();
        std::fs::write(&flow, format!("{text}{flow_extra}")).unwrap();
        std::fs::write(
            root.join(".armadai/project.yaml"),
            format!("schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n  free_agents: [Explore]\n{ui}"),
        )
        .unwrap();
        let output = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(&root)
            .env("ARMADAI_CONFIG_DIR", isolated_config(dir.path()))
            .env("CLAUDE_CONFIG_DIR", dir.path().join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .env("HOME", dir.path())
            .args(["link", "--target", "claude"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        (dir, output)
    }

    fn ui_golden_with(
        ui: &str,
        agent_key: Option<(&str, &str)>,
        flow_extra: &str,
        golden: &str,
        present: &[&str],
    ) {
        let (dir, output) = link_claude(ui, agent_key, flow_extra);
        let root = dir.path().join("project");
        let claude_md = std::fs::read_to_string(root.join("CLAUDE.md")).unwrap();
        let mut rendered = format!(
            "=== CLAUDE.md ===\n{claude_md}\n{}",
            render_tree(&root, &root.join(".claude"))
        );
        if root.join(".armadai/plugins/armadai-ui").is_dir() {
            rendered.push_str(&render_tree(
                &root,
                &root.join(".armadai/plugins/armadai-ui"),
            ));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let report = stdout.split_once("Conformance report:\n").unwrap().1;
        rendered.push_str(&format!("=== report ===\n{report}"));
        for p in present {
            assert!(rendered.contains(p), "{p} missing:\n{rendered}");
        }
        check_golden(golden, &rendered);
    }

    /// `rendered` against `golden/link/<name>.txt`, or written there under
    /// `UPDATE_GOLDEN` (set, not empty, not `0`).
    fn check_golden(name: &str, rendered: &str) {
        let golden = golden_path(name);
        if std::env::var("UPDATE_GOLDEN").is_ok_and(|v| !v.is_empty() && v != "0") {
            std::fs::create_dir_all(golden.parent().unwrap()).unwrap();
            std::fs::write(&golden, rendered).unwrap();
            return;
        }
        let expected = std::fs::read_to_string(&golden).unwrap_or_else(|_| {
            panic!(
                "missing snapshot {} — generate it with UPDATE_GOLDEN=1",
                golden.display()
            )
        });
        assert_eq!(
            rendered, expected,
            "{name}: link output changed. If this is deliberate, \
             regenerate with UPDATE_GOLDEN=1 and justify it in the PR."
        );
    }

    // shortcut: each integration test is its own crate; a copy of the helper the
    // migrate tests also carry, until a shared tests/common module is worth it
    fn copy_tree(from: &Path, to: &Path) {
        for e in std::fs::read_dir(from).unwrap() {
            let p = e.unwrap().path();
            let dest = to.join(p.file_name().unwrap());
            if p.is_dir() {
                std::fs::create_dir_all(&dest).unwrap();
                copy_tree(&p, &dest);
            } else {
                std::fs::copy(&p, &dest).unwrap();
            }
        }
    }

    /// A strict project with a coordinator and a review loop
    /// (`tests/fixtures/opencode-strict/`, also the project of the real OpenCode
    /// trial): `opencode.json`, every file under `.opencode/`, the report.
    #[test]
    fn the_opencode_strict_fixture_matches_its_golden() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir_all(&root).unwrap();
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/opencode-strict"),
            &root,
        );
        let output = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(&root)
            .env("ARMADAI_CONFIG_DIR", isolated_config(dir.path()))
            .env("CLAUDE_CONFIG_DIR", dir.path().join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .env("HOME", dir.path())
            .args(["link"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let json = std::fs::read_to_string(root.join("opencode.json")).unwrap();
        let mut rendered = format!(
            "=== opencode.json ===\n{json}\n{}",
            render_tree(&root, &root.join(".opencode"))
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let report = stdout.split_once("Conformance report:\n").unwrap().1;
        rendered.push_str(&format!("=== report ===\n{report}"));

        check_golden("opencode-strict", &rendered);
    }

    /// Every path under `dir` (directories with a trailing `/`) with its content.
    fn paths(dir: &Path) -> std::collections::BTreeMap<String, String> {
        fn walk(root: &Path, dir: &Path, out: &mut std::collections::BTreeMap<String, String>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let rel = p.strip_prefix(root).unwrap().display().to_string();
                if p.is_dir() {
                    out.insert(format!("{rel}/"), String::new());
                    walk(root, &p, out);
                } else {
                    out.insert(rel, std::fs::read_to_string(&p).unwrap());
                }
            }
        }
        let mut out = std::collections::BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    /// Commands and slots (`tests/fixtures/commands-slots/`): a coordinator and an
    /// agent declaring `code-standards` (filled by `a-std` and `b-std`), `dev` also
    /// declaring the empty `security`, a command with `argument_hint` and one with
    /// `native.claude`. Per target: the generated tree, the shared root file, the
    /// report; then `unlink` brings the project back, directories included, but for
    /// the empty target root (never removed by design).
    #[test]
    fn the_commands_slots_fixture_matches_its_golden_for_each_target() {
        for (target, out_dir) in TARGETS {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("project");
            std::fs::create_dir_all(&root).unwrap();
            copy_tree(
                &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/commands-slots"),
                &root,
            );
            let before = paths(&root);
            let run = |args: &[&str]| {
                let output = Command::cargo_bin("armadai")
                    .unwrap()
                    .current_dir(&root)
                    .env("ARMADAI_CONFIG_DIR", isolated_config(dir.path()))
                    .env("CLAUDE_CONFIG_DIR", dir.path().join("claude"))
                    .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
                    .env("HOME", dir.path())
                    .args(args)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{args:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                String::from_utf8_lossy(&output.stdout).into_owned()
            };
            let stdout = run(&["link", "--target", target]);
            let mut rendered = render_tree(&root, &root.join(out_dir));
            let shared = match *target {
                "claude" => Some("CLAUDE.md"),
                "opencode" => Some("opencode.json"),
                _ => None,
            };
            if let Some(f) = shared {
                let text = std::fs::read_to_string(root.join(f)).unwrap();
                rendered = format!("=== {f} ===\n{text}\n{rendered}");
            }
            let report = stdout.split_once("Conformance report:\n").unwrap().1;
            rendered.push_str(&format!("=== report ===\n{report}"));
            check_golden(&format!("commands-slots-{target}"), &rendered);

            run(&["unlink", "--target", target]);
            let mut after = paths(&root);
            // left on purpose: it keeps the link manifest out of git
            after.remove(".armadai/.gitignore");
            // left on purpose, empty: unlink never removes a target root
            assert_eq!(after.remove(&format!("{out_dir}/")), Some(String::new()));
            assert_eq!(after, before, "target {target}: unlink left a trace");
        }
    }

    /// `link` must never reach the network (decision of 2026-10-09): every
    /// proxy variable points at a live local listener, so any HTTP(S) attempt
    /// from an env-honoring client shows up as an accepted connection.
    /// Direct sockets that bypass the proxy variables are not covered.
    #[test]
    fn link_does_not_touch_the_network() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let proxy = format!("http://{}", listener.local_addr().unwrap());
        let dir = project();
        let root = dir.path().join("project");
        let output = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(&root)
            .env("ARMADAI_CONFIG_DIR", isolated_config(dir.path()))
            .env("CLAUDE_CONFIG_DIR", dir.path().join("claude"))
            .env_remove("CLAUDE_CODE_PLUGIN_CACHE_DIR")
            .env("HTTPS_PROXY", &proxy)
            .env("HTTP_PROXY", &proxy)
            .env("ALL_PROXY", &proxy)
            .env("https_proxy", &proxy)
            .env("http_proxy", &proxy)
            .env("all_proxy", &proxy)
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .args(["link", "--target", "opencode"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "link failed: {text}");
        assert!(
            matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock),
            "link opened a connection through the proxy"
        );
    }
}
