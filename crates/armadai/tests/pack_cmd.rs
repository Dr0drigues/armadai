//! `armadai pack sync` and `armadai pack status`. Origins are local git repositories
//! (`file://`, so that `--depth 1` is honoured); no test reaches a network.

use std::path::{Path, PathBuf};
use std::process::Command as Std;

use assert_cmd::Command;

const URL: &str = "https://example.com/packs.git";
const LOCK_C: &str = "1111111111111111111111111111111111111111";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Std::new("git")
        .args(["-C", dir.to_str().unwrap()])
        .args(["-c", "user.email=t@t", "-c", "user.name=t"])
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn index(version: &str) -> String {
    format!("format: 1\npacks:\n  - name: demo\n    path: demo\n    version: {version}\n")
}

struct Run {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Run {
    fn err_has(&self, line: &str) -> bool {
        self.err.lines().any(|l| l == line)
    }

    fn out_has(&self, line: &str) -> bool {
        self.out.lines().any(|l| l == line)
    }
}

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    fn new() -> Env {
        let dir = tempfile::tempdir().unwrap();
        for d in ["project/.git", "config", "origin"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        git(&dir.path().join("origin"), &["init", "-q"]);
        Env { dir }
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("project")
    }

    fn config(&self) -> PathBuf {
        self.dir.path().join("config")
    }

    fn origin(&self) -> PathBuf {
        self.dir.path().join("origin")
    }

    fn url(&self) -> String {
        format!("file://{}", self.origin().display())
    }

    /// A commit of `demo` in the origin with the index at `version`; returns the commit.
    fn publish(&self, version: &str) -> String {
        put(&self.origin(), "demo/pack.yaml", "name: demo\n");
        put(&self.origin(), "demo/marker", version);
        put(&self.origin(), "armadai-packs.yaml", &index(version));
        git(&self.origin(), &["add", "-A"]);
        git(&self.origin(), &["commit", "-qm", version]);
        git(&self.origin(), &["rev-parse", "HEAD"])
    }

    fn registries(&self, urls: &[&str]) {
        let body: String = urls.iter().map(|u| format!("  - url: '{u}'\n")).collect();
        put(
            &self.config(),
            "registries.yaml",
            &format!("starters:\n{body}"),
        );
    }

    /// The project references `demo` from `url`, locked at `commit` (tag `demo-v1.0.0`).
    fn reference(&self, url: &str, range: &str, commit: &str) {
        put(
            &self.root(),
            ".armadai/project.yaml",
            &format!(
                "schema_version: 1\npack: {{ name: demo, source: '{url}', version: '{range}' }}\n"
            ),
        );
        put(
            &self.root(),
            ".armadai/pack.lock",
            &format!(
                "format: 1\npack: demo\nsource: '{url}'\nresolved:\n  version: 1.0.0\n  tag: demo-v1.0.0\n  commit: '{commit}'\n"
            ),
        );
    }

    fn lock_bytes(&self) -> Vec<u8> {
        std::fs::read(self.root().join(".armadai/pack.lock")).unwrap()
    }

    fn run(&self, args: &[&str], envs: &[(&str, &str)]) -> Run {
        self.run_in(&self.root(), args, envs)
    }

    fn run_in(&self, cwd: &Path, args: &[&str], envs: &[(&str, &str)]) -> Run {
        let mut cmd = Command::cargo_bin("armadai").unwrap();
        cmd.current_dir(cwd)
            .env("ARMADAI_CONFIG_DIR", self.config())
            .env("HOME", self.dir.path())
            .env("NO_COLOR", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args(args);
        for k in ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"] {
            cmd.env_remove(k);
        }
        for (k, v) in envs {
            cmd.env(k, v);
        }
        let out = cmd.output().unwrap();
        Run {
            code: out.status.code(),
            out: String::from_utf8_lossy(&out.stdout).into_owned(),
            err: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn versions_path(&self, url: &str) -> PathBuf {
        self.config()
            .join("registry/packs")
            .join(armadai_core::registries::cache_key(url))
            .join("versions.yaml")
    }
}

fn id12(c: &str) -> &str {
    &c[..12]
}

#[test]
fn sync_refreshes_and_reports() {
    let env = Env::new();
    env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    env.registries(&[&env.url()]);

    let first = env.run(&["pack", "sync"], &[]);
    assert_eq!(first.code, Some(0), "{}{}", first.out, first.err);
    assert_eq!(
        first.out,
        format!("Synced {}: 1 pack(s), 1 version(s)\n", env.url())
    );

    env.publish("1.1.0");
    let second = env.run(&["pack", "sync"], &[]);
    assert_eq!(second.code, Some(0), "{}{}", second.out, second.err);
    assert_eq!(
        second.out,
        format!("Synced {}: 1 pack(s), 2 version(s)\n", env.url())
    );
    let versions = std::fs::read_to_string(env.versions_path(&env.url())).unwrap();
    assert!(versions.contains("version: \"1.1.0\""), "{versions}");
}

/// A project locked on `demo-v1.0.0` (commit c1) whose origin also has `1.1.0`.
fn locked() -> (Env, String, String) {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    let c2 = env.publish("1.1.0");
    git(&env.origin(), &["tag", "demo-v1.1.0"]);
    env.registries(&[&env.url()]);
    env.reference(&env.url(), "^1", &c1);
    (env, c1, c2)
}

#[test]
fn sync_signals_a_moved_tag() {
    let (env, c1, c2) = locked();
    let before = env.lock_bytes();
    let ok = env.run(&["pack", "sync"], &[]);
    assert_eq!(ok.code, Some(0), "{}{}", ok.out, ok.err);
    // a lock with nothing secret in it is not rewritten, nor announced as masked
    assert!(!ok.out.contains("is now masked"), "{}", ok.out);

    git(&env.origin(), &["tag", "-f", "demo-v1.0.0", &c2]);
    let moved = env.run(&["pack", "sync"], &[]);
    assert_eq!(moved.code, Some(0), "{}{}", moved.out, moved.err);
    let m3 = format!(
        "  warn: tag demo-v1.0.0 of pack demo now points to {}, .armadai/pack.lock says {}: the lock is kept (link uses its commit)",
        id12(&c2),
        id12(&c1)
    );
    assert!(moved.err_has(&m3), "{}", moved.err);
    assert_eq!(env.lock_bytes(), before);
}

#[test]
fn sync_signals_a_gone_tag() {
    let (env, c1, _) = locked();
    let before = env.lock_bytes();
    env.run(&["pack", "sync"], &[]);

    git(&env.origin(), &["tag", "-d", "demo-v1.0.0"]);
    let gone = env.run(&["pack", "sync"], &[]);
    assert_eq!(gone.code, Some(0), "{}{}", gone.out, gone.err);
    let m3b = format!(
        "  warn: tag demo-v1.0.0 of pack demo no longer exists, .armadai/pack.lock keeps {}",
        id12(&c1)
    );
    assert!(gone.err_has(&m3b), "{}", gone.err);
    assert!(!gone.err.contains("now points to"), "{}", gone.err);
    assert_eq!(env.lock_bytes(), before);
}

#[test]
fn sync_signals_a_newer_cached_version_and_lays_the_locked_snapshot() {
    let (env, c1, _) = locked();
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert!(
        run.err_has(
            "note: pack demo 1.1.0 is in the cache (locked: 1.0.0): run `armadai pack update`"
        ),
        "{}",
        run.err
    );
    let snap = env
        .config()
        .join("registry/packs")
        .join(armadai_core::registries::cache_key(&env.url()))
        .join("demo")
        .join(&c1);
    assert_eq!(
        std::fs::read_to_string(snap.join("marker")).unwrap(),
        "1.0.0"
    );
}

#[test]
fn sync_reports_an_unreadable_file() {
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    // an index that is not YAML, in a later commit
    put(&env.origin(), "armadai-packs.yaml", "format: [\n");
    git(&env.origin(), &["add", "-A"]);
    git(&env.origin(), &["commit", "-qm", "bad index"]);
    let run = env.run(&["pack", "sync"], &[]);
    let clone_index = env
        .config()
        .join("registry/starters")
        .join(armadai_core::registries::cache_key(&env.url()))
        .join("armadai-packs.yaml");
    let prefix = format!("  warn: {} is not readable: ", clone_index.display());
    let line = run.err.lines().find(|l| l.starts_with(&prefix));
    assert!(
        line.is_some_and(|l| l.len() > prefix.len()),
        "{}{}",
        run.out,
        run.err
    );

    // and a versions.yaml that is not YAML
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    env.run(&["pack", "sync"], &[]);
    let versions = env.versions_path(&env.url());
    std::fs::write(&versions, "format: [\n").unwrap();
    let run = env.run(&["pack", "sync"], &[]);
    let prefix = format!("  warn: {} is not readable: ", versions.display());
    let line = run.err.lines().find(|l| l.starts_with(&prefix));
    assert!(
        line.is_some_and(|l| l.len() > prefix.len()),
        "{}{}",
        run.out,
        run.err
    );
}

const M_FAIL: &str = "Error: 1 source(s) or check(s) did not complete: see the warnings above";

#[test]
fn sync_continues_after_a_failing_source() {
    let env = Env::new();
    env.publish("1.0.0");
    let bad = format!("file://{}/absent", env.dir.path().display());
    env.registries(&[&bad, &env.url()]);
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        format!("Synced {}: 1 pack(s), 1 version(s)\n", env.url())
    );
    let prefix = format!("  warn: failed to sync starter source {bad}: ");
    assert!(
        run.err.lines().any(|l| l.starts_with(&prefix)),
        "{}",
        run.err
    );
    assert_eq!(run.err.lines().last(), Some(M_FAIL), "{}", run.err);
}

/// The `git` found on the PATH now.
fn real_git() -> String {
    let path = std::env::var("PATH").unwrap();
    path.split(':')
        .map(|d| Path::new(d).join("git"))
        .find(|p| p.is_file())
        .unwrap()
        .display()
        .to_string()
}

/// A `git` in front of the PATH running `body`, with `$REAL` the real one.
fn fake_git(dir: &Path, body: &str) -> String {
    let bin = dir.join("gitbin");
    std::fs::create_dir_all(&bin).unwrap();
    let p = bin.join("git");
    std::fs::write(&p, format!("#!/bin/sh\nREAL='{}'\n{body}\n", real_git())).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

/// The S8e lines for `file`: `registries.yaml` does not give `shown`'s real URL back.
fn kept_line(file: &str, shown: &str) -> String {
    format!(
        "  warn: {file} shows a secret of {shown} in clear that your registries.yaml does not give back, so pack sync leaves it as it is (masking it would lose it): add this source with its credentials, once, to your registries.yaml, then run armadai pack sync again"
    )
}

#[test]
fn sync_leaves_a_source_registries_yaml_does_not_give_back() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    let bad = "https://u:s3cret@example.com/nope.git?token=QSECRET";
    let good = "https://u:s3cret@example.com/p.git?token=QSECRET";
    env.registries(&[bad]);
    env.reference(good, "^1", &c1);
    // `good` is served by the local origin; `bad` fails, echoing its URL as git does
    let path = fake_git(
        env.dir.path(),
        r#"for a in "$@"; do
  case "$a" in
    *nope*) echo "fatal: unable to access '$a'" >&2; exit 128;;
  esac
done
# a fetch reaches its source through `url.<real URL>.insteadOf`: point that at the origin
case "$GIT_CONFIG_KEY_0" in
  url.https://u:s3cret@*) export GIT_CONFIG_KEY_0="url.$ORIGIN.insteadOf";;
esac
for a in "$@"; do
  case "$a" in
    https://u:s3cret@*) a="$ORIGIN";;
  esac
  set -- "$@" "$a"; shift
done
exec "$REAL" "$@""#,
    );
    let origin = env.url();
    let envs = [("PATH", path.as_str()), ("ORIGIN", origin.as_str())];
    let lock_before = env.lock_bytes();
    let project_before = std::fs::read(env.root().join(".armadai/project.yaml")).unwrap();
    let shown = armadai_core::registries::redact_url(good);
    for pass in 1..=2 {
        let run = env.run(&["pack", "sync"], &envs);
        // The code 1 comes from `bad` alone. That S8e is not a failure is kept by
        // `sync_masks_nothing_when_registries_yaml_is_empty`, which exits 0.
        assert_eq!(run.code, Some(1), "pass {pass}: {}{}", run.out, run.err);
        assert_eq!(
            run.out,
            format!("Synced {shown}: 1 pack(s), 1 version(s)\n"),
            "pass {pass}"
        );
        for file in [".armadai/pack.lock", ".armadai/project.yaml"] {
            assert!(
                run.err_has(&kept_line(file, &shown)),
                "pass {pass}: {}",
                run.err
            );
        }
        assert!(
            !run.err.contains("matches none"),
            "pass {pass}: {}",
            run.err
        );
        // the only copy of the credentials is still there
        assert_eq!(env.lock_bytes(), lock_before, "pass {pass}");
        assert_eq!(
            std::fs::read(env.root().join(".armadai/project.yaml")).unwrap(),
            project_before,
            "pass {pass}"
        );
        let link = env.run(&["link", "--target", "claude"], &envs);
        assert_eq!(link.code, Some(0), "pass {pass}: {}{}", link.out, link.err);
    }
}

#[test]
fn the_source_is_never_read_as_a_git_option() {
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    let log = env.dir.path().join("argv");
    let path = fake_git(
        env.dir.path(),
        &format!("echo \"$*\" >> '{}'\nexec \"$REAL\" \"$@\"", log.display()),
    );
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    let dest = env
        .config()
        .join("registry/starters")
        .join(armadai_core::registries::cache_key(&env.url()));
    // cloned into a staging folder next to the cache folder, then moved in (#600)
    let want = format!(
        "clone --depth 1 --no-checkout -q -- {} {}/.armadai-staging-{}+",
        env.url(),
        dest.parent().unwrap().display(),
        dest.file_name().unwrap().to_string_lossy()
    );
    let argv = std::fs::read_to_string(&log).unwrap();
    assert!(
        argv.lines()
            .any(|l| l.starts_with(&want) && l.ends_with("/new")),
        "{argv}"
    );
}

/// `git` and `curl` that leave a witness and fail.
fn fake_tools(dir: &Path) -> (String, PathBuf) {
    let bin = dir.join("fakebin");
    let witness = dir.join("witness");
    std::fs::create_dir_all(&bin).unwrap();
    for tool in ["git", "curl"] {
        let p = bin.join(tool);
        std::fs::write(
            &p,
            format!(
                "#!/bin/sh\necho {tool} >> '{}'\nexit 1\n",
                witness.display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    (path, witness)
}

fn cached_versions(env: &Env) {
    let p = env.versions_path(URL);
    put(
        p.parent().unwrap(),
        "versions.yaml",
        "format: 1\npacks:\n  demo:\n    path: demo\n    versions:\n      - { version: 1.0.0, tag: demo-v1.0.0, commit: '1111111111111111111111111111111111111111' }\n      - { version: 1.1.0, tag: demo-v1.1.0, commit: '2222222222222222222222222222222222222222' }\n      - { version: 2.0.0, tag: demo-v2.0.0, commit: '3333333333333333333333333333333333333333' }\n",
    );
}

#[test]
fn status_and_the_signal_touch_no_network() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    cached_versions(&env);
    let (path, witness) = fake_tools(env.dir.path());
    let run = env.run(&["pack", "status"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        "Pack demo (reference)\n  source:    https://example.com/packs.git\n  range:     ^1\n  locked:    1.0.0 (tag demo-v1.0.0, 111111111111)\n  in cache:  1.1.0 matches the range (newest: 2.0.0)\n"
    );
    assert!(!witness.exists(), "git or curl was started");
}

#[test]
fn status_lists_referents_and_flags_the_missing() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    cached_versions(&env);
    let kept = env.dir.path().join("kept");
    put(
        &kept,
        ".armadai/project.yaml",
        &format!("schema_version: 1\npack: {{ name: demo, source: '{URL}', version: latest }}\n"),
    );
    let gone = env.dir.path().join("gone");
    put(
        &env.config(),
        "pack-referents.yaml",
        &format!(
            "format: 1\nreferents:\n  - {{ pack: demo, source: '{URL}', project: '{}' }}\n  - {{ pack: demo, source: '{URL}', project: '{}' }}\n",
            kept.display(),
            gone.display()
        ),
    );
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    let tail = format!(
        "Projects referencing it:\n  {}\n  {} (missing)\n",
        kept.display(),
        gone.display()
    );
    assert!(run.out.ends_with(&tail), "{}", run.out);
}

#[test]
fn status_of_a_copy_and_of_a_project_without_pack() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    let none = env.run(&["pack", "status"], &[]);
    assert_eq!(none.code, Some(0), "{}{}", none.out, none.err);
    assert_eq!(
        none.out,
        "this project references no pack and records no installed pack: use `armadai pack add <name>` or `armadai init --pack <name>`\n"
    );

    put(
        &env.root(),
        ".armadai/link-manifest.yaml",
        &format!(
            "version: 1\npacks:\n  demo:\n    source: '{URL}'\n    version: 1.0.0\n    id: sha256:abcdef0123456789abcdef\n"
        ),
    );
    cached_versions(&env);
    let copy = env.run(&["pack", "status"], &[]);
    assert_eq!(copy.code, Some(0), "{}{}", copy.out, copy.err);
    assert_eq!(
        copy.out,
        "Pack demo (copy)\n  source:    https://example.com/packs.git\n  installed: 1.0.0 (abcdef012345)\n  in cache:  2.0.0\n"
    );
}

#[test]
fn sync_takes_the_projects_own_source_and_says_so() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    env.reference(&env.url(), "^1", &c1);
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        format!("Synced {}: 1 pack(s), 1 version(s)\n", env.url())
    );
    let m2 = format!(
        "note: {} comes from .armadai/project.yaml (pack demo), not from your registries.yaml",
        env.url()
    );
    assert!(run.err_has(&m2), "{}", run.err);
}

fn status_env() -> Env {
    let env = Env::new();
    env.reference(URL, "^3", LOCK_C);
    env
}

#[test]
fn status_says_when_no_cached_version_matches_the_range() {
    let env = status_env();
    cached_versions(&env);
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        "Pack demo (reference)\n  source:    https://example.com/packs.git\n  range:     ^3\n  locked:    1.0.0 (tag demo-v1.0.0, 111111111111)\n  in cache:  none matches the range (newest: 2.0.0)\n"
    );
}

#[test]
fn status_says_when_nothing_is_cached() {
    let env = status_env();
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        "Pack demo (reference)\n  source:    https://example.com/packs.git\n  range:     ^3\n  locked:    1.0.0 (tag demo-v1.0.0, 111111111111)\n  in cache:  nothing (run `armadai pack sync`)\n"
    );
}

#[test]
fn status_without_a_lock_names_pack_update() {
    let env = status_env();
    std::fs::remove_file(env.root().join(".armadai/pack.lock")).unwrap();
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert_eq!(
        run.err,
        "Error: .armadai/project.yaml references pack demo but .armadai/pack.lock is missing: run `armadai pack update`\n"
    );
}

#[test]
fn status_masks_the_secrets_of_the_source() {
    let env = Env::new();
    let url = "https://u:s3cret@example.com/p.git?token=QSECRET";
    env.reference(url, "^1", LOCK_C);
    let shown = armadai_core::registries::redact_url(url);
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert!(
        !run.out.contains("s3cret") && !run.out.contains("QSECRET"),
        "{}",
        run.out
    );
    assert_eq!(
        run.out.lines().nth(1),
        Some(format!("  source:    {shown}").as_str())
    );

    // a copy
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    put(
        &env.root(),
        ".armadai/link-manifest.yaml",
        &format!("version: 1\npacks:\n  demo:\n    source: '{url}'\n    version: 1.0.0\n"),
    );
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        format!("Pack demo (copy)\n  source:    {shown}\n  installed: 1.0.0\n")
    );
}

