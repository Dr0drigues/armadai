//! Native starter packs: a `pack.yaml` with `format: 1` next to a canonical tree.
//!
//! A pack is copied by a white list (`project.yaml`, `agents/*.md`, `templates/*.md`,
//! `commands/*.md`, `skills/**`, `flows/*.yaml`, `automations/*.yaml`); anything else (`pack.yaml`,
//! `.armadai-version`, `link-manifest.yaml`, `.migrated/`, `.gitignore`, ...) stays
//! behind. A pack holding any symbolic link is refused. The pack is validated in a
//! scratch project before anything is written, and the install is undone if it
//! introduces an error into the project it lands in.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use armadai_core::starter::printable;

const IGNORED: &str = "ignored-pack-file";
const TEST_PATH: &str = "pack-test-path-escapes";

/// `project.yaml` of a pack that ships none.
pub const DEFAULT_PROJECT: &str = "schema_version: 1\ntargets: [claude]\n";

pub(crate) fn listed(rel: &Path) -> bool {
    let c: Vec<&str> = rel.iter().filter_map(|s| s.to_str()).collect();
    match c.as_slice() {
        ["project.yaml"] => true,
        ["agents", f] | ["templates", f] | ["commands", f] => f.ends_with(".md"),
        ["flows", f] | ["automations", f] => f.ends_with(".yaml"),
        ["skills", _, _, ..] => true,
        _ => false,
    }
}

/// A pack's files: those it installs, as (path relative to `.armadai/`, bytes,
/// executable on Unix in the pack), and those inside its folders the white list
/// leaves out (top-level files such as `pack.yaml` or a README are expected and not
/// listed).
pub struct PackFiles {
    pub files: Vec<(PathBuf, Vec<u8>, bool)>,
    pub ignored: Vec<PathBuf>,
}

pub fn files(pack_dir: &Path) -> anyhow::Result<PackFiles> {
    let mut out = Vec::new();
    let mut ignored = Vec::new();
    let mut todo = vec![pack_dir.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for e in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let path = e?.path();
            let meta = std::fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                bail!(
                    "the pack holds a symbolic link, refused: {}",
                    printable(&path.display().to_string())
                );
            }
            let rel = path.strip_prefix(pack_dir)?.to_path_buf();
            if meta.is_dir() {
                todo.push(path);
            } else if meta.is_file() && listed(&rel) {
                #[cfg(unix)]
                let exec =
                    std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
                #[cfg(not(unix))]
                let exec = false;
                out.push((rel, std::fs::read(&path)?, exec));
            } else if rel.components().count() > 1 && rel.file_name() != Some(".gitkeep".as_ref()) {
                // a `.gitkeep` only keeps an empty folder in git: neither installed nor reported
                ignored.push(rel);
            }
        }
    }
    out.sort();
    ignored.sort();
    Ok(PackFiles {
        files: out,
        ignored,
    })
}

/// The white-listed files of a project's `.armadai/` (`base`), as `files` reads a pack's,
/// descending only into the folders the list names (`state/`, `.migrated/` and the
/// like are never visited). A symbolic link on a listed path, or standing for a folder
/// inside one of those folders, is refused when `strict` (else a link to a file
/// is read through and the others skipped); any other link is left alone.
pub(crate) fn read_listed(
    base: &Path,
    strict: bool,
) -> anyhow::Result<Vec<(PathBuf, Vec<u8>, bool)>> {
    const DIRS: [&str; 6] = [
        "agents",
        "templates",
        "commands",
        "skills",
        "flows",
        "automations",
    ];
    let mut out = Vec::new();
    let mut todo: Vec<PathBuf> = DIRS.iter().map(|d| base.join(d)).collect();
    let manifest = base.join("project.yaml");
    if std::fs::symlink_metadata(&manifest).is_ok() {
        todo.push(manifest);
    }
    while let Some(path) = todo.pop() {
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        let rel = path.strip_prefix(base)?.to_path_buf();
        if meta.file_type().is_symlink() {
            let to_dir = std::fs::metadata(&path).is_ok_and(|m| m.is_dir());
            if strict && (listed(&rel) || to_dir) {
                bail!(
                    "{} is a symbolic link, refused",
                    printable(&path.display().to_string())
                );
            }
            // not strict: a link to a file is read through, to look at it only
            if !strict
                && listed(&rel)
                && !to_dir
                && let Ok(bytes) = std::fs::read(&path)
            {
                out.push((rel, bytes, false));
            }
        } else if meta.is_dir() {
            for e in
                std::fs::read_dir(&path).with_context(|| format!("reading {}", path.display()))?
            {
                todo.push(e?.path());
            }
        } else if meta.is_file() && listed(&rel) {
            #[cfg(unix)]
            let exec = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
            #[cfg(not(unix))]
            let exec = false;
            out.push((rel, std::fs::read(&path)?, exec));
        }
    }
    out.sort();
    Ok(out)
}

