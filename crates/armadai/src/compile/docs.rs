//! The team documents (`docs` in `project.yaml`): the generated `team.md` page and the
//! doc-writing instruction each target carries. Pure: nothing here reads the disk or the clock.

use armadai_model::{DocsAccess, Project, Tier};

use super::report::{DOCS_CLAUDE_OPENCODE_ONLY, Report, Status};

const AGENT_SECTION: &str = "## Docs

Write each document you produce under `{dir}/` (if your coordinator gives a path, use that path as is), named `<YYYY-MM-DD>-<lot>-<slug>.md` (slug in a-z, 0-9 and -), and start it with this header:

---
type: deliverable
lot: <lot>
run: <flow>#<lot>
state: draft
date: <YYYY-MM-DD>
---

`run` is `<flow>#<lot>`, taken from your delegation marker `[<flow>/<step>#<lot>]` without the step, so the deliverable says which run produced it. Without a lot, use the cross-lot id your coordinator gives. `state` is draft, final or obsolete: write `draft`; the coordinator, or the step that approves the document, sets `final`. `date` is the creation date: keep it when you edit the document. Add `lots: [<lot>, <other>]` when the document serves several lots, `lot` first, and `kind: <label>` if useful. Link other documents with relative Markdown links, never `[[...]]`. Do not edit `team.md`: `armadai link` writes it. `armadai validate` checks every header.
";

const COORDINATOR_SECTION: &str = "### Docs

Team documents live in `{dir}/`; `team.md` is written by `armadai link`. The agents marked `docs: write` write the step deliverables, named `<YYYY-MM-DD>-<lot>-<slug>.md`, with a header (`type`, `lot`, `run`, `state` draft|final|obsolete, `date`); `armadai validate` checks them. A lesson learned goes to the journal: `armadai journal add --lot <lot> --kind lesson \"<one line>\"` (or have an agent run it).
";

/// The `docs.dir` of the project, when the feature is on.
pub fn docs_dir(project: &Project) -> Option<&str> {
    project.manifest.docs.as_ref().map(|d| d.dir())
}

/// Whether the agent carries the full instruction: `docs: write`, and `docs` declared.
pub fn writes_docs(project: &Project, id: &str) -> bool {
    docs_dir(project).is_some()
        && project.agents.get(id).and_then(|a| a.front.docs) == Some(DocsAccess::Write)
}

/// Full instruction for an agent marked `docs: write`, to append after its body
/// (`\n\n## Docs\n\n…\n`).
pub fn agent_docs_section(dir: &str) -> String {
    format!(
        "\n\n{}",
        AGENT_SECTION.replace("{dir}", dir.trim_end_matches('/'))
    )
}

/// The full instruction as the coordinator reads it (marked `docs: write`): the agents' text with
/// four sentences turned to the coordinator's point of view (Dimitri, 2026-12-21).
pub fn coordinator_full_docs_section(dir: &str) -> String {
    const SWAPS: [(&str, &str); 4] = [
        (
            "`{dir}/` (if your coordinator gives a path, use that path as is), named",
            "`{dir}/`, named",
        ),
        (
            "taken from your delegation marker `[<flow>/<step>#<lot>]` without the step, so",
            "the run you coordinate, so",
        ),
        (
            "use the cross-lot id your coordinator gives.",
            "choose a cross-lot id and give it to the agents.",
        ),
        (
            "the coordinator, or the step that approves the document, sets `final`.",
            "you, or the step that approves the document, set `final`.",
        ),
    ];
    let mut t = AGENT_SECTION.to_string();
    for (from, to) in SWAPS {
        assert!(t.contains(from), "docs text drifted: {from}");
        t = t.replace(from, to);
    }
    format!("\n{}", t.replace("{dir}", dir.trim_end_matches('/')))
}

/// Short instruction for the coordinator's block (`\n### Docs\n\n…\n`).
pub fn coordinator_docs_section(dir: &str) -> String {
    format!(
        "\n{}",
        COORDINATOR_SECTION.replace("{dir}", dir.trim_end_matches('/'))
    )
}