#[test]
fn status_of_a_copy_without_a_version() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    put(
        &env.root(),
        ".armadai/link-manifest.yaml",
        &format!("version: 1\npacks:\n  demo:\n    source: '{URL}'\n"),
    );
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        "Pack demo (copy)\n  source:    https://example.com/packs.git\n  installed: (no version)\n"
    );
}

#[test]
fn sync_warns_on_an_unreadable_lock_and_on_an_unverifiable_tag() {
    let (env, c1, _) = locked();
    put(&env.root(), ".armadai/pack.lock", "format: [\n");
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    let line = run
        .err
        .lines()
        .find(|l| l.starts_with("  warn: .armadai/pack.lock: "));
    assert!(line.is_some_and(|l| l.len() > 28), "{}", run.err);
    assert_eq!(run.err.lines().last(), Some(M_FAIL));

    env.reference(&env.url(), "^1", &c1);
    let lock = std::fs::read_to_string(env.root().join(".armadai/pack.lock")).unwrap();
    put(
        &env.root(),
        ".armadai/pack.lock",
        &lock.replace("tag: demo-v1.0.0", "tag: ../x"),
    );
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has("  warn: pack demo has an invalid name or version id: ../x"),
        "{}",
        run.err
    );
    assert_eq!(run.err.lines().last(), Some(M_FAIL));
}

#[test]
fn an_unreadable_versions_file_is_reported_once_when_the_source_fails() {
    let env = Env::new();
    let url = format!("file://{}/absent", env.dir.path().display());
    env.reference(&url, "^1", LOCK_C);
    let versions = env.versions_path(&url);
    put(versions.parent().unwrap(), "versions.yaml", "format: [\n");
    let run = env.run(&["pack", "sync"], &[]);
    let prefix = format!("  warn: {} is not readable: ", versions.display());
    let n = run.err.lines().filter(|l| l.starts_with(&prefix)).count();
    assert_eq!(n, 1, "{}", run.err);
}

#[test]
fn the_signal_survives_an_unrelated_failing_source() {
    let (env, _, _) = locked();
    let bad = format!("file://{}/nowhere", env.dir.path().display());
    env.registries(&[&bad, &env.url()]);
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has(
            "note: pack demo 1.1.0 is in the cache (locked: 1.0.0): run `armadai pack update`"
        ),
        "{}",
        run.err
    );
}

#[test]
fn an_unreadable_versions_file_of_a_copy_is_reported_once_too() {
    let env = Env::new();
    let url = format!("file://{}/absent", env.dir.path().display());
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    put(
        &env.root(),
        ".armadai/link-manifest.yaml",
        &format!("version: 1\npacks:\n  demo:\n    source: '{url}'\n    version: 1.0.0\n"),
    );
    env.registries(&[&url]);
    let versions = env.versions_path(&url);
    put(versions.parent().unwrap(), "versions.yaml", "format: [\n");
    let run = env.run(&["pack", "sync"], &[]);
    let prefix = format!("  warn: {} is not readable: ", versions.display());
    let n = run.err.lines().filter(|l| l.starts_with(&prefix)).count();
    assert_eq!(n, 1, "{}", run.err);
}

// ---- pack add and pack update (reference mode) ----

impl Env {
    /// A valid `demo` at `version` in the origin (an agent, a skill), tagged `demo-v<version>`;
    /// `extra` files are written, `gone` ones removed. Returns the commit.
    fn release(&self, version: &str, extra: &[(&str, &str)], gone: &[&str]) -> String {
        let o = self.origin();
        put(&o, "demo/pack.yaml", "name: demo\n");
        put(
            &o,
            "demo/project.yaml",
            "schema_version: 1\ntargets: [claude]\n",
        );
        put(
            &o,
            "demo/agents/a.md",
            "---\ndescription: from the pack\n---\nA\n",
        );
        put(
            &o,
            "demo/skills/s/SKILL.md",
            "---\nname: s\ndescription: d\n---\nS\n",
        );
        put(&o, "demo/marker", version);
        put(&o, "armadai-packs.yaml", &index(version));
        for (rel, text) in extra {
            put(&o, &format!("demo/{rel}"), text);
        }
        for rel in gone {
            std::fs::remove_file(o.join("demo").join(rel)).unwrap();
        }
        git(&o, &["add", "-A"]);
        git(&o, &["commit", "-qm", version]);
        git(&o, &["tag", &format!("demo-v{version}")]);
        git(&o, &["rev-parse", "HEAD"])
    }

    /// A second project on its own directory.
    fn other_project(&self, name: &str) -> PathBuf {
        let p = self.dir.path().join(name);
        std::fs::create_dir_all(p.join(".git")).unwrap();
        p
    }

    fn head(&self) -> String {
        git(&self.origin(), &["rev-parse", "HEAD"])
    }

    fn text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap()
    }
}

type Tree = std::collections::BTreeMap<String, Vec<u8>>;

/// Every file under `dir` (relative path -> bytes).
fn tree(dir: &Path) -> Tree {
    fn walk(base: &Path, dir: &Path, out: &mut Tree) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().display().to_string();
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = Tree::new();
    walk(dir, dir, &mut out);
    out
}

fn ok(r: &Run) {
    assert_eq!(r.code, Some(0), "{}{}", r.out, r.err);
}

fn released() -> (Env, String, String) {
    let env = Env::new();
    let c1 = env.release("1.0.0", &[], &[]);
    let c2 = env.release("1.1.0", &[], &[]);
    env.registries(&[&env.url()]);
    (env, c1, c2)
}

#[test]
fn add_writes_the_reference_and_the_lock() {
    let (env, _c1, c2) = released();
    let r = env.run(&["pack", "add", "demo@^1.0"], &[]);
    ok(&r);
    let url = env.url();
    assert_eq!(
        env.text(".armadai/project.yaml"),
        format!("schema_version: 1\npack:\n  name: demo\n  source: '{url}'\n  version: '^1.0'\n")
    );
    assert_eq!(
        env.text(".armadai/pack.lock"),
        format!(
            "format: 1\npack: demo\nsource: {url}\nresolved:\n  version: \"1.1.0\"\n  tag: demo-v1.1.0\n  commit: {c2}\n"
        )
    );
    assert_eq!(
        r.out.lines().last().unwrap(),
        format!(
            "Added pack demo 1.1.0 ({}): .armadai/project.yaml (version: ^1.0) and .armadai/pack.lock",
            id12(&c2)
        )
    );
    assert!(
        env.root().join(".claude/agents/a.md").is_file(),
        "{}",
        r.out
    );
    let referents = std::fs::read_to_string(env.config().join("pack-referents.yaml")).unwrap();
    assert!(referents.contains("pack: demo"), "{referents}");
}

#[test]
fn add_defaults_the_range_to_the_caret_of_the_resolved_version() {
    let (env, ..) = released();
    ok(&env.run(&["pack", "add", "demo"], &[]));
    assert!(
        env.text(".armadai/project.yaml")
            .ends_with("  version: '^1.1.0'\n")
    );
}

#[test]
fn add_keeps_the_comments_of_an_existing_project_yaml() {
    let (env, ..) = released();
    let before = "schema_version: 1\n# my own note\ntargets: [claude]";
    put(&env.root(), ".armadai/project.yaml", before);
    ok(&env.run(&["pack", "add", "demo"], &[]));
    assert_eq!(
        env.text(".armadai/project.yaml"),
        format!(
            "{before}\npack:\n  name: demo\n  source: '{}'\n  version: '^1.1.0'\n",
            env.url()
        )
    );
}

#[test]
fn add_refuses_a_second_pack_and_an_unknown_one() {
    let (env, ..) = released();
    ok(&env.run(&["pack", "add", "demo"], &[]));
    let again = env.run(&["pack", "add", "demo"], &[]);
    assert_ne!(again.code, Some(0));
    assert!(
        again.err_has(
            "Error: .armadai/project.yaml already references pack demo: use `armadai pack update`"
        ),
        "{}",
        again.err
    );
    let (env, ..) = released();
    let none = env.run(&["pack", "add", "nope"], &[]);
    assert_ne!(none.code, Some(0));
    assert!(none.err_has(
        "Error: pack nope is in none of your sources (registries.yaml): add its source there, or pass --source <url>"
    ), "{}", none.err);
    assert!(!env.root().join(".armadai/pack.lock").exists());
}

/// Two projects on `demo` 1.0.0.
fn two_projects() -> (Env, PathBuf) {
    let env = Env::new();
    env.release("1.0.0", &[], &[]);
    env.registries(&[&env.url()]);
    let second = env.other_project("project2");
    ok(&env.run(&["pack", "add", "demo"], &[]));
    ok(&env.run_in(&second, &["pack", "add", "demo"], &[]));
    (env, second)
}

#[test]
fn update_advances_the_lock_and_lists_other_projects() {
    let (env, second) = two_projects();
    let c3 = env.release("1.2.0", &[("marker2", "x")], &[]);
    let before = tree(&second);
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        env.text(".armadai/pack.lock")
            .contains("version: \"1.2.0\"\n")
    );
    assert!(
        env.text(".armadai/pack.lock")
            .contains(&format!("commit: {c3}"))
    );
    let lines: Vec<&str> = r.out.lines().collect();
    let n = lines.len();
    assert_eq!(
        lines[n - 3],
        format!(
            "Pack demo: 1.0.0 -> 1.2.0 ({}), .armadai/pack.lock updated",
            id12(&c3)
        )
    );
    assert_eq!(
        lines[n - 2],
        "Other projects referencing pack demo (not changed; run `armadai pack update` in each):"
    );
    let canon = std::fs::canonicalize(&second).unwrap();
    assert_eq!(lines[n - 1], format!("  {}", canon.display()));
    assert_eq!(tree(&second), before, "the other project is not touched");
}

#[test]
fn update_that_would_break_changes_nothing() {
    let (env, _second) = two_projects();
    put(
        &env.root(),
        ".armadai/agents/mine.md",
        "---\ndescription: mine\nskills: [s]\n---\nM\n",
    );
    env.release("1.2.0", &[], &["skills/s/SKILL.md"]);
    let before = tree(&env.root());
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack demo 1.2.0 would make the project invalid; nothing was changed"),
        "{}",
        r.err
    );
    assert!(r.err.contains("error["), "{}", r.err);
    assert_eq!(tree(&env.root()), before);
}

#[test]
fn update_never_touches_state() {
    let (env, _second) = two_projects();
    put(&env.root(), ".armadai/state/flow.json", "{\"a\":1}");
    put(&env.root(), ".armadai/state/sub/x", "x");
    env.release("1.2.0", &[], &[]);
    let before = tree(&env.root().join(".armadai/state"));
    ok(&env.run(&["pack", "update"], &[]));
    assert_eq!(tree(&env.root().join(".armadai/state")), before);
}