/// Refuse a symbolic link, among the entries `read_listed` walks, whose target does not
/// resolve under the resolved `.armadai` of `root` (a linked `.armadai` itself is the base,
/// followed). A broken link is refused too. Links that stay inside pass.
pub(crate) fn links_leaving(root: &Path) -> anyhow::Result<()> {
    let base = std::fs::canonicalize(root.join(".armadai"))
        .with_context(|| format!("reading {}", root.join(".armadai").display()))?;
    let mut todo: Vec<PathBuf> = [
        "project.yaml",
        "agents",
        "templates",
        "commands",
        "skills",
        "flows",
        "automations",
    ]
    .iter()
    .map(|d| root.join(".armadai").join(d))
    .collect();
    let mut seen = std::collections::BTreeSet::new();
    while let Some(path) = todo.pop() {
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        if meta.file_type().is_symlink()
            && !std::fs::canonicalize(&path).is_ok_and(|t| t.starts_with(&base))
        {
            bail!(
                "{} points outside {}; link copies no file from outside .armadai: replace the link by the file, or point it inside .armadai",
                path.display(),
                base.display()
            );
        }
        // a link to a folder is walked too (the loader follows it); `seen` ends a cycle
        let is_dir = std::fs::metadata(&path).is_ok_and(|m| m.is_dir());
        if is_dir && std::fs::canonicalize(&path).is_ok_and(|c| seen.insert(c)) {
            for e in
                std::fs::read_dir(&path).with_context(|| format!("reading {}", path.display()))?
            {
                todo.push(e?.path());
            }
        }
    }
    Ok(())
}

/// The pack as a scratch project (`<tmp>/.armadai/`, the default `project.yaml`
/// when it ships none) and its diagnostics, positioned in the pack itself: one
/// `ignored-pack-file` warning per ignored file first, then the validator's.
pub fn stage(
    pack_dir: &Path,
    pack: &PackFiles,
) -> anyhow::Result<(tempfile::TempDir, Vec<armadai_model::Diagnostic>)> {
    let files = &pack.files;
    let tmp = tempfile::tempdir()?;
    let base = tmp.path().join(".armadai");
    for (rel, bytes, _) in files {
        let dest = base.join(rel);
        std::fs::create_dir_all(dest.parent().context("a file has a parent")?)?;
        std::fs::write(dest, bytes)?;
    }
    if !files.iter().any(|(r, ..)| r == Path::new("project.yaml")) {
        std::fs::create_dir_all(&base)?;
        std::fs::write(base.join("project.yaml"), DEFAULT_PROJECT)?;
    }
    // a file `pack.yaml` lists under `tests:` is part of the pack
    let starter = armadai_core::starter::StarterPack::load(pack_dir).ok();
    let listed_test = |rel: &&PathBuf| {
        (starter.iter().flat_map(|p| &p.tests))
            .any(|t| Path::new(t).components().collect::<PathBuf>() == **rel)
    };
    let escaping = starter
        .iter()
        .flat_map(|p| test_path_diagnostics(pack_dir, p));
    let ignored = pack.ignored.iter().filter(|r| !listed_test(r)).map(|rel| {
        armadai_model::Diagnostic {
        severity: armadai_model::Severity::Warning,
        code: IGNORED,
        file: pack_dir.join(rel),
        path: String::new(),
        line: None,
        column: None,
        message: "not part of a pack: init --pack does not install it".into(),
        hint: Some(
            "a pack installs project.yaml, agents/*.md, templates/*.md, commands/*.md, skills/**, \
             flows/*.yaml and automations/*.yaml"
                .into(),
        ),
    }
    });
    // a standards pack holds skills only: files elsewhere are errors, and a skill that
    // fills no slot is a warning
    let standards = starter
        .as_ref()
        .is_some_and(|p| p.kind == armadai_core::starter::PackKind::Standards);
    let foreign: Vec<PathBuf> = if standards {
        (files.iter())
            .map(|f| f.0.clone())
            .filter(|r| !r.starts_with("skills"))
            .collect()
    } else {
        Vec::new()
    };
    let foreign = crate::pack::standards::foreign(pack_dir, &foreign);
    let ds = escaping
        .chain(ignored)
        .chain(foreign)
        .chain(
            armadai_model::validate(tmp.path())
                .into_iter()
                .map(|mut d| {
                    if let Ok(rel) = d.file.strip_prefix(&base) {
                        d.file = pack_dir.join(rel);
                    }
                    d
                }),
        )
        .collect::<Vec<_>>();
    let no_slot = match armadai_model::load_project(tmp.path()).project {
        Some(p) if standards => crate::pack::standards::no_slot(pack_dir, &p),
        _ => Vec::new(),
    };
    let ds = ds.into_iter().chain(no_slot).collect();
    Ok((tmp, ds))
}

