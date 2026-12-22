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

pub(crate) const OPTIONS: MatchOptions = MatchOptions {
    case_sensitive: true,
    require_literal_separator: true,
    require_literal_leading_dot: false,
};

/// The keys `armadai docs` reads in a document header; unknown keys are ignored.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct DocHeader {
    #[serde(rename = "type")]
    pub doc_type: Option<String>,
    pub kind: Option<String>,
    pub lot: Option<String>,
    pub state: Option<String>,
    pub date: Option<String>,
    pub run: Option<String>,
    pub generated: Option<String>,
    pub events: Option<u64>,
    /// `lot` on sheets whose `events` counts the lot's own `mark` lines (rc.19 sheets lack it).
    pub counted: Option<String>,
    /// `true` on a sheet `armadai docs --close` wrote, or set by hand: the sheet is kept as it is.
    pub closed: Option<bool>,
}

/// The header of a document and the body that follows it, or `None` when the header is
/// missing or unreadable. It imposes nothing: `check_doc` is what judges a header.
pub fn read_header(text: &str) -> Option<(DocHeader, &str)> {
    let (yaml, body, _) = armadai_model::split_frontmatter(text)?;
    Some((armadai_model::yaml::from_str(yaml).ok()?, body))
}

/// The first `# ` line of the body, else the file name.
pub fn title(text: &str, file_name: &str) -> String {
    let body = armadai_model::split_frontmatter(text).map_or(text, |(_, body, _)| body);
    body.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map_or_else(|| file_name.to_string(), |t| t.trim().to_string())
}

/// Text for a Markdown link text, title or heading: `\`, `[`, `]` and `<` escaped.
pub fn escape_md(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '[' | ']' | '<') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A Markdown link target: a path with a space, a parenthesis, `<` or `>` goes between `<`
/// and `>`, with `\`, `<` and `>` escaped inside.
pub fn link_target(path: &str) -> String {
    if path.contains([' ', '(', ')', '<', '>']) {
        let mut inner = String::new();
        for c in path.chars() {
            if matches!(c, '\\' | '<' | '>') {
                inner.push('\\');
            }
            inner.push(c);
        }
        format!("<{inner}>")
    } else {
        path.to_string()
    }
}

/// The compiled `docs.exclude` patterns.
pub struct Excludes(Vec<Pattern>);