#[test]
fn update_with_an_unknown_version_names_it() {
    let (env, _second) = two_projects();
    let before = env.lock_bytes();
    let r = env.run(&["pack", "update", "9.9.9"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: pack demo 9.9.9 is outside the range ^1.0.0 of .armadai/project.yaml; nothing was changed: change pack.version there to move to it"),
        "{}",
        r.err
    );
    assert_eq!(env.lock_bytes(), before);
    // inside the range but nowhere in the cache
    let r = env.run(&["pack", "update", "1.5.0"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: no cached version of pack demo matches 1.5.0 (cached: 1.0.0): run `armadai pack sync`, or change pack.version in .armadai/project.yaml"),
        "{}",
        r.err
    );
    assert_eq!(env.lock_bytes(), before);
}

#[test]
fn update_with_nothing_new_says_so() {
    let (env, _second) = two_projects();
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    let lock = env.text(".armadai/pack.lock");
    let commit = lock
        .lines()
        .find_map(|l| l.trim().strip_prefix("commit: "))
        .unwrap();
    assert_eq!(
        r.out.lines().last().unwrap(),
        format!("Pack demo is up to date: 1.0.0 ({})", id12(commit))
    );
}

#[test]
fn an_overlay_never_reaches_the_other_project() {
    let (env, second) = two_projects();
    let snapshots = env.config().join("registry/packs");
    let before_snap = tree(&snapshots);
    let before_second = tree(&second);
    put(
        &env.root(),
        ".armadai/agents/a.md",
        "---\ndescription: overlaid\n---\nO\n",
    );
    ok(&env.run(&["link"], &[]));
    assert!(env.text(".claude/agents/a.md").contains("O"));
    assert_eq!(tree(&snapshots), before_snap);
    ok(&env.run_in(&second, &["link"], &[]));
    let agent = |t: &Tree| t[".claude/agents/a.md"].clone();
    assert_eq!(agent(&tree(&second)), agent(&before_second));
}

#[test]
fn add_without_a_matching_version_does_not_offer_to_edit_project_yaml() {
    let (env, ..) = released();
    let r = env.run(&["pack", "add", "demo@^9"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: no cached version of pack demo matches ^9 (cached: 1.0.0, 1.1.0): run `armadai pack sync`"),
        "{}",
        r.err
    );
    assert!(!env.root().join(".armadai").exists());
}

#[test]
fn update_outside_the_range_is_refused() {
    let (env, _second) = two_projects();
    env.release("2.0.0", &[], &[]);
    let before = tree(&env.root());
    let r = env.run(&["pack", "update", "2.0.0"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack demo 2.0.0 is outside the range ^1.0.0 of .armadai/project.yaml; nothing was changed: change pack.version there to move to it"),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root()), before);
}

/// A `standards:` entry of `.armadai/pack.lock`, as the writer prints it.
const STD_LOCK: &str = "standards:\n- pack: rust-std\n  source: https://example.com/rust-std.git\n  resolved:\n    version: \"2.0.1\"\n    tag: rust-std-v2.0.1\n    commit: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";

fn team_lock(url: &str, version: &str, commit: &str) -> String {
    format!(
        "format: 1\npack: demo\nsource: {url}\nresolved:\n  version: \"{version}\"\n  tag: demo-v{version}\n  commit: {commit}\n"
    )
}

#[test]
fn add_with_an_unreadable_lock_stops_instead_of_dropping_its_standards() {
    let (env, ..) = released();
    let bad = format!("format: 1\n{STD_LOCK}branch: main\n");
    put(&env.root(), ".armadai/pack.lock", &bad);
    let r = env.run(&["pack", "add", "demo@^1.0"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err
            .starts_with("Error: .armadai/pack.lock: unknown field `branch`"),
        "{}",
        r.err
    );
    assert_eq!(env.text(".armadai/pack.lock"), bad);
    assert!(!env.root().join(".armadai/project.yaml").exists());
}

#[test]
fn update_inside_the_range_by_exact_version_is_allowed() {
    let (env, _second) = two_projects();
    env.release("1.2.0", &[], &[]);
    env.release("1.3.0", &[], &[]);
    ok(&env.run(&["pack", "update", "1.2.0"], &[]));
    assert!(
        env.text(".armadai/pack.lock")
            .contains("version: \"1.2.0\"\n")
    );
}

/// The project already has an error the pack does not cause (`skills: [nope]`).
fn already_invalid() -> (Env, PathBuf) {
    let (env, second) = two_projects();
    put(
        &env.root(),
        ".armadai/agents/mine.md",
        "---\ndescription: mine\nskills: [nope]\n---\nM\n",
    );
    (env, second)
}

const ALREADY_INVALID: &str = "the project is already invalid: nothing was changed; fix the errors above, then run `armadai pack update` again";

#[test]
fn an_already_invalid_project_is_refused_without_blaming_the_new_version() {
    let (env, second) = already_invalid();
    env.release("1.2.0", &[], &[]);
    let before = tree(&env.root());
    let others = tree(&second);
    let referents = std::fs::read(env.config().join("pack-referents.yaml")).unwrap();
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(r.err_has(&format!("Error: {ALREADY_INVALID}")), "{}", r.err);
    assert!(
        !r.err.contains("would make the project invalid"),
        "{}",
        r.err
    );
    assert!(
        r.err.contains("error["),
        "its diagnostics are shown: {}",
        r.err
    );
    assert_eq!(tree(&env.root()), before, "lock and outputs untouched");
    assert_eq!(tree(&second), others);
    assert_eq!(
        std::fs::read(env.config().join("pack-referents.yaml")).unwrap(),
        referents
    );
}

#[test]
fn add_refuses_an_already_invalid_project_too() {
    let (env, ..) = released();
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\ntargets: [claude]\n",
    );
    put(
        &env.root(),
        ".armadai/agents/mine.md",
        "---\ndescription: mine\nskills: [nope]\n---\nM\n",
    );
    let before = tree(&env.root());
    let r = env.run(&["pack", "add", "demo"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: the project is already invalid: nothing was changed; fix the errors above, then run `armadai pack add demo` again"),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root()), before);
}

#[test]
fn add_goes_on_after_a_failing_source() {
    let (env, _c1, c2) = released();
    let bad = format!("file://{}/missing", env.dir.path().display());
    env.registries(&[&bad, &env.url()]);
    let r = env.run(&["pack", "add", "demo"], &[]);
    ok(&r);
    let warn = format!("  warn: failed to sync starter source {bad}: ");
    assert_eq!(
        r.err.lines().filter(|l| l.starts_with(&warn)).count(),
        1,
        "{}",
        r.err
    );
    assert!(env.text(".armadai/pack.lock").contains(&c2));
}

fn archive_path(env: &Env) -> String {
    archive_of(
        env,
        &[
            ("demo/pack.yaml", "name: demo\n"),
            (
                "demo/project.yaml",
                "schema_version: 1\ntargets: [claude]\n",
            ),
            ("demo/agents/a.md", "---\ndescription: d\n---\nA\n"),
        ],
    )
}

/// A `standards` pack `demo` in an archive, served by the same fake `curl`.
fn std_archive_path(env: &Env) -> String {
    archive_of(
        env,
        &[
            (
                "demo/pack.yaml",
                "format: 1\nname: demo\nkind: standards\ndescription: d\n",
            ),
            (
                "demo/skills/demo-rule/SKILL.md",
                "---\nname: demo-rule\ndescription: d\nmetadata:\n  armadai-slot: code-standards\n---\nrule\n",
            ),
        ],
    )
}

fn archive_of(env: &Env, files: &[(&str, &str)]) -> String {
    let src = env.dir.path().join("archive-src");
    put(&src, "armadai-packs.yaml", &index("1.0.0"));
    for (rel, text) in files {
        put(&src, rel, text);
    }
    let tgz = env.dir.path().join("packs.tar.gz");
    let made = Std::new("tar")
        .args([
            "czf",
            tgz.to_str().unwrap(),
            "-C",
            src.to_str().unwrap(),
            ".",
        ])
        .status()
        .unwrap();
    assert!(made.success());
    let bin = env.dir.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let curl = bin.join("curl");
    std::fs::write(
        &curl,
        format!(
            "#!/bin/sh\nwhile [ $# -gt 1 ]; do [ \"$1\" = -o ] && out=$2; shift; done\ncp '{}' \"$out\"\n",
            tgz.display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

#[test]
fn an_archive_source_shows_twelve_characters_of_the_digest() {
    let env = Env::new();
    let path = archive_path(&env);
    let url = "https://example.com/packs.tar.gz";
    env.registries(&[url]);

    let added = env.run(&["pack", "add", "demo"], &[("PATH", &path)]);
    ok(&added);
    let lock = env.text(".armadai/pack.lock");
    let hex = lock
        .lines()
        .find_map(|l| l.trim().strip_prefix("digest: sha256:"))
        .unwrap_or_else(|| panic!("no digest in {lock}"))
        .trim_matches('"')
        .to_string();
    let id = &hex[..12];
    assert_eq!(
        added.out.lines().last().unwrap(),
        format!(
            "Added pack demo 1.0.0 ({id}): .armadai/project.yaml (version: ^1.0.0) and .armadai/pack.lock"
        )
    );
    let again = env.run(&["pack", "update"], &[("PATH", &path)]);
    ok(&again);
    assert_eq!(
        again.out.lines().last().unwrap(),
        format!("Pack demo is up to date: 1.0.0 ({id})")
    );
    let status = env.run(&["pack", "status"], &[("PATH", &path)]);
    assert!(
        status
            .out
            .lines()
            .any(|l| l == format!("  locked:    1.0.0 ({id})")),
        "{}",
        status.out
    );
}

// ---- review of task 15 ----

#[test]
fn add_keeps_a_newline_terminated_project_yaml() {
    let (env, ..) = released();
    let before = "schema_version: 1\n# my own note\ntargets: [claude]\n";
    put(&env.root(), ".armadai/project.yaml", before);
    ok(&env.run(&["pack", "add", "demo"], &[]));
    assert_eq!(
        env.text(".armadai/project.yaml"),
        format!(
            "{before}pack:\n  name: demo\n  source: '{}'\n  version: '^1.1.0'\n",
            env.url()
        )
    );
}

#[test]
fn update_relinks_the_outputs_on_the_new_version() {
    let (env, _second) = two_projects();
    env.release(
        "1.2.0",
        &[("agents/a.md", "---\ndescription: from the pack\n---\nNEW\n")],
        &[],
    );
    ok(&env.run(&["pack", "update"], &[]));
    assert_eq!(
        env.text(".claude/agents/a.md"),
        "---\nname: a\ndescription: from the pack\n---\nNEW\n"
    );
}

#[test]
fn add_names_the_pack_the_project_already_references() {
    let (env, ..) = released();
    ok(&env.run(&["pack", "add", "demo"], &[]));
    let r = env.run(&["pack", "add", "other"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has(
            "Error: .armadai/project.yaml already references pack demo: use `armadai pack update`"
        ),
        "{}",
        r.err
    );
}

const SECRET_URL: &str = "https://user:S3CRETTOK@example.com/packs.tar.gz?sig=S3CRETSIG";
const MASKED_URL: &str = "https://***@example.com/packs.tar.gz?***";

fn secret_in(dir: &Path) -> Vec<String> {
    tree(dir)
        .into_iter()
        .filter(|(_, b)| String::from_utf8_lossy(b).contains("S3CRET"))
        .map(|(p, _)| p)
        .collect()
}

#[test]
fn a_source_with_credentials_is_written_masked_and_still_found() {
    let env = Env::new();
    let path = archive_path(&env);
    env.registries(&[SECRET_URL]);
    let envs = [("PATH", path.as_str())];
    let added = env.run(&["pack", "add", "demo"], &envs);
    ok(&added);
    assert_eq!(
        env.text(".armadai/project.yaml"),
        format!(
            "schema_version: 1\npack:\n  name: demo\n  source: '{MASKED_URL}'\n  version: '^1.0.0'\n"
        )
    );
    assert!(
        env.text(".armadai/pack.lock")
            .contains(&format!("source: {MASKED_URL}\n"))
    );
    assert_eq!(
        secret_in(&env.root().join(".armadai")),
        Vec::<String>::new()
    );
    assert_eq!(
        secret_in(&env.config()).len(),
        1,
        "only registries.yaml keeps it"
    );
    // the masked form is matched to the user's entry to sync, link and show
    ok(&env.run(&["pack", "update"], &envs));
    ok(&env.run(&["link"], &envs));
    let status = env.run(&["pack", "status"], &envs);
    assert!(
        status
            .out
            .lines()
            .any(|l| l == "  in cache:  1.0.0 matches the range (newest: 1.0.0)"),
        "{}",
        status.out
    );
    assert_eq!(
        secret_in(&env.root().join(".armadai")),
        Vec::<String>::new()
    );
    for r in [&added, &status] {
        assert!(!format!("{}{}", r.out, r.err).contains("S3CRET"));
    }
}

#[test]
fn a_masked_source_that_matches_no_entry_or_several_says_so() {
    let env = Env::new();
    let path = archive_path(&env);
    env.registries(&[SECRET_URL]);
    let envs = [("PATH", path.as_str())];
    ok(&env.run(&["pack", "add", "demo"], &envs));
    let none = format!(
        "Error: the source {MASKED_URL} matches none of your sources (registries.yaml): add it there, with its credentials"
    );
    env.registries(&[]);
    for args in [&["link"][..], &["pack", "update"][..]] {
        let r = env.run(args, &envs);
        assert_ne!(r.code, Some(0), "{args:?}");
        assert!(r.err_has(&none), "{args:?}: {}", r.err);
    }
    let sync = env.run(&["pack", "sync"], &envs);
    assert_ne!(sync.code, Some(0), "{}{}", sync.out, sync.err);
    assert!(
        sync.err_has(&format!("  warn: {}", none.trim_start_matches("Error: "))),
        "{}",
        sync.err
    );
    let other = "https://user:OTHERTOK@example.com/packs.tar.gz?sig=OTHERSIG";
    env.registries(&[SECRET_URL, other]);
    let several = format!(
        "Error: the source {MASKED_URL} matches 2 entries of your registries.yaml, which differ only by their credentials: keep one"
    );
    for args in [&["link"][..], &["pack", "update"][..]] {
        let r = env.run(args, &envs);
        assert_ne!(r.code, Some(0), "{args:?}");
        assert!(r.err_has(&several), "{args:?}: {}", r.err);
    }
}

fn seed_versions(env: &Env, url: &str, body: &str) {
    let p = env.versions_path(url);
    put(p.parent().unwrap(), "versions.yaml", body);
}

#[test]
fn add_in_several_sources_lists_them_masked() {
    let env = Env::new();
    let (a, b) = (
        "https://u:TOK1@example.com/a.git",
        "https://u:TOK2@example.com/b.git",
    );
    let body = "format: 1\npacks:\n  demo:\n    path: demo\n    versions:\n      - { version: 1.0.0, tag: demo-v1.0.0, commit: '1111111111111111111111111111111111111111' }\n";
    seed_versions(&env, a, body);
    seed_versions(&env, b, body);
    env.registries(&[a, b]);
    let (path, _) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "add", "demo"], &[("PATH", &path)]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: pack demo is in several of your sources (https://***@example.com/a.git, https://***@example.com/b.git): pass --source <url>"),
        "{}",
        r.err
    );
    assert!(!r.err.contains("TOK"), "{}", r.err);
}

#[test]
fn add_with_nothing_cached_says_none() {
    let env = Env::new();
    let url = "https://example.com/empty.git";
    seed_versions(
        &env,
        url,
        "format: 1\npacks:\n  demo:\n    path: demo\n    versions: []\n",
    );
    env.registries(&[url]);
    let (path, _) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "add", "demo"], &[("PATH", &path)]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: no cached version of pack demo matches latest (cached: none): run `armadai pack sync`"),
        "{}",
        r.err
    );
}

#[test]
fn update_without_a_lock_says_none_as_the_old_version() {
    let (env, ..) = released();
    ok(&env.run(&["pack", "add", "demo"], &[]));
    std::fs::remove_file(env.root().join(".armadai/pack.lock")).unwrap();
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    let lock = env.text(".armadai/pack.lock");
    let commit = lock
        .lines()
        .find_map(|l| l.trim().strip_prefix("commit: "))
        .unwrap();
    assert_eq!(
        r.out
            .lines()
            .filter(|l| l.starts_with("Pack demo"))
            .collect::<Vec<_>>(),
        [format!(
            "Pack demo: (none) -> 1.1.0 ({}), .armadai/pack.lock updated",
            id12(commit)
        )]
    );
}

#[test]
fn update_of_a_project_without_a_pack_says_how_to_get_one() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err_has("Error: this project references no pack and records no installed pack: use `armadai pack add <name>` or `armadai init --pack <name>`"),
        "{}",
        r.err
    );
}

#[test]
fn update_lists_a_missing_and_a_departed_referent() {
    let (env, second) = two_projects();
    let third = env.other_project("project3");
    ok(&env.run_in(&third, &["pack", "add", "demo"], &[]));
    let second_canon = std::fs::canonicalize(&second).unwrap();
    let third_canon = std::fs::canonicalize(&third).unwrap();
    std::fs::remove_dir_all(&second).unwrap();
    put(&third, ".armadai/project.yaml", "schema_version: 1\n");
    env.release("1.2.0", &[], &[]);
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    let lines: Vec<&str> = r.out.lines().collect();
    let n = lines.len();
    assert_eq!(
        lines[n - 2..],
        [
            format!("  {} (missing)", second_canon.display()),
            format!("  {} (no longer references demo)", third_canon.display()),
        ]
    );
}

#[test]
fn add_in_a_legacy_project_is_refused_and_writes_nothing() {
    let (env, ..) = released();
    put(&env.root(), "armadai.yaml", "agents: []\n");
    let r = env.run(&["pack", "add", "demo"], &[]);
    assert_ne!(r.code, Some(0));
    assert!(
        r.err.lines().any(|l| l.starts_with("Error: ")
            && l.ends_with(" uses the legacy format, run `armadai migrate`")),
        "{}",
        r.err
    );
    assert!(!env.root().join(".armadai").exists());
}

const NOT_APPLIED: &str = "pack demo 1.2.0 was not applied: link failed, so .armadai/pack.lock, the referent record and the files link had written are back as they were";

#[test]
fn a_failing_link_puts_the_old_lock_back() {
    let (env, _second) = two_projects();
    env.release(
        "1.2.0",
        &[
            ("agents/a.md", "---\ndescription: from the pack\n---\nNEW\n"),
            ("agents/9.md", &agent("NINE")),
        ],
        &[],
    );
    let out = env.root().join(".claude/agents/a.md");
    let original = std::fs::read(&out).unwrap();
    std::fs::remove_file(&out).unwrap();
    std::fs::create_dir(&out).unwrap();
    let before = tree(&env.root().join(".armadai"));
    let claude = tree(&env.root().join(".claude"));
    // as after a clone: the project is on the pack, the record does not know it yet
    std::fs::remove_file(env.config().join("pack-referents.yaml")).unwrap();
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(r.err_has(NOT_APPLIED), "{}", r.err);
    assert!(!r.out.contains(".armadai/pack.lock updated"), "{}", r.out);
    assert_eq!(tree(&env.root().join(".armadai")), before);
    assert_eq!(tree(&env.root().join(".claude")), claude);
    assert!(!env.config().join("pack-referents.yaml").exists());
    no_stale_edit_after(&env, &out, &original);
}

/// The way out of the failure: the file back, and the next `link` finds nothing edited.
fn no_stale_edit_after(env: &Env, out: &Path, original: &[u8]) {
    std::fs::remove_dir(out).unwrap();
    std::fs::write(out, original).unwrap();
    let r = env.run(&["link"], &[]);
    ok(&r);
    assert!(
        !(r.out.to_string() + &r.err).contains("edited since the last link"),
        "{}{}",
        r.out,
        r.err
    );
}

#[test]
fn a_failing_link_undoes_an_add() {
    let (env, ..) = released();
    let out = env.root().join(".claude/agents/a.md");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(env.root().join(".claude/mine.md"), "mine").unwrap();
    let claude = tree(&env.root().join(".claude"));
    let r = env.run(&["pack", "add", "demo"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert_eq!(tree(&env.root().join(".claude")), claude);
    assert!(
        r.err_has("pack demo 1.1.0 was not applied: link failed, so .armadai/pack.lock, the referent record and the files link had written are back as they were"),
        "{}",
        r.err
    );
    for f in [".armadai/project.yaml", ".armadai/pack.lock"] {
        assert!(!env.root().join(f).exists(), "{f}");
    }
    assert!(!env.config().join("pack-referents.yaml").exists());
}

#[test]
fn an_ssh_source_has_no_secret_and_is_written_as_it_is() {
    const SSH: &str = "git@example.com:org/packs.git";
    let (env, ..) = released();
    env.registries(&[SSH]);
    // the clone of the ssh URL reads the local origin instead
    let body = format!(
        "[ \"$GIT_CONFIG_KEY_0\" = 'url.{SSH}.insteadOf' ] && export GIT_CONFIG_KEY_0='url.{0}.insteadOf'\nn=$#; i=0\nwhile [ $i -lt $n ]; do a=$1; shift; [ \"$a\" = '{SSH}' ] && a='{0}'; set -- \"$@\" \"$a\"; i=$((i+1)); done\nexec \"$REAL\" \"$@\"",
        env.url()
    );
    let path = fake_git(env.dir.path(), &body);
    let envs = [("PATH", path.as_str())];
    ok(&env.run(&["pack", "add", "demo"], &envs));
    assert_eq!(
        env.text(".armadai/project.yaml"),
        format!("schema_version: 1\npack:\n  name: demo\n  source: '{SSH}'\n  version: '^1.1.0'\n")
    );
    assert!(
        env.text(".armadai/pack.lock")
            .contains(&format!("source: {SSH}\n"))
    );
    // not in registries.yaml any more: the project's own source is still synced, and read
    env.registries(&[]);
    let sync = env.run(&["pack", "sync"], &envs);
    ok(&sync);
    assert!(!sync.err.contains("matches none"), "{}", sync.err);
    // a source with no secret is shown as it is written
    assert_eq!(sync.out, format!("Synced {SSH}: 1 pack(s), 2 version(s)\n"));
    assert!(
        sync.err_has(&format!(
            "note: {SSH} comes from .armadai/project.yaml (pack demo), not from your registries.yaml"
        )),
        "{}",
        sync.err
    );
    let status = env.run(&["pack", "status"], &envs);
    assert!(
        status
            .out
            .lines()
            .any(|l| l == format!("  source:    {SSH}")),
        "{}",
        status.out
    );
    ok(&env.run(&["link"], &envs));
}

// --- copy mode: `init --pack` records its origin, `pack update` replaces what is unchanged ---

const NATIVE: &str = "name: demo\ndescription: d\nformat: 1\n";

impl Env {
    /// `demo` at `version` as a native pack of the origin (`format: 1`).
    fn native(&self, version: &str, extra: &[(&str, &str)], gone: &[&str]) -> String {
        let mut all = vec![("pack.yaml", NATIVE)];
        all.extend_from_slice(extra);
        self.release(version, &all, gone)
    }

    /// A project that installed `demo` 1.0.0 by copy, from the origin.
    fn copied(&self, extra: &[(&str, &str)]) {
        self.native("1.0.0", extra, &[]);
        self.registries(&[&self.url()]);
        ok(&self.run(&["init", "--pack", "demo", "--no-link"], &[]));
    }
}

fn agent(body: &str) -> String {
    format!("---\ndescription: d\n---\n{body}\n")
}

fn sha(bytes: &[u8]) -> String {
    use sha2::Digest;
    let hex: String = sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

fn record(env: &Env) -> serde_json::Value {
    armadai_model::yaml::from_str_manifest(&env.text(".armadai/link-manifest.yaml")).unwrap()
}

#[test]
fn update_replaces_unchanged_and_keeps_edited() {
    let env = Env::new();
    env.copied(&[]);
    let mine = agent("MINE");
    put(&env.root(), ".armadai/agents/a.md", &mine);
    let c2 = env.native(
        "1.1.0",
        &[
            ("agents/a.md", &agent("A2")),
            ("agents/b.md", &agent("B")),
            (
                "skills/s/SKILL.md",
                "---\nname: s\ndescription: d\n---\nS2\n",
            ),
        ],
        &[],
    );
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.out_has("  updated .armadai/skills/s/SKILL.md"),
        "{}",
        r.out
    );
    assert!(r.out_has("  added .armadai/agents/b.md"), "{}", r.out);
    assert!(
        r.err_has("  warn: .armadai/agents/a.md was edited since the pack installed it: kept, the pack's new version is not applied"),
        "{}",
        r.err
    );
    assert_eq!(env.text(".armadai/agents/a.md"), mine);
    assert_eq!(env.text(".armadai/agents/b.md"), agent("B"));
    assert_eq!(
        env.text(".armadai/skills/s/SKILL.md"),
        "---\nname: s\ndescription: d\n---\nS2\n"
    );
    let summary: Vec<&str> = r
        .out
        .lines()
        .filter(|l| l.starts_with("Pack demo"))
        .collect();
    assert_eq!(
        summary,
        [format!("Pack demo: 1.0.0 -> 1.1.0 ({})", id12(&c2))]
    );
    // the edited file stays "edited" for the next update, the others are the pack's now
    let rec = record(&env);
    let files = &rec["packs"]["demo"]["files"];
    assert_eq!(files["agents/b.md"], sha(agent("B").as_bytes()));
    assert_eq!(
        files["agents/a.md"],
        sha(b"---\ndescription: from the pack\n---\nA\n")
    );
    assert_eq!(rec["packs"]["demo"]["version"], "1.1.0");
}

#[test]
fn update_merges_project_yaml() {
    let env = Env::new();
    env.copied(&[(
        "project.yaml",
        "schema_version: 1\ntargets: [claude]\npolicy:\n  free_agents: [Explore]\n",
    )]);
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\ntargets: [claude]\npolicy:\n  free_agents: [Explore, Plan]\n",
    );
    env.native(
        "1.1.0",
        &[(
            "project.yaml",
            "schema_version: 1\ntargets: [claude]\npolicy:\n  free_agents: [Explore, general-purpose]\n",
        )],
        &[],
    );
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.out_has("  merged .armadai/project.yaml (your keys kept, the pack's added)"),
        "{}",
        r.out
    );
    // the inline list and the order are the user's, the merge writes the canonical form
    assert!(r.err_has(CANONICAL_WARN), "{}", r.err);
    let merged =
        armadai_model::yaml::from_str_manifest(&env.text(".armadai/project.yaml")).unwrap();
    assert_eq!(
        merged["policy"]["free_agents"],
        serde_json::json!(["Explore", "general-purpose", "Plan"])
    );
}

#[test]
fn update_replaces_an_unchanged_project_yaml() {
    let env = Env::new();
    env.copied(&[]);
    let theirs = "schema_version: 1\ntargets: [claude, opencode]\n";
    env.native("1.1.0", &[("project.yaml", theirs)], &[]);
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(r.out_has("  updated .armadai/project.yaml"), "{}", r.out);
    assert_eq!(env.text(".armadai/project.yaml"), theirs);
}

#[test]
fn update_after_a_fresh_clone_refuses() {
    let env = Env::new();
    env.copied(&[]);
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    std::fs::remove_file(env.root().join(".armadai/link-manifest.yaml")).unwrap();
    let before = tree(&env.root());
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: the origin of this project's pack is unknown here (.armadai/link-manifest.yaml has no packs: section, as after a fresh clone): pack update guesses nothing, nothing was changed"),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root()), before);
}

#[test]
fn update_removes_a_dropped_file_and_its_output() {
    let env = Env::new();
    env.native(
        "1.0.0",
        &[
            ("agents/old.md", &agent("OLD")),
            (
                "skills/gone/SKILL.md",
                "---\nname: gone\ndescription: d\n---\nG\n",
            ),
        ],
        &[],
    );
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--link"], &[]));
    assert!(env.root().join(".claude/agents/old.md").is_file());
    env.native("1.1.0", &[], &["agents/old.md", "skills/gone/SKILL.md"]);
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        !env.root().join(".armadai/skills/gone").exists(),
        "an emptied folder is removed"
    );
    assert!(
        r.out_has("  removed .armadai/agents/old.md (no longer in the pack)"),
        "{}",
        r.out
    );
    assert!(!env.root().join(".armadai/agents/old.md").exists());
    assert!(
        !env.root().join(".claude/agents/old.md").exists(),
        "{}",
        r.out
    );
}

#[test]
fn update_says_what_it_keeps() {
    let env = Env::new();
    env.copied(&[("agents/old.md", &agent("OLD"))]);
    std::fs::remove_file(env.root().join(".armadai/agents/a.md")).unwrap();
    put(&env.root(), ".armadai/agents/old.md", &agent("MINE"));
    env.native(
        "1.1.0",
        &[("agents/a.md", &agent("A2"))],
        &["agents/old.md"],
    );
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.err_has("  warn: .armadai/agents/a.md was removed by hand: not added back"),
        "{}",
        r.err
    );
    assert!(
        r.err_has("  warn: .armadai/agents/old.md is no longer in the pack but was edited: kept"),
        "{}",
        r.err
    );
    assert!(!env.root().join(".armadai/agents/a.md").exists());
    assert_eq!(env.text(".armadai/agents/old.md"), agent("MINE"));
}

#[test]
fn update_twice_is_up_to_date() {
    let env = Env::new();
    env.copied(&[]);
    let c2 = env.native("1.1.0", &[], &[]);
    ok(&env.run(&["pack", "update"], &[]));
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.out_has(&format!("Pack demo is up to date: 1.1.0 ({})", id12(&c2))),
        "{}",
        r.out
    );
}

#[test]
fn a_copy_update_that_would_break_changes_nothing() {
    let env = Env::new();
    env.copied(&[]);
    put(
        &env.root(),
        ".armadai/agents/mine.md",
        "---\ndescription: mine\nskills: [s]\n---\nM\n",
    );
    env.native(
        "1.1.0",
        &[("agents/b.md", &agent("B"))],
        &["skills/s/SKILL.md"],
    );
    let before = tree(&env.root());
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack demo 1.1.0 would make the project invalid; nothing was changed"),
        "{}",
        r.err
    );
    assert!(r.err.contains("error["), "{}", r.err);
    assert_eq!(tree(&env.root()), before);
}

#[test]
fn a_copy_update_on_an_invalid_project_blames_nobody() {
    let env = Env::new();
    env.copied(&[]);
    put(
        &env.root(),
        ".armadai/agents/mine.md",
        "---\ndescription: mine\nskills: [nope]\n---\nM\n",
    );
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let before = tree(&env.root());
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: the project is already invalid: nothing was changed; fix the errors above, then run `armadai pack update` again"),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root()), before);
}

#[test]
fn a_copy_update_never_touches_state() {
    let env = Env::new();
    env.copied(&[]);
    put(&env.root(), ".armadai/state/flow.json", "{\"a\":1}");
    put(&env.root(), ".armadai/state/sub/x", "x");
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let before = tree(&env.root().join(".armadai/state"));
    ok(&env.run(&["pack", "update"], &[]));
    assert_eq!(tree(&env.root().join(".armadai/state")), before);
}

#[test]
fn init_pack_records_its_origin() {
    let env = Env::new();
    env.copied(&[]);
    let rec = record(&env);
    let demo = &rec["packs"]["demo"];
    assert_eq!(demo["source"], env.url());
    assert_eq!(demo["version"], "1.0.0");
    assert_eq!(demo["id"], env.head(), "{demo}");
    assert_eq!(
        demo["files"]["agents/a.md"],
        sha(b"---\ndescription: from the pack\n---\nA\n")
    );
    assert_eq!(
        demo["files"]["project.yaml"],
        sha(b"schema_version: 1\ntargets: [claude]\n")
    );
    let n = demo["files"].as_object().unwrap().len();
    assert_eq!(n, 3, "{demo}"); // project.yaml, agents/a.md, skills/s/SKILL.md
}

#[test]
fn init_pack_from_a_folder_records_the_folder_and_not_a_kept_file() {
    let env = Env::new();
    let dir = env.dir.path().join("mypack");
    put(&dir, "pack.yaml", NATIVE);
    put(&dir, "agents/a.md", &agent("PACK-A"));
    put(&dir, "agents/b.md", &agent("PACK-B"));
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\ntargets: [claude]\n",
    );
    put(&env.root(), ".armadai/agents/a.md", &agent("MINE"));
    let r = env.run(
        &[
            "init",
            "--pack",
            dir.to_str().unwrap(),
            "--force",
            "--no-link",
        ],
        &[],
    );
    ok(&r);
    let rec = record(&env);
    let demo = &rec["packs"]["demo"];
    assert_eq!(
        demo["source"],
        std::fs::canonicalize(&dir).unwrap().to_str().unwrap()
    );
    assert!(demo.get("version").is_none(), "{demo}");
    assert!(
        demo["id"].as_str().unwrap().starts_with("sha256:"),
        "{demo}"
    );
    let files = demo["files"].as_object().unwrap();
    assert_eq!(
        files.keys().map(String::as_str).collect::<Vec<_>>(),
        ["agents/b.md"]
    );
    assert_eq!(files["agents/b.md"], sha(agent("PACK-B").as_bytes()));
}

#[test]
fn a_pack_installed_from_a_folder_updates_from_the_folder() {
    let env = Env::new();
    let dir = env.dir.path().join("mypack");
    put(&dir, "pack.yaml", NATIVE);
    put(&dir, "agents/a.md", &agent("A1"));
    ok(&env.run(&["init", "--pack", dir.to_str().unwrap(), "--no-link"], &[]));
    put(&dir, "agents/a.md", &agent("A2"));
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(r.out_has("  updated .armadai/agents/a.md"), "{}", r.out);
    assert_eq!(env.text(".armadai/agents/a.md"), agent("A2"));
    assert!(
        r.out
            .lines()
            .any(|l| l.starts_with("Pack demo: (no version) -> (no version) (")),
        "{}",
        r.out
    );
    // nothing new: up to date, by content
    let again = env.run(&["pack", "update"], &[]);
    ok(&again);
    assert!(
        again
            .out
            .lines()
            .any(|l| l.starts_with("Pack demo is up to date: (no version) (")),
        "{}",
        again.out
    );
}

#[test]
fn the_origin_of_a_copy_survives_link_and_unlink() {
    let env = Env::new();
    env.native("1.0.0", &[], &[]);
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--link"], &[]));
    let rec = record(&env);
    assert!(rec["targets"]["claude"].is_object(), "{rec}");
    assert!(rec["packs"]["demo"].is_object(), "{rec}");
    ok(&env.run(&["unlink"], &[]));
    let after = record(&env);
    assert_eq!(after["packs"], rec["packs"]);
    assert!(
        after
            .get("targets")
            .is_none_or(|t| t.as_object().is_some_and(|o| o.is_empty())),
        "{after}"
    );
    let c2 = env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.out
            .lines()
            .any(|l| l == format!("Pack demo: 1.0.0 -> 1.1.0 ({})", id12(&c2))),
        "{}",
        r.out
    );
}

