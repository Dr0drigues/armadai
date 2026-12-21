//! `armadai validate` reads the folder named by `docs` and applies the document rules to
//! every `.md` that `docs.exclude` does not skip.

use std::path::{Path, PathBuf};

use assert_cmd::Command;

const OK_DOC: &str = "---\ntype: team\nstate: final\n---\nbody\n";
const BAD_DOC: &str = "---\ntype: run\netat: en-cours\n---\nbody\n";
const NO_HEADER: &str = "no header here\n";
const BAD_STATE_LINE: &str =
    "error[doc-bad-state]: the header has no state; expected one of: draft, final, obsolete";
/// A writer agent, so `docs: {}` raises no `docs-without-writer` warning.
const WRITER: &str = "---\ndescription: writer\ndocs: write\n---\nW\n";

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    /// A project with `manifest` as its `project.yaml` and a writer agent.
    fn new(manifest: &str) -> Env {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("project/.git")).unwrap();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        let env = Env { dir };
        put(&env.root(), ".armadai/project.yaml", manifest);
        put(&env.root(), ".armadai/agents/w.md", WRITER);
        env
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    /// `(exit code, stdout)`
    fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(self.root())
            .env("ARMADAI_CONFIG_DIR", self.dir.path().join("config"))
            .env("HOME", self.dir.path())
            .env("NO_COLOR", "1")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }
}

#[test]
fn validate_without_docs_reads_no_document() {
    let env = Env::new("schema_version: 1\n");
    put(&env.root(), "docs/team/x.md", NO_HEADER);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(0));
    assert_eq!(out, "0 error(s), 0 warning(s)\n");
}

#[test]
fn validate_reports_doc_errors() {
    let env = Env::new("schema_version: 1\ndocs: {}\n");
    put(&env.root(), "docs/team/bad.md", BAD_DOC);
    put(&env.root(), "docs/team/ok.md", OK_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], format!("docs/team/bad.md:1: {BAD_STATE_LINE}"));
    assert_eq!(lines[2], "1 error(s), 0 warning(s)");
    assert_eq!(lines.len(), 3, "{out}");
}

#[test]
fn an_excluded_file_is_not_reported() {
    let env = Env::new("schema_version: 1\ndocs:\n  exclude: [old/**]\n");
    put(&env.root(), "docs/team/old/bad.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "0 error(s), 0 warning(s)\n")
    );

    let env = Env::new("schema_version: 1\ndocs: {}\n");
    put(&env.root(), "docs/team/old/bad.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    assert_eq!(
        out.lines().next().unwrap(),
        format!("docs/team/old/bad.md:1: {BAD_STATE_LINE}")
    );
}

#[test]
fn subfolders_are_checked() {
    let env = Env::new("schema_version: 1\ndocs: {}\n");
    put(&env.root(), "docs/team/a/b/c.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    assert_eq!(
        out.lines().next().unwrap(),
        format!("docs/team/a/b/c.md:1: {BAD_STATE_LINE}")
    );
}