impl Excludes {
    /// Every `.` segment and empty segment (leading `./`, trailing `/`, `//`) is dropped:
    /// `./old/` reads as `old`, the folder.
    /// `Err((pattern, why))` for the first pattern the crate refuses (the model already
    /// refuses the same ones, so this is a guard, never a panic).
    pub fn new(patterns: &[String]) -> Result<Self, (String, String)> {
        patterns
            .iter()
            .map(|p| {
                let kept: Vec<&str> = p
                    .split('/')
                    .filter(|s| !s.is_empty() && *s != ".")
                    .collect();
                Pattern::new(&kept.join("/")).map_err(|e| (p.clone(), e.msg.to_string()))
            })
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

/// What `documents` finds: a document to check, or a path it could not read.
pub type Found = Result<PathBuf, (PathBuf, std::io::Error)>;

/// Every `*.md` under `dir`, sorted by path, minus the excluded ones. A symbolic link to a
/// file is a document (read through the link); a symbolic link to a folder is never entered
/// (no loop). A file or folder that cannot be read is an `Err` naming it; the rest is still
/// listed. A missing `dir` has none.
pub fn documents(dir: &Path, ex: &Excludes) -> Vec<Found> {
    fn walk(root: &Path, dir: &Path, ex: &Excludes, out: &mut Vec<Found>) {
        let entries = match std::fs::read_dir(dir) {
            Ok(r) => r,
            Err(_) if dir == root && !dir.exists() => return,
            Err(e) => return out.push(Err((dir.to_path_buf(), e))),
        };
        for e in entries {
            let e = match e {
                Ok(e) => e,
                Err(err) => {
                    out.push(Err((dir.to_path_buf(), err)));
                    continue;
                }
            };
            let path = e.path();
            let rel = path.strip_prefix(root).unwrap_or(&path);
            let kind = match e.file_type() {
                Ok(t) if t.is_symlink() => std::fs::metadata(&path).map(|m| (m.is_file(), false)),
                Ok(t) => Ok((t.is_file(), t.is_dir())),
                Err(err) => Err(err),
            };
            match kind {
                Ok((_, true)) => {
                    if !ex.excludes(rel) {
                        walk(root, &path, ex, out);
                    }
                }
                Ok((true, false)) => {
                    if path.extension().is_some_and(|x| x == "md") && !ex.excludes(rel) {
                        out.push(Ok(path));
                    }
                }
                Ok(_) => {}
                // a link that leads nowhere: only a `.md` one is a document that fails
                Err(err) => {
                    if path.extension().is_some_and(|x| x == "md") && !ex.excludes(rel) {
                        out.push(Err((path, err)));
                    }
                }
            }
        }
    }
    let mut all = Vec::new();
    walk(dir, dir, ex, &mut all);
    all.sort_by(|a, b| {
        let key = |f: &Found| match f {
            Ok(p) | Err((p, _)) => p.clone(),
        };
        key(a).cmp(&key(b))
    });
    all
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
    let mut ds = Vec::new();
    let unreadable = |p: &Path, e: &std::io::Error| {
        let shown = p.strip_prefix(base).unwrap_or(p);
        error(
            "doc-missing-header",
            shown,
            format!("{} cannot be read: {e}", shown.display()),
        )
    };
    for found in documents(&dir, &ex) {
        let f = match found {
            Ok(f) => f,
            Err((p, e)) => {
                ds.push(unreadable(&p, &e));
                continue;
            }
        };
        let shown = f.strip_prefix(base).unwrap_or(&f);
        let name = f.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        match std::fs::read(&f) {
            // shortcut: a non-UTF-8 byte is replaced, not reported; fine for a header check
            Ok(b) => ds.extend(armadai_model::check_doc(
                shown,
                name,
                &String::from_utf8_lossy(&b),
            )),
            Err(e) => ds.push(unreadable(&f, &e)),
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
        // a trailing slash names the folder: it excludes the folder and what is in it
        assert!(hit("old/", "old/a.md"));
        assert!(hit("old/", "old/x/b.md"));
        assert!(hit("old/", "old"));
        assert!(!hit("old/", "older/a.md"));
    }

    #[test]
    fn every_model_valid_pattern_compiles() {
        for p in [
            "journal/**",
            "old/*.md",
            "old/",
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

#[cfg(test)]
mod header_tests {
    use super::*;

    #[test]
    fn read_header_cases() {
        let (h, body) = read_header(
            "---\ntype: run\nkind: plan\nlot: menu\nstate: final\ndate: 2026-12-18\nrun: deliver#menu\ngenerated: armadai\nevents: 142\ncounted: lot\nclosed: true\nsurprise: yes\n---\n# T\n",
        )
        .unwrap();
        assert_eq!(
            h,
            DocHeader {
                doc_type: Some("run".into()),
                kind: Some("plan".into()),
                lot: Some("menu".into()),
                state: Some("final".into()),
                date: Some("2026-12-18".into()),
                run: Some("deliver#menu".into()),
                generated: Some("armadai".into()),
                events: Some(142),
                counted: Some("lot".into()),
                closed: Some(true),
            }
        );
        assert_eq!(body, "# T\n");
        assert!(read_header("# no header\n").is_none());
        assert!(read_header("---\ntype: [unclosed\n---\nbody\n").is_none());
    }

    #[test]
    fn title_cases() {
        assert_eq!(
            title("---\ntype: team\n---\n\n\n# Plan A\n\ntext\n", "a.md"),
            "Plan A"
        );
        assert_eq!(title("no title here\n", "a.md"), "a.md");
        assert_eq!(title("## Not a title\n", "a.md"), "a.md");
        assert_eq!(link_target("a b.md"), "<a b.md>");
        assert_eq!(link_target("a(b).md"), "<a(b).md>");
        assert_eq!(link_target("a.md"), "a.md");
    }
}
