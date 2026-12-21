//! The binary side of the team page: the `--confirm-docs` and `--force` flags, the absence of a
//! terminal, and `armadai unlink` taking the page away with the last target. No terminal is
//! available here, so the "yes" answer at a terminal is the real trial; the questions and the
//! decisions behind them are unit tests of `cli::link_docs` with an injected `ask`.

use assert_cmd::Command;
use std::path::{Path, PathBuf};

const PAGE: &str = "docs/team/team.md";
const FOREIGN: &str = "docs: team page: not-compiled (docs/team/team.md exists and was not written by link; run armadai link in a terminal to confirm, or use --confirm-docs)";
const EDITED: &str = "docs: team page: not-compiled (docs/team/team.md was edited since the last link; run armadai link in a terminal to confirm, or use --confirm-docs)";
const COMPILED: &str = "docs: team page: compiled (docs/team/team.md)";
const REMOVED: &str = "docs: removed docs/team/team.md";
const NOT_TRUSTED: &str = "docs: stale docs/team/team.md: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)";
const HELP: &str = "Write the team page even over a team.md that armadai link did not write, or through a symbolic link";

struct Env {
    _dir: tempfile::TempDir,
    root: PathBuf,
    config: PathBuf,
}

fn project() -> Env {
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
    std::fs::write(
        root.join(".armadai/project.yaml"),
        "schema_version: 1\ncoordinator: lead\ndocs: {}\n",
    )
    .unwrap();
    std::fs::write(
        root.join(".armadai/agents/dev.md"),
        "---\ndescription: Writes code\ntier: pro\ndocs: write\n---\nYou write code.\n",
    )
    .unwrap();
    Env {
        _dir: dir,
        root,
        config,
    }
}