/// The `docs instruction` line of a target that compiles it. `has_writers`: some agent file
/// of this target carries the full text; `where_short`: the file holding the short text, if
/// the target writes one. No line without `docs`.
pub fn docs_instruction_line(
    report: &mut Report,
    t: &str,
    project: &Project,
    has_writers: bool,
    where_short: Option<&str>,
) {
    if docs_dir(project).is_none() {
        return;
    }
    let (status, why) = match (has_writers, where_short) {
        (true, Some(f)) => (
            Status::Compiled,
            format!("full text in the agents marked docs: write, short text in {f}"),
        ),
        (true, None) => (
            Status::Compiled,
            "full text in the agents marked docs: write; no coordinator: no short text".into(),
        ),
        (false, Some(f)) => (
            Status::Compiled,
            format!("short text in {f}; no agent is marked docs: write"),
        ),
        (false, None) => (
            Status::NotCompiled,
            "no coordinator and no agent marked docs: write: nothing carries the instruction"
                .into(),
        ),
    };
    report.push(t, "docs instruction", status, Some(&why));
}

/// The `docs instruction` line of a target that does not compile it (Codex, Copilot; #631).
pub fn docs_instruction_not_compiled(report: &mut Report, t: &str, project: &Project) {
    if docs_dir(project).is_some() {
        report.push(
            t,
            "docs instruction",
            Status::NotCompiled,
            Some(DOCS_CLAUDE_OPENCODE_ONLY),
        );
    }
}

/// A table cell: one line, `|` escaped.
fn cell(s: &str) -> String {
    super::claude::one_line(s).replace('|', "\\|")
}

fn tier(t: Option<Tier>) -> &'static str {
    match t {
        Some(Tier::Fast) => "fast",
        Some(Tier::Pro) => "pro",
        Some(Tier::Max) => "max",
        None => "-",
    }
}

fn mermaid(code: &str) -> String {
    format!("```mermaid\n{code}```\n")
}

/// The whole `team.md`: header, agents, delegation graph, one Mermaid block per flow,
/// commands. A pure function of the project: no date, so it is stable.
pub fn team_page(project: &Project) -> String {
    let mut out = String::from(
        "---\ntype: team\nstate: final\ngenerated: armadai\n---\n\n# Team\n\nGenerated by `armadai link` from `.armadai/`; do not edit.\n\n## Agents\n\n| Agent | Description | Tier |\n|---|---|---|\n",
    );
    for (id, a) in &project.agents {
        out.push_str(&format!(
            "| `{id}` | {} | {} |\n",
            cell(&a.front.description),
            tier(a.front.tier)
        ));
    }
    let g = armadai_model::team_graph(project);
    out.push_str("\n## Delegation\n\n");
    out.push_str(&mermaid(&armadai_model::team_to_mermaid(&g)));
    if !project.flows.is_empty() {
        out.push_str("\n## Flows\n");
        for (fid, flow) in &project.flows {
            out.push_str(&format!("\n### {fid}\n\n"));
            out.push_str(&mermaid(&armadai_model::flow_to_mermaid(fid, flow)));
        }
    }
    if !project.commands.is_empty() {
        out.push_str("\n## Commands\n\n| Command | Description |\n|---|---|\n");
        for (id, c) in &project.commands {
            out.push_str(&format!("| `{id}` | {} |\n", cell(&c.front.description)));
        }
    }
    out
}

#[cfg(test)]
pub(in crate::compile) mod tests {
    use std::path::Path;

    use super::*;

    fn project(files: &[(&str, &str)]) -> Project {
        let dir = tempfile::tempdir().unwrap();
        for (p, c) in files {
            let path = dir.path().join(p);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, c).unwrap();
        }
        armadai_model::load_checked(dir.path())
            .unwrap_or_else(|ds| panic!("{:?}", ds.iter().map(|d| d.render()).collect::<Vec<_>>()))
            .0
    }

    /// The validated texts (plan §5), typed again here so a change to the source reddens.
    pub(in crate::compile) const FULL_TEXT: &str = "## Docs

Write each document you produce under `docs/team/` (if your coordinator gives a path, use that path as is), named `<YYYY-MM-DD>-<lot>-<slug>.md` (slug in a-z, 0-9 and -), and start it with this header:

---
type: deliverable
lot: <lot>
run: <flow>#<lot>
state: draft
date: <YYYY-MM-DD>
---

