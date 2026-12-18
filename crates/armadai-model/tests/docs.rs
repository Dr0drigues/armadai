use armadai_model::{Diagnostic, check_doc};
use std::path::Path;

const NAME: &str = "2026-12-18-platform-plan.md";

fn run(name: &str, header: &str) -> Vec<(&'static str, Option<usize>, String)> {
    let text = format!("---\n{header}---\nbody\n");
    let ds: Vec<Diagnostic> = check_doc(Path::new("docs/team").join(name).as_path(), name, &text);
    ds.into_iter()
        .map(|d| (d.code, d.line, d.message))
        .collect()
}

const OK: &str =
    "type: deliverable\nlot: platform\nrun: plan#platform\nstate: draft\ndate: 2026-12-18\n";
const TYPES: &str = "run, team, index, deliverable";
const STATES: &str = "draft, final, obsolete";

fn one(v: Vec<(&'static str, Option<usize>, String)>, code: &str) -> (Option<usize>, String) {
    assert_eq!(v.len(), 1, "{v:?}");
    assert_eq!(v[0].0, code);
    (v[0].1, v[0].2.clone())
}

#[test]
fn a_complete_deliverable_has_no_diagnostic() {
    assert_eq!(run(NAME, OK), vec![]);
}

#[test]
fn a_cross_lot_deliverable_is_valid() {
    let h = "type: deliverable\nlot: platform\nlots: [platform, menu]\nrun: review#menu\nstate: final\ndate: 2026-12-18\n";
    assert_eq!(run(NAME, h), vec![]);
}

#[test]
fn no_header() {
    let v: Vec<_> = check_doc(Path::new("docs/team/a.md"), "a.md", "just text\n")
        .into_iter()
        .map(|d| (d.code, d.line, d.message))
        .collect();
    assert_eq!(
        v,
        vec![(
            "doc-missing-header",
            Some(1),
            "docs/team/a.md has no YAML header".to_string()
        )]
    );
    let v = run("a.md", "type: [\n");
    assert_eq!(
        (v.len(), v[0].0, v[0].1),
        (1, "doc-missing-header", Some(1))
    );
    assert!(
        v[0].2
            .starts_with("docs/team/a.md: the header is not valid YAML: "),
        "{v:?}"
    );
}

#[test]
fn unknown_type() {
    let h = "state: draft\ntype: memo\n";
    assert_eq!(
        one(run("a.md", h), "doc-unknown-type"),
        (
            Some(3),
            format!("type `memo` is not a document type; expected one of: {TYPES}")
        )
    );
    assert_eq!(
        one(run("a.md", "state: draft\n"), "doc-unknown-type"),
        (
            Some(1),
            format!("the header has no type; expected one of: {TYPES}")
        )
    );
}

#[test]
fn french_state_key_and_value() {
    assert_eq!(
        one(run("a.md", "type: team\netat: en-cours\n"), "doc-bad-state"),
        (
            Some(1),
            format!("the header has no state; expected one of: {STATES}")
        )
    );
    assert_eq!(
        one(
            run("a.md", "type: team\nstate: en-cours\n"),
            "doc-bad-state"
        ),
        (
            Some(3),
            format!("state `en-cours` is not a document state; expected one of: {STATES}")
        )
    );
}

#[test]
fn bad_run() {
    let h = |run: &str| {
        format!("type: deliverable\nlot: platform\nrun: {run}\nstate: draft\ndate: 2026-12-18\n")
    };
    assert_eq!(
        one(run(NAME, &h("plan")), "doc-bad-run"),
        (Some(4), "run `plan` is not <flow>#<lot>".into())
    );
    assert_eq!(
        one(run(NAME, &h("plan#other")), "doc-bad-run"),
        (
            Some(4),
            "run `plan#other` names lot `other`, which is neither lot nor one of lots".into()
        )
    );
    assert_eq!(
        one(run(NAME, &h("Plan#platform")), "doc-bad-run").1,
        "run `Plan#platform` is not <flow>#<lot>"
    );
}

#[test]
fn bad_lot() {
    let h = |lot: &str| format!("type: deliverable\n{lot}state: draft\ndate: 2026-12-18\n");
    assert_eq!(
        one(run("2026-12-18-x.md", &h("lot: \"a b\"\n")), "doc-bad-lot"),
        (
            Some(3),
            "lot `a b` is not a valid lot (1 to 40 letters, digits, . or -)".into()
        )
    );
    assert_eq!(
        one(run("a.md", &h("")), "doc-bad-lot"),
        (Some(1), "a deliverable needs a lot".into())
    );
    assert_eq!(
        one(
            run("2026-12-18-x-p.md", &h("lot: x\nlots: [y]\n")),
            "doc-bad-lot"
        ),
        (Some(3), "lot `x` is not in lots".into())
    );
}

#[test]
fn bad_date() {
    let h = |d: &str| format!("type: deliverable\nlot: platform\nstate: draft\n{d}");
    assert_eq!(
        one(run(NAME, &h("")), "doc-bad-date"),
        (Some(1), "a deliverable needs a date (YYYY-MM-DD)".into())
    );
    for bad in [
        "2026-13-01",
        "18/12/2026",
        "2026-12-00",
        "2026-1-123",
        "2026-12-32",
    ] {
        assert_eq!(
            one(run(NAME, &h(&format!("date: {bad}\n"))), "doc-bad-date"),
            (Some(5), format!("date `{bad}` is not YYYY-MM-DD")),
            "{bad}"
        );
    }
}

#[test]
fn name_disagrees() {
    let msg = |n: &str| {
        format!(
            "the name `{n}` does not match the header: expected <date>-<lot>-<slug>.md, slug in a-z, 0-9 and -"
        )
    };
    for n in [
        "2026-12-17-platform-plan.md",
        "2026-12-18-menu-plan.md",
        "2026-12-18-platform-Plan.md",
        "2026-12-18-platform-.md",
        "2026-12-18-platform-plan.txt",
    ] {
        assert_eq!(one(run(n, OK), "doc-bad-name"), (Some(1), msg(n)), "{n}");
    }
}

#[test]
fn a_dotted_lot_name() {
    let h = OK.replace("platform", "v1.2-a");
    assert_eq!(run("2026-12-18-v1.2-a-x.md", &h), vec![]);
}

#[test]
fn team_run_index_check_type_and_state_only() {
    assert_eq!(run("a.md", "type: run\nstate: final\n"), vec![]);
    assert_eq!(
        run("a.md", "type: index\nstate: final\nrun: nonsense\n"),
        vec![]
    );
    assert_eq!(
        one(run("a.md", "type: team\n"), "doc-bad-state").1,
        format!("the header has no state; expected one of: {STATES}")
    );
}

#[test]
fn diagnostics_point_to_the_key_line() {
    let h = "type: deliverable\nlot: platform\nrun: plan#platform\ndate: 2026-12-18\nkind: x\nstate: nope\n";
    assert_eq!(one(run(NAME, h), "doc-bad-state").0, Some(7));
}
