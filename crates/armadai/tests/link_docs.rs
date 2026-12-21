//! `armadai link` with `docs` declared: the team page `docs/team/team.md`, written once per
//! project under the manifest key `docs`, and what happens when it cannot be written.
//! Black box (the real binary, no terminal): the decisions with a terminal or
//! `--confirm-docs` are unit tests of `cli::link_docs`. Regenerate the golden page with
//! `UPDATE_GOLDEN=1 cargo test -p armadai --test link_docs` only when the page changes on purpose.

#[cfg(test)]
mod tests {
    use assert_cmd::Command;
    use sha2::{Digest, Sha256};
    use std::path::{Path, PathBuf};

    const PAGE: &str = "docs/team/team.md";
    const NOT_WRITTEN_BY_LINK: &str = "docs: team page: not-compiled (docs/team/team.md exists and was not written by link; run armadai link in a terminal to confirm, or use --confirm-docs)";
    const EDITED: &str = "docs: team page: not-compiled (docs/team/team.md was edited since the last link; run armadai link in a terminal to confirm, or use --confirm-docs)";
    const COMPILED: &str = "docs: team page: compiled (docs/team/team.md)";

    struct Env {
        _dir: tempfile::TempDir,
        root: PathBuf,
        config: PathBuf,
    }

    /// The `link-docs` fixture, copied under a throwaway folder, `docs: {}` added on request.
    fn project(docs: bool) -> Env {
        fn copy(from: &Path, to: &Path) {
            std::fs::create_dir_all(to).unwrap();
            for e in std::fs::read_dir(from).unwrap() {
                let p = e.unwrap().path();
                let dest = to.join(p.file_name().unwrap());
                if p.is_dir() {
                    copy(&p, &dest);
                } else {
                    std::fs::copy(&p, &dest).unwrap();
                }
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let root = base.join("project");
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/link-docs"),
            &root,
        );
        let config = base.join("config");
        std::fs::create_dir_all(&config).unwrap();
        let env = Env {
            _dir: dir,
            root,
            config,
        };
        if docs {
            set_docs(&env, true);
        }
        env
    }

    /// `docs: {}` in `project.yaml`, and `docs: write` on the developer agent, or neither.
    fn set_docs(env: &Env, on: bool) {
        let yaml = env.root.join(".armadai/project.yaml");
        let dev = env.root.join(".armadai/agents/dev.md");
        let (y, d) = if on {
            (
                "schema_version: 1\ncoordinator: lead\ndocs: {}\n",
                "---\ndescription: Writes code\ntier: pro\ndocs: write\n---\nYou write code.\n",
            )
        } else {
            (
                "schema_version: 1\ncoordinator: lead\n",
                "---\ndescription: Writes code\ntier: pro\n---\nYou write code.\n",
            )
        };
        std::fs::write(yaml, y).unwrap();
        std::fs::write(dev, d).unwrap();
    }

    fn run(env: &Env, args: &[&str]) -> (bool, String, String) {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(&env.root)
            .env("HOME", env.root.parent().unwrap())
            .env("ARMADAI_CONFIG_DIR", &env.config)
            .env("CLAUDE_CONFIG_DIR", env.config.join("claude"))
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

    fn link(env: &Env, args: &[&str]) -> String {
        let mut a = vec!["link"];
        a.extend_from_slice(args);
        let (ok, out, err) = run(env, &a);
        assert!(ok, "link failed:\n{out}\n{err}");
        out
    }

    fn lines(out: &str) -> Vec<&str> {
        out.lines().collect()
    }

    fn manifest(env: &Env) -> String {
        let raw = std::fs::read_to_string(env.root.join(".armadai/link-manifest.yaml")).unwrap();
        raw.lines()
            .map(|l| {
                if l.trim_start().starts_with("linked_at:") {
                    "    linked_at: \"2026-01-01T00:00:00Z\"".to_string()
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    }

    fn sha256(content: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(content);
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        format!("sha256:{hex}")
    }

    #[test]
    fn without_docs_the_manifest_is_unchanged() {
        let env = project(false);
        link(&env, &[]);
        link(&env, &[]);
        let before = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/link-docs-manifest-before.yaml"),
        )
        .unwrap();
        // the fixture was written by the binary of the commit before the lot
        assert_eq!(manifest(&env), before);
        assert!(!env.root.join("docs").exists());
    }

    #[test]
    fn docs_empty_block_writes_the_team_page() {
        let env = project(true);
        let out = link(&env, &[]);
        let page = std::fs::read(env.root.join(PAGE)).unwrap();
        let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/docs/link-team.md");
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&golden, &page).unwrap();
        }
        assert_eq!(page, std::fs::read(golden).unwrap());
        assert!(lines(&out).contains(&COMPILED), "{out}");
        assert!(
            lines(&out).contains(&format!("  wrote {}", env.root.join(PAGE).display()).as_str()),
            "{out}"
        );
        let m = manifest(&env);
        let section = m
            .split("\n  docs:\n")
            .nth(1)
            .unwrap_or_else(|| panic!("{m}"));
        assert_eq!(
            section,
            format!(
                "    linked_at: \"2026-01-01T00:00:00Z\"\n    root: '.'\n    created_dirs:\n    - docs/team\n    - docs\n    entries:\n    - path: {PAGE}\n      produced_by:\n        kind: native\n        name: {PAGE}\n      outcome: created\n      digest: {}\n",
                sha256(&page)
            )
        );
        assert!(m.contains("\n  claude:\n"), "{m}");
    }

    #[test]
    fn relink_is_up_to_date() {
        let env = project(true);
        link(&env, &[]);
        let out = link(&env, &[]);
        assert!(
            lines(&out)
                .contains(&format!("  up-to-date {}", env.root.join(PAGE).display()).as_str()),
            "{out}"
        );
        assert!(!out.contains("  wrote "), "{out}");
        assert!(lines(&out).contains(&COMPILED), "{out}");
    }

    #[test]
    fn foreign_team_md_without_terminal() {
        let env = project(true);
        std::fs::create_dir_all(env.root.join("docs/team")).unwrap();
        std::fs::write(env.root.join(PAGE), "mine\n").unwrap();
        let out = link(&env, &[]);
        assert_eq!(
            std::fs::read_to_string(env.root.join(PAGE)).unwrap(),
            "mine\n"
        );
        assert!(lines(&out).contains(&NOT_WRITTEN_BY_LINK), "{out}");
        // the rest of the link is compiled
        assert!(
            lines(&out).contains(&"claude: agent dev: compiled"),
            "{out}"
        );
        assert!(env.root.join(".claude/agents/dev.md").exists());
        assert!(!manifest(&env).contains("\n  docs:\n"));
    }

    #[test]
    fn edited_team_md_is_a_conflict() {
        let env = project(true);
        link(&env, &[]);
        let path = env.root.join(PAGE);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("my note\n");
        std::fs::write(&path, &text).unwrap();
        let out = link(&env, &[]);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert!(lines(&out).contains(&EDITED), "{out}");
    }

    #[test]
    fn force_is_no_consent_for_docs() {
        let env = project(true);
        std::fs::create_dir_all(env.root.join("docs/team")).unwrap();
        std::fs::write(env.root.join(PAGE), "mine\n").unwrap();
        link(&env, &[]);
        // a target file edited by hand: --force still rewrites it
        let dev = env.root.join(".claude/agents/dev.md");
        let generated = std::fs::read_to_string(&dev).unwrap();
        std::fs::write(&dev, "hand written\n").unwrap();
        let out = link(&env, &["--force"]);
        assert_eq!(std::fs::read_to_string(&dev).unwrap(), generated);
        assert_eq!(
            std::fs::read_to_string(env.root.join(PAGE)).unwrap(),
            "mine\n"
        );
        assert!(lines(&out).contains(&NOT_WRITTEN_BY_LINK), "{out}");
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_docs_dir_without_terminal() {
        let env = project(true);
        std::fs::create_dir_all(env.root.join("elsewhere/team")).unwrap();
        std::os::unix::fs::symlink("elsewhere", env.root.join("docs")).unwrap();
        let out = link(&env, &[]);
        assert!(!env.root.join("elsewhere/team/team.md").exists());
        assert!(
            lines(&out).contains(&"docs: team page: not-compiled (docs/team is reached through a symbolic link at docs; run armadai link in a terminal to confirm, or use --confirm-docs)"),
            "{out}"
        );
        // --force is no accord either
        let out = link(&env, &["--force"]);
        assert!(!env.root.join("elsewhere/team/team.md").exists());
        assert!(
            lines(&out).contains(&"docs: team page: not-compiled (docs/team is reached through a symbolic link at docs; run armadai link in a terminal to confirm, or use --confirm-docs)"),
            "{out}"
        );
    }

    #[test]
    fn dry_run_asks_nothing_and_writes_nothing() {
        let env = project(true);
        let out = link(&env, &["--dry-run"]);
        assert!(!env.root.join("docs").exists());
        assert!(!env.root.join(".armadai/link-manifest.yaml").exists());
        assert!(
            lines(&out).contains(&"Dry run — files that would be generated for 'docs':"),
            "{out}"
        );
        assert!(
            lines(&out).contains(&format!("  {}", env.root.join(PAGE).display()).as_str()),
            "{out}"
        );
        assert!(lines(&out).contains(&COMPILED), "{out}");
        // a conflict gives its line, nothing else
        std::fs::create_dir_all(env.root.join("docs/team")).unwrap();
        std::fs::write(env.root.join(PAGE), "mine\n").unwrap();
        let out = link(&env, &["--dry-run"]);
        assert_eq!(
            std::fs::read_to_string(env.root.join(PAGE)).unwrap(),
            "mine\n"
        );
        assert!(lines(&out).contains(&NOT_WRITTEN_BY_LINK), "{out}");
    }

    #[test]
    fn docs_removed_makes_team_md_stale() {
        let env = project(true);
        link(&env, &[]);
        set_docs(&env, false);
        let out = link(&env, &["--dry-run"]);
        assert!(env.root.join(PAGE).exists());
        assert!(
            lines(&out).contains(
                &"docs: stale docs/team/team.md: compiled (would be removed: no longer produced)"
            ),
            "{out}"
        );
        let out = link(&env, &[]);
        assert!(
            lines(&out)
                .contains(&"docs: stale docs/team/team.md: compiled (removed: no longer produced)"),
            "{out}"
        );
        assert!(!env.root.join("docs").exists());
        assert!(!manifest(&env).contains("\n  docs:\n"));
    }

    #[test]
    fn docs_removed_keeps_an_edited_page_and_a_deliverable() {
        let env = project(true);
        link(&env, &[]);
        std::fs::write(env.root.join(PAGE), "my page\n").unwrap();
        std::fs::write(env.root.join("docs/team/2026-01-01-x-notes.md"), "x\n").unwrap();
        set_docs(&env, false);
        let out = link(&env, &[]);
        assert_eq!(
            std::fs::read_to_string(env.root.join(PAGE)).unwrap(),
            "my page\n"
        );
        assert!(env.root.join("docs/team/2026-01-01-x-notes.md").exists());
        assert!(
            lines(&out).contains(&"docs: stale docs/team/team.md: approximated (stale file left in place: edited since link wrote it)"),
            "{out}"
        );
    }

    #[test]
    fn agents_flag_leaves_the_team_page() {
        let env = project(true);
        link(&env, &["--agents", "dev"]);
        assert!(!env.root.join("docs").exists());
        assert!(!manifest(&env).contains("\n  docs:\n"));
        // nor does it remove a page whose `docs` key is gone
        link(&env, &[]);
        set_docs(&env, false);
        let docs_of = |m: String| m.split("\n  docs:\n").nth(1).map(str::to_string);
        let before = docs_of(manifest(&env)).expect("the docs key");
        link(&env, &["--agents", "dev"]);
        assert!(env.root.join(PAGE).exists());
        assert_eq!(docs_of(manifest(&env)), Some(before));
    }

    #[test]
    fn a_manifest_with_the_docs_key_is_read_back_by_the_targets() {
        let env = project(true);
        link(&env, &[]);
        let (ok, out, err) = run(&env, &["unlink", "--target", "claude"]);
        assert!(ok, "{out}\n{err}");
        assert!(!env.root.join(".claude/agents/dev.md").exists());
    }

    fn set_dir(env: &Env, dir: &str) {
        std::fs::write(
            env.root.join(".armadai/project.yaml"),
            format!("schema_version: 1\ncoordinator: lead\ndocs:\n  dir: {dir}\n"),
        )
        .unwrap();
    }

    fn docs_section(env: &Env) -> String {
        let m = manifest(env);
        m.split("\n  docs:\n")
            .nth(1)
            .unwrap_or_else(|| panic!("{m}"))
            .to_string()
    }

    #[test]
    fn changing_docs_dir_retires_the_old_page() {
        let env = project(true);
        link(&env, &[]);
        set_dir(&env, "notes");
        let out = link(&env, &["--dry-run"]);
        assert!(
            lines(&out).contains(
                &"docs: stale docs/team/team.md: compiled (would be removed: no longer produced)"
            ),
            "{out}"
        );
        assert!(env.root.join(PAGE).exists());
        let out = link(&env, &[]);
        assert!(
            lines(&out)
                .contains(&"docs: stale docs/team/team.md: compiled (removed: no longer produced)"),
            "{out}"
        );
        assert!(
            lines(&out).contains(&"docs: team page: compiled (notes/team.md)"),
            "{out}"
        );
        assert!(!env.root.join("docs").exists());
        assert!(env.root.join("notes/team.md").exists());
        let section = docs_section(&env);
        assert!(
            section.contains(
                "    created_dirs:\n    - notes\n    entries:\n    - path: notes/team.md\n"
            ),
            "{section}"
        );
        assert!(!section.contains("docs/team"), "{section}");
    }

    #[test]
    fn changing_docs_dir_keeps_an_edited_old_page_and_says_so() {
        let env = project(true);
        link(&env, &[]);
        std::fs::write(env.root.join(PAGE), "my page\n").unwrap();
        set_dir(&env, "notes");
        let out = link(&env, &[]);
        assert_eq!(
            std::fs::read_to_string(env.root.join(PAGE)).unwrap(),
            "my page\n"
        );
        assert!(
            lines(&out).contains(&"docs: stale docs/team/team.md: approximated (stale file left in place: edited since link wrote it)"),
            "{out}"
        );
        assert!(env.root.join("notes/team.md").exists());
    }

    #[test]
    fn a_forged_docs_entry_outside_the_project_is_never_removed() {
        let env = project(true);
        link(&env, &[]);
        let outside = env.root.parent().unwrap().join("outside.txt");
        std::fs::write(&outside, "victim\n").unwrap();
        let page = std::fs::read(env.root.join(PAGE)).unwrap();
        let path = env.root.join(".armadai/link-manifest.yaml");
        let forged = std::fs::read_to_string(&path)
            .unwrap()
            .replace(&format!("- path: {PAGE}"), "- path: ../outside.txt")
            .replace(&sha256(&page), &sha256(b"victim\n"));
        std::fs::write(&path, forged).unwrap();
        set_docs(&env, false);
        let out = link(&env, &[]);
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "victim\n");
        assert!(
            lines(&out).contains(&"docs: stale ../outside.txt: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)"),
            "{out}"
        );
    }

    /// `.armadai` is a link to a folder whose parent is not the project root (a worktree that
    /// shares the sources of a main checkout): the page lives with the real `.armadai`.
    #[cfg(unix)]
    #[test]
    fn a_shared_armadai_keeps_a_record_that_cleaning_can_use() {
        let main = project(true);
        let wt = main.root.parent().unwrap().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        std::os::unix::fs::symlink(main.root.join(".armadai"), wt.join(".armadai")).unwrap();
        let shared = Env {
            _dir: tempfile::tempdir().unwrap(),
            root: wt.clone(),
            config: main.config.clone(),
        };
        link(&shared, &[]);
        let page = main.root.join(PAGE);
        assert!(page.exists());
        set_docs(&main, false);
        let out = link(&shared, &[]);
        assert!(
            lines(&out).contains(
                &format!(
                    "docs: stale {}: compiled (removed: no longer produced)",
                    page.display()
                )
                .as_str()
            ),
            "{out}"
        );
        assert!(!main.root.join("docs").exists());
    }

    #[test]
    fn a_forged_docs_root_is_not_trusted() {
        let env = project(true);
        link(&env, &[]);
        let outside = env.root.parent().unwrap().join("outside.txt");
        std::fs::write(&outside, "victim\n").unwrap();
        let page = std::fs::read(env.root.join(PAGE)).unwrap();
        let path = env.root.join(".armadai/link-manifest.yaml");
        let forged = std::fs::read_to_string(&path).unwrap();
        let at = forged.find("\n  docs:\n").unwrap();
        let (head, docs) = forged.split_at(at);
        let docs = docs
            .replace("root: '.'", "root: '/'")
            .replace(
                &format!("- path: {PAGE}"),
                &format!("- path: {}", outside.display()),
            )
            .replace(&sha256(&page), &sha256(b"victim\n"));
        std::fs::write(&path, format!("{head}{docs}")).unwrap();
        set_docs(&env, false);
        link(&env, &[]);
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "victim\n");
        // nothing was touched: the real page and its folders are still there
        assert!(env.root.join(PAGE).exists());
    }

    #[test]
    fn a_record_whose_root_is_not_ours_is_left_alone() {
        let env = project(true);
        link(&env, &[]);
        let path = env.root.join(".armadai/link-manifest.yaml");
        let forged = std::fs::read_to_string(&path).unwrap();
        let at = forged.find("\n  docs:\n").unwrap();
        let (head, docs) = forged.split_at(at);
        let docs = docs.replace("root: '.'", "root: '/'");
        std::fs::write(&path, format!("{head}{docs}")).unwrap();
        set_docs(&env, false);
        let out = link(&env, &[]);
        // the entry itself is fine, but the record is not this project's: nothing is removed,
        // and the entry says so
        assert!(env.root.join(PAGE).exists(), "{out}");
        assert!(
            lines(&out).contains(&"docs: stale docs/team/team.md: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)"),
            "{out}"
        );
        let (ok, json, _) = run(&env, &["link", "--json"]);
        assert!(ok);
        assert!(
            json.contains("\"element\": \"stale docs/team/team.md\"")
                && json.contains("previous record not trusted: its root is not this project; remove the file by hand if it is stale"),
            "{json}"
        );
    }

    /// One page, one key: the main checkout and a worktree sharing its `.armadai` take turns,
    /// and neither sees the page the other wrote as stale or as someone else's.
    #[cfg(unix)]
    #[test]
    fn main_and_a_worktree_take_turns_on_one_page() {
        let main = project(true);
        let wt = main.root.parent().unwrap().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        std::os::unix::fs::symlink(main.root.join(".armadai"), wt.join(".armadai")).unwrap();
        let shared = Env {
            _dir: tempfile::tempdir().unwrap(),
            root: wt,
            config: main.config.clone(),
        };
        let page = main.root.join(PAGE);
        for (i, env) in [&main, &shared, &main, &shared].into_iter().enumerate() {
            let out = link(env, &[]);
            assert!(!out.contains("stale"), "link {i}:\n{out}");
            let rewritten = lines(&out)
                .iter()
                .any(|l| l.starts_with("  wrote ") && l.ends_with(PAGE));
            assert_eq!(rewritten, i == 0, "link {i}:\n{out}");
            assert!(lines(&out).contains(&COMPILED), "link {i}:\n{out}");
            assert!(page.exists());
        }
        // the sources change: each checkout regenerates the page, also the one the other wrote
        let source = main.root.join(".armadai/agents/dev.md");
        for (env, text) in [(&main, "other"), (&shared, "more"), (&main, "last")] {
            std::fs::write(
                &source,
                format!("---\ndescription: Writes {text} code\ntier: pro\ndocs: write\n---\nYou write code.\n"),
            )
            .unwrap();
            let out = link(env, &[]);
            assert!(lines(&out).contains(&COMPILED), "{text}:\n{out}");
            let now = std::fs::read_to_string(&page).unwrap();
            assert!(
                now.contains(&format!("Writes {text} code")),
                "{text}:\n{out}"
            );
        }
    }
}
