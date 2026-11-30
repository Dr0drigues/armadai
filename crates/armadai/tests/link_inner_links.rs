//! `link` copies no file that a symbolic link brings from outside the resolved `.armadai`.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use assert_cmd::Command;

const AGENT: &str = "---\ndescription: Leads\n---\nYou lead.\n";
const SHARED: &str = "---\ndescription: Shared\n---\nSHARED-BODY\n";

fn put(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn project(root: &Path) {
    std::fs::create_dir_all(root.join(".git")).unwrap();
    put(
        &root.join(".armadai/project.yaml"),
        "schema_version: 1\nname: p\n",
    );
    put(&root.join(".armadai/agents/lead.md"), AGENT);
}

fn link(root: &Path, home: &Path, who: Option<&str>) -> std::process::Output {
    let mut c = Command::cargo_bin("armadai").unwrap();
    c.current_dir(root)
        .env("HOME", home)
        .env("ARMADAI_CONFIG_DIR", home.join("config"))
        .env("CLAUDE_CONFIG_DIR", home.join("claude"))
        .args(["link", "--target", "claude"]);
    if let Some(w) = who {
        c.env("who", w);
    }
    // 60 s: a normal link ends in about a second, a walk without a guard never ends;
    // assert_cmd kills the child when it is exceeded (the output then has no exit code)
    c.timeout(std::time::Duration::from_secs(60));
    c.output().unwrap()
}

fn files(d: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn tmp() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = std::fs::canonicalize(dir.path()).unwrap();
    (dir, root)
}

#[test]
fn a_link_out_of_armadai_is_refused_by_link_for_each_kind() {
    // each linked file is valid, so the refusal comes from `link` and not from the loader
    let md = |k: &str| format!("---\ndescription: D\n---\nMARQUEUR-{k}\n");
    let cases = [
        ("agents/x.md", "agents", md("agents")),
        ("templates/t.md", "templates", md("templates")),
        ("commands/c.md", "commands", md("commands")),
        (
            "flows/f.yaml",
            "flows",
            "description: MARQUEUR-flows\nsequence: [lead]\n".to_string(),
        ),
        (
            "skills/s/SKILL.md",
            "skills",
            "---\nname: s\ndescription: MARQUEUR-skills\n---\nBody\n".to_string(),
        ),
        (
            "automations/a.yaml",
            "automations",
            "event: after-tool\nrun: echo MARQUEUR-automations\n".to_string(),
        ),
        (
            "project.yaml",
            "project",
            "schema_version: 1\nname: MARQUEUR-project\n".to_string(),
        ),
    ];
    let mut rounds = 0;
    for (rel, kind, content) in cases {
        let (_guard, root) = tmp();
        project(&root);
        let outside = root.join("outside.txt");
        put(&outside, &content);
        let l = root.join(".armadai").join(rel);
        std::fs::create_dir_all(l.parent().unwrap()).unwrap();
        if l.exists() {
            std::fs::remove_file(&l).unwrap();
        }
        symlink(&outside, &l).unwrap();
        let out = link(&root, &root.join("home"), None);
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert_eq!(out.status.code(), Some(1), "{kind}: {err}");
        let want = format!(
            "Error: {} points outside {}; link copies no file from outside .armadai: replace the link by the file, or point it inside .armadai\n",
            l.display(),
            root.join(".armadai").display()
        );
        assert_eq!(err, want, "{kind}");
        assert!(!root.join(".claude").exists(), "{kind}");
        assert!(!root.join(".armadai/link-manifest.yaml").exists(), "{kind}");
        let mut all = Vec::new();
        files(&root, &mut all);
        for f in all {
            if f.starts_with(root.join(".git")) || f == outside || f.is_symlink() {
                continue;
            }
            if let Ok(t) = std::fs::read_to_string(&f) {
                assert!(!t.contains("MARQUEUR"), "{kind}: {}", f.display());
            }
        }
        rounds += 1;
    }
    assert_eq!(rounds, 7);
}

#[test]
fn a_link_inside_armadai_is_read() {
    let (_guard, root) = tmp();
    project(&root);
    put(&root.join(".armadai/shared/x.md"), SHARED);
    symlink("../shared/x.md", root.join(".armadai/agents/x.md")).unwrap();
    let out = link(&root, &root.join("home"), None);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(root.join(".claude/agents/x.md")).unwrap();
    assert!(text.contains("SHARED-BODY"), "{text}");
}

#[test]
fn a_linked_armadai_folder_is_the_base() {
    let (_guard, root) = tmp();
    let shared = root.join("shared-armadai");
    put(&shared.join("project.yaml"), "schema_version: 1\nname: p\n");
    put(&shared.join("agents/lead.md"), AGENT);
    put(&shared.join("pool/x.md"), SHARED);
    let wt = root.join("wt");
    std::fs::create_dir_all(wt.join(".git")).unwrap();
    symlink(&shared, wt.join(".armadai")).unwrap();
    symlink("../pool/x.md", wt.join(".armadai/agents/x.md")).unwrap();
    let out = link(&wt, &root.join("home"), None);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(wt.join(".claude/agents/x.md").exists());
}

#[test]
fn a_variable_project_still_refuses_any_link_with_the_old_message() {
    let (_guard, root) = tmp();
    project(&root);
    put(
        &root.join(".armadai/agents/v.md"),
        "---\ndescription: V\n---\n{{var.who}}\n",
    );
    let outside = root.join("outside.txt");
    put(&outside, "---\ndescription: O\n---\nMARQUEUR\n");
    symlink(&outside, root.join(".armadai/agents/o.md")).unwrap();
    let out = link(&root, &root.join("home"), Some("x"));
    let err = String::from_utf8_lossy(&out.stderr);
    let want = format!(
        "Error: {}/.armadai/agents/o.md is a symbolic link, refused\n",
        root.display()
    );
    assert_eq!(err, want);
    assert!(!err.contains("points outside"), "{err}");
}

/// `kind` is a linked folder inside `.armadai` whose file links out: the loader follows the
/// folder link, so `link` must walk it too.
fn linked_folder_case(kind: &str, file: &str, content: &str) {
    let (_guard, root) = tmp();
    project(&root);
    let a = root.join(".armadai");
    let outside = root.join("outside.md");
    put(&outside, content);
    let pool = a.join(format!("{kind}-pool"));
    std::fs::create_dir_all(&pool).unwrap();
    symlink(&outside, pool.join(file)).unwrap();
    if kind == "agents" {
        std::fs::remove_dir_all(a.join("agents")).unwrap();
    }
    symlink(format!("{kind}-pool"), a.join(kind)).unwrap();
    if kind == "agents" {
        // a lead agent is still needed by the project
        put(&pool.join("lead.md"), AGENT);
    }
    let out = link(&root, &root.join("home"), None);
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(out.status.code(), Some(1), "{kind}: {err}");
    let want = format!(
        "Error: {} points outside {}; link copies no file from outside .armadai: replace the link by the file, or point it inside .armadai\n",
        a.join(kind).join(file).display(),
        a.display()
    );
    assert_eq!(err, want, "{kind}");
    assert!(!root.join(".claude").exists(), "{kind}");
}

#[test]
fn a_file_link_out_behind_a_linked_agents_folder_is_refused() {
    linked_folder_case("agents", "x.md", "---\ndescription: D\n---\nMARQUEUR\n");
}

#[test]
fn a_file_link_out_behind_a_linked_templates_folder_is_refused() {
    linked_folder_case("templates", "t.md", "---\ndescription: D\n---\nMARQUEUR\n");
}

#[test]
fn a_folder_link_cycle_inside_armadai_ends() {
    let (_guard, root) = tmp();
    project(&root);
    symlink(".", root.join(".armadai/agents/loop")).unwrap();
    // two cycles: without a guard the walk fans out 2^40 times before the OS stops it
    symlink(".", root.join(".armadai/agents/loop2")).unwrap();
    let out = link(&root, &root.join("home"), None);
    assert!(
        out.status.code().is_some(),
        "link was still walking the folder link cycle after 60 s and was killed"
    );
    // the cycle is not a link out: whatever the loader says, the walk returned
    assert!(!String::from_utf8_lossy(&out.stderr).contains("points outside"));
}

#[test]
fn a_broken_link_among_the_files_the_loader_does_not_read_is_refused() {
    let (_guard, root) = tmp();
    project(&root);
    put(
        &root.join(".armadai/skills/s/SKILL.md"),
        "---\nname: s\ndescription: D\n---\nBody\n",
    );
    let l = root.join(".armadai/skills/s/scripts/r.sh");
    std::fs::create_dir_all(l.parent().unwrap()).unwrap();
    symlink(root.join("missing.sh"), &l).unwrap();
    let out = link(&root, &root.join("home"), None);
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.starts_with(&format!("Error: {} points outside ", l.display())),
        "{err}"
    );
}
