//! The header of a team document (`docs.dir/*.md`): the rules `validate` applies to each file.
//! Pure: the caller reads the text.

use std::path::Path;

use serde::Deserialize;

use crate::check::{is_valid_id, is_valid_lot};
use crate::diag::{Diagnostic, Severity};
use crate::load::split_frontmatter;

pub const DOC_TYPES: [&str; 4] = ["run", "team", "index", "deliverable"];
pub const DOC_STATES: [&str; 3] = ["draft", "final", "obsolete"];

const KEYS_HINT: &str =
    "header keys are English: type, lot, lots, run, state, date, kind, sources, generated";

/// The keys this check reads; any other key is ignored.
#[derive(Deserialize, Default)]
struct Header {
    #[serde(rename = "type")]
    kind: Option<String>,
    lot: Option<String>,
    #[serde(default)]
    lots: Vec<String>,
    run: Option<String>,
    state: Option<String>,
    date: Option<String>,
}

/// `YYYY-MM-DD`, month 01-12, day 01-31 (no calendar).
fn is_valid_date(d: &str) -> bool {
    let b = d.as_bytes();
    let num = |r: std::ops::Range<usize>| d.get(r).and_then(|s| s.parse::<u32>().ok());
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
        && num(5..7).is_some_and(|m| (1..=12).contains(&m))
        && num(8..10).is_some_and(|d| (1..=31).contains(&d))
}

/// Diagnostics of one document. `file` is the path shown (relative to the project);
/// `name` is the file name. Pure: the caller read the text.
pub fn check_doc(file: &Path, name: &str, text: &str) -> Vec<Diagnostic> {
    let shown = file.display().to_string();
    let mut ds = Vec::new();
    let mut emit = |code: &'static str, line: usize, message: String, hint: Option<&str>| {
        ds.push(Diagnostic {
            severity: Severity::Error,
            code,
            file: file.to_path_buf(),
            path: String::new(),
            line: Some(line),
            column: None,
            message,
            hint: hint.map(Into::into),
        });
    };
    let missing =
        "start the file with a --- header (type, state, ...), or exclude it with docs.exclude";
    let Some((yaml, _, first)) = split_frontmatter(text) else {
        emit(
            "doc-missing-header",
            1,
            format!("{shown} has no YAML header"),
            Some(missing),
        );
        return ds;
    };
    let h: Header = match crate::yaml::from_str(yaml) {
        Ok(h) => h,
        Err(e) => {
            emit(
                "doc-missing-header",
                1,
                format!("{shown}: the header is not valid YAML: {e}"),
                Some(missing),
            );
            return ds;
        }
    };
    // line of `key:` in the header, else 1
    let line = |key: &str| {
        yaml.lines()
            .position(|l| {
                l.strip_prefix(key)
                    .is_some_and(|r| r.trim_start().starts_with(':'))
            })
            .map_or(1, |i| first + i)
    };
    let list = |v: &[&str]| v.join(", ");

    match h.kind.as_deref() {
        Some(t) if DOC_TYPES.contains(&t) => {}
        Some(t) => emit(
            "doc-unknown-type",
            line("type"),
            format!(
                "type `{t}` is not a document type; expected one of: {}",
                list(&DOC_TYPES)
            ),
            Some(KEYS_HINT),
        ),
        None => emit(
            "doc-unknown-type",
            1,
            format!(
                "the header has no type; expected one of: {}",
                list(&DOC_TYPES)
            ),
            Some(KEYS_HINT),
        ),
    }
    match h.state.as_deref() {
        Some(s) if DOC_STATES.contains(&s) => {}
        Some(s) => emit(
            "doc-bad-state",
            line("state"),
            format!(
                "state `{s}` is not a document state; expected one of: {}",
                list(&DOC_STATES)
            ),
            Some(KEYS_HINT),
        ),
        None => emit(
            "doc-bad-state",
            1,
            format!(
                "the header has no state; expected one of: {}",
                list(&DOC_STATES)
            ),
            Some(KEYS_HINT),
        ),
    }
    if h.kind.as_deref() != Some("deliverable") {
        return ds;
    }

    let bad_lot =
        |v: &str| format!("lot `{v}` is not a valid lot (1 to 40 letters, digits, . or -)");
    let mut lot_ok = false;
    match h.lot.as_deref() {
        None => emit("doc-bad-lot", 1, "a deliverable needs a lot".into(), None),
        Some(l) if !is_valid_lot(l) => emit("doc-bad-lot", line("lot"), bad_lot(l), None),
        Some(l) => {
            lot_ok = true;
            if !h.lots.is_empty() && !h.lots.iter().any(|x| x == l) {
                emit(
                    "doc-bad-lot",
                    line("lot"),
                    format!("lot `{l}` is not in lots"),
                    Some("lots lists every lot of the document, lot first"),
                );
            }
        }
    }
    for l in h.lots.iter().filter(|l| !is_valid_lot(l)) {
        emit("doc-bad-lot", line("lots"), bad_lot(l), None);
    }
    if let Some(r) = h.run.as_deref() {
        let hint = Some("such as plan#<lot>");
        match r.split_once('#') {
            Some((f, l)) if is_valid_id(f) && is_valid_lot(l) => {
                let known = h.lot.as_deref() == Some(l) || h.lots.iter().any(|x| x == l);
                if !known {
                    emit(
                        "doc-bad-run",
                        line("run"),
                        format!("run `{r}` names lot `{l}`, which is neither lot nor one of lots"),
                        hint,
                    );
                }
            }
            _ => emit(
                "doc-bad-run",
                line("run"),
                format!("run `{r}` is not <flow>#<lot>"),
                hint,
            ),
        }
    }
    let mut date_ok = false;
    match h.date.as_deref() {
        None => emit(
            "doc-bad-date",
            1,
            "a deliverable needs a date (YYYY-MM-DD)".into(),
            None,
        ),
        Some(d) if !is_valid_date(d) => emit(
            "doc-bad-date",
            line("date"),
            format!("date `{d}` is not YYYY-MM-DD"),
            None,
        ),
        Some(_) => date_ok = true,
    }
    if let (true, true, Some(l), Some(d)) = (lot_ok, date_ok, h.lot.as_deref(), h.date.as_deref()) {
        let slug = name
            .strip_suffix(".md")
            .and_then(|n| n.strip_prefix(&format!("{d}-{l}-")));
        let ok = slug.is_some_and(|s| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        });
        if !ok {
            emit(
                "doc-bad-name",
                1,
                format!(
                    "the name `{name}` does not match the header: expected <date>-<lot>-<slug>.md, slug in a-z, 0-9 and -"
                ),
                Some("rename the file, or fix date and lot in the header"),
            );
        }
    }
    ds
}