#[test]
fn a_merge_with_nothing_to_add_leaves_the_file_as_written() {
    let env = Env::new();
    env.copied(&[]);
    let mine = "# my team\nschema_version: 1\ntargets: [claude]\n";
    put(&env.root(), ".armadai/project.yaml", mine);
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert_eq!(env.text(".armadai/project.yaml"), mine);
    assert!(!r.out.contains("merged"), "{}", r.out);
}

#[cfg(unix)]
#[test]
fn a_copy_update_never_writes_through_a_symbolic_link() {
    let env = Env::new();
    env.copied(&[]);
    let target = env.dir.path().join("elsewhere.md");
    std::fs::write(&target, agent("OUTSIDE")).unwrap();
    let link = env.root().join(".armadai/agents/a.md");
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    env.native("1.1.0", &[("agents/a.md", &agent("A2"))], &[]);
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has(&format!(
            "Error: {} is a symbolic link; it is not written through",
            std::fs::canonicalize(env.root())
                .unwrap()
                .join(".armadai/agents/a.md")
                .display()
        )),
        "{}",
        r.err
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), agent("OUTSIDE"));
}

const NOT_APPLIED_COPY: &str = "pack demo 1.1.0 was not applied: link failed, so the files of .armadai/, the record of the pack and the files link had written are back as they were";

#[test]
fn a_failing_link_puts_a_copy_update_back() {
    let env = Env::new();
    env.native("1.0.0", &[("agents/9.md", &agent("NINE0"))], &[]);
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--link"], &[]));
    env.native(
        "1.1.0",
        &[
            ("agents/a.md", &agent("NEW")),
            ("agents/9.md", &agent("NINE")),
        ],
        &[],
    );
    let out = env.root().join(".claude/agents/a.md");
    let original = std::fs::read(&out).unwrap();
    std::fs::remove_file(&out).unwrap();
    std::fs::create_dir(&out).unwrap();
    let armadai = tree(&env.root().join(".armadai"));
    let claude = tree(&env.root().join(".claude"));
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(r.err_has(NOT_APPLIED_COPY), "{}", r.err);
    assert_eq!(tree(&env.root().join(".armadai")), armadai);
    assert_eq!(tree(&env.root().join(".claude")), claude);
    no_stale_edit_after(&env, &out, &original);
}

const CANONICAL_WARN: &str = "  warn: .armadai/project.yaml was rewritten in canonical form: its comments, key order and inline forms are not kept";

#[test]
fn a_merge_warns_when_it_drops_comments() {
    let env = Env::new();
    env.copied(&[]);
    put(
        &env.root(),
        ".armadai/project.yaml",
        "# my team\nschema_version: 1\ntargets: [claude]\npolicy:\n  free_agents: [Explore]\n",
    );
    env.native(
        "1.1.0",
        &[(
            "project.yaml",
            "schema_version: 1\ntargets: [claude]\npolicy:\n  free_agents: [Explore, Plan]\n",
        )],
        &[],
    );
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(r.err_has(CANONICAL_WARN), "{}", r.err);
    assert!(!env.text(".armadai/project.yaml").contains("# my team"));
}

#[test]
fn a_merge_of_a_canonical_file_says_nothing() {
    let env = Env::new();
    env.copied(&[]);
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\ntargets:\n- claude\npolicy:\n  free_agents:\n  - Explore\n",
    );
    env.native(
        "1.1.0",
        &[(
            "project.yaml",
            "schema_version: 1\ntargets: [claude]\npolicy:\n  free_agents: [Explore, Plan]\n",
        )],
        &[],
    );
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.out_has("  merged .armadai/project.yaml (your keys kept, the pack's added)"),
        "{}",
        r.out
    );
    assert!(!r.err.contains("canonical form"), "{}", r.err);
}

#[test]
fn a_vanished_source_folder_is_named() {
    let env = Env::new();
    let dir = env.dir.path().join("mypack");
    put(&dir, "pack.yaml", NATIVE);
    put(&dir, "agents/a.md", &agent("A1"));
    ok(&env.run(&["init", "--pack", dir.to_str().unwrap(), "--no-link"], &[]));
    let real = std::fs::canonicalize(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let before = tree(&env.root());
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has(&format!(
            "Error: pack demo was installed from the folder {}, which is no longer there: nothing was changed",
            real.display()
        )),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root()), before);
}

#[test]
fn a_folder_with_dot_dot_is_recorded_without_it() {
    let env = Env::new();
    let dir = env.dir.path().join("mypack");
    put(&dir, "pack.yaml", NATIVE);
    put(&dir, "agents/a.md", &agent("A1"));
    let odd = format!("{}/../mypack", env.root().display());
    ok(&env.run(&["init", "--pack", &odd, "--no-link"], &[]));
    let rec = record(&env);
    assert_eq!(
        rec["packs"]["demo"]["source"],
        std::fs::canonicalize(&dir).unwrap().to_str().unwrap()
    );
}

#[test]
fn a_file_the_pack_never_installed_is_not_called_edited() {
    let env = Env::new();
    let dir = env.dir.path().join("mypack");
    put(&dir, "pack.yaml", NATIVE);
    put(&dir, "agents/a.md", &agent("A1"));
    put(&dir, "agents/b.md", &agent("B1"));
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\ntargets: [claude]\n",
    );
    put(&env.root(), ".armadai/agents/a.md", &agent("MINE"));
    ok(&env.run(
        &[
            "init",
            "--pack",
            dir.to_str().unwrap(),
            "--force",
            "--no-link",
        ],
        &[],
    ));
    put(&dir, "agents/a.md", &agent("A2"));
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.err_has("  warn: .armadai/agents/a.md exists and was not installed by the pack: kept, the pack's version is not applied"),
        "{}",
        r.err
    );
    assert!(!r.err.contains("edited since"), "{}", r.err);
    assert_eq!(env.text(".armadai/agents/a.md"), agent("MINE"));
}

/// A heavy folder of someone else's (Claude Code worktrees hold whole `target/` trees) is
/// never read by an update, whether it changes anything or not.
#[cfg(unix)]
#[test]
fn an_update_never_reads_a_worktree_under_claude() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    env.native("1.0.0", &[], &[]);
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--link"], &[]));
    let wt = env.root().join(".claude/worktrees/w");
    put(&wt, "target/debug/big.rlib", "x");
    std::fs::set_permissions(&wt, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&wt).is_ok() {
        return; // root reads everything: the measure means nothing
    }
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let changed = env.run(&["pack", "update"], &[]);
    let same = env.run(&["pack", "update"], &[]);
    std::fs::set_permissions(&wt, std::fs::Permissions::from_mode(0o755)).unwrap();
    ok(&changed);
    ok(&same);
    assert!(same.out_has(&format!(
        "Pack demo is up to date: 1.1.0 ({})",
        id12(&env.head())
    )));
}

#[test]
fn a_failing_link_brings_back_the_output_it_removed() {
    let env = Env::new();
    env.native("1.0.0", &[("agents/old.md", &agent("OLD"))], &[]);
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--link"], &[]));
    let old = env.root().join(".claude/agents/old.md");
    let compiled = std::fs::read(&old).unwrap();
    // 1.1.0 drops old.md (its output goes stale and link removes it) and changes a.md,
    // whose output cannot be written
    env.native(
        "1.1.0",
        &[("agents/a.md", &agent("NEW"))],
        &["agents/old.md"],
    );
    let a = env.root().join(".claude/agents/a.md");
    std::fs::remove_file(&a).unwrap();
    std::fs::create_dir(&a).unwrap();
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(r.err_has(NOT_APPLIED_COPY), "{}", r.err);
    assert_eq!(std::fs::read(&old).unwrap(), compiled);
}

/// A manifest tracked by git is never written: `pack update` of a copied pack refuses before
/// applying anything, and does not claim to put a record back (#599).
/// Mutation: remove the early `ensure_writable` of `update_in`.
#[test]
fn update_of_a_copied_pack_refuses_before_writing_when_the_manifest_is_tracked() {
    let env = Env::new();
    env.copied(&[]);
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    git(&env.root(), &["init", "-q"]);
    git(&env.root(), &["add", "-f", ".armadai/link-manifest.yaml"]);
    let before = tree(&env.root().join(".armadai"));
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err
            .lines()
            .any(|l| l.contains("the link manifest is tracked by git and is not written")),
        "{}",
        r.err
    );
    assert!(!r.err.contains("could not put the record"), "{}", r.err);
    assert_eq!(tree(&env.root().join(".armadai")), before);
}

#[test]
fn update_refuses_several_copied_packs() {
    let env = Env::new();
    env.copied(&[]);
    put(
        &env.root(),
        ".armadai/link-manifest.yaml",
        &format!(
            "version: 1\npacks:\n  demo: {{ source: '{URL}', version: 1.0.0 }}\n  other: {{ source: '{URL}', version: 1.0.0 }}\n"
        ),
    );
    let before = tree(&env.root().join(".armadai"));
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: several packs were installed by copy in this project: pack update takes one; nothing was changed"),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root().join(".armadai")), before);
}

#[test]
fn status_classifies_like_update() {
    let env = Env::new();
    let empty = env.other_project("empty");
    put(&empty, ".armadai/project.yaml", "schema_version: 1\n");
    let held = env.other_project("held");
    put(&held, ".armadai/project.yaml", "schema_version: 1\n");
    put(&held, ".armadai/agents/a.md", &agent("A"));
    for (dir, line) in [
        (
            &empty,
            "this project references no pack and records no installed pack: use `armadai pack add <name>` or `armadai init --pack <name>`",
        ),
        (
            &held,
            "the origin of this project's pack is unknown here (.armadai/link-manifest.yaml has no packs: section, as after a fresh clone): pack update guesses nothing, nothing was changed",
        ),
    ] {
        let status = env.run_in(dir, &["pack", "status"], &[]);
        assert_eq!(status.out, format!("{line}\n"), "{}", status.err);
        let update = env.run_in(dir, &["pack", "update"], &[]);
        assert_ne!(update.code, Some(0));
        assert!(update.err_has(&format!("Error: {line}")), "{}", update.err);
    }
}

#[test]
fn a_badly_named_pack_is_left_out() {
    let env = Env::new();
    put(&env.origin(), "Demo_Pack/pack.yaml", "name: Demo_Pack\n");
    put(&env.origin(), "demo/pack.yaml", "name: demo\n");
    git(&env.origin(), &["add", "-A"]);
    git(&env.origin(), &["commit", "-qm", "two packs"]);
    env.registries(&[&env.url()]);
    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(
        r.err_has("  warn: pack Demo_Pack has an invalid name or version id: Demo_Pack"),
        "{}",
        r.err
    );
    let text = std::fs::read_to_string(env.versions_path(&env.url())).unwrap();
    let keys: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
        .collect();
    assert_eq!(keys, ["  demo:"], "{text}");
    assert!(!text.contains("Demo_Pack"), "{text}");
}

#[test]
fn init_pack_from_git_records_the_commit() {
    let env = Env::new();
    env.copied(&[]);
    let id = record(&env)["packs"]["demo"]["id"].clone();
    assert_eq!(id, env.head());
    assert_eq!(id.as_str().unwrap().len(), 40);
}

#[test]
fn init_pack_from_git_installs_the_commit_of_the_tag() {
    let env = Env::new();
    let c1 = env.native("1.0.0", &[], &[]);
    // the head moves on, the index still says 1.0.0
    put(&env.origin(), "demo/agents/a.md", &agent("CHANGED"));
    git(&env.origin(), &["add", "-A"]);
    git(&env.origin(), &["commit", "-qm", "later"]);
    assert_ne!(env.head(), c1);
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--no-link"], &[]));
    assert_eq!(record(&env)["packs"]["demo"]["id"], c1);
    assert_eq!(
        env.text(".armadai/agents/a.md"),
        "---\ndescription: from the pack\n---\nA\n"
    );
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(
        r.out_has(&format!("Pack demo is up to date: 1.0.0 ({})", id12(&c1))),
        "{}",
        r.out
    );
}

#[test]
fn init_pack_refuses_a_source_pack_whose_name_is_not_an_id() {
    let env = Env::new();
    put(
        &env.origin(),
        "Demo_Pack/pack.yaml",
        &NATIVE.replace("demo", "Demo_Pack"),
    );
    git(&env.origin(), &["add", "-A"]);
    git(&env.origin(), &["commit", "-qm", "odd name"]);
    env.registries(&[&env.url()]);
    let r = env.run(&["init", "--pack", "Demo_Pack", "--no-link"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack Demo_Pack has an invalid name or version id: Demo_Pack"),
        "{}",
        r.err
    );
    assert!(!env.root().join(".armadai").exists());
}

#[test]
fn init_pack_warns_when_the_sync_fails_and_installs_from_the_cache() {
    let env = Env::new();
    env.native("1.0.0", &[], &[]);
    env.registries(&[&env.url()]);
    ok(&env.run(&["init", "--pack", "demo", "--no-link"], &[]));
    // the cache holds the pack, but no versions.yaml and the origin is gone
    std::fs::remove_file(env.versions_path(&env.url())).unwrap();
    std::fs::remove_dir_all(env.origin()).unwrap();
    let second = env.other_project("second");
    let r = env.run_in(&second, &["init", "--pack", "demo", "--no-link"], &[]);
    ok(&r);
    let prefix = format!("  warn: failed to sync starter source {}: ", env.url());
    assert!(r.err.lines().any(|l| l.starts_with(&prefix)), "{}", r.err);
    assert!(second.join(".armadai/agents/a.md").is_file());
}

// ---- pack pin / unpin (the worktree pin) ----

const LOCK_D: &str = "2222222222222222222222222222222222222222";

/// The committed lock moved on to `1.1.0`, as a `pack update` of the main checkout would.
fn move_committed_lock(env: &Env) {
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: '{URL}'\nresolved:\n  version: 1.1.0\n  tag: demo-v1.1.0\n  commit: '{LOCK_D}'\n"
        ),
    );
}

fn pin_file(env: &Env) -> PathBuf {
    env.root().join(".git/armadai/pack.lock")
}

const T1: &str = "pinned pack demo 1.0.0 for this checkout; pack update is refused here until armadai pack unpin";