/// One `pack-test-path-escapes` error per `tests:` entry that is not a relative path
/// inside the pack.
pub fn test_path_diagnostics(
    pack_dir: &Path,
    pack: &armadai_core::starter::StarterPack,
) -> Vec<armadai_model::Diagnostic> {
    (pack.bad_test_paths().into_iter())
        .map(|t| armadai_model::Diagnostic {
            severity: armadai_model::Severity::Error,
            code: TEST_PATH,
            file: pack_dir.join("pack.yaml"),
            path: "tests".into(),
            line: None,
            column: None,
            // a NUL byte would end the line on some terminals
            message: format!(
                "test `{}` must be a relative path inside the pack",
                t.replace('\0', "\\0")
            ),
            hint: Some("write it as tests/<name>.sh, without .. or a leading /".into()),
        })
        .collect()
}

/// What an install created, to undo it.
#[derive(Default)]
struct Created {
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl Created {
    /// Write `bytes` at `base/rel`, never through a symbolic link, never over a file.
    fn write(
        &mut self,
        base: &Path,
        rel: &Path,
        bytes: &[u8],
        executable: bool,
    ) -> anyhow::Result<()> {
        let mut at = base.to_path_buf();
        for c in std::iter::once(None).chain(rel.components().map(Some)) {
            if let Some(c) = c {
                at.push(c);
            }
            match std::fs::symlink_metadata(&at) {
                Ok(m) if m.file_type().is_symlink() => {
                    bail!(
                        "refusing to write through the symbolic link {}",
                        at.display()
                    )
                }
                Ok(_) => {}
                Err(_) if at != base.join(rel) => {
                    std::fs::create_dir(&at)
                        .with_context(|| format!("creating {}", at.display()))?;
                    self.dirs.push(at.clone());
                }
                Err(_) => {}
            }
        }
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&at)
            .with_context(|| format!("creating {}", at.display()))?;
        self.files.push(at);
        f.write_all(bytes)?;
        #[cfg(unix)]
        if executable {
            // only the executable bit, like `copy_executable_bits` in `link`
            use std::os::unix::fs::PermissionsExt;
            let mode = f.metadata()?.permissions().mode();
            f.set_permissions(std::fs::Permissions::from_mode(
                mode | ((mode & 0o444) >> 2),
            ))?;
        }
        #[cfg(not(unix))]
        let _ = executable;
        Ok(())
    }

    fn undo(&self) {
        for f in &self.files {
            let _ = std::fs::remove_file(f);
        }
        for d in self.dirs.iter().rev() {
            let _ = std::fs::remove_dir(d);
        }
    }
}

/// Diagnostics of a project root, read through its effective view (a pack it references
/// is part of it).
fn project_diagnostics(root: &Path) -> anyhow::Result<Vec<armadai_model::Diagnostic>> {
    Ok(crate::pack::effective::open(root, crate::pack::effective::Vars::Literal)?.validate())
}

