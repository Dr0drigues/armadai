//! `skills sync` hardening: `--` before the URL, unsafe sources refused before any
//! `git` run, sources masked in warnings. A fake `git` records its argv; no network.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use assert_cmd::Command;

/// Run `armadai skills sync` with `source` as the only custom skill source; returns
/// (stderr, lines of the fake git journal, config dir).
fn sync(source: &str) -> (String, Vec<String>, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let journal = dir.path().join("git.log");
    let git = bin.join("git");
    std::fs::write(
        &git,
        format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n[ \"$1\" = clone ] && exit 1\nexit 0\n",
            journal.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
    let cfg = dir.path().join("cfg");
    std::fs::create_dir(&cfg).unwrap();
    std::fs::write(
        cfg.join("registries.yaml"),
        format!("skills:\n  - url: \"{source}\"\n"),
    )
    .unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("ARMADAI_CONFIG_DIR", &cfg)
        .env("PATH", path)
        .args(["skills", "sync"])
        .output()
        .unwrap();
    let lines = read_lines(&journal);
    (
        String::from_utf8_lossy(&out.stderr).into_owned(),
        lines,
        cfg,
    )
}

fn read_lines(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

/// The journal lines of the clones of the two built-in sources are not under test.
fn custom(lines: &[String]) -> Vec<&String> {
    lines
        .iter()
        .filter(|l| !l.contains("anthropics/") && !l.contains("openai/"))
        .collect()
}

#[test]
fn skills_sync_passes_double_dash_before_the_url() {
    let (_, lines, cfg) = sync("https://github.com/acme/tools");
    let mine = custom(&lines);
    assert_eq!(mine.len(), 1, "{lines:?}");
    let want = format!(
        "clone --depth 1 -- https://github.com/acme/tools.git {}/skills-registry/repos/acme/tools",
        cfg.display()
    );
    assert_eq!(*mine[0], want);
}

#[test]
fn a_source_starting_with_a_dash_is_refused_before_git() {
    let (stderr, lines, _) = sync("--upload-pack=x/y");
    let want = "  warn: failed to sync --upload-pack=x/y: Invalid source '--upload-pack=x/y'. A source cannot start with '-'.";
    assert!(stderr.lines().any(|l| l == want), "{stderr}");
    assert!(custom(&lines).is_empty(), "{lines:?}");
}

#[test]
fn owner_and_repo_outside_the_alphabet_are_refused_before_git() {
    let tail = "Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.";
    for src in ["../x", "a/..", "./x", "o/.", "o$/r", "o/-r"] {
        let (stderr, lines, _) = sync(src);
        let want = format!("  warn: failed to sync {src}: Invalid source '{src}'. {tail}");
        assert!(stderr.lines().any(|l| l == want), "{src}: {stderr}");
        assert!(custom(&lines).is_empty(), "{src}: {lines:?}");
    }
}

#[test]
fn a_failed_sync_masks_the_source() {
    let (stderr, lines, _) = sync("https://github.com/o/r?sig=SECRETSECRET");
    assert!(!stderr.contains("SECRETSECRET"), "{stderr}");
    assert!(
        stderr
            .lines()
            .any(|l| l.starts_with("  warn: failed to sync https://github.com/o/r?***: ")),
        "{stderr}"
    );
    assert!(custom(&lines).is_empty(), "{lines:?}");
}

#[test]
fn skills_add_masks_a_refused_source() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("ARMADAI_CONFIG_DIR", dir.path().join("cfg"))
        .args(["skills", "add", "a/b?sig=SECRETSECRET"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(!stderr.contains("SECRETSECRET"), "{stderr}");
    let want = "Error: Invalid source 'a/b?***'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.";
    assert!(stderr.lines().any(|l| l == want), "{stderr}");
}