#[test]
fn pin_copies_the_committed_lock_and_refuses_a_second_pin() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    let run = env.run(&["pack", "pin"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(run.out, format!("{T1}\n"));
    // re-serialised by the canonical writer: same lock, not the same bytes
    assert_eq!(
        std::fs::read_to_string(pin_file(&env)).unwrap(),
        format!(
            "format: 1\npack: demo\nsource: https://example.com/packs.git\nresolved:\n  version: \"1.0.0\"\n  tag: demo-v1.0.0\n  commit: \"{LOCK_C}\"\n"
        )
    );
    let again = env.run(&["pack", "pin"], &[]);
    assert_eq!(again.code, Some(1), "{}{}", again.out, again.err);
    assert!(
        again.err_has(
            "Error: this checkout already pins pack demo 1.0.0; run armadai pack unpin first"
        ),
        "{}",
        again.err
    );
}

#[test]
fn pin_needs_a_pack_reference_and_a_git_checkout() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    let copy = env.run(&["pack", "pin"], &[]);
    assert_eq!(copy.code, Some(1), "{}{}", copy.out, copy.err);
    assert!(
        copy.err_has("Error: this project references no pack (pack: in .armadai/project.yaml); a pack installed by copy is already in the checkout and needs no pin"),
        "{}",
        copy.err
    );
    // no `.git` above the project
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    std::fs::remove_dir_all(env.root().join(".git")).unwrap();
    let root = std::fs::canonicalize(env.root()).unwrap();
    let run = env.run(&["pack", "pin"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has(&format!("Error: pack pin needs a git checkout: the pin is kept in its git directory, and there is no .git above {}", root.display())),
        "{}",
        run.err
    );
}

#[test]
fn pin_refuses_a_gitdir_that_leads_nowhere_and_creates_no_folder() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    let root = std::fs::canonicalize(env.root()).unwrap();
    let absent = env.dir.path().join("absent");
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    std::fs::write(
        root.join(".git"),
        format!("gitdir: {}\n", absent.join(".git/worktrees/wt").display()),
    )
    .unwrap();
    let run = env.run(&["pack", "pin"], &[]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has(&format!("Error: pack pin refused: {}/.git does not lead to a git directory, where this checkout keeps its pack pin; repair it (git worktree repair) and run the command again", root.display())),
        "{}",
        run.err
    );
    assert!(!absent.exists());
}

#[test]
fn a_pinned_checkout_keeps_its_version_in_status_and_refuses_update_before_the_network() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    cached_versions(&env);
    assert_eq!(env.run(&["pack", "pin"], &[]).code, Some(0));
    move_committed_lock(&env);
    let (path, witness) = fake_tools(env.dir.path());
    let status = env.run(&["pack", "status"], &[("PATH", &path)]);
    assert_eq!(status.code, Some(0), "{}{}", status.out, status.err);
    assert_eq!(
        status.out,
        "Pack demo (reference)\n  source:    https://example.com/packs.git\n  range:     ^1\n  locked:    1.1.0 (tag demo-v1.1.0, 222222222222)\n  pinned (worktree): 1.0.0 (tag demo-v1.0.0, 111111111111) (not in cache: run armadai pack sync)\n  in cache:  1.1.0 matches the range (newest: 2.0.0)\n"
    );
    let update = env.run(&["pack", "update"], &[("PATH", &path)]);
    assert_eq!(update.code, Some(1), "{}{}", update.out, update.err);
    assert!(
        update.err_has("Error: refused: this checkout pins pack demo 1.0.0 (armadai pack pin); run armadai pack unpin first"),
        "{}",
        update.err
    );
    assert!(!witness.exists(), "git or curl was started");
    // once the snapshot is in the cache the suffix goes
    let snap = env
        .config()
        .join("registry/packs")
        .join(armadai_core::registries::cache_key(URL))
        .join("demo")
        .join(LOCK_C);
    put(&snap, "project.yaml", "schema_version: 1\n");
    let status = env.run(&["pack", "status"], &[]);
    assert!(
        status.out_has("  pinned (worktree): 1.0.0 (tag demo-v1.0.0, 111111111111)"),
        "{}",
        status.out
    );
}

#[test]
fn status_without_a_pin_has_no_pinned_line() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    cached_versions(&env);
    let run = env.run(&["pack", "status"], &[]);
    assert_eq!(
        run.out,
        "Pack demo (reference)\n  source:    https://example.com/packs.git\n  range:     ^1\n  locked:    1.0.0 (tag demo-v1.0.0, 111111111111)\n  in cache:  1.1.0 matches the range (newest: 2.0.0)\n"
    );
}

#[test]
fn unpin_removes_the_pin_and_keeps_the_folder() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    assert_eq!(env.run(&["pack", "pin"], &[]).code, Some(0));
    put(&env.root(), ".git/armadai/other", "keep");
    move_committed_lock(&env);
    let run = env.run(&["pack", "unpin"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert_eq!(
        run.out,
        "unpinned pack demo (was 1.0.0); this checkout follows .armadai/pack.lock (1.1.0) again\n"
    );
    assert!(!pin_file(&env).exists());
    assert!(env.root().join(".git/armadai/other").exists());
    let none = env.run(&["pack", "unpin"], &[]);
    assert_eq!(none.code, Some(1), "{}{}", none.out, none.err);
    assert!(
        none.err_has("Error: this checkout pins no pack"),
        "{}",
        none.err
    );
}

#[test]
fn sync_lays_the_snapshot_the_pin_names_not_the_committed_one() {
    let (env, c1, c2) = locked();
    assert_eq!(env.run(&["pack", "pin"], &[]).code, Some(0));
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: '{}'\nresolved:\n  version: 1.1.0\n  tag: demo-v1.1.0\n  commit: '{c2}'\n",
            env.url()
        ),
    );
    let run = env.run(&["pack", "sync"], &[]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    // the committed lock is on the best version: no "newer version" note under the pin
    assert!(
        !run.err.lines().any(|l| l.starts_with("note:")),
        "{}",
        run.err
    );
    let snap = |c: &str| {
        env.config()
            .join("registry/packs")
            .join(armadai_core::registries::cache_key(&env.url()))
            .join("demo")
            .join(c)
    };
    assert_eq!(
        std::fs::read_to_string(snap(&c1).join("marker")).unwrap(),
        "1.0.0"
    );
    assert!(
        !snap(&c2).exists(),
        "the committed lock's snapshot was laid"
    );
}

/// Pinned on c1 (tag demo-v1.0.0), the committed lock moved on to c2 (1.1.0).
fn pinned_on_c1() -> (Env, String, String) {
    let (env, c1, c2) = locked();
    assert_eq!(env.run(&["pack", "pin"], &[]).code, Some(0));
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: '{}'\nresolved:\n  version: 1.1.0\n  tag: demo-v1.1.0\n  commit: '{c2}'\n",
            env.url()
        ),
    );
    (env, c1, c2)
}

#[test]
fn a_moved_tag_names_the_pin_under_a_pin() {
    let (env, c1, c2) = pinned_on_c1();
    assert_eq!(env.run(&["pack", "sync"], &[]).code, Some(0));
    git(&env.origin(), &["tag", "-f", "demo-v1.0.0", &c2]);
    let moved = env.run(&["pack", "sync"], &[]);
    assert_eq!(moved.code, Some(0), "{}{}", moved.out, moved.err);
    let want = format!(
        "  warn: tag demo-v1.0.0 of pack demo now points to {}, the pack pin of this checkout says {}: the pin is kept (link uses its commit)",
        id12(&c2),
        id12(&c1)
    );
    assert!(moved.err_has(&want), "{}", moved.err);
}

#[test]
fn a_gone_tag_names_the_pin_under_a_pin() {
    let (env, c1, _) = pinned_on_c1();
    assert_eq!(env.run(&["pack", "sync"], &[]).code, Some(0));
    git(&env.origin(), &["tag", "-d", "demo-v1.0.0"]);
    let gone = env.run(&["pack", "sync"], &[]);
    assert_eq!(gone.code, Some(0), "{}{}", gone.out, gone.err);
    let want = format!(
        "  warn: tag demo-v1.0.0 of pack demo no longer exists, the pack pin of this checkout keeps {}",
        id12(&c1)
    );
    assert!(gone.err_has(&want), "{}", gone.err);
}

#[test]
fn a_pinned_checkout_gets_no_update_advice_from_sync_or_link() {
    // pinned, committed lock unchanged, a newer version in the cache
    let (env, _, _) = locked();
    assert_eq!(env.run(&["pack", "pin"], &[]).code, Some(0));
    let sync = env.run(&["pack", "sync"], &[]);
    assert_eq!(sync.code, Some(0), "{}{}", sync.out, sync.err);
    let link = env.run(&["link"], &[]);
    assert!(
        !sync
            .err
            .lines()
            .chain(link.err.lines())
            .any(|l| l.starts_with("note:")),
        "{}{}",
        sync.err,
        link.err
    );
    // without the pin the same state does advise (the case the guard must not hide)
    env.run(&["pack", "unpin"], &[]);
    let sync = env.run(&["pack", "sync"], &[]);
    assert!(
        sync.err_has(
            "note: pack demo 1.1.0 is in the cache (locked: 1.0.0): run `armadai pack update`"
        ),
        "{}",
        sync.err
    );
}

#[test]
fn add_under_a_pin_is_refused_before_the_network() {
    let env = Env::new();
    env.reference(URL, "^1", LOCK_C);
    assert_eq!(env.run(&["pack", "pin"], &[]).code, Some(0));
    put(&env.root(), ".armadai/project.yaml", "schema_version: 1\n");
    let (path, witness) = fake_tools(env.dir.path());
    let run = env.run(&["pack", "add", "demo"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has("Error: refused: this checkout pins pack demo 1.0.0 (armadai pack pin); run armadai pack unpin first"),
        "{}",
        run.err
    );
    assert!(!witness.exists(), "git or curl was started");
}

// --- standards packs: `pack add --standards`, `pack update`, `pack sync` ---

const DEV_SLOT: &str = "---\ndescription: d\nslots: [code-standards]\n---\nDev\n";

impl Env {
    /// The standards pack `name` at `version` in an origin of its own (tag `<name>-v<version>`),
    /// with one skill `<name>-rule` that fills `code-standards`. Returns its URL and commit.
    fn std_release(&self, name: &str, version: &str) -> (String, String) {
        let o = self.dir.path().join(format!("origin-{name}"));
        if !o.join(".git").exists() {
            std::fs::create_dir_all(&o).unwrap();
            git(&o, &["init", "-q"]);
        }
        put(
            &o,
            &format!("{name}/pack.yaml"),
            &format!("format: 1\nname: {name}\nkind: standards\ndescription: d\n"),
        );
        put(
            &o,
            &format!("{name}/skills/{name}-rule/SKILL.md"),
            &format!(
                "---\nname: {name}-rule\ndescription: d\nmetadata:\n  armadai-slot: code-standards\n---\nrule {version}\n"
            ),
        );
        put(
            &o,
            "armadai-packs.yaml",
            &format!(
                "format: 1\npacks:\n  - name: {name}\n    path: {name}\n    version: {version}\n"
            ),
        );
        git(&o, &["add", "-A"]);
        git(&o, &["commit", "-qm", version]);
        git(&o, &["tag", &format!("{name}-v{version}")]);
        (
            format!("file://{}", o.display()),
            git(&o, &["rev-parse", "HEAD"]),
        )
    }

    /// A project of its own agent `dev`, which declares the slot the standards fill.
    fn std_project(&self) {
        put(
            &self.root(),
            ".armadai/project.yaml",
            "schema_version: 1\n# mine\n",
        );
        put(&self.root(), ".armadai/agents/dev.md", DEV_SLOT);
    }

    fn snapshot(&self, url: &str, name: &str, commit: &str) -> PathBuf {
        let key = armadai_core::registries::cache_key(url);
        (self.config().join("registry/packs"))
            .join(key)
            .join(name)
            .join(commit)
    }
}

fn std_entry(url: &str, name: &str, version: &str, commit: &str) -> String {
    format!(
        "- pack: {name}\n  source: {url}\n  resolved:\n    version: \"{version}\"\n    tag: {name}-v{version}\n    commit: {commit}\n"
    )
}

#[test]
fn add_standards_writes_the_entry_the_lock_and_links() {
    let env = Env::new();
    env.std_project();
    let (u1, c1) = env.std_release("alpha-std", "1.0.0");
    let (u2, c2) = env.std_release("beta-std", "2.0.0");
    env.registries(&[&u1, &u2]);
    let r = env.run(&["pack", "add", "alpha-std", "--standards"], &[]);
    ok(&r);
    let first = format!(
        "schema_version: 1\n# mine\nstandards:\n  - name: alpha-std\n    source: '{u1}'\n    version: '^1.0.0'\n"
    );
    assert_eq!(env.text(".armadai/project.yaml"), first);
    assert!(
        r.out_has(&format!(
            "Added standards alpha-std 1.0.0 ({}): .armadai/project.yaml (version: ^1.0.0) and .armadai/pack.lock",
            id12(&c1)
        )),
        "{}",
        r.out
    );
    assert!(
        r.out_has(&format!(
            "claude: standards alpha-std: compiled (1.0.0 ({}), from the cache)",
            id12(&c1)
        )),
        "{}",
        r.out
    );
    // a key after the block and a comment of the user's: the second entry goes into the block
    put(
        &env.root(),
        ".armadai/project.yaml",
        &format!("{first}targets: [claude]\n# trailing\n"),
    );
    ok(&env.run(&["pack", "add", "beta-std@^2", "--standards"], &[]));
    assert_eq!(
        env.text(".armadai/project.yaml"),
        format!(
            "{first}  - name: beta-std\n    source: '{u2}'\n    version: '^2'\ntargets: [claude]\n# trailing\n"
        )
    );
    assert_eq!(
        env.text(".armadai/pack.lock"),
        format!(
            "format: 1\nstandards:\n{}{}",
            std_entry(&u1, "alpha-std", "1.0.0", &c1),
            std_entry(&u2, "beta-std", "2.0.0", &c2)
        )
    );
    assert!(!env.config().join("pack-referents.yaml").exists());
}

#[test]
fn add_standards_refuses_a_standards_key_that_is_not_a_block_list() {
    let env = Env::new();
    let (u1, _) = env.std_release("alpha-std", "1.0.0");
    env.registries(&[&u1]);
    for body in [
        "standards: []\n".to_string(),
        format!("standards: [ {{ name: other, source: '{u1}', version: '^1' }} ]\n"),
        "standards:\ntargets: [claude]\n".to_string(),
    ] {
        let text = format!("schema_version: 1\n{body}");
        put(&env.root(), ".armadai/project.yaml", &text);
        let r = env.run(&["pack", "add", "alpha-std", "--standards"], &[]);
        assert_eq!(r.code, Some(1), "{body}{}{}", r.out, r.err);
        assert!(
            r.err_has("Error: .armadai/project.yaml has a standards: key that pack add cannot extend (not a block list): add the entry by hand, then run `armadai pack update`"),
            "{}",
            r.err
        );
        assert_eq!(env.text(".armadai/project.yaml"), text);
        assert!(!env.root().join(".armadai/pack.lock").exists());
    }
}

#[test]
fn add_standards_twice_is_refused() {
    let env = Env::new();
    env.std_project();
    let (u1, _) = env.std_release("alpha-std", "1.0.0");
    env.registries(&[&u1]);
    ok(&env.run(&["pack", "add", "alpha-std", "--standards"], &[]));
    let (yaml, lock) = (env.text(".armadai/project.yaml"), env.lock_bytes());
    let r = env.run(&["pack", "add", "alpha-std", "--standards"], &[]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: .armadai/project.yaml already references standards alpha-std: use `armadai pack update`"),
        "{}",
        r.err
    );
    assert_eq!(env.text(".armadai/project.yaml"), yaml);
    assert_eq!(env.lock_bytes(), lock);
}

#[test]
fn add_standards_of_a_team_pack_is_refused() {
    let env = Env::new();
    env.std_project();
    env.native("1.1.0", &[], &[]);
    env.registries(&[&env.url()]);
    let r = env.run(&["pack", "add", "demo", "--standards"], &[]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(
        r.err
            .lines()
            .any(|l| l.ends_with(": error[standards-wrong-kind]: standards demo is a team pack (its pack.yaml has no kind: standards): reference it with pack:, not standards:")),
        "{}",
        r.err
    );
    assert!(
        r.err_has(
            "Error: standards demo 1.1.0 would make the project invalid; nothing was changed"
        ),
        "{}",
        r.err
    );
    assert_eq!(
        env.text(".armadai/project.yaml"),
        "schema_version: 1\n# mine\n"
    );
    assert!(!env.root().join(".armadai/pack.lock").exists());
}

/// `demo` (team) 1.0.0, `alpha-std` 2.0.0 and `beta-std` 1.0.0 added, in that order.
fn team_and_two_standards() -> (Env, [(String, String); 2]) {
    let env = Env::new();
    env.std_project();
    env.release("1.0.0", &[], &[]);
    let a = env.std_release("alpha-std", "2.0.0");
    let b = env.std_release("beta-std", "1.0.0");
    env.registries(&[&env.url(), &a.0, &b.0]);
    ok(&env.run(&["pack", "add", "demo"], &[]));
    ok(&env.run(&["pack", "add", "alpha-std", "--standards"], &[]));
    ok(&env.run(&["pack", "add", "beta-std", "--standards"], &[]));
    (env, [a, b])
}

#[test]
fn update_moves_every_standards_lock() {
    let (env, [(ua, ca), (ub, cb1)]) = team_and_two_standards();
    let before = env.lock_bytes();
    let c2 = env.release("1.1.0", &[], &[]);
    let (_, cb2) = env.std_release("beta-std", "1.1.0");
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    for line in [
        format!(
            "Pack demo: 1.0.0 -> 1.1.0 ({}), .armadai/pack.lock updated",
            id12(&c2)
        ),
        format!("Standards alpha-std is up to date: 2.0.0 ({})", id12(&ca)),
        format!(
            "Standards beta-std: 1.0.0 -> 1.1.0 ({}), .armadai/pack.lock updated",
            id12(&cb2)
        ),
    ] {
        assert!(r.out_has(&line), "no {line:?} in\n{}", r.out);
    }
    assert_ne!(env.lock_bytes(), before);
    assert_eq!(
        env.text(".armadai/pack.lock"),
        format!(
            "{}standards:\n{}{}",
            team_lock(&env.url(), "1.1.0", &c2),
            std_entry(&ua, "alpha-std", "2.0.0", &ca),
            std_entry(&ub, "beta-std", "1.1.0", &cb2)
        )
    );
    assert_ne!(cb1, cb2);
    // `link` reads the cache: the origins are gone
    for name in ["alpha-std", "beta-std"] {
        let o = env.dir.path().join(format!("origin-{name}"));
        std::fs::rename(&o, env.dir.path().join(format!("gone-{name}"))).unwrap();
    }
    let linked = env.run(&["link"], &[]);
    ok(&linked);
    assert!(
        linked.out_has(&format!(
            "claude: standards beta-std: compiled (1.1.0 ({}), from the cache)",
            id12(&cb2)
        )),
        "{}",
        linked.out
    );
}

/// A project on `alpha-std` 1.0.0 alone (no team pack), and its origin's URL and commit.
fn standards_only() -> (Env, String, String) {
    let env = Env::new();
    env.std_project();
    let (u, c) = env.std_release("alpha-std", "1.0.0");
    env.registries(&[&u]);
    ok(&env.run(&["pack", "add", "alpha-std", "--standards"], &[]));
    (env, u, c)
}

#[test]
fn update_under_a_pin_is_refused_before_the_network_with_standards() {
    let (env, ..) = standards_only();
    put(
        &env.root(),
        ".git/armadai/pack.lock",
        &env.text(".armadai/pack.lock"),
    );
    env.std_release("alpha-std", "1.1.0");
    let lock = env.lock_bytes();
    let (path, witness) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "update"], &[("PATH", &path)]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: refused: this checkout pins standards alpha-std 1.0.0 (armadai pack pin); run armadai pack unpin first"),
        "{}",
        r.err
    );
    assert!(!witness.exists(), "git or curl was started");
    assert_eq!(env.lock_bytes(), lock);
}