#[test]
fn an_invalid_docs_is_not_read() {
    // `docs.dir` is refused by the model: the folder it names is not read
    let env = Env::new("schema_version: 1\ndocs:\n  dir: ../out\n");
    put(&env.root(), "../out/bad.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    let codes: Vec<&str> = out.lines().filter(|l| l.contains("error[")).collect();
    assert_eq!(codes.len(), 1, "{out}");
    assert!(codes[0].ends_with("error[invalid-docs-dir]: docs.dir must be a relative path on one line, without .., outside .armadai/ and .git/"), "{out}");
}

#[test]
fn a_custom_dir_is_read() {
    let env = Env::new("schema_version: 1\ndocs:\n  dir: notes/x\n");
    put(&env.root(), "notes/x/bad.md", BAD_DOC);
    put(&env.root(), "docs/team/other.md", NO_HEADER);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    assert_eq!(
        out.lines().next().unwrap(),
        format!("notes/x/bad.md:1: {BAD_STATE_LINE}")
    );
}

#[test]
fn an_existing_team_folder_with_its_exclusions() {
    // INDEX.md, decisions/, data/, scripts/ and runs/ hold files with no header
    let env = Env::new(
        "schema_version: 1\ndocs:\n  exclude: [INDEX.md, 'decisions/**', 'data/**', 'scripts/**', 'runs/**']\n",
    );
    for f in [
        "INDEX.md",
        "decisions/d1.md",
        "decisions/2026/d2.md",
        "data/notes.md",
        "scripts/README.md",
        "runs/lot-1.md",
    ] {
        put(&env.root(), &format!("docs/team/{f}"), NO_HEADER);
    }
    put(&env.root(), "docs/team/team.md", OK_DOC);
    put(&env.root(), "docs/team/sub/other.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines,
        [
            format!("docs/team/sub/other.md:1: {BAD_STATE_LINE}").as_str(),
            "  hint: header keys are English: type, lot, lots, run, state, date, kind, sources, generated",
            "1 error(s), 0 warning(s)",
        ]
    );
}

#[test]
fn json_output_carries_doc_diagnostics() {
    let env = Env::new("schema_version: 1\ndocs: {}\n");
    put(&env.root(), "docs/team/bad.md", BAD_DOC);
    let (code, out) = env.run(&["validate", "--json"]);
    assert_eq!(code, Some(1));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        v,
        serde_json::json!([{
            "severity": "error",
            "code": "doc-bad-state",
            "file": "docs/team/bad.md",
            "path": "",
            "line": 1,
            "column": null,
            "message": "the header has no state; expected one of: draft, final, obsolete",
            "hint": "header keys are English: type, lot, lots, run, state, date, kind, sources, generated",
        }])
    );
}

#[cfg(unix)]
#[test]
fn docs_dir_is_relative_to_the_resolved_armadai() {
    // `.armadai` is a link to a folder elsewhere: the docs folder sits next to its target
    let env = Env::new("schema_version: 1\n");
    let shared = env.dir.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    put(&shared, "project.yaml", "schema_version: 1\ndocs: {}\n");
    put(&shared, "agents/w.md", WRITER);
    std::fs::remove_dir_all(env.root().join(".armadai")).unwrap();
    std::os::unix::fs::symlink(&shared, env.root().join(".armadai")).unwrap();
    // next to the link (the project): must NOT be read
    put(&env.root(), "docs/team/bad.md", NO_HEADER);
    // next to the target: read
    put(env.dir.path(), "docs/team/bad2.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1));
    assert_eq!(
        out.lines().next().unwrap(),
        // shown relative to the base, which is the parent of `shared`
        format!("docs/team/bad2.md:1: {BAD_STATE_LINE}")
    );
}

#[test]
fn a_pack_docs_is_read_from_the_real_project() {
    const URL: &str = "https://example.com/packs.git";
    const COMMIT: &str = "1111111111111111111111111111111111111111";
    let env = Env::new(
        "schema_version: 1\npack: { name: demo, source: 'https://example.com/packs.git', version: latest }\n",
    );
    let snap = env
        .dir
        .path()
        .join("config/registry/packs")
        .join(armadai_core::registries::cache_key(URL))
        .join("demo")
        .join(COMMIT);
    put(
        &snap,
        "project.yaml",
        "schema_version: 1\ndocs: {dir: notes}\n",
    );
    put(
        &env.root(),
        ".armadai/pack.lock",
        "format: 1\npack: demo\nsource: https://example.com/packs.git\nresolved:\n  version: 1.0.0\n  commit: '1111111111111111111111111111111111111111'\n",
    );
    put(&env.root(), "notes/x.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(code, Some(1), "{out}");
    assert_eq!(
        out.lines().next().unwrap(),
        format!("notes/x.md:1: {BAD_STATE_LINE}")
    );
}

#[test]
fn many_documents_validate_fast() {
    // volume: 300 valid deliverables across subfolders
    let env = Env::new("schema_version: 1\ndocs: {}\n");
    for i in 0..300 {
        put(
            &env.root(),
            &format!("docs/team/lot-{}/2026-12-18-lot{i}-slug.md", i % 10),
            &format!(
                "---\ntype: deliverable\nlot: lot{i}\ndate: 2026-12-18\nstate: final\n---\nb\n"
            ),
        );
    }
    let t = std::time::Instant::now();
    let (code, out) = env.run(&["validate"]);
    let took = t.elapsed();
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "0 error(s), 0 warning(s)\n")
    );
    eprintln!("OBSERVED: 300 documents validated in {took:?}");
    assert!(took.as_secs() < 5, "{took:?}");
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn chmod(p: &Path, mode: u32) {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    /// Whether this process still reads a `chmod 000` folder (root does): the test is moot.
    fn permissions_hold(p: &Path) -> bool {
        std::fs::read_dir(p).is_err()
    }

    #[test]
    fn an_unreadable_subfolder_names_itself_and_the_rest_is_checked() {
        let env = Env::new("schema_version: 1\ndocs: {}\n");
        put(&env.root(), "docs/team/a.md", BAD_DOC);
        put(&env.root(), "docs/team/sub/b.md", BAD_DOC);
        let sub = env.root().join("docs/team/sub");
        chmod(&sub, 0o000);
        let held = permissions_hold(&sub);
        let (code, out) = env.run(&["validate"]);
        chmod(&sub, 0o755);
        if !held {
            return;
        }
        assert_eq!(code, Some(1));
        let lines: Vec<&str> = out.lines().filter(|l| !l.starts_with("  hint")).collect();
        assert_eq!(
            lines,
            [
                format!("docs/team/a.md:1: {BAD_STATE_LINE}").as_str(),
                "docs/team/sub: error[doc-missing-header]: docs/team/sub cannot be read: Permission denied (os error 13)",
                "2 error(s), 0 warning(s)",
            ]
        );
    }

    #[test]
    fn an_unreadable_file_names_itself_and_the_rest_is_checked() {
        let env = Env::new("schema_version: 1\ndocs: {}\n");
        put(&env.root(), "docs/team/a.md", BAD_DOC);
        put(&env.root(), "docs/team/b.md", OK_DOC);
        let b = env.root().join("docs/team/b.md");
        chmod(&b, 0o000);
        let held = std::fs::read(&b).is_err();
        let (code, out) = env.run(&["validate"]);
        chmod(&b, 0o644);
        if !held {
            return;
        }
        assert_eq!(code, Some(1));
        let lines: Vec<&str> = out.lines().filter(|l| !l.starts_with("  hint")).collect();
        assert_eq!(
            lines,
            [
                format!("docs/team/a.md:1: {BAD_STATE_LINE}").as_str(),
                "docs/team/b.md: error[doc-missing-header]: docs/team/b.md cannot be read: Permission denied (os error 13)",
                "2 error(s), 0 warning(s)",
            ]
        );
    }

    #[test]
    fn a_linked_file_is_checked_and_a_linked_folder_is_not_entered() {
        let env = Env::new("schema_version: 1\ndocs: {}\n");
        put(&env.root(), "outside.md", BAD_DOC);
        put(&env.root(), "docs/team/ok.md", OK_DOC);
        std::fs::create_dir_all(env.root().join("docs/team")).unwrap();
        symlink("../../outside.md", env.root().join("docs/team/linked.md")).unwrap();
        // a loop back to the parent, and a link to a folder holding a broken document
        symlink("..", env.root().join("docs/team/loop")).unwrap();
        put(&env.root(), "elsewhere/c.md", BAD_DOC);
        symlink("../../elsewhere", env.root().join("docs/team/dir")).unwrap();
        let (code, out) = env.run(&["validate"]);
        assert_eq!(code, Some(1));
        let lines: Vec<&str> = out.lines().filter(|l| !l.starts_with("  hint")).collect();
        assert_eq!(
            lines,
            [
                format!("docs/team/linked.md:1: {BAD_STATE_LINE}").as_str(),
                "1 error(s), 0 warning(s)",
            ]
        );
    }
}

#[test]
fn a_leading_dot_slash_in_an_exclude_pattern_is_dropped() {
    let env = Env::new("schema_version: 1\ndocs:\n  exclude: ['./old']\n");
    put(&env.root(), "docs/team/old/bad.md", BAD_DOC);
    let (code, out) = env.run(&["validate"]);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "0 error(s), 0 warning(s)\n")
    );
}

#[test]
fn every_dot_segment_of_an_exclude_pattern_is_dropped() {
    for pat in ["././old", "old/./", "./old/", "old//", ".//old", "./**/old"] {
        let env = Env::new(&format!("schema_version: 1\ndocs:\n  exclude: ['{pat}']\n"));
        put(&env.root(), "docs/team/old/bad.md", BAD_DOC);
        let (code, out) = env.run(&["validate"]);
        assert_eq!(
            (code, out.as_str()),
            (Some(0), "0 error(s), 0 warning(s)\n"),
            "pattern {pat}"
        );
    }
}

#[test]
fn a_bare_dot_exclude_pattern_excludes_nothing() {
    for pat in [".", "./"] {
        let env = Env::new(&format!("schema_version: 1\ndocs:\n  exclude: ['{pat}']\n"));
        put(&env.root(), "docs/team/old/bad.md", BAD_DOC);
        let (code, _) = env.run(&["validate"]);
        assert_eq!(code, Some(1), "pattern {pat}");
    }
}