/// Install the native pack at `pack_dir` into `root/.armadai/`. Existing files are
/// kept (one warning each); an existing `project.yaml` wins over the pack's. Returns what
/// it wrote (path relative to `.armadai/` -> digest of its bytes), for `pack update`.
pub fn install(
    root: &Path,
    pack_dir: &Path,
    name: &str,
) -> anyhow::Result<std::collections::BTreeMap<PathBuf, String>> {
    let pack = files(pack_dir)?;
    let files = &pack.files;
    let w = crate::cli::style::warn();
    let (tmp, ds) = stage(pack_dir, &pack)?;
    // the other warnings of the validator stay silent here
    for d in ds.iter().filter(|d| d.code == IGNORED) {
        eprintln!("{}", d.render());
    }
    if armadai_model::has_errors(&ds) {
        for d in ds.iter().filter(|d| d.code != IGNORED) {
            eprintln!("{}", d.render());
        }
        bail!("pack '{}' is invalid; nothing was written", printable(name));
    }
    let base = root.join(".armadai");
    let had_project = base.join("project.yaml").is_file();
    let key = |d: &armadai_model::Diagnostic| (d.code, d.file.clone());
    let before: BTreeSet<_> = if had_project {
        project_diagnostics(root)?.iter().map(key).collect()
    } else {
        BTreeSet::new()
    };

    let mut created = Created::default();
    let mut installed: Vec<&Path> = Vec::new();
    let mut kept = 0;
    let mut skills_kept = BTreeSet::new();
    // the skill folders the project had before this install
    let had_skill = |skill: &std::ffi::OsStr| {
        std::fs::symlink_metadata(base.join("skills").join(skill)).is_ok()
    };
    let existing: BTreeSet<std::ffi::OsString> = (files.iter())
        .filter_map(|(r, ..)| r.starts_with("skills").then(|| r.iter().nth(1)).flatten())
        .filter(|s| had_skill(s))
        .map(|s| s.to_owned())
        .collect();
    let result = (|| -> anyhow::Result<()> {
        for (rel, bytes, exec) in files {
            if rel == Path::new("project.yaml") && had_project {
                anstream::eprintln!(
                    "{w}  warn: .armadai/project.yaml exists: the project.yaml of the pack is \
                     ignored (its targets, coordinator and policy are not applied){w:#}"
                );
                kept += 1;
                continue;
            }
            // a skill is one folder: one the project has is never mixed with the pack's
            if let Some(skill) = rel
                .starts_with("skills")
                .then(|| rel.iter().nth(1))
                .flatten()
                && existing.contains(skill)
            {
                if skills_kept.insert(skill.to_owned()) {
                    anstream::eprintln!(
                        "{w}  warn: skills/{} exists, kept (the pack's skill is not mixed in){w:#}",
                        skill.to_string_lossy()
                    );
                }
                kept += 1;
                continue;
            }
            if std::fs::symlink_metadata(base.join(rel)).is_ok() {
                anstream::eprintln!("{w}  warn: {} exists, kept{w:#}", rel.display());
                kept += 1;
                continue;
            }
            created.write(&base, rel, bytes, *exec)?;
            installed.push(rel);
        }
        if !base.join("project.yaml").exists() {
            created.write(
                &base,
                Path::new("project.yaml"),
                DEFAULT_PROJECT.as_bytes(),
                false,
            )?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        created.undo();
        return Err(e);
    }
    let after = match project_diagnostics(root) {
        Ok(ds) => ds,
        Err(e) => {
            created.undo();
            return Err(e);
        }
    };
    let introduced: Vec<_> = after
        .into_iter()
        .filter(|d| !before.contains(&key(d)))
        .collect();
    if armadai_model::has_errors(&introduced) {
        created.undo();
        for d in &introduced {
            eprintln!("(rolled back) {}", d.render());
        }
        bail!(
            "pack '{}' would make the project invalid; nothing was written",
            printable(name)
        );
    }
    crate::linker::manifest::ensure_gitignore(root).context("cannot write .armadai/.gitignore")?;

    // automations become hooks the target runs: never installed in silence
    if let Some(p) = armadai_model::load_project(tmp.path()).project {
        let new = |id: &str| {
            installed.contains(
                &Path::new("automations")
                    .join(format!("{id}.yaml"))
                    .as_path(),
            )
        };
        for (id, a) in p.automations.iter().filter(|(id, _)| new(id)) {
            let event = armadai_model::yaml::to_string(&a.event).unwrap_or_default();
            anstream::eprintln!(
                "{w}  warn: automation {} runs `{}` on {} (it becomes a hook of the target){w:#}",
                printable(id),
                printable(&a.run),
                printable(event.trim())
            );
        }
    }
    let count = |dir: &str| {
        (installed.iter())
            .filter(|r| r.starts_with(dir))
            .filter(|r| dir != "skills" || r.ends_with("SKILL.md"))
            .count()
    };
    let o = crate::cli::style::ok();
    let a = crate::cli::style::accent();
    let m = crate::cli::style::muted();
    let templates = match count("templates") {
        0 => String::new(),
        n => format!(", {n} template(s)"),
    };
    let commands = match count("commands") {
        0 => String::new(),
        n => format!(", {n} command(s)"),
    };
    anstream::println!(
        "{o}Created .armadai/ from pack{o:#} {a}'{}'{a:#}: {m}{} agent(s), {} skill(s), \
         {} flow(s), {} automation(s){templates}{commands}{m:#}",
        printable(name),
        count("agents"),
        count("skills"),
        count("flows"),
        count("automations"),
    );
    if kept > 0 {
        anstream::println!("{m}  {kept} existing file(s) kept{m:#}");
    }
    Ok((files.iter())
        .filter(|(r, ..)| installed.contains(&r.as_path()))
        .map(|(r, bytes, _)| (r.clone(), crate::linker::manifest::digest_of(bytes)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gitkeep_is_not_reported_as_ignored() {
        let d = tempfile::tempdir().unwrap();
        for f in [
            "agents/.gitkeep",
            "agents/a.md",
            "agents/notes.txt",
            "pack.yaml",
        ] {
            let p = d.path().join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        }
        let pack = files(d.path()).unwrap();
        assert_eq!(pack.ignored, [PathBuf::from("agents/notes.txt")]);
        assert_eq!(pack.files.len(), 1);
    }

    #[test]
    fn the_white_list() {
        for ok in [
            "project.yaml",
            "agents/a.md",
            "templates/t.md",
            "commands/c.md",
            "flows/f.yaml",
            "automations/x.yaml",
            "skills/s/SKILL.md",
            "skills/s/scripts/run.sh",
        ] {
            assert!(listed(Path::new(ok)), "{ok}");
        }
        for no in [
            "pack.yaml",
            ".armadai-version",
            "link-manifest.yaml",
            ".gitignore",
            ".migrated/x/a.md",
            "agents/a.txt",
            "agents/sub/a.md",
            "templates/t.txt",
            "templates/sub/t.md",
            "commands/c.txt",
            "commands/sub/c.md",
            "flows/f.yml",
            "skills/SKILL.md",
            "prompts/p.md",
            "native/claude/x",
        ] {
            assert!(!listed(Path::new(no)), "{no}");
        }
    }

    fn stage_codes(kind: &str) -> Vec<(&'static str, PathBuf)> {
        let d = tempfile::tempdir().unwrap();
        let put = |rel: &str, text: &str| {
            let p = d.path().join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        let kind_line = if kind.is_empty() {
            String::new()
        } else {
            format!("kind: {kind}\n")
        };
        put(
            "pack.yaml",
            &format!("format: 1\nname: p\n{kind_line}description: d\n"),
        );
        put("agents/a.md", "---\ndescription: an agent\n---\nA\n");
        put(
            "skills/free/SKILL.md",
            "---\nname: free\ndescription: d\n---\nF\n",
        );
        put(
            "skills/slotted/SKILL.md",
            "---\nname: slotted\ndescription: d\nmetadata:\n  armadai-slot: code-standards\n---\nS\n",
        );
        let pack = files(d.path()).unwrap();
        let (_tmp, ds) = stage(d.path(), &pack).unwrap();
        ds.into_iter()
            .filter(|x| x.code.starts_with("standards-"))
            .map(|x| (x.code, x.file.strip_prefix(d.path()).unwrap().to_path_buf()))
            .collect()
    }

    #[test]
    fn stage_of_a_standards_pack() {
        assert_eq!(
            stage_codes("standards"),
            [
                ("standards-foreign-file", PathBuf::from("agents/a.md")),
                (
                    "standards-skill-no-slot",
                    PathBuf::from("skills/free/SKILL.md")
                ),
            ]
        );
        // the same files in a team pack: nothing about standards
        assert_eq!(stage_codes(""), []);
    }

    #[cfg(unix)]
    #[test]
    fn read_listed_escapes_the_link_it_refuses() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("agents/real")).unwrap();
        std::os::unix::fs::symlink("real", d.path().join("agents/l\u{1b}")).unwrap();
        assert_eq!(
            read_listed(d.path(), true).unwrap_err().to_string(),
            format!(
                "{}/agents/l\\u{{1b}} is a symbolic link, refused",
                d.path().display()
            )
        );
    }
}