#[test]
fn update_with_a_version_and_no_team_pack_is_refused() {
    let (env, ..) = standards_only();
    let lock = env.lock_bytes();
    let (path, witness) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "update", "1.0.0"], &[("PATH", &path)]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack update <version> moves the pack: of .armadai/project.yaml, and this project has none; armadai pack update alone moves its standards"),
        "{}",
        r.err
    );
    assert!(!witness.exists(), "git or curl was started");
    assert_eq!(env.lock_bytes(), lock);
}

#[test]
fn a_failed_link_puts_the_standards_lock_back() {
    let (env, ..) = standards_only();
    env.std_release("alpha-std", "1.1.0");
    let out = env.root().join(".claude/skills/alpha-std-rule/SKILL.md");
    assert!(out.is_file());
    std::fs::remove_file(&out).unwrap();
    std::fs::create_dir(&out).unwrap();
    let armadai = tree(&env.root().join(".armadai"));
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("standards alpha-std 1.1.0 was not applied: link failed, so .armadai/pack.lock, the referent record and the files link had written are back as they were"),
        "{}",
        r.err
    );
    assert!(!r.out.contains(".armadai/pack.lock updated"), "{}", r.out);
    assert_eq!(tree(&env.root().join(".armadai")), armadai);
}

/// A project that installed `demo` 1.0.0 by copy and added `alpha-std` 1.0.0.
fn copied_with_standards() -> (Env, String) {
    let env = Env::new();
    env.copied(&[]);
    let (u, _) = env.std_release("alpha-std", "1.0.0");
    env.registries(&[&env.url(), &u]);
    ok(&env.run(&["pack", "add", "alpha-std", "--standards"], &[]));
    (env, u)
}

#[test]
fn update_of_a_copied_pack_moves_its_standards_under_one_link() {
    let (env, u) = copied_with_standards();
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let (_, c2) = env.std_release("alpha-std", "1.1.0");
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    assert!(env.root().join(".armadai/agents/b.md").is_file());
    assert!(
        r.out
            .lines()
            .any(|l| l.starts_with("Pack demo: 1.0.0 -> 1.1.0 (")),
        "{}",
        r.out
    );
    assert!(
        r.out_has(&format!(
            "Standards alpha-std: 1.0.0 -> 1.1.0 ({}), .armadai/pack.lock updated",
            id12(&c2)
        )),
        "{}",
        r.out
    );
    assert_eq!(
        env.text(".armadai/pack.lock"),
        format!(
            "format: 1\nstandards:\n{}",
            std_entry(&u, "alpha-std", "1.1.0", &c2)
        )
    );
    assert!(env.text(".armadai/project.yaml").contains("standards:\n"));
    assert!(
        env.root().join(".claude/agents/b.md").is_file(),
        "one link made the copied file's output and the standards'"
    );
}

#[test]
fn a_failed_link_puts_the_copy_and_the_standards_back() {
    let (env, _) = copied_with_standards();
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    env.std_release("alpha-std", "1.1.0");
    let out = env.root().join(".claude/skills/alpha-std-rule/SKILL.md");
    std::fs::remove_file(&out).unwrap();
    std::fs::create_dir(&out).unwrap();
    let armadai = tree(&env.root().join(".armadai"));
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(r.err_has(NOT_APPLIED_COPY), "{}", r.err);
    assert_eq!(tree(&env.root().join(".armadai")), armadai);
}

#[test]
fn a_standards_error_after_the_copy_puts_the_copy_back() {
    let (env, _) = copied_with_standards();
    let yaml = env
        .text(".armadai/project.yaml")
        .replace("'^1.0.0'", "'^9'");
    put(&env.root(), ".armadai/project.yaml", &yaml);
    env.native("1.1.0", &[("agents/b.md", &agent("B"))], &[]);
    let armadai = tree(&env.root().join(".armadai"));
    let r = env.run(&["pack", "update"], &[]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: no cached version of standards alpha-std matches ^9 (cached: 1.0.0): run `armadai pack sync`, or change the version of standards alpha-std in .armadai/project.yaml"),
        "{}",
        r.err
    );
    assert_eq!(tree(&env.root().join(".armadai")), armadai);
}

#[test]
fn sync_lays_the_snapshot_of_each_standards_entry() {
    let (env, [(ua, ca), (ub, cb)]) = team_and_two_standards();
    let snaps = [
        env.snapshot(&ua, "alpha-std", &ca),
        env.snapshot(&ub, "beta-std", &cb),
    ];
    for s in &snaps {
        assert!(s.is_dir(), "{}", s.display());
        std::fs::remove_dir_all(s).unwrap();
    }
    ok(&env.run(&["pack", "sync"], &[]));
    for s in &snaps {
        assert!(s.is_dir(), "{} was not laid again", s.display());
    }
    ok(&env.run(&["link"], &[]));
}

#[test]
fn the_newer_note_names_a_standards_pack() {
    let (env, ..) = standards_only();
    env.std_release("alpha-std", "1.1.0");
    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(
        r.err_has("note: standards alpha-std 1.1.0 is in the cache (locked: 1.0.0): run `armadai pack update`"),
        "{}",
        r.err
    );
}

#[test]
fn sync_signals_a_moved_tag_of_a_standards_pack() {
    let (env, _, c1) = standards_only();
    let (_, c2) = env.std_release("alpha-std", "1.1.0");
    git(
        &env.dir.path().join("origin-alpha-std"),
        &["tag", "-f", "alpha-std-v1.0.0", &c2],
    );
    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(
        r.err_has(&format!(
            "  warn: tag alpha-std-v1.0.0 of standards alpha-std now points to {}, .armadai/pack.lock says {}: the lock is kept (link uses its commit)",
            id12(&c2),
            id12(&c1)
        )),
        "{}",
        r.err
    );
}

#[test]
fn sync_takes_the_source_of_a_standards_entry_and_says_so() {
    let env = Env::new();
    env.std_project();
    let (u, _) = env.std_release("alpha-std", "1.0.0");
    ok(&env.run(
        &["pack", "add", "alpha-std", "--standards", "--source", &u],
        &[],
    ));
    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(
        r.out_has(&format!("Synced {u}: 1 pack(s), 1 version(s)")),
        "{}",
        r.out
    );
    assert!(
        r.err_has(&format!(
            "note: {u} comes from .armadai/project.yaml (standards alpha-std), not from your registries.yaml"
        )),
        "{}",
        r.err
    );
}

// --- standards packs: `pack status`, `pack pin`, `pack unpin`, `pack new --kind` ---

const ABSENT_PIN_COMMIT: &str = LOCK_C;

#[test]
fn status_shows_each_standards_pack() {
    let (env, [(ua, ca), (ub, cb)]) = team_and_two_standards();
    let team = env.head();
    let (_, cb2) = env.std_release("beta-std", "1.1.0");
    ok(&env.run(&["pack", "sync"], &[]));
    let r = env.run(&["pack", "status"], &[]);
    ok(&r);
    let url = env.url();
    assert_eq!(
        r.out,
        format!(
            "Pack demo (reference)\n  source:    {url}\n  range:     ^1.0.0\n  locked:    1.0.0 (tag demo-v1.0.0, {t})\n  in cache:  1.0.0 matches the range (newest: 1.0.0)\n\n\
             Standards alpha-std (reference)\n  source:    {ua}\n  range:     ^2.0.0\n  locked:    2.0.0 (tag alpha-std-v2.0.0, {a})\n  in cache:  2.0.0 matches the range (newest: 2.0.0)\n\n\
             Standards beta-std (reference)\n  source:    {ub}\n  range:     ^1.0.0\n  locked:    1.0.0 (tag beta-std-v1.0.0, {b})\n  in cache:  1.1.0 matches the range (newest: 1.1.0)\n",
            t = id12(&team),
            a = id12(&ca),
            b = id12(&cb)
        )
    );
    assert_ne!(cb, cb2);
}

#[test]
fn status_under_a_pin_marks_each_entry() {
    let (env, [(ua, ca), (ub, _)]) = team_and_two_standards();
    let team = env.head();
    // the pin: the team entry, alpha-std at a commit that is not in the cache, no beta-std
    put(
        &env.root(),
        ".git/armadai/pack.lock",
        &format!(
            "{}standards:\n{}",
            team_lock(&env.url(), "1.0.0", &team),
            std_entry(&ua, "alpha-std", "2.0.0", ABSENT_PIN_COMMIT)
        ),
    );
    let r = env.run(&["pack", "status"], &[]);
    ok(&r);
    let (alpha, beta) = (
        "Standards alpha-std (reference)",
        "Standards beta-std (reference)",
    );
    let at = |name: &str| {
        let i = r.out.find(name).unwrap();
        r.out[i..].lines().take(6).collect::<Vec<_>>().join("\n")
    };
    assert_eq!(
        at(alpha).lines().nth(4).unwrap(),
        "  pinned (worktree): 2.0.0 (tag alpha-std-v2.0.0, 111111111111) (not in cache: run armadai pack sync)"
    );
    assert_eq!(
        at(beta).lines().nth(4).unwrap(),
        "  pinned (worktree): no entry (run armadai pack unpin)"
    );
    assert!(at(alpha).contains(&id12(&ca).to_string()), "{}", r.out);
    assert!(r.out.contains(&ub), "{}", r.out);
}

#[test]
fn pin_copies_every_entry_and_a_standards_only_project_pins() {
    let (env, ..) = standards_only();
    let r = env.run(&["pack", "pin"], &[]);
    ok(&r);
    assert_eq!(
        r.out,
        "pinned standards alpha-std 1.0.0 for this checkout; pack update is refused here until armadai pack unpin\n"
    );
    assert_eq!(std::fs::read(pin_file(&env)).unwrap(), env.lock_bytes());
    let again = env.run(&["pack", "pin"], &[]);
    assert_eq!(again.code, Some(1), "{}{}", again.out, again.err);
    assert!(
        again.err_has("Error: this checkout already pins standards alpha-std 1.0.0; run armadai pack unpin first"),
        "{}",
        again.err
    );
    let un = env.run(&["pack", "unpin"], &[]);
    ok(&un);
    assert_eq!(
        un.out,
        "unpinned standards alpha-std (was 1.0.0); this checkout follows .armadai/pack.lock (1.0.0) again\n"
    );
}

#[test]
fn unpin_says_each_entry() {
    let (env, ..) = team_and_two_standards();
    let r = env.run(&["pack", "pin"], &[]);
    ok(&r);
    assert_eq!(
        r.out,
        "pinned pack demo 1.0.0 for this checkout; pack update is refused here until armadai pack unpin\n\
         pinned standards alpha-std 2.0.0 for this checkout; pack update is refused here until armadai pack unpin\n\
         pinned standards beta-std 1.0.0 for this checkout; pack update is refused here until armadai pack unpin\n"
    );
    assert_eq!(std::fs::read(pin_file(&env)).unwrap(), env.lock_bytes());
    // the committed lock moved on: beta-std is gone from it
    let lock = env.text(".armadai/pack.lock");
    let cut = lock.find("- pack: beta-std").unwrap();
    put(&env.root(), ".armadai/pack.lock", &lock[..cut]);
    let un = env.run(&["pack", "unpin"], &[]);
    ok(&un);
    assert_eq!(
        un.out,
        "unpinned pack demo (was 1.0.0); this checkout follows .armadai/pack.lock (1.0.0) again\n\
         unpinned standards alpha-std (was 2.0.0); this checkout follows .armadai/pack.lock (2.0.0) again\n\
         unpinned standards beta-std (was 1.0.0); this checkout follows .armadai/pack.lock (missing) again\n"
    );
}

#[test]
fn pin_and_unpin_of_a_standards_project_refuse_on_a_broken_git_dir() {
    let (env, ..) = standards_only();
    let root = std::fs::canonicalize(env.root()).unwrap();
    let absent = env.dir.path().join("absent");
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    std::fs::write(
        root.join(".git"),
        format!("gitdir: {}\n", absent.join(".git/worktrees/wt").display()),
    )
    .unwrap();
    for (cmd, word) in [("pin", "pin"), ("unpin", "unpin")] {
        let run = env.run(&["pack", cmd], &[]);
        assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
        assert!(
            run.err_has(&format!("Error: pack {word} refused: {}/.git does not lead to a git directory, where this checkout keeps its pack pin; repair it (git worktree repair) and run the command again", root.display())),
            "{}",
            run.err
        );
    }
    assert!(!absent.exists());
}

#[test]
fn pack_new_kind_standards_validates() {
    let env = Env::new();
    let dir = env.dir.path().join("out");
    let d = dir.to_str().unwrap();
    let r = env.run(
        &[
            "pack",
            "new",
            "rust-std",
            "--kind",
            "standards",
            "--empty",
            "--dir",
            d,
        ],
        &[],
    );
    ok(&r);
    let made = dir.join("rust-std");
    assert_eq!(
        r.out,
        format!(
            "Created pack rust-std in {}: pack.yaml, skills/\n",
            made.display()
        )
    );
    assert_eq!(
        std::fs::read_to_string(made.join("pack.yaml")).unwrap(),
        "format: 1\nname: rust-std\nkind: standards\ndescription: \"A standards pack\"\n"
    );
    assert_eq!(
        tree(&made).keys().cloned().collect::<Vec<_>>(),
        ["pack.yaml", "skills/.gitkeep"]
    );
    // the pack is valid as it is, and not once it holds an agent
    let valid = env.run_in(&made, &["validate", made.to_str().unwrap()], &[]);
    assert_eq!(valid.code, Some(0), "{}{}", valid.out, valid.err);
    put(&made, "agents/a.md", "---\ndescription: d\n---\nA\n");
    let bad = env.run_in(&made, &["validate", made.to_str().unwrap()], &[]);
    assert_eq!(bad.code, Some(1), "{}{}", bad.out, bad.err);
    assert!(
        (bad.out.clone() + &bad.err)
            .lines()
            .any(|l| l.ends_with(": error[standards-foreign-file]: a standards pack holds only skills: `agents/a.md` is not under skills/")),
        "{}{}",
        bad.out,
        bad.err
    );
}

#[test]
fn new_from_project_refuses_a_project_with_standards() {
    let (env, ..) = standards_only();
    let before = tree(&env.dir.path().join("out"));
    let out = env.dir.path().join("out");
    let r = env.run(
        &[
            "pack",
            "new",
            "x",
            "--from-project",
            "--dir",
            out.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: this project references standards alpha-std: its .armadai/ is an overlay, not a pack; create the pack from its source instead"),
        "{}",
        r.err
    );
    assert_eq!(tree(&out), before);
    assert!(!out.join("x").exists());
}

#[test]
fn status_of_a_standards_entry_without_a_lock_entry_names_pack_update() {
    let (env, ..) = standards_only();
    std::fs::remove_file(env.root().join(".armadai/pack.lock")).unwrap();
    let none = env.run(&["pack", "status"], &[]);
    assert_eq!(none.code, Some(1), "{}{}", none.out, none.err);
    assert!(
        none.err_has("Error: .armadai/project.yaml references standards alpha-std but .armadai/pack.lock is missing: run `armadai pack update`"),
        "{}",
        none.err
    );
    put(&env.root(), ".armadai/pack.lock", "format: 1\n");
    let some = env.run(&["pack", "status"], &[]);
    assert_eq!(some.code, Some(1), "{}{}", some.out, some.err);
    assert!(
        some.err_has("Error: .armadai/project.yaml references standards alpha-std but .armadai/pack.lock has no entry for it: run `armadai pack update`"),
        "{}",
        some.err
    );
}

#[test]
fn add_of_a_team_pack_keeps_the_declared_standards_entries() {
    let (env, u, ca) = standards_only();
    let team = env.release("1.0.0", &[], &[]);
    env.registries(&[&env.url(), &u]);
    ok(&env.run(&["pack", "add", "demo"], &[]));
    assert_eq!(
        env.text(".armadai/pack.lock"),
        format!(
            "{}standards:\n{}",
            team_lock(&env.url(), "1.0.0", &team),
            std_entry(&u, "alpha-std", "1.0.0", &ca)
        )
    );
}

#[test]
fn update_and_add_leave_the_lock_entry_of_a_standards_pack_the_project_dropped() {
    let (env, [(ua, ca), (_, _)]) = team_and_two_standards();
    // beta-std is no longer referenced: it goes from the lock on the next update
    let yaml = env.text(".armadai/project.yaml");
    let cut = yaml.find("  - name: beta-std").unwrap();
    put(&env.root(), ".armadai/project.yaml", &yaml[..cut]);
    ok(&env.run(&["pack", "update"], &[]));
    let lock = env.text(".armadai/pack.lock");
    assert!(!lock.contains("beta-std"), "{lock}");
    assert!(
        lock.ends_with(&std_entry(&ua, "alpha-std", "2.0.0", &ca)),
        "{lock}"
    );
    // and the same on `pack add`: gamma-std joins, delta-std (dropped by hand) leaves
    let (ug, cg) = env.std_release("gamma-std", "3.0.0");
    let (ud, _) = env.std_release("delta-std", "1.0.0");
    env.registries(&[&env.url(), &ua, &ug, &ud]);
    ok(&env.run(&["pack", "add", "delta-std", "--standards"], &[]));
    let yaml = env.text(".armadai/project.yaml");
    let cut = yaml.find("  - name: delta-std").unwrap();
    put(&env.root(), ".armadai/project.yaml", &yaml[..cut]);
    assert!(env.text(".armadai/pack.lock").contains("delta-std"));
    ok(&env.run(&["pack", "add", "gamma-std", "--standards"], &[]));
    let lock = env.text(".armadai/pack.lock");
    assert!(!lock.contains("delta-std"), "{lock}");
    assert!(
        lock.ends_with(&std_entry(&ug, "gamma-std", "3.0.0", &cg)),
        "{lock}"
    );
    assert!(
        lock.contains(&std_entry(&ua, "alpha-std", "2.0.0", &ca)),
        "{lock}"
    );
}

#[test]
fn a_copied_pack_keeps_its_newer_version_note_next_to_standards() {
    let (env, _) = copied_with_standards();
    env.native("1.1.0", &[], &[]);
    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(
        r.err_has(
            "note: pack demo 1.1.0 is in the cache (installed: 1.0.0): run `armadai pack update`"
        ),
        "{}",
        r.err
    );
}

#[test]
fn sync_signals_a_gone_tag_of_a_standards_pack() {
    let (env, _, c1) = standards_only();
    git(
        &env.dir.path().join("origin-alpha-std"),
        &["tag", "-d", "alpha-std-v1.0.0"],
    );
    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(
        r.err_has(&format!(
            "  warn: tag alpha-std-v1.0.0 of standards alpha-std no longer exists, .armadai/pack.lock keeps {}",
            id12(&c1)
        )),
        "{}",
        r.err
    );
}

#[test]
fn an_unfinished_standards_entry_is_left_to_validate_by_status_and_pin() {
    let (env, ..) = standards_only();
    let yaml = env.text(".armadai/project.yaml");
    put(
        &env.root(),
        ".armadai/project.yaml",
        &format!("{yaml}  - name: half\n    source: ''\n    version: ''\n"),
    );
    let status = env.run(&["pack", "status"], &[]);
    ok(&status);
    assert!(
        status.out.starts_with("Standards alpha-std (reference)\n"),
        "{}",
        status.out
    );
    assert!(!status.out.contains("half"), "{}", status.out);
    let pin = env.run(&["pack", "pin"], &[]);
    ok(&pin);
    assert_eq!(
        pin.out,
        "pinned standards alpha-std 1.0.0 for this checkout; pack update is refused here until armadai pack unpin\n"
    );
}

#[cfg(unix)]
#[test]
fn a_failed_referent_record_puts_the_lock_back() {
    use std::os::unix::fs::PermissionsExt;
    let (env, _second) = two_projects();
    env.release("1.2.0", &[], &[]);
    let lock = env.lock_bytes();
    // as after a clone the record is to be written again, in a config folder that can no
    // longer take a new file
    std::fs::remove_file(env.config().join("pack-referents.yaml")).unwrap();
    let config = env.config();
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o555)).unwrap();
    let r = env.run(&["pack", "update"], &[]);
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert_eq!(env.lock_bytes(), lock, "{}{}", r.out, r.err);
}