`run` is `<flow>#<lot>`, taken from your delegation marker `[<flow>/<step>#<lot>]` without the step, so the deliverable says which run produced it. Without a lot, use the cross-lot id your coordinator gives. `state` is draft, final or obsolete: write `draft`; the coordinator, or the step that approves the document, sets `final`. `date` is the creation date: keep it when you edit the document. Add `lots: [<lot>, <other>]` when the document serves several lots, `lot` first, and `kind: <label>` if useful. Link other documents with relative Markdown links, never `[[...]]`. Do not edit `team.md`: `armadai link` writes it. `armadai validate` checks every header.
";
    pub(in crate::compile) const SHORT_TEXT: &str = "### Docs

Team documents live in `docs/team/`; `team.md` is written by `armadai link`. The agents marked `docs: write` write the step deliverables, named `<YYYY-MM-DD>-<lot>-<slug>.md`, with a header (`type`, `lot`, `run`, `state` draft|final|obsolete, `date`); `armadai validate` checks them. A lesson learned goes to the journal: `armadai journal add --lot <lot> --kind lesson \"<one line>\"` (or have an agent run it).
";

    /// Dimitri's coordinator variant, 2026-12-21 (plan section 5): four sentences differ.
    pub(in crate::compile) const COORDINATOR_FULL_TEXT: &str = "## Docs

Write each document you produce under `docs/team/`, named `<YYYY-MM-DD>-<lot>-<slug>.md` (slug in a-z, 0-9 and -), and start it with this header:

---
type: deliverable
lot: <lot>
run: <flow>#<lot>
state: draft
date: <YYYY-MM-DD>
---

