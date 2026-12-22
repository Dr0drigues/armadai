//! The index of the team documents (`INDEX.md`): pure rendering of the documents the
//! caller listed. Text in, text out: the disk and `docs.exclude` are the caller's business.

use std::collections::BTreeMap;

use crate::docs::{DocHeader, escape_md, link_target};

/// A document to list: its path relative to `docs.dir`, its header and its title.
pub struct IndexEntry {
    pub rel: String,
    pub header: DocHeader,
    pub title: String,
}

/// A `kind` written on several lines keeps its first non-empty line; none means no kind.
fn first_line(k: &str) -> Option<&str> {
    k.lines().map(str::trim).find(|l| !l.is_empty())
}

fn line(e: &IndexEntry) -> String {
    let h = &e.header;
    let parts: Vec<String> = [
        h.date.clone(),
        h.lot.as_ref().map(|l| format!("lot {l}")),
        h.state.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let target = link_target(&e.rel);
    let parts = if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(", "))
    };
    format!(
        "- [{}]({target}): {}{parts}\n",
        escape_md(&e.rel),
        escape_md(&e.title)
    )
}

/// The whole `INDEX.md`. An entry whose type is not one of the three listed (an index
/// included: an index does not list indexes) is skipped; entries may come in any order.
pub fn render_index(entries: &[IndexEntry]) -> String {
    let mut sorted: Vec<&IndexEntry> = entries.iter().collect();
    sorted.sort_by(|a, b| a.rel.cmp(&b.rel));
    let of = |t: &str| {
        sorted
            .iter()
            .copied()
            .filter(|e| e.header.doc_type.as_deref() == Some(t))
            .collect::<Vec<_>>()
    };
    let mut out =
        String::from("---\ntype: index\nstate: final\ngenerated: armadai\n---\n\n# Index\n");

    let deliverables = of("deliverable");
    if !deliverables.is_empty() {
        out.push_str("\n## Deliverables\n");
        let mut by_kind: BTreeMap<&str, Vec<&IndexEntry>> = BTreeMap::new();
        let mut no_kind = Vec::new();
        for e in deliverables {
            match e.header.kind.as_deref().and_then(first_line) {
                Some(k) => by_kind.entry(k).or_default().push(e),
                None => no_kind.push(e),
            }
        }
        for (k, es) in by_kind {
            out.push_str(&format!("\n### {}\n\n", escape_md(k)));
            es.iter().for_each(|e| out.push_str(&line(e)));
        }
        if !no_kind.is_empty() {
            out.push_str("\n### (no kind)\n\n");
            no_kind.iter().for_each(|e| out.push_str(&line(e)));
        }
    }
    for (title, t) in [("Runs", "run"), ("Archived runs", "run"), ("Team", "team")] {
        let archived = title == "Archived runs";
        let es: Vec<_> = of(t)
            .into_iter()
            .filter(|e| e.rel.starts_with("runs/archive/") == archived)
            .collect();
        if !es.is_empty() {
            out.push_str(&format!("\n## {title}\n\n"));
            es.iter().for_each(|e| out.push_str(&line(e)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn entry(
        rel: &str,
        t: &str,
        kind: Option<&str>,
        lot: Option<&str>,
        state: &str,
        date: Option<&str>,
        title: &str,
    ) -> IndexEntry {
        IndexEntry {
            rel: rel.into(),
            header: DocHeader {
                doc_type: Some(t.into()),
                kind: kind.map(Into::into),
                lot: lot.map(Into::into),
                state: Some(state.into()),
                date: date.map(Into::into),
                ..DocHeader::default()
            },
            title: title.into(),
        }
    }

    // Input order is neither path order nor title order, so a missing or wrong sort shows.
    fn sample() -> Vec<IndexEntry> {
        vec![
            entry(
                "team.md",
                "team",
                None,
                None,
                "final",
                None,
                "Team of the project",
            ),
            entry(
                "runs/menu.md",
                "run",
                None,
                Some("menu"),
                "draft",
                None,
                "Runs of lot menu",
            ),
            entry(
                "2026-12-18-platform-spec.md",
                "deliverable",
                Some("analysis"),
                Some("platform"),
                "final",
                Some("2026-12-18"),
                "Spec of the platform",
            ),
            entry(
                "2026-12-10-zeta-plan.md",
                "deliverable",
                Some("analysis"),
                Some("platform"),
                "draft",
                Some("2026-12-10"),
                "Zeta plan",
            ),
            entry(
                "notes/free form.md",
                "deliverable",
                None,
                Some("menu"),
                "draft",
                None,
                "Free form notes",
            ),
            entry(
                "2026-12-20-audit-report.md",
                "deliverable",
                Some("report"),
                Some("audit"),
                "obsolete",
                Some("2026-12-20"),
                "Audit report",
            ),
        ]
    }

    fn golden(name: &str, got: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden/docs")
            .join(name);
        if std::env::var("UPDATE_GOLDEN").is_ok_and(|v| !v.is_empty() && v != "0") {
            std::fs::write(&path, got).unwrap();
        }
        assert_eq!(
            got,
            std::fs::read_to_string(&path).unwrap(),
            "regenerate with UPDATE_GOLDEN=1 if deliberate"
        );
    }

    #[test]
    fn an_index_golden() {
        golden("index.md", &render_index(&sample()));
    }

    #[test]
    fn an_index_with_archived_runs() {
        let mut es = sample();
        es.push(entry(
            "runs/archive/old.md",
            "run",
            None,
            Some("old"),
            "final",
            None,
            "Runs of lot old",
        ));
        let out = render_index(&es);
        let heads: Vec<&str> = out.lines().filter(|l| l.starts_with("## ")).collect();
        assert_eq!(
            heads,
            ["## Deliverables", "## Runs", "## Archived runs", "## Team"]
        );
        assert!(
            out.contains(
                "\n## Archived runs\n\n- [runs/archive/old.md](runs/archive/old.md): Runs of lot old (lot old, final)\n\n## Team"
            ),
            "{out}"
        );
        assert!(!out.contains("## Runs\n\n- [runs/archive/"), "{out}");
    }

    #[test]
    fn an_empty_section_is_not_written() {
        let only_team = vec![entry("team.md", "team", None, None, "final", None, "T")];
        let out = render_index(&only_team);
        assert_eq!(
            out,
            "---\ntype: index\nstate: final\ngenerated: armadai\n---\n\n# Index\n\n## Team\n\n- [team.md](team.md): T (final)\n"
        );
        assert!(!render_index(&[]).contains("## "));
    }

    #[test]
    fn entry_parts_cases() {
        let out = render_index(&sample());
        let lines: Vec<&str> = out.lines().collect();
        for want in [
            "- [2026-12-18-platform-spec.md](2026-12-18-platform-spec.md): Spec of the platform (2026-12-18, lot platform, final)",
            "- [runs/menu.md](runs/menu.md): Runs of lot menu (lot menu, draft)",
            "- [team.md](team.md): Team of the project (final)",
        ] {
            assert!(lines.contains(&want), "{want}\n{out}");
        }
    }

    #[test]
    fn another_index_is_not_listed() {
        let mut es = sample();
        es.push(entry(
            "sub/INDEX.md",
            "index",
            None,
            None,
            "final",
            None,
            "Index",
        ));
        assert!(!render_index(&es).contains("sub/INDEX.md"));
        assert_eq!(render_index(&es), render_index(&sample()));
    }

    #[test]
    fn the_index_header_passes_check_doc() {
        let out = render_index(&sample());
        let ds = armadai_model::check_doc(Path::new("INDEX.md"), "INDEX.md", &out);
        assert!(ds.is_empty(), "{ds:?}");
        assert!(render_index(&[]).starts_with("---\ntype: index\nstate: final\n"));
    }

    #[test]
    fn render_index_is_stable() {
        let mut shuffled = sample();
        shuffled.reverse();
        assert_eq!(render_index(&sample()), render_index(&shuffled));
        assert_eq!(render_index(&sample()), render_index(&sample()));
    }

    #[test]
    fn a_multiline_kind_and_special_characters_keep_the_markdown_whole() {
        let es = vec![
            entry(
                "a.md",
                "deliverable",
                Some("audit\nsecond line"),
                None,
                "final",
                None,
                "T",
            ),
            entry(
                "b.md",
                "deliverable",
                Some("audit"),
                None,
                "final",
                None,
                "T",
            ),
            entry(
                "c]x<y.md",
                "deliverable",
                None,
                None,
                "final",
                None,
                "Title ] <b>",
            ),
        ];
        let out = render_index(&es);
        assert!(
            out.contains("\n### audit\n\n- [a.md](a.md): T (final)\n- [b.md](b.md): T (final)\n"),
            "{out}"
        );
        assert!(!out.contains("second line"), "{out}");
        assert!(
            out.contains("- [c\\]x\\<y.md](<c]x\\<y.md>): Title \\] \\<b> (final)\n"),
            "{out}"
        );
    }

    #[test]
    fn every_special_character_is_escaped_in_headings_and_links() {
        let es = vec![
            entry(
                "p\\q[r.md",
                "deliverable",
                Some("<x> \\ k]"),
                None,
                "final",
                None,
                "T\\ [t]",
            ),
            entry(
                "blank.md",
                "deliverable",
                Some("\n\n  lead \nsecond"),
                None,
                "final",
                None,
                "B",
            ),
            entry(
                "empty.md",
                "deliverable",
                Some("\n  \n"),
                None,
                "final",
                None,
                "E",
            ),
        ];
        let out = render_index(&es);
        assert!(
            out.contains(
                "\n### \\<x> \\\\ k\\]\n\n- [p\\\\q\\[r.md](p\\q[r.md): T\\\\ \\[t\\] (final)\n"
            ),
            "{out}"
        );
        assert!(
            out.contains("\n### lead\n\n- [blank.md](blank.md): B (final)\n"),
            "{out}"
        );
        assert!(
            out.contains("\n### (no kind)\n\n- [empty.md](empty.md): E (final)\n"),
            "{out}"
        );
    }
}