#[test]
fn update_drops_the_last_standards_entry_when_nothing_is_referenced_any_more() {
    let (env, ..) = standards_only();
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\n# mine\n",
    );
    assert!(env.text(".armadai/pack.lock").contains("- pack: alpha-std"));
    let r = env.run(&["pack", "update"], &[]);
    ok(&r);
    // the lock stays, as a file with no entry
    assert_eq!(env.text(".armadai/pack.lock"), "format: 1\n");
}

const HALF_ONLY: &str =
    "schema_version: 1\nstandards:\n  - name: half\n    source: ''\n    version: ''\n";

fn half_only_says(cmd: &str) -> String {
    format!(
        "Error: .armadai/project.yaml has a standards: entry that is not complete: fix the errors `armadai validate` reports in standards:, then run `armadai pack {cmd}` again"
    )
}

#[test]
fn pack_status_sends_an_unfinished_standards_entry_to_validate() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", HALF_ONLY);
    let r = env.run(&["pack", "status"], &[]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(r.err_has(&half_only_says("status")), "{}", r.err);
}

#[test]
fn pack_pin_sends_an_unfinished_standards_entry_to_validate() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", HALF_ONLY);
    let r = env.run(&["pack", "pin"], &[]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(r.err_has(&half_only_says("pin")), "{}", r.err);
    assert!(!pin_file(&env).exists());
}

#[test]
fn pack_update_sends_an_unfinished_standards_entry_to_validate() {
    let env = Env::new();
    put(&env.root(), ".armadai/project.yaml", HALF_ONLY);
    let (path, witness) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "update"], &[("PATH", &path)]);
    assert_eq!(r.code, Some(1), "{}{}", r.out, r.err);
    assert!(r.err_has(&half_only_says("update")), "{}", r.err);
    assert!(!witness.exists(), "git or curl was started");
}

#[cfg(unix)]
#[test]
fn a_failed_referent_record_puts_an_add_back() {
    use std::os::unix::fs::PermissionsExt;
    let (env, ..) = released();
    ok(&env.run(&["pack", "add", "demo"], &[]));
    let second = env.other_project("project2");
    let config = env.config();
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o555)).unwrap();
    let r = env.run_in(&second, &["pack", "add", "demo"], &[]);
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    for f in [".armadai/pack.lock", ".armadai/project.yaml"] {
        assert!(!second.join(f).exists(), "{f} was left\n{}{}", r.out, r.err);
    }
}

// ---- A8: a fragment secret left in the lock ----

/// A project locked on an archive source whose fragment holds a token, as it was added before
/// the fragment was masked: `project.yaml`, the lock and the user's `registries.yaml` hold the
/// source in clear. Returns the PATH of the fake `curl`.
fn fragment_lock() -> (Env, String, String, String) {
    let env = Env::new();
    let path = archive_path(&env);
    let clear = "https://example.com/packs.tar.gz#TOKENFRAG".to_string();
    let masked = "https://example.com/packs.tar.gz#***".to_string();
    env.registries(&[&clear]);
    ok(&env.run(&["pack", "add", "demo"], &[("PATH", &path)]));
    let lock = env.text(".armadai/pack.lock");
    assert!(lock.contains(&format!("source: {masked}")), "{lock}");
    put(
        &env.root(),
        ".armadai/pack.lock",
        &lock.replace(&masked, &clear),
    );
    // a project added before the fix names its source in clear too
    let project = env.text(".armadai/project.yaml");
    assert!(project.contains(&format!("'{masked}'")), "{project}");
    put(
        &env.root(),
        ".armadai/project.yaml",
        &format!("# mine\n{}", project.replace(&masked, &clear)),
    );
    (env, path, clear, masked)
}

#[test]
fn sync_masks_a_fragment_secret_left_in_the_lock() {
    let (env, path, _clear, masked) = fragment_lock();
    // before the sync: both files in clear, then the lock masked alone, `link` goes on
    let before = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(before.code, Some(0), "{}{}", before.out, before.err);
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    for file in [".armadai/pack.lock", ".armadai/project.yaml"] {
        assert!(
            run.out_has(&format!(
                "  {file}: the secret in the source {masked} is now masked"
            )),
            "{}",
            run.out
        );
    }
    let project = env.text(".armadai/project.yaml");
    assert!(!project.contains("TOKENFRAG"), "{project}");
    assert!(project.starts_with("# mine\n"), "{project}");
    assert!(
        project.contains(&format!("source: '{masked}'")),
        "{project}"
    );
    let lock = env.text(".armadai/pack.lock");
    assert!(!lock.contains("TOKENFRAG"), "{lock}");
    assert!(lock.contains(&format!("source: {masked}")), "{lock}");
    // the masked source still finds its entry of registries.yaml
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
}

#[test]
fn sync_masks_nothing_when_registries_yaml_is_empty() {
    let (env, path, _clear, masked) = fragment_lock();
    env.registries(&[]);
    let lock_before = env.lock_bytes();
    let project_before = env.text(".armadai/project.yaml");
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    // S8e is a warning, not a failure: the exit code is rc.15's
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    for file in [".armadai/pack.lock", ".armadai/project.yaml"] {
        assert!(run.err_has(&kept_line(file, &masked)), "{}", run.err);
    }
    assert!(!run.out.contains("is now masked"), "{}", run.out);
    assert_eq!(env.lock_bytes(), lock_before);
    assert_eq!(env.text(".armadai/project.yaml"), project_before);
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
}

#[test]
fn sync_masks_each_source_it_can_give_back() {
    let env = Env::new();
    // one archive, two packs: the fake curl serves it whatever the URL
    let two = "format: 1\npacks:\n  - name: demo\n    path: demo\n    version: 1.0.0\n  - name: rules\n    path: rules\n    version: 1.0.0\n";
    let path = archive_of(
        &env,
        &[
            ("armadai-packs.yaml", two),
            ("demo/pack.yaml", "name: demo\n"),
            (
                "demo/project.yaml",
                "schema_version: 1\ntargets: [claude]\n",
            ),
            ("demo/agents/a.md", "---\ndescription: d\n---\nA\n"),
            (
                "rules/pack.yaml",
                "format: 1\nname: rules\nkind: standards\ndescription: d\n",
            ),
            (
                "rules/skills/rules-rule/SKILL.md",
                "---\nname: rules-rule\ndescription: d\nmetadata:\n  armadai-slot: code-standards\n---\nrule\n",
            ),
        ],
    );
    let (a, b) = (
        "https://example.com/packs.tar.gz#TOKENAAAA",
        "https://example.com/std.tar.gz#TOKENBBBB",
    );
    let (ma, mb) = (
        "https://example.com/packs.tar.gz#***",
        "https://example.com/std.tar.gz#***",
    );
    env.registries(&[a, b]);
    ok(&env.run(&["pack", "add", "demo", "--source", a], &[("PATH", &path)]));
    put(&env.root(), ".armadai/agents/dev.md", DEV_SLOT);
    ok(&env.run(
        &["pack", "add", "rules", "--standards", "--source", b],
        &[("PATH", &path)],
    ));
    for f in [".armadai/pack.lock", ".armadai/project.yaml"] {
        let text = env.text(f);
        assert!(text.contains(ma) && text.contains(mb), "{f}: {text}");
        put(&env.root(), f, &text.replace(ma, a).replace(mb, b));
    }
    // only A is given back
    env.registries(&[a]);
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    for f in [".armadai/pack.lock", ".armadai/project.yaml"] {
        assert!(
            run.out_has(&format!(
                "  {f}: the secret in the source {ma} is now masked"
            )),
            "{}",
            run.out
        );
        assert!(run.err_has(&kept_line(f, mb)), "{}", run.err);
        let text = env.text(f);
        assert!(
            text.contains(ma) && !text.contains("TOKENAAAA"),
            "{f}: {text}"
        );
        assert!(text.contains(b), "{f}: {text}");
    }
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
    let again = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(again.code, Some(0), "{}{}", again.out, again.err);
}

#[test]
fn sync_names_a_source_value_it_cannot_rewrite() {
    let (env, path, clear, masked) = fragment_lock();
    // the value of `source:` on the next line, indented: a plain YAML scalar the text rewrite misses
    let project = env.text(".armadai/project.yaml");
    let moved = project.replace(
        &format!("source: '{clear}'"),
        &format!("source:\n    '{clear}'"),
    );
    assert_ne!(moved, project, "{project}");
    put(&env.root(), ".armadai/project.yaml", &moved);
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    assert!(
        run.out_has(&format!(
            "  .armadai/pack.lock: the secret in the source {masked} is now masked"
        )),
        "{}",
        run.out
    );
    assert!(
        !run.out.contains(".armadai/project.yaml: the secret"),
        "{}",
        run.out
    );
    assert!(
        run.err_has(&format!(
            "  warn: .armadai/project.yaml shows a secret of {masked} in clear in a form pack sync does not rewrite (an anchor, an alias or a value on another line than its key): replace that value by '{masked}' yourself"
        )),
        "{}",
        run.err
    );
    assert_eq!(env.text(".armadai/project.yaml"), moved);
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
}

#[test]
fn sync_under_a_pin_does_not_rewrite_the_lock_and_says_what_to_do() {
    let (env, path, _clear, masked) = fragment_lock();
    let pin = pin_file(&env);
    ok(&env.run(&["pack", "pin"], &[("PATH", &path)]));
    let (lock_before, pin_before) = (env.lock_bytes(), std::fs::read(&pin).unwrap());
    let project_before = env.text(".armadai/project.yaml");
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    for file in [".armadai/pack.lock", ".armadai/project.yaml"] {
        assert!(
            run.err_has(&format!(
                "  warn: {file} shows a secret of {masked} in clear and this checkout pins its pack, so pack sync does not rewrite it: run armadai pack unpin, armadai pack sync, then armadai pack pin"
            )),
            "{}",
            run.err
        );
    }
    assert_eq!(
        run.err.lines().last(),
        Some("Error: 2 source(s) or check(s) did not complete: see the warnings above"),
        "{}",
        run.err
    );
    assert_eq!(env.text(".armadai/project.yaml"), project_before);
    assert_eq!(env.lock_bytes(), lock_before);
    assert_eq!(std::fs::read(&pin).unwrap(), pin_before);
}

#[test]
fn add_records_a_fragment_secret_masked() {
    let env = Env::new();
    let path = archive_path(&env);
    env.registries(&["https://example.com/packs.tar.gz#TOKENFRAG"]);
    let run = env.run(&["pack", "add", "demo"], &[("PATH", &path)]);
    ok(&run);
    assert!(!run.out.contains("TOKENFRAG") && !run.err.contains("TOKENFRAG"));
    let lock = env.text(".armadai/pack.lock");
    assert!(
        lock.contains("source: https://example.com/packs.tar.gz#***"),
        "{lock}"
    );
    let cache = env.config().join("registry/starters");
    let names: Vec<String> = std::fs::read_dir(&cache)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        !names.is_empty(),
        "no cache folder under {}",
        cache.display()
    );
    assert!(names.iter().all(|n| !n.contains("TOKENFRAG")), "{names:?}");
}

#[test]
fn a_standards_pack_with_a_fragment_secret_is_masked_the_same_way() {
    let env = Env::new();
    env.std_project();
    let path = std_archive_path(&env);
    let clear = "https://example.com/packs.tar.gz#TOKENFRAG";
    let masked = "https://example.com/packs.tar.gz#***";
    env.registries(&[clear]);
    ok(&env.run(&["pack", "add", "demo", "--standards"], &[("PATH", &path)]));
    for f in [".armadai/pack.lock", ".armadai/project.yaml"] {
        let text = env.text(f);
        assert!(text.contains(masked), "{f}: {text}");
        put(&env.root(), f, &text.replace(masked, clear));
    }
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(0), "{}{}", run.out, run.err);
    for f in [".armadai/pack.lock", ".armadai/project.yaml"] {
        assert!(
            run.out_has(&format!(
                "  {f}: the secret in the source {masked} is now masked"
            )),
            "{}",
            run.out
        );
        assert!(!env.text(f).contains("TOKENFRAG"), "{f}");
    }
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
}

#[test]
fn a_lock_for_another_source_names_both_sources_masked() {
    let (env, path, _clear, _masked) = fragment_lock();
    let other = "https://example.com/other.tar.gz#TOKENOTHER";
    let project = env.text(".armadai/project.yaml");
    put(
        &env.root(),
        ".armadai/project.yaml",
        &project.replace("https://example.com/packs.tar.gz#TOKENFRAG", other),
    );
    let run = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has("Error: .armadai/pack.lock is for pack demo from https://example.com/packs.tar.gz#***, but .armadai/project.yaml references demo from https://example.com/other.tar.gz#***: run `armadai pack update`"),
        "{}",
        run.err
    );
    assert!(!run.err.contains("TOKEN"), "{}", run.err);
    // under a pin of that lock, the message is the pin's
    put(&env.root(), ".armadai/project.yaml", &project);
    ok(&env.run(&["pack", "pin"], &[("PATH", &path)]));
    put(
        &env.root(),
        ".armadai/project.yaml",
        &project.replace("https://example.com/packs.tar.gz#TOKENFRAG", other),
    );
    let run = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    assert!(
        run.err_has("Error: the pack pin of this checkout is for pack demo from https://example.com/packs.tar.gz#***, but .armadai/project.yaml references demo from https://example.com/other.tar.gz#***: run armadai pack unpin"),
        "{}",
        run.err
    );
    assert!(!run.err.contains("TOKEN"), "{}", run.err);
}

#[test]
fn a_masked_lock_matches_a_clear_source_of_project_yaml_and_update_keeps_it_masked() {
    let (env, path, clear, masked) = fragment_lock();
    // the lock alone is masked (what `pack sync` leaves when `project.yaml` is refused)
    let lock = env.text(".armadai/pack.lock");
    put(
        &env.root(),
        ".armadai/pack.lock",
        &lock.replace(&clear, &masked),
    );
    let link = env.run(&["link", "--target", "claude"], &[("PATH", &path)]);
    assert_eq!(link.code, Some(0), "{}{}", link.out, link.err);
    let update = env.run(&["pack", "update"], &[("PATH", &path)]);
    ok(&update);
    assert!(
        update
            .out
            .lines()
            .any(|l| l.starts_with("Pack demo is up to date: 1.0.0 (")),
        "{}",
        update.out
    );
    assert!(!env.text(".armadai/pack.lock").contains("TOKENFRAG"));
}

// `refs/armadai/locked/<commit>`: a locked or copied commit outlives the tag and `gc` (#540)

impl Env {
    fn clone_dir(&self) -> PathBuf {
        self.config()
            .join("registry/starters")
            .join(armadai_core::registries::cache_key(&self.url()))
    }

    fn locked_refs(&self) -> String {
        git(
            &self.clone_dir(),
            &["for-each-ref", "--format=%(refname)", "refs/armadai/locked"],
        )
    }

    /// Cuts every way the cache clone could still reach a commit but `refs/armadai/`
    /// (branch, remote branches, tags, reflog), then collects.
    fn gc_clone(&self, back_to: &str) {
        let c = self.clone_dir();
        git(&c, &["reset", "-q", "--hard", back_to]);
        for r in git(&c, &["for-each-ref", "--format=%(refname)"]).lines() {
            if !r.starts_with("refs/armadai/") && r != git(&c, &["symbolic-ref", "HEAD"]) {
                git(&c, &["update-ref", "-d", r]);
            }
        }
        git(&c, &["reflog", "expire", "--expire=now", "--all"]);
        git(&c, &["gc", "-q", "--prune=now"]);
    }

    fn installed_by_copy(&self, version: &str, commit: &str) {
        put(&self.root(), ".armadai/project.yaml", "schema_version: 1\n");
        put(
            &self.root(),
            ".armadai/link-manifest.yaml",
            &format!(
                "version: 1\npacks:\n  demo:\n    source: '{}'\n    version: {version}\n    id: '{commit}'\n",
                self.url()
            ),
        );
    }
}

fn lost_line(what: &str, version: &str, commit: &str, url: &str) -> String {
    format!(
        "  warn: {what} demo {version}: commit {} is no longer in the cache of {url} and its snapshot is gone; run armadai pack update to lock a version the source still has",
        id12(commit)
    )
}

#[test]
fn sync_keeps_a_ref_to_each_locked_commit_and_survives_a_gc() {
    let (env, c1, c2) = released();
    ok(&env.run(&["pack", "add", "demo@^1.0"], &[]));
    ok(&env.run(&["pack", "sync"], &[]));
    assert_eq!(env.locked_refs(), format!("refs/armadai/locked/{c2}"));

    git(&env.origin(), &["tag", "-d", "demo-v1.1.0"]);
    env.gc_clone(&c1);
    git(&env.clone_dir(), &["cat-file", "-e", &c2]);
    let snapshot = env
        .config()
        .join("registry/packs")
        .join(armadai_core::registries::cache_key(&env.url()))
        .join("demo")
        .join(&c2);
    std::fs::remove_dir_all(&snapshot).unwrap();

    let r = env.run(&["pack", "sync"], &[]);
    ok(&r);
    assert!(!r.err.contains("is no longer in the cache"), "{}", r.err);
    assert_eq!(env.locked_refs(), format!("refs/armadai/locked/{c2}"));
    git(&env.clone_dir(), &["cat-file", "-e", &c2]);
    assert!(snapshot.join("marker").is_file());
    ok(&env.run(&["link"], &[]));
}