`run` is `<flow>#<lot>`, the run you coordinate, so the deliverable says which run produced it. Without a lot, choose a cross-lot id and give it to the agents. `state` is draft, final or obsolete: write `draft`; you, or the step that approves the document, set `final`. `date` is the creation date: keep it when you edit the document. Add `lots: [<lot>, <other>]` when the document serves several lots, `lot` first, and `kind: <label>` if useful. Link other documents with relative Markdown links, never `[[...]]`. Do not edit `team.md`: `armadai link` writes it. `armadai validate` checks every header.
";

    #[test]
    fn the_coordinator_variant_is_the_validated_one_and_the_agents_text_is_untouched() {
        assert_eq!(
            coordinator_full_docs_section("docs/team/"),
            format!("\n{COORDINATOR_FULL_TEXT}")
        );
        // the agents' text keeps the sentences the variant replaces
        let a = agent_docs_section("docs/team");
        for kept in [
            "(if your coordinator gives a path, use that path as is)",
            "taken from your delegation marker `[<flow>/<step>#<lot>]` without the step",
            "use the cross-lot id your coordinator gives.",
            "the coordinator, or the step that approves the document, sets `final`.",
        ] {
            assert!(a.contains(kept), "{kept}");
        }
        assert_eq!(a, format!("\n\n{FULL_TEXT}"));
    }

    #[test]
    fn the_instruction_texts_are_the_validated_ones() {
        assert_eq!(agent_docs_section("docs/team"), format!("\n\n{FULL_TEXT}"));
        assert_eq!(
            coordinator_docs_section("docs/team"),
            format!("\n{SHORT_TEXT}")
        );
    }

    #[test]
    fn docs_instruction_report_lines() {
        let p = team();
        let mut r = Report::default();
        docs_instruction_line(&mut r, "claude", &p, true, Some("CLAUDE.md"));
        docs_instruction_line(&mut r, "claude", &p, true, None);
        docs_instruction_line(&mut r, "claude", &p, false, Some("CLAUDE.md"));
        docs_instruction_line(&mut r, "claude", &p, false, None);
        docs_instruction_line(
            &mut r,
            "opencode",
            &p,
            true,
            Some(".opencode/armadai-team.md"),
        );
        docs_instruction_not_compiled(&mut r, "codex", &p);
        docs_instruction_not_compiled(&mut r, "copilot", &p);
        assert_eq!(
            r.render_text(),
            "claude: docs instruction: compiled (full text in the agents marked docs: write, short text in CLAUDE.md)\n\
             claude: docs instruction: compiled (full text in the agents marked docs: write; no coordinator: no short text)\n\
             claude: docs instruction: compiled (short text in CLAUDE.md; no agent is marked docs: write)\n\
             claude: docs instruction: not-compiled (no coordinator and no agent marked docs: write: nothing carries the instruction)\n\
             codex: docs instruction: not-compiled (Claude Code and OpenCode only)\n\
             copilot: docs instruction: not-compiled (Claude Code and OpenCode only)\n\
             opencode: docs instruction: compiled (full text in the agents marked docs: write, short text in .opencode/armadai-team.md)\n"
        );
    }

    #[test]
    fn no_docs_no_section_no_line() {
        let p = project(&[
            (".armadai/project.yaml", "schema_version: 1\n"),
            (".armadai/agents/a.md", "---\ndescription: d\n---\nB\n"),
        ]);
        assert!(!writes_docs(&p, "a"));
        // an agent marked docs: write in a project that does not declare docs carries nothing
        let mut q = team();
        assert!(writes_docs(&q, "dev"));
        q.manifest.docs = None;
        assert!(!writes_docs(&q, "dev"));
        let mut r = Report::default();
        docs_instruction_line(&mut r, "claude", &p, true, Some("CLAUDE.md"));
        docs_instruction_not_compiled(&mut r, "codex", &p);
        assert!(r.lines.is_empty(), "{r:?}");
    }

    fn team() -> Project {
        project(&[
            (
                ".armadai/project.yaml",
                "schema_version: 1\ncoordinator: lead\ndocs: {}\n",
            ),
            (
                ".armadai/agents/lead.md",
                "---\ndescription: Coordinates the team\ntier: max\n---\nYou lead.\n",
            ),
            (
                ".armadai/agents/dev.md",
                "---\ndescription: Builds | and tests\ntier: pro\ndocs: write\n---\nYou build.\n",
            ),
            (
                ".armadai/agents/rev.md",
                "---\ndescription: Reviews\n---\nYou review.\n",
            ),
            (
                ".armadai/flows/ship.yaml",
                "steps:\n  build: { agent: dev }\n  check: { agent: rev, states: [approved, rejected] }\nlinks:\n  - { from: build, to: check }\n  - { from: check, to: build, when: rejected }\n",
            ),
            (
                ".armadai/flows/quick.yaml",
                "steps:\n  go: { agent: dev }\nlinks: []\n",
            ),
            (
                ".armadai/commands/fix.md",
                "---\ndescription: Fixes | one thing\n---\nFix it.\n",
            ),
        ])
    }

    #[test]
    fn team_page_golden() {
        let got = team_page(&team());
        let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/docs/team.md");
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(golden.parent().unwrap()).unwrap();
            std::fs::write(&golden, &got).unwrap();
        }
        assert_eq!(got, std::fs::read_to_string(&golden).unwrap());
    }

    #[test]
    fn team_page_is_stable() {
        let p = team();
        let a = team_page(&p);
        assert_eq!(a, team_page(&p));
        // no date-shaped text (YYYY-MM-DD): the page never reads the clock
        let b = a.as_bytes();
        let dated = b.windows(10).any(|w| {
            w.iter().enumerate().all(|(i, c)| match i {
                4 | 7 => *c == b'-',
                _ => c.is_ascii_digit(),
            })
        });
        assert!(!dated, "{a}");
    }

    #[test]
    fn team_page_header_passes_check_doc() {
        let ds = armadai_model::check_doc(
            Path::new("docs/team/team.md"),
            "team.md",
            &team_page(&team()),
        );
        assert!(ds.is_empty(), "{ds:?}");
    }

    #[test]
    fn a_project_without_flows_or_commands_has_neither_section() {
        let p = project(&[
            (".armadai/project.yaml", "schema_version: 1\n"),
            (".armadai/agents/a.md", "---\ndescription: d\n---\nB\n"),
        ]);
        let t = team_page(&p);
        assert!(!t.contains("## Flows") && !t.contains("## Commands"), "{t}");
        assert!(t.contains("| `a` | d | - |\n"), "{t}");
    }

    #[test]
    fn the_instruction_texts_carry_the_directory() {
        let full = agent_docs_section("docs/x/");
        assert!(
            full.starts_with("\n\n## Docs\n\nWrite each document you produce under `docs/x/` (if")
        );
        assert!(!full.contains('{'), "{full}");
        let short = coordinator_docs_section("docs/x/");
        assert!(short.starts_with("\n### Docs\n\nTeam documents live in `docs/x/`; `team.md`"));
        assert!(short.ends_with("(or have an agent run it).\n"));
    }
}