fn run_in(root: &Path, env: &Env, args: &[&str]) -> (bool, String, String) {
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(root)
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

fn run(env: &Env, args: &[&str]) -> (bool, String, String) {
    run_in(&env.root, env, args)
}

fn ok(env: &Env, args: &[&str]) -> String {
    let (good, out, err) = run(env, args);
    assert!(good, "{args:?} failed:\n{out}\n{err}");
    out
}

fn has(out: &str, line: &str) -> bool {
    out.lines().any(|l| l == line)
}

fn page(env: &Env) -> PathBuf {
    env.root.join(PAGE)
}

fn manifest_path(env: &Env) -> PathBuf {
    env.root.join(".armadai/link-manifest.yaml")
}

fn write_foreign(env: &Env) {
    std::fs::create_dir_all(env.root.join("docs/team")).unwrap();
    std::fs::write(page(env), "by hand\n").unwrap();
}

#[test]
fn link_without_terminal_never_prompts() {
    let env = project();
    write_foreign(&env);
    let out = ok(&env, &["link"]);
    assert!(has(&out, FOREIGN), "{out}");
    assert_eq!(std::fs::read_to_string(page(&env)).unwrap(), "by hand\n");
    // the rest of the report is compiled
    assert!(
        out.lines()
            .any(|l| l.starts_with("claude: ") && l.contains(": compiled"))
    );
}

#[test]
fn confirm_docs_flag_at_the_binary() {
    let env = project();
    write_foreign(&env);
    let out = ok(&env, &["link", "--confirm-docs"]);
    assert!(has(&out, COMPILED), "{out}");
    assert_ne!(std::fs::read_to_string(page(&env)).unwrap(), "by hand\n");
    let help = ok(&env, &["link", "--help"]);
    assert!(has(&help, &format!("          {HELP}")), "{help}");
    assert!(has(&help, "      --confirm-docs"), "{help}");
}

#[test]
fn confirm_docs_covers_an_edited_page() {
    let env = project();
    ok(&env, &["link"]);
    std::fs::write(page(&env), "edited\n").unwrap();
    let out = ok(&env, &["link"]);
    assert!(has(&out, EDITED), "{out}");
    let out = ok(&env, &["link", "--confirm-docs"]);
    assert!(has(&out, COMPILED), "{out}");
}

#[test]
fn force_flag_at_the_binary_is_no_consent() {
    let env = project();
    write_foreign(&env);
    // a target file changed by hand
    ok(&env, &["link"]);
    let agent = env.root.join(".claude/agents/dev.md");
    let written = std::fs::read_to_string(&agent).unwrap();
    std::fs::write(&agent, "hand edit\n").unwrap();
    let out = ok(&env, &["link", "--force"]);
    assert!(has(&out, FOREIGN), "{out}");
    assert_eq!(std::fs::read_to_string(page(&env)).unwrap(), "by hand\n");
    // `--force` still means what it did for the target files
    assert_eq!(std::fs::read_to_string(&agent).unwrap(), written);
}

#[test]
fn unlink_removes_the_team_page() {
    let env = project();
    ok(&env, &["link"]);
    assert!(page(&env).exists());
    let out = ok(&env, &["unlink"]);
    assert!(has(&out, REMOVED), "{out}");
    assert!(!env.root.join("docs").exists());
    assert!(!manifest_path(&env).exists());
}

#[test]
fn unlink_keeps_an_edited_team_page() {
    let env = project();
    ok(&env, &["link"]);
    std::fs::write(page(&env), "edited\n").unwrap();
    let out = ok(&env, &["unlink"]);
    assert!(
        has(
            &out,
            "docs: kept docs/team/team.md (edited since link wrote it)"
        ),
        "{out}"
    );
    assert_eq!(std::fs::read_to_string(page(&env)).unwrap(), "edited\n");
}

#[test]
fn unlink_keeps_a_folder_with_a_deliverable() {
    let env = project();
    ok(&env, &["link"]);
    let deliverable = env.root.join("docs/team/2026-12-18-lot-x.md");
    std::fs::write(&deliverable, "mine\n").unwrap();
    let out = ok(&env, &["unlink"]);
    assert!(has(&out, REMOVED), "{out}");
    assert!(!page(&env).exists());
    assert_eq!(std::fs::read_to_string(&deliverable).unwrap(), "mine\n");
}

#[test]
fn unlink_one_target_of_two_keeps_the_page() {
    let env = project();
    ok(&env, &["link", "--target", "claude", "opencode"]);
    let out = ok(&env, &["unlink", "--target", "claude"]);
    assert!(!out.contains("docs:"), "{out}");
    assert!(page(&env).exists());
    let out = ok(&env, &["unlink", "--target", "opencode"]);
    assert!(has(&out, REMOVED), "{out}");
    assert!(!page(&env).exists());
}

#[test]
fn unlink_agents_keeps_the_page() {
    let env = project();
    ok(&env, &["link"]);
    let out = ok(&env, &["unlink", "--agents", "dev"]);
    assert!(!out.contains("docs:"), "{out}");
    assert!(page(&env).exists());
}

#[test]
fn unlink_dry_run_names_the_page_and_removes_nothing() {
    let env = project();
    ok(&env, &["link"]);
    let out = ok(&env, &["unlink", "--dry-run"]);
    assert!(has(&out, "docs: would remove docs/team/team.md"), "{out}");
    assert!(page(&env).exists());
}

#[cfg(unix)]
#[test]
fn a_linked_armadai_outside_root_unlinks_its_page() {
    let main = project();
    let wt = main.root.parent().unwrap().join("wt");
    std::fs::create_dir_all(&wt).unwrap();
    std::os::unix::fs::symlink(main.root.join(".armadai"), wt.join(".armadai")).unwrap();
    // a file outside the base, named by hand in the record
    let outside = main.root.parent().unwrap().join("victim.txt");
    std::fs::write(&outside, "victim\n").unwrap();
    let (good, out, err) = run_in(&wt, &main, &["link"]);
    assert!(good, "{out}{err}");
    assert!(page(&main).exists());
    let path = manifest_path(&main);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.find("\n  docs:\n").unwrap();
    let (head, docs) = text.split_at(at);
    // one more entry, outside the base, with a digest that matches it
    let digest = {
        use sha2::{Digest, Sha256};
        let hex: String = Sha256::digest(b"victim\n")
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("sha256:{hex}")
    };
    let docs = docs.replacen(
        "    entries:\n",
        &format!(
            "    entries:\n    - path: {}\n      outcome: created\n      digest: {digest}\n      produced_by:\n        kind: native\n        name: x\n",
            outside.display()
        ),
        1,
    );
    std::fs::write(&path, format!("{head}{docs}")).unwrap();
    // the dry run and the real run name the page relative to the base, not as recorded
    let (good, out, err) = run_in(&wt, &main, &["unlink", "--dry-run"]);
    assert!(good, "{out}{err}");
    assert!(has(&out, "docs: would remove docs/team/team.md"), "{out}");
    let (good, out, err) = run_in(&wt, &main, &["unlink"]);
    assert!(good, "{out}{err}");
    assert!(has(&out, REMOVED), "{out}");
    assert!(!page(&main).exists(), "{out}");
    assert!(!main.root.join("docs").exists(), "{out}");
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "victim\n");
    assert!(
        out.lines().any(|l| l
            == format!(
                "docs: stale {}: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)",
                outside.display()
            )),
        "{out}"
    );
}

#[test]
fn unlink_does_not_trust_a_forged_docs_root() {
    let env = project();
    ok(&env, &["link"]);
    let path = manifest_path(&env);
    let text = std::fs::read_to_string(&path).unwrap();
    let at = text.find("\n  docs:\n").unwrap();
    let (head, docs) = text.split_at(at);
    assert!(docs.contains("root: '.'"), "{docs}");
    std::fs::write(
        &path,
        format!("{head}{}", docs.replace("root: '.'", "root: '/'")),
    )
    .unwrap();
    let out = ok(&env, &["unlink"]);
    assert!(has(&out, NOT_TRUSTED), "{out}");
    assert!(page(&env).exists());
}