#[test]
fn sync_names_a_locked_commit_already_lost() {
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    env.reference(&env.url(), "^1", LOCK_C);
    let r = env.run(&["pack", "sync"], &[("LC_ALL", "C")]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    let line = lost_line("pack", "1.0.0", LOCK_C, &env.url());
    assert!(r.err_has(&line), "{}", r.err);
    // `git archive` is not run on the lost commit: no `git -C ...` failure, whatever the locale
    assert!(!r.err.contains("git -C"), "{}", r.err);
    assert!(!r.err.contains("not a valid object name"), "{}", r.err);
}

#[test]
fn sync_keeps_a_ref_to_the_commit_of_a_copied_pack() {
    let (env, c1, c2) = released();
    env.installed_by_copy("1.1.0", &c2);
    ok(&env.run(&["pack", "sync"], &[]));
    assert_eq!(env.locked_refs(), format!("refs/armadai/locked/{c2}"));

    git(&env.origin(), &["tag", "-d", "demo-v1.1.0"]);
    env.gc_clone(&c1);
    git(&env.clone_dir(), &["cat-file", "-e", &c2]);
    assert_eq!(env.locked_refs(), format!("refs/armadai/locked/{c2}"));
}

#[test]
fn sync_names_a_copied_pack_whose_commit_is_lost() {
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    env.installed_by_copy("1.0.0", LOCK_C);
    let r = env.run(&["pack", "sync"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    let line = lost_line("pack", "1.0.0", LOCK_C, &env.url());
    assert_eq!(r.err.lines().filter(|l| *l == line).count(), 1, "{}", r.err);
}

#[test]
fn sync_says_once_a_commit_both_locked_and_copied() {
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    // the copy's record first: `reference` then writes the project's own pack and lock
    env.installed_by_copy("1.0.0", LOCK_C);
    env.reference(&env.url(), "^1", LOCK_C);
    let r = env.run(&["pack", "sync"], &[("LC_ALL", "C")]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    let line = lost_line("pack", "1.0.0", LOCK_C, &env.url());
    assert_eq!(r.err.lines().filter(|l| *l == line).count(), 1, "{}", r.err);
}

#[test]
fn sync_recovers_from_a_rewritten_history() {
    let (env, _c1, c2) = released();
    ok(&env.run(&["pack", "add", "demo@^1.0"], &[]));
    ok(&env.run(&["pack", "sync"], &[]));

    git(
        &env.origin(),
        &["commit", "-q", "--amend", "-m", "rewritten"],
    );
    let head = git(&env.origin(), &["rev-parse", "HEAD"]);
    let line = format!(
        "  warn: the history of {} was rewritten at the source; its cache was reset to it",
        env.url()
    );

    let r = env.run(&["pack", "sync"], &[("LC_ALL", "C")]);
    ok(&r);
    assert!(r.err_has(&line), "{}", r.err);
    assert_eq!(git(&env.clone_dir(), &["rev-parse", "HEAD"]), head);
    // the reset leaves the ref that keeps a locked commit alive
    assert_eq!(env.locked_refs(), format!("refs/armadai/locked/{c2}"));

    let again = env.run(&["pack", "sync"], &[("LC_ALL", "C")]);
    ok(&again);
    assert!(!again.err.contains("was rewritten"), "{}", again.err);
}

#[cfg(unix)]
#[test]
fn pack_sync_moves_a_project_off_the_rc15_cache() {
    use armadai_core::registries::{cache_key, cache_key_rc15};
    let env = Env::new();
    let url = "https://example.com/Packs/demo.tar.gz";
    env.registries(&[url]);
    let path = archive_path(&env);
    ok(&env.run(&["pack", "add", "demo"], &[("PATH", &path)]));

    // play rc.15: both folders sit under the key it gave the URL
    let (new, old) = (cache_key(url), cache_key_rc15(url).unwrap());
    assert_ne!(new.to_lowercase(), old.to_lowercase());
    let reg = env.config().join("registry");
    for zone in ["packs", "starters"] {
        std::fs::rename(reg.join(zone).join(&new), reg.join(zone).join(&old)).unwrap();
    }
    let held = |zone: &str| tree(&reg.join(zone).join(&old));
    let (packs_before, starters_before) = (held("packs"), held("starters"));
    assert!(!packs_before.is_empty() && !starters_before.is_empty());

    // the source moves on to 1.1.0, the lock stays on 1.0.0
    let newer = archive_of(
        &env,
        &[
            ("armadai-packs.yaml", &index("1.1.0")),
            ("demo/pack.yaml", "name: demo\n"),
            (
                "demo/project.yaml",
                "schema_version: 1\ntargets: [claude]\n",
            ),
            ("demo/agents/a.md", "---\ndescription: d\n---\nA\n"),
            ("demo/marker", "1.1.0"),
        ],
    );

    // (1) link reads the old folder
    ok(&env.run(&["link", "--target", "claude"], &[]));
    assert!(env.root().join(".claude/agents/a.md").is_file());

    // (2) pack sync takes the locked snapshot over under the current key
    let sync = env.run(&["pack", "sync"], &[("PATH", &newer)]);
    ok(&sync);
    assert!(!sync.err.contains("warn:"), "{}", sync.err);
    let lock = env.text(".armadai/pack.lock");
    let hex = lock
        .lines()
        .find_map(|l| l.trim().strip_prefix("digest: sha256:"))
        .unwrap()
        .trim_matches('"')
        .to_string();
    let snapshot = reg
        .join("packs")
        .join(&new)
        .join("demo")
        .join(format!("sha256-{hex}"));
    assert!(snapshot.join("agents/a.md").is_file());
    let versions = std::fs::read_to_string(env.versions_path(url)).unwrap();
    assert!(versions.contains("- version: \"1.1.0\""), "{versions}");
    assert!(!versions.contains("\"1.0.0\""), "{versions}");

    // (3) the old folders were never written
    assert_eq!(held("packs"), packs_before);
    assert_eq!(held("starters"), starters_before);

    // (4) the current key is enough: the old folders can go
    for zone in ["packs", "starters"] {
        std::fs::rename(
            reg.join(zone).join(&old),
            env.dir.path().join(format!("gone-{zone}")),
        )
        .unwrap();
    }
    ok(&env.run(&["link", "--target", "claude"], &[]));
}

/// Every file under `dir` named `name`.
fn find_named(dir: &Path, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            found.extend(find_named(&p, name));
        } else if p.file_name().is_some_and(|n| n == name) {
            found.push(p);
        }
    }
    found
}

/// `tar -t` prints `é` as `\303\251` in the C locale: the name is decoded, not refused.
#[cfg(unix)]
#[test]
fn pack_sync_accepts_an_archive_with_a_unicode_name_in_the_c_locale() {
    let env = Env::new();
    let path = archive_of(
        &env,
        &[
            ("demo/pack.yaml", "name: demo\n"),
            (
                "demo/project.yaml",
                "schema_version: 1\ntargets: [claude]\n",
            ),
            ("demo/agents/a.md", "---\ndescription: d\n---\nA\n"),
            ("demo/é.md", "unicode body"),
        ],
    );
    env.registries(&["https://example.com/packs.tar.gz"]);
    let run = env.run(&["pack", "sync"], &[("PATH", &path), ("LC_ALL", "C")]);
    ok(&run);
    // `é` may come back decomposed (macOS): find the file by its extension and folder
    let found = find_named(&env.config().join("registry/starters"), "a.md");
    assert_eq!(found.len(), 1, "{found:?}\n{}{}", run.out, run.err);
    let demo = found[0].parent().unwrap().parent().unwrap();
    let names: Vec<_> = std::fs::read_dir(demo)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .filter(|n| n.to_string_lossy().ends_with(".md"))
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(
        std::fs::read_to_string(demo.join(&names[0])).unwrap(),
        "unicode body"
    );
}

/// A real `\` in a name stays refused: tar doubles it, the decoder gives it back.
#[cfg(unix)]
#[test]
fn pack_sync_refuses_an_archive_with_a_backslash_name() {
    let env = Env::new();
    let path = archive_of(
        &env,
        &[
            ("demo/pack.yaml", "name: demo\n"),
            (
                "demo/project.yaml",
                "schema_version: 1\ntargets: [claude]\n",
            ),
            ("demo/agents/a.md", "---\ndescription: d\n---\nA\n"),
            ("..\\x", "x"),
        ],
    );
    env.registries(&["https://example.com/packs.tar.gz"]);
    let run = env.run(&["pack", "sync"], &[("PATH", &path), ("LC_ALL", "C")]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    let line = "  warn: failed to sync starter source https://example.com/packs.tar.gz: refusing to extract archive https://example.com/packs.tar.gz: unsafe entry path './..\\x' (zip-slip guard)";
    assert!(run.err_has(line), "{}{}", run.out, run.err);
    assert!(find_named(&env.config().join("registry/starters"), "a.md").is_empty());
}

// ---- #502: the messages of a failing source escape what it cites ----

/// The source of `pack sync` and `pack add`, as `registries.yaml` writes it (escaped YAML),
/// with an ESC, a bidi mark and a secret in its query.
const HOSTILE_YAML: &str = "https://example.com/a\\e[31m\\u202eb.tar.gz?sig=SECRETSECRET";

/// A `curl` that fails with exit 22 and a stderr full of control characters and the URL.
fn hostile_curl(env: &Env) -> String {
    let bin = env.dir.path().join("hostilebin");
    std::fs::create_dir_all(&bin).unwrap();
    let curl = bin.join("curl");
    std::fs::write(
        &curl,
        "#!/bin/sh\nwhile [ $# -gt 1 ]; do shift; done\n\
         printf 'curl: (22) %s \\033[31m\\007 \\r\\342\\200\\256 end\\n' \"$1\" >&2\nexit 22\n",
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

/// What a failing `HOSTILE_YAML` source shows: the URL masked then escaped, once in the
/// prefix and once in the `curl` error, the `curl` stderr masked then escaped.
const HOSTILE_SHOWN: &str = "https://example.com/a\\u{1b}[31m\\u{202e}b.tar.gz?***";
const HOSTILE_DETAIL: &str = "failed (exit status: 22): curl: (22) https://example.com/a\\u{1b}[31m\\u{202e}b.tar.gz?*** \\u{1b}[31m\\u{7} \\u{d}\\u{202e} end";

fn no_raw_control(text: &str) {
    for bad in ['\u{1b}', '\u{7}', '\r', '\u{202e}'] {
        assert!(!text.contains(bad), "{bad:?} in {text:?}");
    }
    assert!(!text.contains("SECRETSECRET"), "{text}");
}

#[test]
fn sync_escapes_and_masks_a_failing_archive_source() {
    let env = Env::new();
    put(
        &env.config(),
        "registries.yaml",
        &format!("starters:\n  - url: \"{HOSTILE_YAML}\"\n"),
    );
    let path = hostile_curl(&env);
    let run = env.run(&["pack", "sync"], &[("PATH", &path)]);
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    no_raw_control(&run.err);
    let want = format!(
        "  warn: failed to sync starter source {HOSTILE_SHOWN}: download {HOSTILE_SHOWN} {HOSTILE_DETAIL}"
    );
    assert!(run.err_has(&want), "{}", run.err);
}

#[test]
fn add_escapes_a_failing_source() {
    let env = Env::new();
    let path = hostile_curl(&env);
    let source = "https://example.com/a\u{1b}[31m\u{202e}b.tar.gz?sig=SECRETSECRET";
    let run = env.run(
        &["pack", "add", "demo", "--source", source],
        &[("PATH", &path)],
    );
    assert_eq!(run.code, Some(1), "{}{}", run.out, run.err);
    no_raw_control(&run.err);
    let want = format!(
        "Error: warn: failed to sync starter source {HOSTILE_SHOWN}: download {HOSTILE_SHOWN} {HOSTILE_DETAIL}"
    );
    assert!(run.err_has(&want), "{}", run.err);
}

// ---- #502: the messages of `pack` quote what a source or a project file holds ----

/// `text` with each ESC in the form `printable` shows it.
fn shown_esc(text: &str) -> String {
    text.replace('\u{1b}', "\\u{1b}")
}

#[test]
fn sync_escapes_an_invalid_pack_name_from_the_index() {
    let env = Env::new();
    env.publish("1.0.0");
    put(
        &env.origin(),
        "armadai-packs.yaml",
        "format: 1\npacks:\n  - name: \"bad\\e[31m\"\n    path: demo\n    version: 1.0.0\n",
    );
    git(&env.origin(), &["add", "-A"]);
    git(&env.origin(), &["commit", "-qm", "hostile name"]);
    env.registries(&[&env.url()]);
    let run = env.run(&["pack", "sync"], &[]);
    assert!(
        run.err_has(
            "  warn: pack bad\\u{1b}[31m has an invalid name or version id: bad\\u{1b}[31m"
        ),
        "{}{}",
        run.out,
        run.err
    );
    assert!(!run.err.contains('\u{1b}'), "{:?}", run.err);
}

#[test]
fn sync_escapes_the_project_source_and_name_it_notes_and_syncs() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    // a source whose address holds an ESC: the origin folder is renamed
    let hostile = env.dir.path().join("origin\u{1b}[31m");
    std::fs::rename(env.origin(), &hostile).unwrap();
    let url = format!("file://{}", hostile.display());
    put(
        &env.root(),
        ".armadai/project.yaml",
        &format!(
            "schema_version: 1\npack: {{ name: \"demo\\e[31m\", source: \"{}\", version: '^1' }}\n",
            url.replace('\u{1b}', "\\e")
        ),
    );
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: \"{}\"\nresolved:\n  version: 1.0.0\n  tag: demo-v1.0.0\n  commit: '{c1}'\n",
            url.replace('\u{1b}', "\\e")
        ),
    );
    let run = env.run(&["pack", "sync"], &[]);
    let shown = shown_esc(&url);
    let note = format!(
        "note: {shown} comes from .armadai/project.yaml (pack demo\\u{{1b}}[31m), not from your registries.yaml"
    );
    assert!(run.err_has(&note), "{}{}", run.out, run.err);
    let synced = format!("Synced {shown}: 1 pack(s), 1 version(s)");
    assert!(run.out_has(&synced), "{}{}", run.out, run.err);
}

#[test]
fn add_escapes_the_cached_versions_it_lists() {
    let env = Env::new();
    let url = "https://example.com/hostile.git";
    seed_versions(
        &env,
        url,
        "format: 1\npacks:\n  demo:\n    path: demo\n    versions:\n      - { version: \"1.0.0-\\e[31m\", tag: demo-v1.0.0, commit: '1111111111111111111111111111111111111111' }\n",
    );
    env.registries(&[url]);
    let (path, _) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "add", "demo@^9"], &[("PATH", &path)]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: no cached version of pack demo matches ^9 (cached: 1.0.0-\\u{1b}[31m): run `armadai pack sync`"),
        "{}",
        r.err
    );
}

/// A project that references `demo` under a name holding an ESC (escaped YAML).
fn hostile_name_project(env: &Env, range: &str, commit: &str) {
    put(
        &env.root(),
        ".armadai/project.yaml",
        &format!(
            "schema_version: 1\npack: {{ name: \"demo\\e[31m\", source: '{}', version: '{range}' }}\n",
            env.url()
        ),
    );
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: '{}'\nresolved:\n  version: 1.0.0\n  tag: demo-v1.0.0\n  commit: '{commit}'\n",
            env.url()
        ),
    );
}

#[test]
fn update_outside_the_range_escapes_the_project_pack_name() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    hostile_name_project(&env, "^1", &c1);
    let r = env.run(&["pack", "update", "2.0.0"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack demo\\u{1b}[31m 2.0.0 is outside the range ^1 of .armadai/project.yaml; nothing was changed: change pack.version there to move to it"),
        "{}{}",
        r.out,
        r.err
    );
}

#[test]
fn update_with_no_matching_version_escapes_the_project_pack_name() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    hostile_name_project(&env, "^3", &c1);
    let r = env.run(&["pack", "update"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: no cached version of pack demo\\u{1b}[31m matches ^3 (cached: none): run `armadai pack sync`, or change pack.version in .armadai/project.yaml"),
        "{}{}",
        r.out,
        r.err
    );
    assert!(!r.err.contains('\u{1b}'), "{:?}", r.err);
}

#[test]
fn sync_escapes_the_lock_commit_it_cites_in_the_tag_warnings() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    env.registries(&[&env.url()]);
    // a lock whose commit holds an ESC (escaped YAML): the tag points elsewhere
    env.reference(&env.url(), "^1", &c1);
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: '{}'\nresolved:\n  version: 1.0.0\n  tag: demo-v1.0.0\n  commit: \"c\\e[31m0123456789abcdef\"\n",
            env.url()
        ),
    );
    let moved = env.run(&["pack", "sync"], &[]);
    // id12 keeps 12 bytes: `c`, ESC, `[31m`, then `012345`
    let line = format!(
        "  warn: tag demo-v1.0.0 of pack demo now points to {}, .armadai/pack.lock says c\\u{{1b}}[31m012345: the lock is kept (link uses its commit)",
        id12(&c1)
    );
    assert!(moved.err_has(&line), "{}{}", moved.out, moved.err);
    // the tag is gone: the other message
    git(&env.origin(), &["tag", "-d", "demo-v1.0.0"]);
    let gone = env.run(&["pack", "sync"], &[]);
    let line = "  warn: tag demo-v1.0.0 of pack demo no longer exists, .armadai/pack.lock keeps c\\u{1b}[31m012345";
    assert!(gone.err_has(line), "{}{}", gone.out, gone.err);
}

#[test]
fn sync_escapes_an_unreadable_index() {
    let env = Env::new();
    env.publish("1.0.0");
    put(
        &env.origin(),
        "armadai-packs.yaml",
        "format: 1\n\"\u{202e}k\": 1\n\"\u{202e}k\": 2\n",
    );
    git(&env.origin(), &["add", "-A"]);
    git(&env.origin(), &["commit", "-qm", "hostile index"]);
    env.registries(&[&env.url()]);
    let run = env.run(&["pack", "sync"], &[]);
    let file = env
        .config()
        .join("registry/starters")
        .join(armadai_core::registries::cache_key(&env.url()))
        .join("armadai-packs.yaml");
    let line = format!(
        "  warn: {} is not readable: duplicate mapping key: \\u{{202e}}k at line 3, column 1",
        file.display()
    );
    assert!(run.err_has(&line), "{}{}", run.out, run.err);
    assert!(!run.err.contains('\u{202e}'), "{:?}", run.err);
}

#[test]
fn sync_escapes_an_unreadable_versions_file() {
    let env = Env::new();
    env.publish("1.0.0");
    env.registries(&[&env.url()]);
    seed_versions(
        &env,
        &env.url(),
        "format: 1\npacks:\n  \"\u{202e}k\": {path: x}\n  \"\u{202e}k\": {path: y}\n",
    );
    let run = env.run(&["pack", "sync"], &[]);
    let line = format!(
        "  warn: {} is not readable: duplicate mapping key: \\u{{202e}}k at line 4, column 3",
        env.versions_path(&env.url()).display()
    );
    assert!(run.err_has(&line), "{}{}", run.out, run.err);
    assert!(!run.err.contains('\u{202e}'), "{:?}", run.err);
}

#[test]
fn add_escapes_the_pack_name_the_project_already_references() {
    let env = Env::new();
    put(
        &env.root(),
        ".armadai/project.yaml",
        &format!(
            "schema_version: 1\npack: {{ name: \"d\\e[31m\", source: '{URL}', version: '^1' }}\n"
        ),
    );
    let r = env.run(&["pack", "add", "demo"], &[]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: .armadai/project.yaml already references pack d\\u{1b}[31m: use `armadai pack update`"),
        "{}",
        r.err
    );
}

#[test]
fn add_in_several_sources_escapes_their_urls() {
    let env = Env::new();
    let (a, b) = (
        "https://example.com/a\u{1b}[31m.git",
        "https://example.com/b\u{202e}.git",
    );
    let body = "format: 1\npacks:\n  demo:\n    path: demo\n    versions:\n      - { version: 1.0.0, tag: demo-v1.0.0, commit: '1111111111111111111111111111111111111111' }\n";
    seed_versions(&env, a, body);
    seed_versions(&env, b, body);
    put(
        &env.config(),
        "registries.yaml",
        "starters:\n  - url: \"https://example.com/a\\e[31m.git\"\n  - url: \"https://example.com/b\\u202e.git\"\n",
    );
    let (path, _) = fake_tools(env.dir.path());
    let r = env.run(&["pack", "add", "demo"], &[("PATH", &path)]);
    assert_ne!(r.code, Some(0), "{}{}", r.out, r.err);
    assert!(
        r.err_has("Error: pack demo is in several of your sources (https://example.com/a\\u{1b}[31m.git, https://example.com/b\\u{202e}.git): pass --source <url>"),
        "{}",
        r.err
    );
}

#[test]
fn sync_escapes_the_locked_version_in_its_note() {
    let env = Env::new();
    let c1 = env.publish("1.0.0");
    git(&env.origin(), &["tag", "demo-v1.0.0"]);
    env.publish("1.1.0");
    git(&env.origin(), &["tag", "demo-v1.1.0"]);
    env.registries(&[&env.url()]);
    env.reference(&env.url(), "^1", &c1);
    put(
        &env.root(),
        ".armadai/pack.lock",
        &format!(
            "format: 1\npack: demo\nsource: '{}'\nresolved:\n  version: \"1.0.0-a\\e[31m\"\n  tag: demo-v1.0.0\n  commit: '{c1}'\n",
            env.url()
        ),
    );
    let run = env.run(&["pack", "sync"], &[]);
    let line = "note: pack demo 1.1.0 is in the cache (locked: 1.0.0-a\\u{1b}[31m): run `armadai pack update`";
    assert!(run.err_has(line), "{}{}", run.out, run.err);
    assert!(!run.err.contains('\u{1b}'), "{:?}", run.err);
}

#[test]
fn add_escapes_the_parse_error_of_project_yaml() {
    let env = Env::new();
    put(
        &env.root(),
        ".armadai/project.yaml",
        "schema_version: 1\n\"\u{202e}k\": 1\n\"\u{202e}k\": 2\n",
    );
    let r = env.run(&["pack", "add", "demo"], &[]);
    let line = format!(
        "Error: {}: duplicate mapping key: \\u{{202e}}k at line 3, column 1",
        env.root()
            .canonicalize()
            .unwrap()
            .join(".armadai/project.yaml")
            .display()
    );
    assert!(r.err_has(&line), "{}{}", r.out, r.err);
}
