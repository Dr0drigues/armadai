//! Remote starter registries (B2 Lot B): fetch starter packs from git (Lot 1)
//! or archive (Lot 2) sources into a cache, discovered by the existing
//! `StarterPack` convention (+ an optional `armadai-starters.yaml` manifest).
//!
//! Cache-dir resolution and pack discovery (`starters_cache_dir`,
//! `discover_packs`) live in `armadai_core::starter` — pure filesystem/YAML
//! logic with no coupling to fetching, re-exported here for the fetchers
//! below (which own the git/archive sync path).

use std::path::{Path, PathBuf};

use armadai_core::project::find_project_config;
use armadai_core::registries::{
    RegistrySource, SourceKind, cache_key, load_user_registries, mask_url_secrets, redact_url,
};
#[cfg(test)]
use armadai_core::starter::discover_packs;
pub use armadai_core::starter::starters_cache_dir;
use armadai_core::starter::{printable, printable_text};

/// Cache dir for one source URL.
pub fn source_cache_dir(url: &str) -> PathBuf {
    starters_cache_dir().join(cache_key(url))
}

/// Gather typed starter registry sources (user ∪ project), deduplicated by
/// URL. Keeps the full [`RegistrySource`] so `sync_starters` can dispatch via
/// `resolved_kind()` with an explicit `kind:` honored when set.
pub fn effective_starter_sources() -> Vec<RegistrySource> {
    let user = load_user_registries();
    let project = find_project_config()
        .map(|(_, cfg)| cfg)
        .and_then(|cfg| cfg.registries);

    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let project_starters = project.map(|cfg| cfg.starters).unwrap_or_default();
    for source in user.starters.into_iter().chain(project_starters) {
        if seen.insert(source.url.clone()) {
            out.push(source);
        }
    }
    out
}

pub trait StarterFetcher {
    fn fetch(&self, url: &str, dest: &Path) -> anyhow::Result<()>;
}

/// Git-backed fetcher: clone if absent, else pull. Shells out to `git`.
pub struct GitFetcher;

impl StarterFetcher for GitFetcher {
    fn fetch(&self, url: &str, dest: &Path) -> anyhow::Result<()> {
        let result = fetch_git(url, dest);
        // on every way out: a failed run leaves what git wrote of the URL just the same
        scrub_cache(dest);
        result
    }
}

fn fetch_git(url: &str, dest: &Path) -> anyhow::Result<()> {
    if dest.join(".git").is_dir() {
        let dir = path_arg(dest)?;
        // An older cache holds the raw URL: record the masked one before fetching.
        mask_remote(dir, url)?;
        git_with_url(&["-C", dir, "fetch", "--force", "-q"], url)?;
        // before anything is updated: a refused tree leaves the cache as it was
        check_tree(dir, "FETCH_HEAD", url)?;
        // The cache keeps nothing of its own, so a reset loses nothing: it is how
        // an origin whose history was rewritten (amend, forced branch) is followed.
        let args = [
            "-C",
            dir,
            "merge-base",
            "--is-ancestor",
            "HEAD",
            "FETCH_HEAD",
        ];
        // A cache cloned from an empty origin has no HEAD yet: nothing to compare.
        let has_head = std::process::Command::new("git")
            .args(["-C", dir, "rev-parse", "--verify", "-q", "HEAD"])
            .output()?
            .status
            .success();
        let code = if has_head {
            std::process::Command::new("git")
                .args(args)
                .output()?
                .status
                .code()
        } else {
            Some(0)
        };
        match code {
            Some(0) => {}
            Some(1) => eprintln!("{}", history_rewritten_warning(url)),
            _ => anyhow::bail!(masked(
                anyhow::anyhow!("git {} failed", args.join(" ")),
                url
            )),
        }
        run_git(&["-C", dir, "reset", "--hard", "-q", "FETCH_HEAD"]).map_err(|e| masked(e, url))?;
    } else {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Cloned without a checkout next to `dest`, its names checked, then moved in:
        // a refused source leaves no folder in the cache. The clone gets the masked URL
        // and the real one through the environment, so `origin` is masked from the start.
        let parent = dest
            .parent()
            .ok_or_else(|| anyhow::anyhow!("no parent directory for {}", dest.display()))?;
        sweep_orphans(parent, STAGING_PREFIX, true);
        let staging = private_tempdir(
            &format!(
                "{STAGING_PREFIX}{}+",
                dest.file_name().unwrap_or_default().to_string_lossy()
            ),
            parent,
        )?;
        let clone = staging.path().join("new");
        let dir = path_arg(&clone)?;
        git_with_url(
            &[
                "clone",
                "--depth",
                "1",
                "--no-checkout",
                "-q",
                // a source starting with `-` is a URL, never an option
                "--",
                &redact_url(url),
                dir,
            ],
            url,
        )?;
        // an empty origin has no HEAD: nothing to check or check out
        if has_commit(dir, "HEAD")? {
            check_tree(dir, "HEAD", url)?;
            run_git(&["-C", dir, "reset", "--hard", "-q", "HEAD"]).map_err(|e| masked(e, url))?;
        }
        std::fs::rename(&clone, dest)?;
    }
    Ok(())
}

fn has_commit(dir: &str, rev: &str) -> anyhow::Result<bool> {
    Ok(std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--verify", "-q", rev])
        .output()?
        .status
        .success())
}

/// Refuse a source whose git tree at `rev` holds an entry name that [`entry_name_is_safe`]
/// refuses, before any checkout: the names an archive may not carry, a git source may not
/// either. The message names the source masked and the entry escaped.
fn check_tree(dir: &str, rev: &str, url: &str) -> anyhow::Result<()> {
    // run apart from `git_output`, which trims: a name may start with a newline
    let out = std::process::Command::new("git")
        .args(["-C", dir, "ls-tree", "-r", "-z", "--name-only", rev])
        .output()?;
    if !out.status.success() {
        anyhow::bail!(masked(
            anyhow::anyhow!(git_failure(
                &["-C", dir, "ls-tree", rev],
                &String::from_utf8_lossy(&out.stderr)
            )),
            url
        ));
    }
    for name in out.stdout.split(|b| *b == 0).filter(|n| !n.is_empty()) {
        // a name that is not valid UTF-8 is refused, shown escaped (lossy)
        let valid = std::str::from_utf8(name).ok();
        let name = String::from_utf8_lossy(name);
        if !valid.is_some_and(entry_name_is_safe) {
            anyhow::bail!(
                "refusing source {}: unsafe entry path '{}' in its git tree",
                printable(&redact_url(url)),
                printable(&name)
            );
        }
    }
    Ok(())
}

/// Record `redact_url(url)` as the remote of the clone in `dir`: the raw URL may hold a
/// secret, and `.git/config` is not ours alone. No-op when the URL has nothing to mask.
fn mask_remote(dir: &str, url: &str) -> anyhow::Result<()> {
    let shown = redact_url(url);
    if shown == url {
        return Ok(());
    }
    run_git(&["-C", dir, "remote", "set-url", "--", "origin", &shown]).map_err(|e| masked(e, url))
}

