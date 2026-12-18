//! The team documents folder (`docs.dir`): where it is, which files `docs.exclude` skips,
//! and the diagnostics `validate` gives each document. The header rules are pure and live in
//! `armadai_model::check_doc`; only the disk is read here.

use std::path::{Path, PathBuf};

use armadai_model::{Diagnostic, Severity};
use glob::{MatchOptions, Pattern};

/// The parent of the resolved `.armadai` (links followed): the base of `journal_dir` and
/// `docs.dir`, so worktrees sharing one `.armadai` agree on the folder.
pub fn project_base(root: &Path) -> anyhow::Result<PathBuf> {
    let real = std::fs::canonicalize(root.join(".armadai"))?;
    real.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| anyhow::anyhow!("{} has no parent folder", real.display()))
}

const OPTIONS: MatchOptions = MatchOptions {
    case_sensitive: true,
    require_literal_separator: true,
    require_literal_leading_dot: false,
};

/// The compiled `docs.exclude` patterns.
pub struct Excludes(Vec<Pattern>);

impl Excludes {
    /// `Err((pattern, why))` for the first pattern the crate refuses (the model already
    /// refuses the same ones, so this is a guard, never a panic).
    pub fn new(patterns: &[String]) -> Result<Self, (String, String)> {
        patterns
            .iter()
            .map(|p| Pattern::new(p).map_err(|e| (p.clone(), e.msg.to_string())))
            .collect::<Result<_, _>>()
            .map(Excludes)
    }

    /// Whether `rel` (relative to `docs.dir`) or one of its parent folders matches a pattern;
    /// `team.md` at the root is never excluded.
    pub fn excludes(&self, rel: &Path) -> bool {
        rel != Path::new("team.md")
            && rel
                .ancestors()
                .filter(|a| !a.as_os_str().is_empty())
                .any(|a| self.0.iter().any(|p| p.matches_path_with(a, OPTIONS)))
    }
}

/// Every `*.md` under `dir`, sorted, symbolic links not followed, minus the excluded ones.
/// A missing `dir` has none.
pub fn documents(dir: &Path, ex: &Excludes) -> std::io::Result<Vec<PathBuf>> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let t = e.file_type()?; // does not follow a link
            if t.is_dir() {
                walk(&e.path(), out)?;
            } else if t.is_file() && e.path().extension().is_some_and(|x| x == "md") {
                out.push(e.path());
            }
        }
        Ok(())
    }
    let mut all = Vec::new();
    match walk(dir, &mut all) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !dir.exists() => return Ok(all),
        r => r?,
    }
    all.retain(|p| p.strip_prefix(dir).is_ok_and(|rel| !ex.excludes(rel)));
    all.sort();
    Ok(all)
}

fn error(code: &'static str, file: &Path, message: String) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        code,
        file: file.to_path_buf(),
        path: String::new(),
        line: None,
        column: None,
        message,
        hint: None,
    }
}

/// The diagnostics of every document under `base/docs.dir`, files shown relative to `base`.
pub fn check_docs(base: &Path, docs: &armadai_model::Docs) -> Vec<Diagnostic> {
    let dir = base.join(docs.dir());
    let ex = match Excludes::new(&docs.exclude) {
        Ok(ex) => ex,
        Err((p, why)) => {
            return vec![error(
                "invalid-docs-exclude",
                Path::new(".armadai/project.yaml"),
                format!("docs.exclude pattern `{p}` is invalid: {why}"),
            )];
        }
    };
    let files = match documents(&dir, &ex) {
        Ok(f) => f,
        Err(e) => {
            return vec![error(
                "doc-missing-header",
                Path::new(docs.dir()),
                format!("{} cannot be read: {e}", docs.dir()),
            )];
        }
    };
    let mut ds = Vec::new();
    for f in files {
        let shown = f.strip_prefix(base).unwrap_or(&f);
        let name = f.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        match std::fs::read(&f) {
            // shortcut: a non-UTF-8 byte is replaced, not reported; fine for a header check
            Ok(b) => ds.extend(armadai_model::check_doc(
                shown,
                name,
                &String::from_utf8_lossy(&b),
            )),
            Err(e) => ds.push(error(
                "doc-missing-header",
                shown,
                format!("{} cannot be read: {e}", shown.display()),
            )),
        }
    }
    ds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex(p: &[&str]) -> Excludes {
        Excludes::new(&p.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
    }

    fn hit(p: &str, rel: &str) -> bool {
        ex(&[p]).excludes(Path::new(rel))
    }

    #[test]
    fn exclude_patterns() {
        assert!(hit("journal/**", "journal/a.md"));
        assert!(hit("journal/**", "journal/x/b.md"));
        assert!(hit("old/*.md", "old/a.md"));
        assert!(!hit("old/*.md", "old/x/a.md"));
        assert!(hit("a?.md", "ab.md"));
        assert!(!hit("a?.md", "abc.md"));
        assert!(hit("journal", "journal/a.md"));
        assert!(!hit("**", "team.md"));
        assert!(hit("**", "other.md"));
    }

    #[test]
    fn every_model_valid_pattern_compiles() {
        for p in [
            "journal/**",
            "old/*.md",
            "a?.md",
            "**",
            "**/x.md",
            "a/**/b.md",
            "journal",
            "INDEX.md",
            "decisions/**",
            "a b/*.md",
        ] {
            assert_eq!(armadai_model::docs_exclude_problem(p), None, "{p}");
            assert!(Excludes::new(&[p.to_string()]).is_ok(), "{p}");
        }
        // what the model refuses and the crate would also refuse or misread
        for p in ["", "a**", "***", "[a", "a[b", "{a,b}"] {
            assert!(armadai_model::docs_exclude_problem(p).is_some(), "{p:?}");
        }
    }
}
