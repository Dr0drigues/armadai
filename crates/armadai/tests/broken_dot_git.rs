//! A `.git` that leads nowhere (a dangling link) is still the nearest checkout: `link` and
//! `unlink` stop there instead of climbing to a project above it.

use std::path::{Path, PathBuf};

use assert_cmd::Command;

const MANIFEST: &str = "schema_version: 1\ncoordinator: lead\npolicy:\n  grants:\n    read-logs:\n      description: Lire les journaux de recette\n      allow: [\"Bash(tail *)\"]\n";

fn run(env: &Path, cwd: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(cwd)
        .env("ARMADAI_CONFIG_DIR", env.join("config"))
        .env("HOME", env)
        .env("CLAUDE_CONFIG_DIR", env.join("claude"))
        .env("NO_COLOR", "1")
        .env_remove("CLAUDECODE")
        .args(args)
        .timeout(std::time::Duration::from_secs(30))
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Every file under `root` with its bytes, in a stable order.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = vec![];
    let mut todo = vec![root.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_symlink() {
                continue;
            } else if p.is_dir() {
                todo.push(p);
            } else {
                out.push((p.clone(), std::fs::read(&p).unwrap()));
            }
        }
    }
    out.sort();
    out
}

#[cfg(unix)]
#[test]
fn link_and_unlink_stop_at_a_dangling_dot_git() {
    let dir = tempfile::tempdir().unwrap();
    let env = dir.path().canonicalize().unwrap();
    let parent = env.join("parent");
    let a = parent.join(".armadai");
    std::fs::create_dir_all(a.join("agents")).unwrap();
    std::fs::create_dir_all(parent.join(".git")).unwrap();
    std::fs::write(a.join("project.yaml"), MANIFEST).unwrap();
    std::fs::write(a.join("agents/lead.md"), "---\ndescription: d\n---\nB\n").unwrap();
    let child = parent.join("child");
    std::fs::create_dir_all(&child).unwrap();
    std::os::unix::fs::symlink(env.join("nowhere"), child.join(".git")).unwrap();

    // the parent holds written files, a manifest and a grant state
    let (code, _, err) = run(&env, &parent, &["link", "--target", "claude"]);
    assert_eq!(code, Some(0), "{err}");
    let (code, _, err) = run(&env, &parent, &["grant", "read-logs", "--for", "1h"]);
    assert_eq!(code, Some(0), "{err}");
    let before = snapshot(&parent);
    assert!(before.iter().any(|(p, _)| p.ends_with("grants.yaml")));
    assert!(
        before
            .iter()
            .any(|(p, _)| p.ends_with("link-manifest.yaml"))
    );

    for args in [&["link", "--target", "claude"][..], &["unlink"][..]] {
        let (code, out, err) = run(&env, &child, args);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (
                Some(1),
                "",
                "Error: no ArmadAI project found (.armadai/project.yaml); run `armadai init --project`, or `armadai migrate` for a legacy project\n"
            ),
            "{args:?}"
        );
        assert_eq!(snapshot(&parent), before, "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn the_gate_says_nothing_under_a_dangling_dot_git() {
    let dir = tempfile::tempdir().unwrap();
    let env = dir.path().canonicalize().unwrap();
    let parent = env.join("parent");
    let a = parent.join(".armadai");
    std::fs::create_dir_all(a.join("agents")).unwrap();
    std::fs::create_dir_all(parent.join(".git")).unwrap();
    std::fs::write(
        a.join("project.yaml"),
        "schema_version: 1\ncoordinator: lead\npolicy:\n  delegation: strict\n",
    )
    .unwrap();
    std::fs::write(a.join("agents/lead.md"), "---\ndescription: d\n---\nB\n").unwrap();
    let child = parent.join("child");
    std::fs::create_dir_all(&child).unwrap();
    std::os::unix::fs::symlink(env.join("nowhere"), child.join(".git")).unwrap();
    let payload = |cwd: &Path| {
        serde_json::json!({"cwd": cwd.to_string_lossy(), "tool_name": "Agent",
            "tool_input": {"description": "x", "prompt": "y", "subagent_type": "doc"}})
        .to_string()
    };
    let gate = |cwd: &Path| {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(cwd)
            .env("ARMADAI_CONFIG_DIR", env.join("config"))
            .env("HOME", &env)
            .env("CLAUDE_CONFIG_DIR", env.join("claude"))
            .arg("__claude-policy-gate")
            .write_stdin(payload(cwd))
            .timeout(std::time::Duration::from_secs(30))
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let (code, out) = gate(&parent);
    assert_eq!(code, Some(0));
    assert!(out.contains("\"deny\""), "the parent is policed: {out}");
    assert_eq!(gate(&child), (Some(0), String::new()));
}

#[cfg(unix)]
#[test]
fn the_gate_does_not_warn_about_a_legacy_project_above_a_dangling_dot_git() {
    let dir = tempfile::tempdir().unwrap();
    let env = dir.path().canonicalize().unwrap();
    let parent = env.join("parent");
    std::fs::create_dir_all(parent.join(".git")).unwrap();
    std::fs::write(parent.join("armadai.yaml"), "agents: []\n").unwrap();
    let child = parent.join("child");
    std::fs::create_dir_all(&child).unwrap();
    std::os::unix::fs::symlink(env.join("nowhere"), child.join(".git")).unwrap();
    let gate_stderr = |cwd: &Path| {
        let payload = serde_json::json!({"cwd": cwd.to_string_lossy(), "tool_name": "Agent",
            "tool_input": {"description": "x", "prompt": "y", "subagent_type": "doc"}})
        .to_string();
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(cwd)
            .env("ARMADAI_CONFIG_DIR", env.join("config"))
            .env("HOME", &env)
            .env("CLAUDE_CONFIG_DIR", env.join("claude"))
            .arg("__claude-policy-gate")
            .write_stdin(payload)
            .timeout(std::time::Duration::from_secs(30))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        assert!(out.stdout.is_empty());
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    assert!(gate_stderr(&parent).contains("uses the legacy format"));
    assert_eq!(gate_stderr(&child), "");
}