/// Like [`git_output`], for a run that talks to the source: git gets the real URL for
/// the masked one of `origin` through its environment (`url.<real>.insteadOf`, git 2.31+),
/// so the secret stays out of `.git/config` and out of the argv of `git`. `-c` would
/// split the key at the first `=`, which a query may contain.
fn git_with_url(args: &[&str], url: &str) -> anyhow::Result<String> {
    let out = std::process::Command::new("git")
        .args(args)
        .envs(rewrite_env(url))
        .output()?;
    if !out.status.success() {
        return Err(masked(
            anyhow::anyhow!(git_failure(args, &String::from_utf8_lossy(&out.stderr))),
            url,
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The environment that makes git read the masked URL of `origin` as `url`; empty when
/// the URL has nothing to mask.
fn rewrite_env(url: &str) -> Vec<(&'static str, String)> {
    let shown = redact_url(url);
    if shown == url {
        return Vec::new();
    }
    vec![
        ("GIT_CONFIG_COUNT", "1".into()),
        ("GIT_CONFIG_KEY_0", format!("url.{url}.insteadOf")),
        ("GIT_CONFIG_VALUE_0", shown),
    ]
}

/// Remove what git wrote of the source URL outside `.git/config`: `FETCH_HEAD` and the
/// reflogs (an old cache holds `clone: from <url>`). Nothing of ours reads them.
fn scrub_cache(dest: &Path) {
    let git = dest.join(".git");
    let _ = std::fs::remove_file(git.join("FETCH_HEAD"));
    let _ = std::fs::remove_dir_all(git.join("logs"));
}

/// The warning for a source whose history was rewritten, its URL masked then escaped.
fn history_rewritten_warning(url: &str) -> String {
    format!(
        "  warn: the history of {} was rewritten at the source; its cache was reset to it",
        printable(&redact_url(url))
    )
}

fn run_git(args: &[&str]) -> anyhow::Result<()> {
    git_output(args).map(|_| ())
}

/// Stdout of a `git` run (trimmed); failures are masked by [`git_failure`].
pub(crate) fn git_output(args: &[&str]) -> anyhow::Result<String> {
    let out = std::process::Command::new("git").args(args).output()?;
    if !out.status.success() {
        anyhow::bail!(git_failure(args, &String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Give a clone its whole history and every tag: `pack sync` extracts any version
/// from it. The `--depth 1` clone of `init --pack` is completed in place.
pub(crate) fn complete_clone(dest: &Path, url: &str) -> anyhow::Result<()> {
    let dir = path_arg(dest)?;
    let shallow = dest.join(".git").join("shallow").exists();
    let mut args = vec!["-C", dir, "fetch"];
    if shallow {
        args.push("--unshallow");
    }
    // A tag deleted in the origin is deleted here too (`pack sync` reports it as gone);
    // `--tags` would turn pruning off, `--prune-tags` fetches the tags by itself.
    args.extend(["--force", "--prune", "--prune-tags", "-q"]);
    let result = git_with_url(&args, url).map(|_| ());
    scrub_cache(dest);
    result
}

/// A path as a `git` argument; a path that is not UTF-8 is an error, never `.`.
pub(crate) fn path_arg(path: &Path) -> anyhow::Result<&str> {
    path.to_str()
        .ok_or_else(|| anyhow::anyhow!("path {} is not valid UTF-8", path.display()))
}

/// `err` with the credentials of `url` masked: git names the remote in its messages
/// but the argv of a `-C <dir>` run does not, so [`git_failure`] cannot see it.
fn masked(err: anyhow::Error, url: &str) -> anyhow::Error {
    anyhow::anyhow!(mask_url_secrets(&err.to_string(), url))
}

/// The error for a failed `git` run, with any URL credential in argv or stderr masked.
pub(crate) fn git_failure(args: &[&str], stderr: &str) -> String {
    let msg = format!("git {} failed: {}", args.join(" "), stderr.trim());
    // mask first: an escaped URL would no longer be found in the text
    printable_text(
        &args
            .iter()
            .fold(msg, |msg, arg| mask_url_secrets(&msg, arg)),
    )
}

/// Check whether an archive entry's path is safe to extract under a fixed
/// `dest` directory (zip-slip guard).
///
/// Rejects:
/// - an absolute path (leading `/`, i.e. a `RootDir` path component),
/// - any `..` (`ParentDir`) path component, at any depth,
/// - Windows-style separators (`\`) or a drive-absolute prefix (`C:\...`,
///   `C:/...`) — we only expect POSIX-style entries from `tar -tzf`/
///   `unzip -Z1`, so anything shaped like this is already suspicious and
///   `Path` on a non-Windows host wouldn't otherwise recognize it as
///   absolute.
///
/// Pure and testable in isolation from the actual shell-out extraction.
fn archive_entry_is_safe(name: &str) -> bool {
    if name.is_empty() || name.contains('\\') {
        return false;
    }
    let mut chars = name.chars();
    if let (Some(letter), Some(':')) = (chars.next(), chars.next())
        && letter.is_ascii_alphabetic()
    {
        // Drive-absolute, e.g. `C:/foo` — not a `RootDir` component on a
        // non-Windows host, so it must be checked explicitly.
        return false;
    }
    !Path::new(name).components().any(|c| {
        matches!(
            c,
            std::path::Component::RootDir | std::path::Component::ParentDir
        )
    })
}

/// [`archive_entry_is_safe`] and no control character (a newline or an escape in a name
/// forges lines in every listing): the one rule for an archive entry and a git tree entry.
fn entry_name_is_safe(name: &str) -> bool {
    archive_entry_is_safe(name) && !name.chars().any(char::is_control)
}

/// `program` with stdin closed: `tar`, `unzip` and `curl` never wait on the terminal.
fn tool(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    cmd.stdin(std::process::Stdio::null());
    cmd
}

/// Undo the escaping `tar -t` applies to a listed name (bsdtar and GNU tar alike, in the C
/// locale and in a UTF-8 one): `\ooo` for a byte it never prints raw (control, DEL, >= 0x80),
/// `\\` for a real backslash, `\n` `\t` `\r` `\a` `\b` `\f` `\v`. A `\` followed by
/// anything else (so `\101`, an `A` tar would print as is) is kept, so a name that held a real
/// backslash is never turned into a safe-looking one: [`archive_entry_is_safe`] still
/// refuses it. `None` when the decoded bytes are not UTF-8.
#[cfg(test)]
fn decode_tar_name(line: &[u8]) -> Option<String> {
    String::from_utf8(decode_tar_bytes(line)).ok()
}

/// The bytes of a listed `tar -t` name, escapes undone ([`decode_tar_name`] without the UTF-8 check).
fn decode_tar_bytes(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(line.len());
    let mut i = 0;
    while i < line.len() {
        let b = line[i];
        i += 1;
        if b != b'\\' {
            out.push(b);
            continue;
        }
        let rest = &line[i..];
        let octal = rest
            .get(..3)
            .filter(|d| d.iter().all(|c| (b'0'..=b'7').contains(c)));
        let decoded = match (octal, rest.first()) {
            (Some(d), _) => {
                let v = d.iter().fold(0u32, |v, c| v * 8 + u32::from(c - b'0'));
                u8::try_from(v)
                    .ok()
                    .filter(|v| *v < 0x20 || *v == 0x7f || *v >= 0x80)
                    .map(|v| (v, 3))
            }
            (None, Some(c)) => match c {
                b'\\' => Some((b'\\', 1)),
                b'n' => Some((b'\n', 1)),
                b't' => Some((b'\t', 1)),
                b'r' => Some((b'\r', 1)),
                b'a' => Some((0x07, 1)),
                b'b' => Some((0x08, 1)),
                b'f' => Some((0x0c, 1)),
                b'v' => Some((0x0b, 1)),
                _ => None,
            },
            (None, None) => None,
        };
        match decoded {
            Some((v, used)) => {
                out.push(v);
                i += used;
            }
            None => out.push(b'\\'),
        }
    }
    out
}

/// List entry paths inside an archive without extracting it, so they can be
/// validated by [`archive_entry_is_safe`] before anything is written to disk.
///
/// The listing is read as it comes: past `limits` (entries, length of one name,
/// total length of the names) the lister is killed and the archive refused, so a
/// small archive declaring huge names never fills memory.
fn list_archive_entries(
    archive: &Path,
    is_zip: bool,
    label: &str,
    limits: ExtractLimits,
) -> anyhow::Result<Vec<String>> {
    use std::io::{BufRead, Read};
    let mut cmd = if is_zip {
        let mut c = tool("unzip");
        // Under `C` or `POSIX`, `unzip -Z1` turns a byte it cannot print into `?`, and the
        // name would pass the guard: ask for a UTF-8 locale so it prints the raw byte.
        // shortcut: where `C.UTF-8` does not exist (measured on macOS only, not on Linux)
        // the name may still print as `?`, which is safe to extract and never a path escape.
        c.env("LC_ALL", "C.UTF-8").arg("-Z1").arg(archive);
        c
    } else {
        let mut c = tool("tar");
        c.arg("-tzf").arg(archive);
        c
    };
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    // Drained apart (a full stderr pipe would stall the lister); its first KiB is kept.
    let mut stderr = child.stderr.take().expect("piped stderr");
    let stderr = std::thread::spawn(move || {
        let mut kept = Vec::new();
        let _ = (&mut stderr).take(1024).read_to_end(&mut kept);
        let _ = std::io::copy(&mut stderr, &mut std::io::sink());
        kept
    });
    let mut stdout = std::io::BufReader::new(child.stdout.take().expect("piped stdout"));
    let (mut entries, mut names_bytes, mut line) = (Vec::new(), 0usize, Vec::new());
    let mut bad_name: Option<String> = None;
    let refusal = loop {
        line.clear();
        let max_line = limits.name_bytes as u64 + 1; // the name and its newline
        // A read error refuses too, so the lister is still killed and reaped below.
        match (&mut stdout).take(max_line).read_until(b'\n', &mut line) {
            Ok(0) => break None,
            Ok(_) => {}
            Err(e) => break Some(format!("cannot read its listing: {e}")),
        }
        if line.pop_if(|b| *b == b'\n').is_none() && line.len() > limits.name_bytes {
            break Some(format!(
                "an entry name is longer than {} bytes",
                limits.name_bytes
            ));
        }
        if line.is_empty() {
            continue;
        }
        names_bytes += line.len();
        if names_bytes > limits.names_bytes {
            break Some(format!(
                "its entry names exceed {} bytes in total",
                limits.names_bytes
            ));
        }
        if entries.len() == limits.entries {
            break Some(format!("more than the {} entries allowed", limits.entries));
        }
        // `unzip -Z1` prints names raw; only `tar -t` escapes them.
        let bytes = if is_zip {
            line.clone()
        } else {
            decode_tar_bytes(&line)
        };
        match String::from_utf8(bytes) {
            Ok(name) => entries.push(name),
            // not valid UTF-8: refused like any unsafe name, shown escaped (lossy)
            Err(e) => {
                bad_name = Some(String::from_utf8_lossy(e.as_bytes()).into_owned());
                break None;
            }
        }
    };
    if let Some(bad) = bad_name {
        let _ = child.kill();
        let _ = child.wait();
        anyhow::bail!(
            "refusing to extract archive {label}: unsafe entry path '{}' (zip-slip guard)",
            printable(&bad)
        );
    }
    if let Some(reason) = refusal {
        let _ = child.kill();
        let _ = child.wait();
        anyhow::bail!("refusing archive {label}: {reason}");
    }
    let status = child.wait()?;
    let stderr = stderr.join().unwrap_or_default();
    if !status.success() {
        anyhow::bail!(
            "failed to list archive entries for {label}: {}",
            printable_text(&String::from_utf8_lossy(&stderr))
        );
    }
    Ok(entries)
}

/// Extract a downloaded archive (.tar.gz/.tgz or .zip) into `dest` by shelling
/// out to system `tar`/`unzip` (no extra crate). `dest` is created.
///
/// Before extracting, every entry is listed and validated with
/// [`archive_entry_is_safe`]: a malicious archive with a `../../etc/x` or
/// absolute-path entry (zip-slip) is rejected up front rather than allowed to
/// write outside `dest`. `label` names the archive in messages. An archive over
/// `limits` (entry count, then total file size) is refused before extraction.
pub(crate) fn extract_archive(
    archive: &Path,
    dest: &Path,
    label: &str,
    limits: ExtractLimits,
) -> anyhow::Result<()> {
    std::fs::create_dir_all(dest)?;
    let name = archive.to_string_lossy().to_lowercase();
    let is_zip = name.ends_with(".zip");

    let entries = list_archive_entries(archive, is_zip, label, limits)?;
    check_extracted_size(archive, is_zip, limits.bytes, label)?;
    if let Some(unsafe_entry) = entries.iter().find(|e| !entry_name_is_safe(e)) {
        anyhow::bail!(
            "refusing to extract archive {label}: unsafe entry path '{}' (zip-slip guard)",
            printable(unsafe_entry)
        );
    }

    // `-P ""`: an encrypted entry fails instead of prompting for a password on the tty.
    let status = if is_zip {
        tool("unzip")
            .args([
                "-q",
                "-o",
                "-P",
                "",
                archive.to_str().unwrap_or(""),
                "-d",
                dest.to_str().unwrap_or(""),
            ])
            .status()?
    } else {
        // .tar.gz / .tgz
        tool("tar")
            .args([
                "-xzf",
                archive.to_str().unwrap_or(""),
                "-C",
                dest.to_str().unwrap_or(""),
            ])
            .status()?
    };
    if !status.success() {
        anyhow::bail!("failed to extract archive {label}");
    }
    Ok(())
}

/// Upper bounds on what one archive may hold once extracted.
#[derive(Clone, Copy)]
pub(crate) struct ExtractLimits {
    /// Total size of its files.
    bytes: u64,
    /// Number of entries (files, directories, links): each costs an inode.
    entries: usize,
    /// Length of one entry name, in bytes.
    name_bytes: usize,
    /// Total length of the entry names: what the listing keeps in memory.
    names_bytes: usize,
}

pub(crate) const EXTRACT_LIMITS: ExtractLimits = ExtractLimits {
    bytes: 1 << 30, // 1 GiB
    entries: 100_000,
    // PATH_MAX on Linux (macOS: 1024): a longer name cannot be extracted anyway.
    name_bytes: 4096,
    // 100,000 names of 670 bytes on average; real packs hold names under 200 bytes.
    names_bytes: 64 << 20, // 64 MiB
};

/// Refuse an archive whose files add up to more than `max_bytes`, by streaming their
/// contents (`tar -xO`, `unzip -p`) and counting, before anything is written to disk.
fn check_extracted_size(
    archive: &Path,
    is_zip: bool,
    max_bytes: u64,
    label: &str,
) -> anyhow::Result<()> {
    use std::io::Read;
    let mut cmd = if is_zip {
        let mut c = tool("unzip");
        c.args(["-p", "-P", ""]).arg(archive);
        c
    } else {
        let mut c = tool("tar");
        c.arg("-xzOf").arg(archive);
        c
    };
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let mut stdout = child.stdout.take().expect("piped stdout");
    let (mut total, mut buf) = (0u64, vec![0u8; 64 * 1024]);
    loop {
        let n = stdout.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > max_bytes {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!(
                "refusing archive {label}: its files exceed {max_bytes} bytes once extracted"
            );
        }
    }
    // A corrupt archive is reported by the extraction itself.
    let _ = child.wait();
    Ok(())
}

/// Archive-backed fetcher: download via `curl`, then extract via `tar`/`unzip`.
pub struct ArchiveFetcher;

impl StarterFetcher for ArchiveFetcher {
    fn fetch(&self, url: &str, dest: &Path) -> anyhow::Result<()> {
        fetch_archive("curl", url, dest, &std::env::temp_dir())
    }
}

/// Download into a private temp dir under `tmp_root`, extract into a staging dir next
/// to `dest`, check it, then swap it in: a failed sync leaves the previous cache intact
/// and a partial pack is never visible. Both temp dirs are removed on return; ones a
/// killed sync left behind are swept on the next sync (see [`sweep_orphans`]).
fn fetch_archive(curl: &str, url: &str, dest: &Path, tmp_root: &Path) -> anyhow::Result<()> {
    let shown = printable(&redact_url(url));
    let parent = dest
        .parent()
        .ok_or_else(|| anyhow::anyhow!("no parent directory for {}", dest.display()))?;
    // `+` never occurs in a cache key: no other source's prefix can match this one.
    let staging_prefix = format!(
        "{STAGING_PREFIX}{}+",
        dest.file_name().unwrap_or_default().to_string_lossy()
    );
    sweep_orphans(parent, STAGING_PREFIX, true);
    sweep_orphans(tmp_root, "armadai-dl-", false);

    let download = private_tempdir("armadai-dl-", tmp_root)?;
    // The extension makes extract_archive pick tar vs unzip.
    let src = download
        .path()
        .join(format!("archive.{}", archive_ext(url)));
    download_to(curl, url, &src)?;

    // Same filesystem as `dest`, so the swap is a rename; the leading dot keeps it
    // out of pack discovery even if a crash leaves it behind.
    std::fs::create_dir_all(parent)
        .and_then(|()| private_tempdir(&staging_prefix, parent))
        .map_err(|e| anyhow::anyhow!("cannot stage {shown} in {}: {e}", parent.display()))
        .and_then(|staging| {
            let new = staging.path().join("new");
            extract_archive(&src, &new, &shown, EXTRACT_LIMITS)?;
            reject_escaping_links(&new, &shown)?;
            swap_in(&new, dest, &staging.path().join("old"))
                .map_err(|e| anyhow::anyhow!("could not install archive {shown}: {e}"))
        })
}

/// Replace `dest` (if any) by `new`, parking the old copy at `old`; if `new` cannot
/// take its place, the old copy goes back. A symlinked `dest` is replaced, not followed.
fn swap_in(new: &Path, dest: &Path, old: &Path) -> anyhow::Result<()> {
    let had_old = std::fs::symlink_metadata(dest).is_ok();
    if had_old {
        std::fs::rename(dest, old)
            .map_err(|e| anyhow::anyhow!("cannot move {} aside: {e}", dest.display()))?;
    }
    if let Err(e) = std::fs::rename(new, dest) {
        if had_old {
            let _ = std::fs::rename(old, dest);
        }
        anyhow::bail!("cannot move the new copy to {}: {e}", dest.display());
    }
    Ok(())
}

/// How old a temp dir must be before a sync treats it as left by a killed run.
const ORPHAN_AGE: std::time::Duration = std::time::Duration::from_secs(3600);

/// Name prefix of a sync's staging dir: `<prefix><cache key>+<random>`.
const STAGING_PREFIX: &str = ".armadai-staging-";

/// Remove `prefix*` dirs in `dir` older than [`ORPHAN_AGE`], whatever source left them.
/// With `restore`, they are staging dirs: a source whose cache dir (`<cache key>` in
/// their name) is missing first gets back the copy an interrupted swap parked in `old`.
fn sweep_orphans(dir: &Path, prefix: &str, restore: bool) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().is_ok_and(|age| age > ORPHAN_AGE));
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix(prefix).filter(|_| stale) else {
            continue;
        };
        // `+` never occurs in a cache key.
        if restore && let Some((key, _)) = rest.split_once('+') {
            let dest = dir.join(key);
            if !key.is_empty() && std::fs::symlink_metadata(&dest).is_err() {
                let _ = std::fs::rename(path.join("old"), &dest);
            }
        }
        let _ = std::fs::remove_dir_all(&path);
    }
}

/// A uniquely named temp dir, private (0700) on unix, removed on drop.
pub(crate) fn private_tempdir(prefix: &str, parent: &Path) -> std::io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix);
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    builder.tempdir_in(parent)
}

/// Refuse an extracted tree holding a symlink that resolves outside `root`
/// (or nowhere): a pack must not reach the rest of the disk through its cache.
pub(crate) fn reject_escaping_links(root: &Path, label: &str) -> anyhow::Result<()> {
    let root = root.canonicalize()?;
    let mut dirs = vec![root.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            let kind = std::fs::symlink_metadata(&path)?.file_type();
            if kind.is_symlink() {
                let link = printable(
                    &path
                        .strip_prefix(&root)
                        .unwrap_or(&path)
                        .display()
                        .to_string(),
                );
                match path.canonicalize() {
                    Err(_) => anyhow::bail!("refusing archive {label}: link '{link}' is dangling"),
                    Ok(t) if !t.starts_with(&root) => anyhow::bail!(
                        "refusing archive {label}: link '{link}' points outside the archive"
                    ),
                    Ok(_) => {}
                }
            } else if kind.is_dir() {
                dirs.push(path);
            }
        }
    }
    Ok(())
}

fn archive_ext(url: &str) -> &'static str {
    let u = url.to_lowercase();
    let u = u.split(['?', '#']).next().unwrap_or_default();
    if u.ends_with(".zip") {
        "zip"
    } else if u.ends_with(".tgz") {
        "tgz"
    } else {
        "tar.gz"
    }
}

/// Upper bounds for one archive download (curl `--max-time`, `--max-filesize`).
const DOWNLOAD_MAX_SECS: &str = "300";
const DOWNLOAD_MAX_BYTES: &str = "104857600"; // 100 MiB

/// Download `url` to `out` with the `curl` program (`update` uses it too).
/// HTTPS only, redirects followed (still HTTPS), proxies from the standard env vars.
/// `-q` (must stay first) ignores `.curlrc`, which could e.g. turn TLS checks off;
/// `--globoff` keeps `{}`/`[]` in the URL literal instead of expanding to many requests.
/// On any failure `out` is removed, so a truncated file is never extracted.
pub(crate) fn download_to(curl: &str, url: &str, out: &Path) -> anyhow::Result<()> {
    let shown = printable(&redact_url(url));
    if !url
        .get(..8)
        .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
    {
        anyhow::bail!("download {shown} refused: archive sources must use an https:// URL");
    }
    let result = tool(curl)
        .args([
            "-q",
            "--globoff",
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            DOWNLOAD_MAX_SECS,
            "--max-filesize",
            DOWNLOAD_MAX_BYTES,
            "-o",
        ])
        .arg(out)
        .arg(url)
        .output();
    let output = match result {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => anyhow::bail!(
            "download {shown} failed: `{curl}` not found in PATH; install curl (bundled with Windows 10+, macOS and most Linux distributions)"
        ),
        Err(e) => anyhow::bail!("download {shown} failed: could not run `{curl}`: {e}"),
    };
    if !output.status.success() {
        let _ = std::fs::remove_file(out);
        anyhow::bail!(
            "download {shown} failed ({}): {}",
            output.status,
            printable_text(&mask_url_secrets(
                String::from_utf8_lossy(&output.stderr).trim(),
                url
            ))
        );
    }
    Ok(())
}

/// Fetch one source into its cache dir. Git only in Lot 1; archive is Lot 2.
pub fn fetch_starter_source(source: &RegistrySource) -> anyhow::Result<PathBuf> {
    let dest = source_cache_dir(&source.url);
    match source.resolved_kind() {
        SourceKind::Git => {
            GitFetcher.fetch(&source.url, &dest)?;
            Ok(dest)
        }
        SourceKind::Archive => {
            ArchiveFetcher.fetch(&source.url, &dest)?;
            Ok(dest)
        }
    }
}

/// The warning for a source that failed to sync, with its credentials masked
/// in the URL and in the error (git echoes its argv and URL).
pub(crate) fn sync_warning(url: &str, err: &anyhow::Error) -> String {
    let line = format!(
        "  warn: failed to sync starter source {}: {err}",
        printable(&redact_url(url))
    );
    mask_url_secrets(&line, url)
}

/// Sync all sources; warn+continue on failure. Returns the URLs that failed to sync.
pub fn sync_starters(sources: &[RegistrySource]) -> Vec<String> {
    let mut failed = Vec::new();
    for s in sources {
        if let Err(e) = fetch_starter_source(s) {
            eprintln!("{}", sync_warning(&s.url, &e));
            failed.push(s.url.clone());
        }
    }
    failed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(p: &Path, s: &str) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, s).unwrap();
    }

    #[test]
    fn discover_by_convention_scans_pack_yaml() {
        let tmp = std::env::temp_dir().join(format!("armadai-st-conv-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        write(&tmp.join("rust-qa/pack.yaml"), "name: rust-qa\n");
        write(&tmp.join("nested/web/pack.yaml"), "name: web\n");
        write(&tmp.join("not-a-pack/readme.md"), "x");
        let packs = discover_packs(&tmp);
        let names: Vec<_> = packs
            .iter()
            .filter_map(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"rust-qa".to_string()));
        assert!(names.contains(&"web".to_string()));
        assert!(!names.iter().any(|n| n == "not-a-pack"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn discover_with_manifest_restricts_to_listed() {
        let tmp = std::env::temp_dir().join(format!("armadai-st-man-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        write(&tmp.join("rust-qa/pack.yaml"), "name: rust-qa\n");
        write(&tmp.join("hidden/pack.yaml"), "name: hidden\n");
        write(
            &tmp.join("armadai-starters.yaml"),
            "packs:\n  - path: rust-qa\n",
        );
        let packs = discover_packs(&tmp);
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].file_name().unwrap().to_string_lossy(), "rust-qa");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn archive_entry_is_safe_accepts_normal_nested_path() {
        assert!(archive_entry_is_safe("dir/sub/file.txt"));
    }

    #[test]
    fn archive_entry_is_safe_accepts_flat_path() {
        assert!(archive_entry_is_safe("a/b/c"));
    }

    #[test]
    fn archive_entry_is_safe_rejects_leading_parent_dir() {
        assert!(!archive_entry_is_safe("../escape"));
    }

    #[test]
    fn archive_entry_is_safe_rejects_embedded_parent_dir() {
        assert!(!archive_entry_is_safe("a/../../b"));
    }

    #[test]
    fn archive_entry_is_safe_rejects_absolute_path() {
        assert!(!archive_entry_is_safe("/abs"));
    }

    #[test]
    fn archive_entry_is_safe_rejects_windows_separator() {
        assert!(!archive_entry_is_safe("a\\..\\b"));
    }

    #[test]
    fn archive_entry_is_safe_rejects_windows_drive_absolute() {
        assert!(!archive_entry_is_safe("C:/windows/system32"));
        assert!(!archive_entry_is_safe("C:\\windows\\system32"));
    }

    #[test]
    fn archive_entry_is_safe_rejects_empty() {
        assert!(!archive_entry_is_safe(""));
    }

    #[test]
    fn discover_rejects_parent_traversal_in_manifest() {
        let tmp = std::env::temp_dir().join(format!("armadai-trav-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("ok")).unwrap();
        fs::write(tmp.join("ok/pack.yaml"), "name: ok\n").unwrap();
        fs::write(
            tmp.join("armadai-starters.yaml"),
            "packs:\n  - path: ../escape\n  - path: ok\n",
        )
        .unwrap();
        let packs = discover_packs(&tmp);
        // The `../escape` entry is rejected; only `ok` survives.
        assert_eq!(packs.len(), 1);
        assert!(packs[0].ends_with("ok"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn git_fetcher_clones_local_repo() {
        // Build a local git repo containing a pack, fetch it, discover the pack.
        // (Skip gracefully if `git` is unavailable.)
        if std::process::Command::new("git")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("armadai-st-git-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let repo = tmp.join("origin");
        write(&repo.join("demo/pack.yaml"), "name: demo\n");
        for args in [
            vec!["init", "-q"],
            vec!["add", "-A"],
            vec![
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-qm",
                "x",
            ],
        ] {
            std::process::Command::new("git")
                .current_dir(&repo)
                .args(&args)
                .output()
                .unwrap();
        }
        let dest = tmp.join("dest");
        GitFetcher.fetch(repo.to_str().unwrap(), &dest).unwrap();
        let packs = discover_packs(&dest);
        assert!(
            packs
                .iter()
                .any(|p| p.file_name().unwrap().to_string_lossy() == "demo")
        );
        let _ = fs::remove_dir_all(&tmp);
    }
}

#[cfg(test)]
pub(crate) mod archive_tests {
    use super::*;
    use std::fs;

    fn write(p: &std::path::Path, s: &str) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, s).unwrap();
    }

    // Extract a local .tar.gz built with system `tar` and confirm packs discovered.
    #[test]
    fn archive_fetcher_extracts_local_targz() {
        if std::process::Command::new("tar")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("armadai-arc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        // Build a source tree with a pack, tar it.
        let srcroot = tmp.join("srcroot");
        write(&srcroot.join("rust-qa/pack.yaml"), "name: rust-qa\n");
        let archive = tmp.join("packs.tar.gz");
        std::process::Command::new("tar")
            .args([
                "-czf",
                archive.to_str().unwrap(),
                "-C",
                srcroot.to_str().unwrap(),
                ".",
            ])
            .output()
            .unwrap();
        // Extract via the fetcher's extract helper (file:// or local path).
        let dest = tmp.join("dest");
        extract_archive(&archive, &dest, "test", EXTRACT_LIMITS).unwrap();
        let packs = discover_packs(&dest);
        assert!(
            packs
                .iter()
                .any(|p| p.file_name().unwrap().to_string_lossy() == "rust-qa")
        );
        let _ = fs::remove_dir_all(&tmp);
    }

    /// Runs `f` again while exec hits ETXTBSY: on Linux, a fork from a concurrent test
    /// can briefly hold the fake script's write handle open.
    #[cfg(unix)]
    pub(crate) fn retry_busy<T>(f: impl Fn() -> anyhow::Result<T>) -> anyhow::Result<T> {
        for _ in 0..20 {
            match f() {
                Err(e) if e.to_string().contains("Text file busy") => {
                    std::thread::sleep(std::time::Duration::from_millis(50))
                }
                r => return r,
            }
        }
        f()
    }

    /// A fake `curl` that records its args, writes `-o`'s target then runs `body`.
    #[cfg(unix)]
    pub(crate) fn fake_curl(dir: &Path, body: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("curl");
        fs::write(
            &script,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$(dirname \"$0\")/args\"\n\
                 [ /dev/fd/0 -ef /dev/null ] && echo null > \"$(dirname \"$0\")/stdin\"\n\
                 while [ $# -gt 1 ]; do [ \"$1\" = -o ] && out=$2; shift; done\n{body}\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        script.to_str().unwrap().to_string()
    }

    #[cfg(unix)]
    #[test]
    fn download_writes_the_body_with_bounded_https_only_curl() {
        let dir = tempfile::tempdir().unwrap();
        let curl = fake_curl(dir.path(), "printf payload > \"$out\"");
        let out = dir.path().join("a.tar.gz");
        retry_busy(|| download_to(&curl, "https://example.com/a.tar.gz", &out)).unwrap();
        assert_eq!(fs::read_to_string(&out).unwrap(), "payload");
        let args = fs::read_to_string(dir.path().join("args")).unwrap();
        let args: Vec<_> = args.lines().collect();
        // `-q` only works as the very first argument.
        assert_eq!(args.first(), Some(&"-q"));
        for flag in [
            "--globoff",
            "-fsSL",
            "--proto",
            "--proto-redir",
            "--max-time",
            "--max-filesize",
        ] {
            assert!(args.contains(&flag), "missing {flag} in {args:?}");
        }
        assert_eq!(args.iter().filter(|a| **a == "=https").count(), 2);
        assert_eq!(args.last(), Some(&"https://example.com/a.tar.gz"));
        let stdin = fs::read_to_string(dir.path().join("stdin")).unwrap_or_default();
        assert_eq!(stdin, "null\n", "curl may read the terminal");
    }

    #[cfg(unix)]
    #[test]
    fn download_reports_http_errors() {
        let dir = tempfile::tempdir().unwrap();
        let curl = fake_curl(
            dir.path(),
            "echo 'curl: (22) The requested URL returned error: 404' >&2; exit 22",
        );
        let out = dir.path().join("a.tar.gz");
        let err = retry_busy(|| download_to(&curl, "https://example.com/a.tar.gz", &out))
            .unwrap_err()
            .to_string();
        assert!(err.contains("returned error: 404"), "{err}");
        assert!(err.contains("https://example.com/a.tar.gz"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn download_removes_a_truncated_file() {
        let dir = tempfile::tempdir().unwrap();
        let curl = fake_curl(
            dir.path(),
            "printf partial > \"$out\"; echo 'curl: (18) transfer closed' >&2; exit 18",
        );
        let out = dir.path().join("a.tar.gz");
        let err = retry_busy(|| download_to(&curl, "https://example.com/a.tar.gz", &out))
            .unwrap_err()
            .to_string();
        assert!(err.contains("transfer closed"), "{err}");
        assert!(!out.exists(), "truncated download left behind");
    }

    #[test]
    fn download_without_curl_says_to_install_it() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("no-such-curl");
        let err = download_to(
            missing.to_str().unwrap(),
            "https://example.com/a.tar.gz",
            &dir.path().join("a.tar.gz"),
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("not found in PATH"), "{err}");
        assert!(err.contains("install curl"), "{err}");
    }

    #[test]
    fn download_refuses_non_https_urls() {
        let dir = tempfile::tempdir().unwrap();
        // A program that would succeed if it were run: the refusal must come first.
        for url in ["http://example.com/a.tar.gz", "-o/etc/x https://e.com"] {
            let err = download_to("true", url, &dir.path().join("a.tar.gz"))
                .unwrap_err()
                .to_string();
            assert!(err.contains("must use an https:// URL"), "{url}: {err}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn download_accepts_an_uppercase_scheme() {
        let dir = tempfile::tempdir().unwrap();
        let curl = fake_curl(dir.path(), "printf payload > \"$out\"");
        let out = dir.path().join("a.tar.gz");
        retry_busy(|| download_to(&curl, "HTTPS://example.com/a.tar.gz", &out)).unwrap();
        assert_eq!(fs::read_to_string(&out).unwrap(), "payload");
    }

    #[cfg(unix)]
    #[test]
    fn download_masks_credentials_in_errors() {
        let dir = tempfile::tempdir().unwrap();
        let curl = fake_curl(dir.path(), "echo 'curl: (22) error: 401' >&2; exit 22");
        let out = dir.path().join("a.tar.gz");
        for url in [
            "https://user:s3cret@example.com/a.tar.gz",
            "http://user:s3cret@example.com/a.tar.gz",
        ] {
            let err = retry_busy(|| download_to(&curl, url, &out))
                .unwrap_err()
                .to_string();
            assert!(!err.contains("s3cret"), "{err}");
            assert!(err.contains("://***@example.com/a.tar.gz"), "{err}");
        }
    }

    #[test]
    fn git_failure_masks_credentials_in_argv_and_stderr() {
        let url = "https://u:s3cret@example.com/x.git";
        let msg = git_failure(
            &["clone", "-q", url, "/tmp/d"],
            "fatal: unable to access 'https://u:s3cret@example.com/x.git/'\n",
        );
        assert!(!msg.contains("s3cret"), "{msg}");
        assert!(
            msg.contains("git clone -q https://***@example.com/x.git /tmp/d failed"),
            "{msg}"
        );
        let url = "https://127.0.0.1:9/e.git?token=s3cretQ";
        let msg = git_failure(
            &["clone", url, "/tmp/d"],
            "fatal: unable to access 'https://127.0.0.1:9/e.git?token=s3cretQ/'",
        );
        assert!(!msg.contains("s3cretQ"), "{msg}");
    }

    const SECRET_URL: &str = "file:///nonexistent/armadai-probe.git?access_token=QUERYSECRET123";

    /// A clone whose `origin` is [`SECRET_URL`]: any fetch from it fails, locally.
    fn clone_with_failing_origin(dir: &Path) {
        let git = |args: &[&str]| {
            let mut full = vec!["-C", dir.to_str().unwrap()];
            full.extend(args);
            assert!(
                std::process::Command::new("git")
                    .args(&full)
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
        };
        fs::create_dir_all(dir).unwrap();
        git(&["init", "-q"]);
        git(&["remote", "add", "origin", SECRET_URL]);
        git(&["config", "branch.master.remote", "origin"]);
        git(&["config", "branch.master.merge", "refs/heads/master"]);
        git(&["symbolic-ref", "HEAD", "refs/heads/master"]);
    }

    #[test]
    fn a_failed_pull_masks_the_url_query() {
        let tmp = tempfile::tempdir().unwrap();
        clone_with_failing_origin(tmp.path());
        let err = GitFetcher.fetch(SECRET_URL, tmp.path()).unwrap_err();
        assert!(!err.to_string().contains("QUERYSECRET123"), "{err}");
        assert!(err.to_string().contains(" fetch --force"), "{err}");
    }

    fn git_in(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-C", dir.to_str().unwrap()])
            .args([
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// Runs `GitFetcher.fetch` in a child process: the warning goes to stderr, which the
    /// test harness cannot capture in-process.
    fn fetch_in_child(url: &str, dest: &Path) -> std::process::Output {
        std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "starters_registry::archive_tests::fast_forward_child",
                "--nocapture",
            ])
            .env("ARMADAI_FF_URL", url)
            .env("ARMADAI_FF_DEST", dest)
            .output()
            .unwrap()
    }

    #[test]
    fn a_cache_cloned_empty_follows_its_origin() {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin");
        fs::create_dir_all(&origin).unwrap();
        git_in(&origin, &["init", "-q"]);
        let url = format!("file://{}", origin.display());
        let dest = tmp.path().join("cache");
        GitFetcher.fetch(&url, &dest).unwrap();

        write(&origin.join("a"), "a");
        git_in(&origin, &["add", "-A"]);
        git_in(&origin, &["commit", "-qm", "a"]);
        let out = fetch_in_child(&url, &dest);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        assert!(!err.contains("was rewritten"), "{err}");
        assert_eq!(
            git_in(&dest, &["rev-parse", "HEAD"]),
            git_in(&origin, &["rev-parse", "HEAD"])
        );
    }

    #[test]
    fn a_rewritten_history_warning_masks_the_source() {
        let tmp = tempfile::tempdir().unwrap();
        // the secret is in the URL itself: git reads the directory name as the path
        let origin = tmp.path().join("origin?sig=SIGSECRET62");
        fs::create_dir_all(&origin).unwrap();
        git_in(&origin, &["init", "-q"]);
        write(&origin.join("a"), "a");
        git_in(&origin, &["add", "-A"]);
        git_in(&origin, &["commit", "-qm", "a"]);
        let url = format!("file://{}", origin.display());
        let dest = tmp.path().join("cache");
        GitFetcher.fetch(&url, &dest).unwrap();

        // The origin rewrites its history: another tree under another message.
        write(&origin.join("a"), "changed");
        git_in(&origin, &["add", "-A"]);
        git_in(&origin, &["commit", "--amend", "-qm", "a2"]);
        let out = fetch_in_child(&url, &dest);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        let expected = format!(
            "  warn: the history of file://{}/origin?*** was rewritten at the source; its cache was reset to it",
            tmp.path().display()
        );
        assert_eq!(err.lines().filter(|l| *l == expected).count(), 1, "{err}");
        assert!(!err.contains("SIGSECRET62"), "{err}");
        assert_eq!(
            git_in(&dest, &["rev-parse", "HEAD"]),
            git_in(&origin, &["rev-parse", "HEAD"])
        );
    }

    #[test]
    fn a_fetch_without_a_branch_is_an_error_not_a_rewrite() {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin");
        fs::create_dir_all(&origin).unwrap();
        git_in(&origin, &["init", "-q"]);
        write(&origin.join("a"), "a");
        git_in(&origin, &["add", "-A"]);
        git_in(&origin, &["commit", "-qm", "a"]);
        let url = format!("file://{}", origin.display());
        let dest = tmp.path().join("cache");
        GitFetcher.fetch(&url, &dest).unwrap();

        git_in(
            &dest,
            &[
                "config",
                "remote.origin.fetch",
                "+refs/heads/*:refs/remotes/origin/*",
            ],
        );
        let branch = git_in(&origin, &["rev-parse", "--abbrev-ref", "HEAD"]);
        git_in(&origin, &["checkout", "-q", "--detach"]);
        git_in(&origin, &["branch", "-q", "-D", &branch]);
        let out = fetch_in_child(&url, &dest);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{err}");
        assert!(!err.contains("was rewritten"), "{err}");
    }

    #[test]
    fn a_fast_forward_is_silent_even_shallow() {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin");
        fs::create_dir_all(&origin).unwrap();
        git_in(&origin, &["init", "-q"]);
        for n in ["a", "b"] {
            write(&origin.join(n), n);
            git_in(&origin, &["add", "-A"]);
            git_in(&origin, &["commit", "-qm", n]);
        }
        let url = format!("file://{}", origin.display());
        let dest = tmp.path().join("cache");
        GitFetcher.fetch(&url, &dest).unwrap();
        assert!(dest.join(".git/shallow").exists());

        write(&origin.join("c"), "c");
        git_in(&origin, &["add", "-A"]);
        git_in(&origin, &["commit", "-qm", "c"]);
        let out = fetch_in_child(&url, &dest);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        assert!(!err.contains("was rewritten"), "{err}");
        assert_eq!(
            git_in(&dest, &["rev-parse", "HEAD"]),
            git_in(&origin, &["rev-parse", "HEAD"])
        );
    }

    #[test]
    fn fast_forward_child() {
        let (Ok(url), Ok(dest)) = (
            std::env::var("ARMADAI_FF_URL"),
            std::env::var("ARMADAI_FF_DEST"),
        ) else {
            return;
        };
        GitFetcher.fetch(&url, Path::new(&dest)).unwrap();
    }

    #[test]
    fn a_failed_history_fetch_masks_the_url_query() {
        let tmp = tempfile::tempdir().unwrap();
        clone_with_failing_origin(tmp.path());
        let err = complete_clone(tmp.path(), SECRET_URL).unwrap_err();
        assert!(!err.to_string().contains("QUERYSECRET123"), "{err}");
    }

    #[test]
    fn credentials_reach_git_through_its_environment_only() {
        let url = "https://user:v1f-fake-token@example.com/org/repo.git".to_string();
        let env = rewrite_env(&url);
        assert_eq!(
            env,
            vec![
                ("GIT_CONFIG_COUNT", "1".to_string()),
                ("GIT_CONFIG_KEY_0", format!("url.{url}.insteadOf")),
                (
                    "GIT_CONFIG_VALUE_0",
                    "https://***@example.com/org/repo.git".to_string()
                ),
            ]
        );
        assert!(rewrite_env("file:///srv/repo").is_empty());
    }

    #[test]
    fn the_history_warning_names_the_source_masked() {
        assert_eq!(
            history_rewritten_warning(
                "https://u:TOKUSER61@h.invalid/x?sig=SIGSECRET62#FRAGSECRET63"
            ),
            "  warn: the history of https://***@h.invalid/x?*** was rewritten at the source; its cache was reset to it"
        );
        assert_eq!(
            history_rewritten_warning("https://u:TOKUSER61@h.invalid/x#FRAGSECRET63"),
            "  warn: the history of https://***@h.invalid/x#*** was rewritten at the source; its cache was reset to it"
        );
    }

    #[test]
    fn archive_ext_ignores_the_query() {
        assert_eq!(archive_ext("https://e.com/a.zip?token=x.tar.gz"), "zip");
        assert_eq!(archive_ext("https://e.com/a.tgz#x"), "tgz");
    }

    #[test]
    fn sync_warning_masks_credentials_in_url_and_error() {
        let url = "https://u:s3cret@example.com/x.git?token=t0ken";
        let err = anyhow::anyhow!("git clone https://u:s3cret@example.com/x.git failed");
        let line = sync_warning(url, &err);
        assert!(!line.contains("s3cret"), "{line}");
        assert!(!line.contains("t0ken"), "{line}");
        assert!(
            line.contains("source https://***@example.com/x.git?***: git clone https://***@"),
            "{line}"
        );
    }

    /// A .tar.gz of what `build` writes into a fresh source dir.
    #[cfg(unix)]
    fn tar_gz(dir: &Path, name: &str, build: impl Fn(&Path)) -> std::path::PathBuf {
        let root = dir.join(format!("{name}-src"));
        fs::create_dir_all(&root).unwrap();
        build(&root);
        let archive = dir.join(format!("{name}.tar.gz"));
        let status = std::process::Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&root)
            .arg(".")
            .status()
            .unwrap();
        assert!(status.success());
        archive
    }

    /// `fetch_archive` with a fake curl serving `archive`, into `<dir>/cache/src`
    /// pre-filled with an `old-pack`. Returns the result and that dest.
    #[cfg(unix)]
    fn fetch_over_old_cache(
        dir: &Path,
        archive: &Path,
    ) -> (anyhow::Result<()>, std::path::PathBuf) {
        let dest = dir.join("cache/src");
        write(&dest.join("old-pack/pack.yaml"), "name: old-pack\n");
        let curl = fake_curl(dir, &format!("cp '{}' \"$out\"", archive.display()));
        let tmp_root = dir.join("tmp");
        fs::create_dir_all(&tmp_root).unwrap();
        let res = retry_busy(|| fetch_archive(&curl, "https://e.com/a.tar.gz", &dest, &tmp_root));
        let cache: Vec<_> = fs::read_dir(dir.join("cache"))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(cache, ["src"], "staging left in the cache root");
        assert_eq!(fs::read_dir(&tmp_root).unwrap().count(), 0);
        (res, dest)
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_replaces_the_cache_on_success() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "ok", |root| {
            write(&root.join("demo/pack.yaml"), "name: demo\n");
            std::os::unix::fs::symlink("demo", root.join("inner")).unwrap();
        });
        let (res, dest) = fetch_over_old_cache(dir.path(), &archive);
        res.unwrap();
        assert!(dest.join("demo/pack.yaml").is_file());
        assert!(dest.join("inner/pack.yaml").is_file(), "inner link kept");
        assert!(!dest.join("old-pack").exists(), "old cache replaced");
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_rejects_a_link_out_of_the_archive() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        for (name, target) in [("abs", outside.clone()), ("rel", "../../..".into())] {
            let archive = tar_gz(dir.path(), name, |root| {
                write(&root.join("demo/pack.yaml"), "name: demo\n");
                // Nested, so the check must walk the whole tree.
                std::os::unix::fs::symlink(&target, root.join("demo/l")).unwrap();
            });
            let (res, dest) = fetch_over_old_cache(dir.path(), &archive);
            let err = res.unwrap_err().to_string();
            assert!(err.contains("'demo/l' points outside"), "{name}: {err}");
            assert!(err.contains("https://e.com/a.tar.gz"), "{name}: {err}");
            assert!(
                dest.join("old-pack/pack.yaml").is_file(),
                "{name}: old cache lost"
            );
            assert!(!dest.join("demo").exists(), "{name}: partial pack visible");
        }
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_keeps_the_old_cache_when_extraction_stops_midway() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        // `demo/` extracts, then `l/pwned` would be written through the link `l`.
        let first = dir.path().join("first");
        write(&first.join("demo/pack.yaml"), "name: demo\n");
        std::os::unix::fs::symlink(&outside, first.join("l")).unwrap();
        let second = dir.path().join("second");
        write(&second.join("l/pwned"), "x");
        let archive = dir.path().join("evil.tar.gz");
        let status = std::process::Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&first)
            .args(["demo", "l"])
            .arg("-C")
            .arg(&second)
            .arg("l/pwned")
            .status()
            .unwrap();
        assert!(status.success());
        let (res, dest) = fetch_over_old_cache(dir.path(), &archive);
        assert!(res.is_err());
        assert!(!outside.join("pwned").exists(), "wrote outside the archive");
        assert!(dest.join("old-pack/pack.yaml").is_file(), "old cache lost");
        assert!(!dest.join("demo").exists(), "partial pack visible");
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_keeps_the_old_cache_on_a_truncated_archive() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "full", |root| {
            for i in 0..50 {
                write(&root.join(format!("demo/f{i}.md")), &"x".repeat(2000 + i));
            }
            write(&root.join("demo/pack.yaml"), "name: demo\n");
        });
        let bytes = fs::read(&archive).unwrap();
        let cut = dir.path().join("cut.tar.gz");
        fs::write(&cut, &bytes[..bytes.len() / 2]).unwrap();
        let (res, dest) = fetch_over_old_cache(dir.path(), &cut);
        let err = res.unwrap_err().to_string();
        assert!(
            !err.contains("armadai-dl-"),
            "cites a deleted temp path: {err}"
        );
        assert!(dest.join("old-pack/pack.yaml").is_file(), "old cache lost");
        assert!(!dest.join("demo").exists(), "partial pack visible");
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_leaves_nothing_in_the_temp_root() {
        let dir = tempfile::tempdir().unwrap();
        let tmp_root = dir.path().join("tmp");
        fs::create_dir(&tmp_root).unwrap();
        let curl = fake_curl(
            dir.path(),
            "ls -ld \"$(dirname \"$out\")\" > \"$(dirname \"$0\")/mode\"; printf 'not an archive' > \"$out\"",
        );
        let dest = dir.path().join("dest");
        let res = retry_busy(|| fetch_archive(&curl, "https://e.com/a.tar.gz", &dest, &tmp_root));
        assert!(res.is_err(), "garbage must not extract");
        let mode = fs::read_to_string(dir.path().join("mode")).unwrap();
        assert!(
            mode.starts_with("drwx------"),
            "download dir not private: {mode}"
        );
        let left: Vec<_> = fs::read_dir(&tmp_root).unwrap().collect();
        assert!(left.is_empty(), "left in temp root: {left:?}");
    }

    #[cfg(unix)]
    #[test]
    fn extract_archive_refuses_an_archive_too_big_once_extracted() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "big", |root| {
            write(&root.join("demo/big.md"), &"x".repeat(5000));
        });
        let mut archives = vec![archive];
        let zip_src = dir.path().join("big-src");
        let zip = dir.path().join("big.zip");
        let zipped = std::process::Command::new("zip")
            .current_dir(&zip_src)
            .arg("-qr")
            .arg(&zip)
            .arg(".")
            .status();
        if zipped.is_ok_and(|s| s.success()) {
            archives.push(zip);
        }
        for archive in archives {
            let dest = dir.path().join("dest");
            let limits = |bytes| ExtractLimits {
                bytes,
                entries: 10,
                ..EXTRACT_LIMITS
            };
            let err = extract_archive(&archive, &dest, "lbl", limits(4000))
                .unwrap_err()
                .to_string();
            assert!(
                err.contains("exceed 4000 bytes"),
                "{}: {err}",
                archive.display()
            );
            assert!(!dest.join("demo").exists(), "extracted anyway");
            extract_archive(&archive, &dest, "lbl", limits(6000)).unwrap();
            assert!(dest.join("demo/big.md").is_file());
            fs::remove_dir_all(&dest).unwrap();
        }
    }

    #[test]
    fn swap_in_puts_the_old_copy_back_when_the_new_one_cannot_move() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("src");
        write(&dest.join("old-pack/pack.yaml"), "name: old-pack\n");
        let missing = dir.path().join("no-new-copy");
        let err = swap_in(&missing, &dest, &dir.path().join("old"))
            .unwrap_err()
            .to_string();
        assert!(err.contains(&dest.display().to_string()), "{err}");
        assert!(dest.join("old-pack/pack.yaml").is_file(), "old copy lost");
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_sweeps_what_a_killed_sync_left() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("cache");
        let tmp_root = dir.path().join("tmp");
        // Stale staging dirs (killed syncs): this source, another one whose cache is
        // still there, and one removed from the config whose cache is missing.
        let stale_stages = [
            cache.join(".armadai-staging-src+killed"),
            cache.join(".armadai-staging-src-2+killed"),
            cache.join(".armadai-staging-gone~ab12+killed"),
        ];
        for stage in &stale_stages {
            write(&stage.join("old/parked/pack.yaml"), "name: parked\n");
        }
        write(&cache.join("src-2/current/pack.yaml"), "name: current\n");
        let fresh_stage = cache.join(".armadai-staging-src+running");
        let stale_dl = tmp_root.join("armadai-dl-killed");
        let fresh_dl = tmp_root.join("armadai-dl-running");
        for d in [&fresh_stage, &stale_dl, &fresh_dl] {
            fs::create_dir_all(d).unwrap();
        }
        let two_hours_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        for d in stale_stages.iter().chain([&stale_dl]) {
            fs::File::open(d)
                .unwrap()
                .set_modified(two_hours_ago)
                .unwrap();
        }
        let curl = fake_curl(dir.path(), "exit 6");
        let dest = cache.join("src");
        let res = retry_busy(|| fetch_archive(&curl, "https://e.com/a.tar.gz", &dest, &tmp_root));
        assert!(res.is_err());
        assert!(dest.join("parked/pack.yaml").is_file(), "src not restored");
        assert!(
            cache.join("gone~ab12/parked/pack.yaml").is_file(),
            "gone not restored"
        );
        assert!(
            cache.join("src-2/current/pack.yaml").is_file(),
            "src-2 overwritten"
        );
        assert!(!cache.join("src-2/parked").exists(), "src-2 overwritten");
        for stale in stale_stages.iter().chain([&stale_dl]) {
            assert!(!stale.exists(), "{} kept", stale.display());
        }
        assert!(
            fresh_stage.exists() && fresh_dl.exists(),
            "a running sync's dirs removed"
        );
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_names_the_directory_it_cannot_write() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "ok", |root| {
            write(&root.join("demo/pack.yaml"), "name: demo\n");
        });
        let cache = dir.path().join("cache");
        fs::create_dir_all(&cache).unwrap();
        fs::set_permissions(&cache, fs::Permissions::from_mode(0o555)).unwrap();
        let curl = fake_curl(dir.path(), &format!("cp '{}' \"$out\"", archive.display()));
        let tmp_root = dir.path().join("tmp");
        fs::create_dir_all(&tmp_root).unwrap();
        let res = retry_busy(|| {
            fetch_archive(
                &curl,
                "https://e.com/a.tar.gz",
                &cache.join("src"),
                &tmp_root,
            )
        });
        fs::set_permissions(&cache, fs::Permissions::from_mode(0o755)).unwrap();
        let err = res.unwrap_err().to_string();
        let ours = format!("cannot stage https://e.com/a.tar.gz in {}", cache.display());
        assert!(err.contains(&ours), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_rejects_a_dangling_link() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "dangling", |root| {
            write(&root.join("demo/pack.yaml"), "name: demo\n");
            std::os::unix::fs::symlink("missing", root.join("demo/l")).unwrap();
        });
        let (res, dest) = fetch_over_old_cache(dir.path(), &archive);
        let err = res.unwrap_err().to_string();
        assert!(err.contains("'demo/l' is dangling"), "{err}");
        assert!(dest.join("old-pack/pack.yaml").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn extract_archive_refuses_too_many_entries() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "many", |root| {
            for i in 0..12 {
                write(&root.join(format!("f{i}")), "");
            }
        });
        let dest = dir.path().join("dest");
        let limits = |entries| ExtractLimits {
            bytes: 1 << 20,
            entries,
            ..EXTRACT_LIMITS
        };
        let err = extract_archive(&archive, &dest, "lbl", limits(10))
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "refusing archive lbl: more than the 10 entries allowed"
        );
        assert!(!dest.join("f0").exists(), "extracted anyway");
        extract_archive(&archive, &dest, "lbl", limits(20)).unwrap();
        assert!(dest.join("f0").exists());
    }

    /// `build`'s tree as a .tar.gz, and as a .zip when `zip` is installed.
    #[cfg(unix)]
    fn tar_gz_and_zip(dir: &Path, name: &str, build: impl Fn(&Path)) -> Vec<PathBuf> {
        let mut archives = vec![tar_gz(dir, name, build)];
        let zip = dir.join(format!("{name}.zip"));
        let zipped = std::process::Command::new("zip")
            .current_dir(dir.join(format!("{name}-src")))
            .arg("-qr")
            .arg(&zip)
            .arg(".")
            .status();
        if zipped.is_ok_and(|s| s.success()) {
            archives.push(zip);
        }
        archives
    }

    fn is_zip(archive: &Path) -> bool {
        archive.extension().is_some_and(|e| e == "zip")
    }

    #[test]
    fn decode_tar_name_decodes_what_tar_escapes() {
        let d = |s: &str| decode_tar_name(s.as_bytes());
        assert_eq!(d(r"\303\251.md").as_deref(), Some("é.md"));
        assert_eq!(d(r"a\\b").as_deref(), Some(r"a\b"));
        assert_eq!(d(r"t\tx").as_deref(), Some("t\tx"));
        assert_eq!(d(r"n\nx").as_deref(), Some("n\nx"));
        assert_eq!(d(r"c\033[31m").as_deref(), Some("c\u{1b}[31m"));
        // `A` is printable: tar never writes it as `\101`, so this backslash is the name's own
        assert_eq!(d(r"a\101.md").as_deref(), Some(r"a\101.md"));
        assert_eq!(d(r"x\").as_deref(), Some(r"x\"));
        assert_eq!(d(r"x\9").as_deref(), Some(r"x\9"));
        // tar always writes three octal digits: a shorter run is the name's own backslash
        assert_eq!(d(r"x\05").as_deref(), Some(r"x\05"));
        assert_eq!(d(r"\377"), None, "not UTF-8");
    }

    /// In the C locale `tar -t` prints `é` as `\303\251`: the name is decoded, not refused.
    #[cfg(unix)]
    #[test]
    fn extract_archive_accepts_a_unicode_name_listed_in_the_c_locale() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("out");
        let res = {
            // the tar children inherit the process environment: set it under the lock
            let _g = armadai_core::test_support::IsolatedConfigDir::enter()
                .with_var("LC_ALL", Some("C"));
            let archive = tar_gz(dir.path(), "u", |root| write(&root.join("é.md"), "body"));
            extract_archive(&archive, &dest, "lbl", EXTRACT_LIMITS)
        };
        res.unwrap();
        assert_eq!(fs::read_to_string(dest.join("é.md")).unwrap(), "body");
    }

    /// `unzip -Z1` prints names raw: a zip name holding `\t` (backslash, `t`) is a real
    /// backslash, never a tab, and stays refused.
    #[cfg(unix)]
    #[test]
    fn extract_archive_does_not_decode_a_zip_listing() {
        let dir = tempfile::tempdir().unwrap();
        let archives = tar_gz_and_zip(dir.path(), "z", |root| write(&root.join("a\\tb"), ""));
        let Some(zip) = archives.iter().find(|a| is_zip(a)) else {
            return; // no `zip` on this host
        };
        let err = extract_archive(zip, &dir.path().join("out"), "lbl", EXTRACT_LIMITS)
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "refusing to extract archive lbl: unsafe entry path 'a\\tb' (zip-slip guard)"
        );
    }

    /// Each bound accepts the archive at its exact value and refuses it one below,
    /// for tar.gz and zip alike.
    #[cfg(unix)]
    #[test]
    fn list_archive_entries_refuses_at_each_bound() {
        let dir = tempfile::tempdir().unwrap();
        let archives = tar_gz_and_zip(dir.path(), "names", |root| {
            write(&root.join("short"), "");
            write(&root.join("a-much-longer-entry-name.md"), "");
        });
        for archive in &archives {
            let list = |limits| list_archive_entries(archive, is_zip(archive), "lbl", limits);
            let names = list(EXTRACT_LIMITS).unwrap();
            assert!(names.iter().any(|n| n.ends_with("short")), "{names:?}");
            let longest = names.iter().map(String::len).max().unwrap();
            let total = names.iter().map(String::len).sum::<usize>();
            let exact = ExtractLimits {
                entries: names.len(),
                name_bytes: longest,
                names_bytes: total,
                ..EXTRACT_LIMITS
            };
            assert_eq!(list(exact).unwrap(), names, "{}", archive.display());
            for (limits, refusal) in [
                (
                    ExtractLimits {
                        entries: names.len() - 1,
                        ..exact
                    },
                    format!("more than the {} entries allowed", names.len() - 1),
                ),
                (
                    ExtractLimits {
                        name_bytes: longest - 1,
                        ..exact
                    },
                    format!("an entry name is longer than {} bytes", longest - 1),
                ),
                (
                    ExtractLimits {
                        names_bytes: total - 1,
                        ..exact
                    },
                    format!("its entry names exceed {} bytes in total", total - 1),
                ),
            ] {
                let err = list(limits).unwrap_err().to_string();
                assert_eq!(err, format!("refusing archive lbl: {refusal}"));
            }
        }
    }

    /// Past a bound the lister is killed: never waited on with its listing unread
    /// (it would block on the full pipe), never read to the end.
    #[cfg(unix)]
    #[test]
    fn list_archive_entries_kills_the_lister_past_a_bound() {
        let dir = tempfile::tempdir().unwrap();
        let archives = tar_gz_and_zip(dir.path(), "long", |root| {
            for i in 0..2000 {
                write(&root.join(format!("{i:04}-{}", "n".repeat(100))), "");
            }
        });
        for archive in archives {
            let (tx, rx) = std::sync::mpsc::channel();
            let zip = is_zip(&archive);
            std::thread::spawn(move || {
                let limits = ExtractLimits {
                    entries: 10,
                    ..EXTRACT_LIMITS
                };
                let _ = tx.send(list_archive_entries(&archive, zip, "lbl", limits));
            });
            let res = rx
                .recv_timeout(std::time::Duration::from_secs(60))
                .expect("lister not killed: still waiting on it");
            assert_eq!(
                res.unwrap_err().to_string(),
                "refusing archive lbl: more than the 10 entries allowed"
            );
        }
    }

    /// Run as `name` under a pseudo-terminal (`script`), so that a tool reading the
    /// terminal would block there; fails past 60 s instead of hanging. `false` when
    /// `script` is missing.
    #[cfg(unix)]
    fn run_under_a_terminal(name: &str) -> bool {
        let exe = std::env::current_exe().unwrap();
        let test = format!("starters_registry::archive_tests::{name}");
        let mut cmd = std::process::Command::new("script");
        if cfg!(target_os = "macos") {
            cmd.args(["-q", "/dev/null"])
                .arg(&exe)
                .args([&test, "--exact", "--nocapture"]);
        } else {
            let line = format!("'{}' '{test}' --exact --nocapture", exe.display());
            cmd.args(["-qec", &line, "/dev/null"]);
        }
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("log");
        let child = cmd
            .env("ARMADAI_TEST_UNDER_TERMINAL", "1")
            .stdin(std::process::Stdio::null())
            .stdout(fs::File::create(&out).unwrap())
            .stderr(std::process::Stdio::null())
            .spawn();
        let Ok(mut child) = child else {
            return false;
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if std::time::Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("{name} still running after 60 s: blocked on the terminal");
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        let log = fs::read_to_string(&out).unwrap_or_default();
        assert!(
            status.success() && log.contains("1 passed"),
            "{name} under a terminal: {status}\n{log}"
        );
        true
    }

    /// Under a terminal, an encrypted zip fails instead of asking for its password,
    /// and the tools do not get the terminal as stdin.
    #[cfg(unix)]
    #[test]
    fn extract_archive_refuses_an_encrypted_zip_without_prompting() {
        let name = "extract_archive_refuses_an_encrypted_zip_without_prompting";
        if std::env::var_os("ARMADAI_TEST_UNDER_TERMINAL").is_none() {
            if run_under_a_terminal(name) {
                return;
            }
            eprintln!("{name}: no `script`, run without a terminal");
        } else {
            let tty = |mut c: std::process::Command| {
                c.args(["-c", "test -t 0"]).status().unwrap().success()
            };
            assert!(
                tty(std::process::Command::new("sh")),
                "not under a terminal"
            );
            assert!(!tty(tool("sh")), "stdin of the tools is the terminal");
        }
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        write(&src.join("demo/pack.yaml"), "name: demo\n");
        let zip = dir.path().join("enc.zip");
        let zipped = std::process::Command::new("zip")
            .current_dir(&src)
            .args(["-qr", "-P", "secret"])
            .arg(&zip)
            .arg(".")
            .status();
        if !zipped.is_ok_and(|s| s.success()) {
            return; // no `zip` to build the fixture
        }
        let dest = dir.path().join("dest");
        assert!(extract_archive(&zip, &dest, "lbl", EXTRACT_LIMITS).is_err());
        assert!(!dest.join("demo/pack.yaml").exists());
    }

    // --- #502: every message of the sync path escapes the value it cites ---

    #[test]
    fn history_rewritten_warning_escapes_the_url() {
        assert_eq!(
            history_rewritten_warning("https://h/a\u{1b}[31m\u{202e}?sig=SECRETSECRET"),
            "  warn: the history of https://h/a\\u{1b}[31m\\u{202e}?*** was rewritten at the source; its cache was reset to it"
        );
    }

    #[test]
    fn git_failure_masks_then_escapes_stderr() {
        let msg = git_failure(
            &[
                "clone",
                "--",
                "https://u:SECRETSECRET@h/r\u{1b}",
                // the ESC sits inside the secret: escaped first, it would no longer be found
                "https://h/q?sig=SECRET\u{1b}SECRET",
            ],
            "fatal: one\u{1b}[31m\u{202e}\nhint: two\rmore",
        );
        assert_eq!(
            msg,
            "git clone -- https://***@h/r\\u{1b} https://h/q?*** failed: fatal: one\\u{1b}[31m\\u{202e}\nhint: two\\u{d}more"
        );
    }

    #[cfg(unix)]
    #[test]
    fn fetch_archive_escapes_the_source_it_refuses() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "esc", |root| {
            write(&root.join("demo/pack.yaml"), "name: demo\n");
            std::os::unix::fs::symlink("/", root.join("l")).unwrap();
        });
        let curl = fake_curl(dir.path(), &format!("cp '{}' \"$out\"", archive.display()));
        let tmp_root = dir.path().join("tmp");
        fs::create_dir_all(&tmp_root).unwrap();
        let err = retry_busy(|| {
            fetch_archive(
                &curl,
                "https://h/a\u{1b}[31m.tar.gz",
                &dir.path().join("cache/src"),
                &tmp_root,
            )
        })
        .unwrap_err()
        .to_string();
        assert_eq!(
            err,
            "refusing archive https://h/a\\u{1b}[31m.tar.gz: link 'l' points outside the archive"
        );
    }

    #[test]
    fn download_to_escapes_the_url_it_refuses() {
        let err = download_to("true", "http://h/a\u{1b}[31m\u{202e}", Path::new("unused"))
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "download http://h/a\\u{1b}[31m\\u{202e} refused: archive sources must use an https:// URL"
        );
    }

    #[cfg(unix)]
    #[test]
    fn download_to_masks_and_escapes_curl_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let curl = fake_curl(
            dir.path(),
            r"printf 'curl: (22) https://h/a.tar.gz?sig=SECRETSECRET\nsecond\r\033[31m\007\n' >&2; exit 22",
        );
        let out = dir.path().join("a.tar.gz");
        let err = retry_busy(|| download_to(&curl, "https://h/a.tar.gz?sig=SECRETSECRET", &out))
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "download https://h/a.tar.gz?*** failed (exit status: 22): curl: (22) https://h/a.tar.gz?***\nsecond\\u{d}\\u{1b}[31m\\u{7}"
        );
    }

    /// `unzip` echoes the path it cannot open raw (measured: `tar` does not), so a
    /// missing `x<ESC>[31m.zip` puts an ESC on its stderr.
    #[cfg(unix)]
    #[test]
    fn list_archive_entries_escapes_the_tool_stderr() {
        if std::process::Command::new("unzip")
            .arg("-v")
            .output()
            .is_err()
        {
            return; // no `unzip` on this host
        }
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("x\u{1b}[31m.zip");
        let err = list_archive_entries(&missing, true, "lbl", EXTRACT_LIMITS)
            .unwrap_err()
            .to_string();
        assert!(
            err.starts_with("failed to list archive entries for lbl: "),
            "{err}"
        );
        assert!(!err.contains('\u{1b}'), "{err:?}");
        assert!(err.contains("x\\u{1b}[31m.zip"), "{err}");
    }

    #[test]
    fn entry_name_is_safe_refuses_each_form() {
        for bad in ["..", "/abs", "a\\b", "C:/x", "a\nb", "a\u{1b}b", ""] {
            assert!(!entry_name_is_safe(bad), "{bad:?}");
        }
        for good in ["a/b.md", "\u{e9}.md"] {
            assert!(entry_name_is_safe(good), "{good:?}");
        }
    }

    /// Measure (#600): a control character in an archive name is refused like any unsafe name.
    #[cfg(unix)]
    #[test]
    fn an_archive_with_a_control_character_in_a_name_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let archive = tar_gz(dir.path(), "c", |root| write(&root.join("a\nb.md"), "x"));
        let out = dir.path().join("out");
        assert_eq!(
            extract_archive(&archive, &out, "lbl", EXTRACT_LIMITS)
                .unwrap_err()
                .to_string(),
            r"refusing to extract archive lbl: unsafe entry path './a\u{a}b.md' (zip-slip guard)"
        );
        assert!(!out.join("a\nb.md").exists());
    }

    /// A zip entry whose name is not valid UTF-8, written by hand (no file system involved:
    /// APFS refuses such a name). `unzip -Z1` prints it raw.
    #[cfg(unix)]
    #[test]
    fn a_zip_entry_with_a_name_that_is_not_utf8_is_refused() {
        let name: &[u8] = b"a\xffb.md";
        let n = u16::try_from(name.len()).unwrap().to_le_bytes();
        let mut z = Vec::new();
        z.extend(b"PK\x03\x04");
        z.extend([10, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // version, flags, method, time, date
        z.extend([0u8; 12]); // crc, sizes
        z.extend(n);
        z.extend([0, 0]);
        z.extend(name);
        let cd = z.len();
        z.extend(b"PK\x01\x02");
        z.extend([10, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        z.extend([0u8; 12]); // crc, sizes
        z.extend(n);
        z.extend([0u8; 12]); // extra, comment, disk, attrs
        z.extend(0u32.to_le_bytes()); // offset of the local header
        z.extend(name);
        let cd_len = u32::try_from(z.len() - cd).unwrap().to_le_bytes();
        z.extend(b"PK\x05\x06");
        z.extend([0, 0, 0, 0, 1, 0, 1, 0]);
        z.extend(cd_len);
        z.extend(u32::try_from(cd).unwrap().to_le_bytes());
        z.extend([0, 0]);
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("n.zip");
        fs::write(&zip, z).unwrap();
        for locale in [None, Some("C")] {
            let res = {
                // the unzip child inherits the process environment: set it under the lock
                let _g = armadai_core::test_support::IsolatedConfigDir::enter()
                    .with_var("LC_ALL", locale);
                extract_archive(&zip, &dir.path().join("out"), "lbl", EXTRACT_LIMITS)
            };
            assert_eq!(
                res.unwrap_err().to_string(),
                "refusing to extract archive lbl: unsafe entry path 'a\u{fffd}b.md' (zip-slip guard)",
                "{locale:?}"
            );
        }
    }

    /// A tar entry whose name is not valid UTF-8, header written by hand (no file system
    /// involved). `tar -t` prints the raw byte in a UTF-8 locale and `\377` in the C one:
    /// both are refused.
    #[cfg(unix)]
    #[test]
    fn a_tar_entry_with_a_name_that_is_not_utf8_is_refused() {
        use std::io::Write;
        let mut h = [0u8; 512];
        h[..6].copy_from_slice(b"a\xffb.md");
        h[100..108].copy_from_slice(b"0000644\0");
        h[124..136].copy_from_slice(b"00000000000\0");
        h[148..156].copy_from_slice(b"        ");
        h[156] = b'0';
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
        h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        let mut tar = h.to_vec();
        tar.extend([0u8; 1024]);
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("n.tar.gz");
        let gz = std::fs::File::create(&archive).unwrap();
        let mut child = std::process::Command::new("gzip")
            .arg("-c")
            .stdin(std::process::Stdio::piped())
            .stdout(gz)
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(&tar).unwrap();
        assert!(child.wait().unwrap().success());
        for locale in [None, Some("C")] {
            let res = {
                // the tar child inherits the process environment: set it under the lock
                let _g = armadai_core::test_support::IsolatedConfigDir::enter()
                    .with_var("LC_ALL", locale);
                extract_archive(&archive, &dir.path().join("out"), "lbl", EXTRACT_LIMITS)
            };
            assert_eq!(
                res.unwrap_err().to_string(),
                "refusing to extract archive lbl: unsafe entry path 'a\u{fffd}b.md' (zip-slip guard)",
                "{locale:?}"
            );
        }
    }

    /// The name keeps its real backslash (so the guard refuses it) and its ESC is shown escaped.
    #[cfg(unix)]
    #[test]
    fn extract_archive_escapes_an_unsafe_entry_name() {
        let dir = tempfile::tempdir().unwrap();
        let res = {
            let _g = armadai_core::test_support::IsolatedConfigDir::enter()
                .with_var("LC_ALL", Some("C"));
            let archive = tar_gz(dir.path(), "n", |root| {
                write(&root.join("..\\\u{1b}[31m.md"), "x")
            });
            extract_archive(&archive, &dir.path().join("out"), "lbl", EXTRACT_LIMITS)
        };
        assert_eq!(
            res.unwrap_err().to_string(),
            r"refusing to extract archive lbl: unsafe entry path './..\\u{1b}[31m.md' (zip-slip guard)"
        );
    }

    #[cfg(unix)]
    #[test]
    fn reject_escaping_links_escapes_the_link_name() {
        let dir = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink("/", dir.path().join("l\u{1b}[31m")).unwrap();
        let err = reject_escaping_links(dir.path(), "lbl")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "refusing archive lbl: link 'l\\u{1b}[31m' points outside the archive"
        );
    }

    #[test]
    fn sync_warning_escapes_and_masks_the_url() {
        assert_eq!(
            sync_warning(
                "https://h/a\u{1b}[31m\u{202e}?sig=SECRETSECRET",
                &anyhow::anyhow!("boom")
            ),
            "  warn: failed to sync starter source https://h/a\\u{1b}[31m\\u{202e}?***: boom"
        );
        let url = "https://h/x?sig=SECRETSECRET";
        assert_eq!(
            sync_warning(url, &anyhow::anyhow!("at {url}")),
            "  warn: failed to sync starter source https://h/x?***: at https://h/x?***"
        );
    }
}
