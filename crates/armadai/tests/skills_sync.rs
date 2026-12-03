//! `skills sync` hardening: `--` before the URL, unsafe sources refused before any
//! `git` run, sources masked in warnings. A fake `git` records its argv; no network.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use assert_cmd::Command;

/// A fake `git` in `<dir>/bin` that logs its argv and fails every `clone`; returns
/// (its folder, the journal path).
fn fake_git(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let bin = dir.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let journal = dir.join("git.log");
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
    (bin, journal)
}

fn path_with(bin: &Path) -> String {
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

/// Run `armadai skills sync` with `source` as the only custom skill source; returns
/// (stderr, lines of the fake git journal, config dir).
fn sync(source: &str) -> (String, Vec<String>, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let (bin, journal) = fake_git(dir.path());
    let cfg = dir.path().join("cfg");
    std::fs::create_dir(&cfg).unwrap();
    std::fs::write(
        cfg.join("registries.yaml"),
        format!("skills:\n  - url: \"{source}\"\n"),
    )
    .unwrap();
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("ARMADAI_CONFIG_DIR", &cfg)
        .env("PATH", path_with(&bin))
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

/// Run `armadai skills add <source>` under the fake `git`; returns (stderr, journal lines).
fn add(source: &str) -> (String, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let (bin, journal) = fake_git(dir.path());
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("ARMADAI_CONFIG_DIR", dir.path().join("cfg"))
        .env("PATH", path_with(&bin))
        .args(["skills", "add", source])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "{stderr}");
    // The refusal comes before the `Syncing ...` line: nothing reaches stdout.
    assert_eq!(String::from_utf8_lossy(&out.stdout), "", "{stderr}");
    (stderr, read_lines(&journal))
}

#[test]
fn skills_add_masks_a_refused_source() {
    let (stderr, lines) = add("a/b?sig=SECRETSECRET");
    assert!(!stderr.contains("SECRETSECRET"), "{stderr}");
    let want = "Error: Invalid source 'a/b?***'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.";
    assert!(stderr.lines().any(|l| l == want), "{stderr}");
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn skills_add_names_the_three_forms() {
    let (stderr, lines) = add("foo?sig=SECRETSECRET");
    assert!(!stderr.contains("SECRETSECRET"), "{stderr}");
    let want =
        "Error: Invalid source 'foo?***'. Use owner/repo, owner/repo/skill-name or a GitHub URL.";
    assert!(stderr.lines().any(|l| l == want), "{stderr}");
    assert!(lines.is_empty(), "{lines:?}");
}

/// `skills info` reads a SKILL.md from a repo dir only when the entry's source passes
/// `check_source`; a valid one is the positive witness.
#[test]
fn skills_info_ignores_the_repo_of_a_refused_source() {
    let dir = tempfile::tempdir().unwrap();
    let reg = dir.path().join("cfg/skills-registry");
    let mut entries = Vec::new();
    for (name, repo) in [("bad", "r$"), ("good", "r")] {
        let skill = reg.join("repos/o").join(repo).join("s");
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), format!("MARK-{name}\n")).unwrap();
        entries.push(format!(
            r#"{{"name":"{name}","description":null,"source_repo":"o/{repo}","path":"s","tags":[]}}"#
        ));
    }
    std::fs::write(
        reg.join("index.json"),
        format!(r#"{{"entries":[{}]}}"#, entries.join(",")),
    )
    .unwrap();
    let info = |name: &str| {
        let out = Command::cargo_bin("armadai")
            .unwrap()
            .current_dir(dir.path())
            .env("HOME", dir.path())
            .env("ARMADAI_CONFIG_DIR", dir.path().join("cfg"))
            .args(["skills", "info", name])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert!(info("good").lines().any(|l| l.trim() == "MARK-good"));
    let bad = info("bad");
    assert!(
        !bad.contains("MARK-bad") && !bad.contains("--- SKILL.md ---"),
        "{bad}"
    );
}

/// Run `armadai skills sync` for `yaml_url` (the text inside the double quotes of
/// `registries.yaml`) under a fake `git` whose script is `git_script`; `pre` runs on the
/// config dir first. Returns the raw stderr and the config dir.
fn sync_script(
    yaml_url: &str,
    git_script: &str,
    pre: impl Fn(&Path),
) -> (Vec<u8>, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let git = bin.join("git");
    std::fs::write(&git, format!("#!/bin/sh\n{git_script}\nexit 0\n")).unwrap();
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
    let cfg = dir.path().join("cfg");
    std::fs::create_dir(&cfg).unwrap();
    std::fs::write(
        cfg.join("registries.yaml"),
        format!("skills:\n  - url: \"{yaml_url}\"\n"),
    )
    .unwrap();
    pre(&cfg);
    let out = Command::cargo_bin("armadai")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("ARMADAI_CONFIG_DIR", &cfg)
        .env("PATH", path_with(&bin))
        .args(["skills", "sync"])
        .output()
        .unwrap();
    // keep the dir alive until here, then hand the path over for messages only
    let cfg_path = cfg.clone();
    drop(dir);
    (out.stderr, cfg_path)
}

/// Sites `check_source` and `sync_all`: a source with a control character is refused, and
/// its refusal shows it escaped, once in the reason and once in the `warn:` prefix.
#[test]
fn a_source_with_a_control_character_is_escaped_in_its_refusal() {
    let (stderr, _) = sync_script("o\\e[31m/r", "exit 1", |_| {});
    let stderr = String::from_utf8(stderr).unwrap();
    let want = "  warn: failed to sync o\\u{1b}[31m/r: Invalid source 'o\\u{1b}[31m/r'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.";
    assert!(stderr.lines().any(|l| l == want), "{stderr}");
    assert!(!stderr.contains('\u{1b}'), "{stderr:?}");
}

/// Site `clone`: the stderr of `git clone` is escaped, its lines kept.
#[test]
fn sync_escapes_git_clone_stderr_and_keeps_its_lines() {
    let script = r"if [ $1 = clone ]; then printf 'fatal: one\033[31m\342\200\256\nhint: two\n' >&2; exit 128; fi";
    let (stderr, _) = sync_script("https://github.com/acme/tools", script, |_| {});
    let text = String::from_utf8(stderr.clone()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let first = "  warn: failed to sync https://github.com/acme/tools: git clone failed for https://github.com/acme/tools.git: fatal: one\\u{1b}[31m\\u{202e}";
    let at = lines
        .iter()
        .position(|l| *l == first)
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(lines[at + 1], "hint: two", "{text}");
    assert!(!stderr.contains(&0x1b), "{text:?}");
    assert!(!text.contains('\u{202e}'), "{text:?}");
}

/// Site `pull`: the stderr of `git pull` is escaped.
#[test]
fn pull_failure_escapes_git_stderr() {
    let script = r"if [ $1 = pull ]; then printf 'fatal: one\033[31m\n' >&2; exit 1; fi; [ $1 = clone ] && exit 1";
    let (stderr, cfg) = sync_script("https://github.com/acme/tools", script, |cfg| {
        std::fs::create_dir_all(cfg.join("skills-registry/repos/acme/tools/.git")).unwrap();
    });
    let text = String::from_utf8(stderr).unwrap();
    let want = format!(
        "  warn: failed to sync https://github.com/acme/tools: git pull failed for {}/skills-registry/repos/acme/tools: fatal: one\\u{{1b}}[31m",
        cfg.display()
    );
    assert!(text.lines().any(|l| l == want), "{text}");
    assert!(!text.contains('\u{1b}'), "{text:?}");
}

/// `skills add` refuses a source that is no `owner/repo` with it escaped.
#[test]
fn skills_add_escapes_an_unparsable_source() {
    let (stderr, lines) = add("x\u{1b}[31mRED");
    let want = "Error: Invalid source 'x\\u{1b}[31mRED'. Use owner/repo, owner/repo/skill-name or a GitHub URL.";
    assert!(stderr.lines().any(|l| l == want), "{stderr}");
    assert!(!stderr.contains('\u{1b}'), "{stderr:?}");
    assert!(lines.is_empty(), "{lines:?}");
}
