//! The workspace's single YAML entry point: serde-saphyr with fixed options.
//!
//! Reading:
//! - duplicate keys are rejected everywhere (typed fields and free maps alike), at the
//!   second occurrence;
//! - `<<` is an ordinary key (no merge); unknown tags (`!foo`, `!env`) are refused;
//! - plain scalars the previous reader (serde_yaml_ng) kept as text stay text where saphyr
//!   would read a number, a boolean or null: leading zeros (`0123`), `_` separators
//!   (`1_000`), upper-case prefixes (`0X1F`), mixed-case `tRuE`/`nUlL`, and number
//!   literals beyond 64-bit integers or `f64` (kept as their exact text, never rounded);
//!   A typed number field refuses that text, as the previous reader did: `1_000`, `0X10`
//!   and `0b1_0` are refused there, `0123` too; a boolean field takes only the six YAML 1.2
//!   Core spellings (`tRuE` is refused);
//! - a quoted scalar is a string, never a number or a boolean: `n: "5"` and `b: "true"` are
//!   refused by a typed field (write `n: 5`); `!str` is an application tag and is refused
//!   (write `!!str`);
//! - a blank or `~` value where a list, map or struct is required is an error (write `[]`
//!   or `{}`, or leave the key out);
//! - in a free (`native`) value `.inf`/`.nan` are refused (JSON data has no such number);
//! - content after the root node (`{a: 1}` then `b: 2`) is an error, never dropped;
//! - mappings nested deeper than 64 levels are refused (the previous reader allowed 128);
//! - `!!binary` is base64-decoded (it was kept as its base64 text);
//! - `null`/`~` where a string is required is an error (it was the text `null`/`~`).
//!
//! Writing never folds long strings, and quotes any string that would read back as
//! something else.

use std::borrow::Cow;
use std::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_saphyr::granit_parser::{Event, Parser, ScalarStyle};

pub use serde_saphyr::SerializeError;

/// A read error with its position; the message carries no advice on saphyr's options.
#[derive(Debug)]
pub struct Error(serde_saphyr::Error);

impl Error {
    pub fn location(&self) -> Option<serde_saphyr::Location> {
        self.0.location()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = self.0.to_string();
        f.write_str(
            &msg.replace(", set DuplicateKeyPolicy in Options if acceptable", "")
                .replace("; use Option<String>", "")
                // a blank or `~` value where a collection is required (serde-saphyr 3.0)
                .replace(
                    "expected sequence start",
                    "expected a list (an empty one is written `[]`)",
                )
                .replace(
                    "expected mapping start",
                    "expected a map (an empty one is written `{}`)",
                ),
        )
    }
}

impl std::error::Error for Error {}

pub fn from_str<T: DeserializeOwned>(s: &str) -> Result<T, Error> {
    let mut o = serde_saphyr::Options::default();
    o.strict_booleans = true;
    o.with_snippet = false;
    o.reject_unsupported_tags = true;
    o.merge_keys = serde_saphyr::MergeKeyPolicy::AsOrdinary;
    serde_saphyr::from_str_with_options(&keep_text(s, was_text), o).map_err(Error)
}

/// `from_str` into a JSON value for a `project.yaml`: outside `native`, a plain
/// decimal-looking scalar (`1.10`) stays the text the typed loader reads, instead of the
/// number `1.1`; under `native` a number stays a number.
pub fn from_str_manifest(s: &str) -> Result<serde_json::Value, Error> {
    let mut v: serde_json::Value = from_str(s)?;
    let mut o = serde_saphyr::Options::default();
    o.strict_booleans = true;
    o.with_snippet = false;
    o.reject_unsupported_tags = true;
    o.merge_keys = serde_saphyr::MergeKeyPolicy::AsOrdinary;
    let text: serde_json::Value =
        serde_saphyr::from_str_with_options(&keep_text(s, |t| was_text(t) || is_float(t)), o)
            .map_err(Error)?;
    let native = v.get_mut("native").map(std::mem::take);
    v = text;
    if let (Some(n), Some(m)) = (native, v.as_object_mut()) {
        m.insert("native".into(), n);
    }
    Ok(v)
}

/// A plain scalar written as a decimal or exponent number (an integer is not one).
fn is_float(t: &str) -> bool {
    t.bytes().any(|c| matches!(c, b'.' | b'e' | b'E')) && t.parse::<f64>().is_ok()
}

pub fn to_string<T: Serialize>(v: &T) -> Result<String, SerializeError> {
    let mut o = serde_saphyr::SerializerOptions::default();
    // never fold long strings over several lines
    o.folded_wrap_chars = usize::MAX;
    serde_saphyr::to_string_with_options(v, o)
}

/// `s` with every plain, untagged scalar that the previous reader kept as text
/// single-quoted (`'` doubled), so saphyr reads it as text too. Quoting shifts the columns
/// that follow on the same line by two, plus one per `'` in the scalar. Input that does not parse is returned as is: saphyr reports it.
fn keep_text(s: &str, quote: impl Fn(&str) -> bool) -> Cow<'_, str> {
    let mut spans = Vec::new();
    for ev in Parser::new_from_str(s) {
        let Ok((ev, span)) = ev else {
            return Cow::Borrowed(s);
        };
        let Event::Scalar {
            value: text,
            style: ScalarStyle::Plain { .. },
            tag: None,
            ..
        } = ev
        else {
            continue;
        };
        let (Some(a), Some(b)) = (span.start.byte_offset(), span.end.byte_offset()) else {
            continue;
        };
        // only a scalar whose span is exactly its text is rewritten
        if s.get(a..b) == Some(&*text) && quote(&text) {
            spans.push((a, b));
        }
    }
    if spans.is_empty() {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 4 * spans.len());
    let mut at = 0;
    for (a, b) in spans {
        out.push_str(&s[at..a]);
        out.push('\'');
        out.push_str(&s[a..b].replace('\'', "''"));
        out.push('\'');
        at = b;
    }
    out.push_str(&s[at..]);
    Cow::Owned(out)
}

/// A plain scalar serde_yaml_ng read as a string but saphyr reads as a number, a boolean
/// or null, or refuses (a literal beyond `f64`).
fn was_text(t: &str) -> bool {
    let unsigned = t.strip_prefix(['-', '+']).unwrap_or(t);
    let numeric = unsigned.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    let all_digits = !unsigned.is_empty() && unsigned.bytes().all(|c| c.is_ascii_digit());
    // `true`, `True` and `TRUE` are the only spellings serde_yaml_ng resolved
    let mixed_case =
        |w: &str| t.eq_ignore_ascii_case(w) && t != w && t != w.to_uppercase() && t[1..] != w[1..];
    (numeric && t.contains('_'))
        || (all_digits && unsigned.len() > 1 && unsigned.starts_with('0'))
        || ["0X", "0O", "0B"].iter().any(|p| unsigned.starts_with(p))
        || mixed_case("true")
        || mixed_case("false")
        || mixed_case("null")
        || (all_digits && t.parse::<i64>().is_err() && t.parse::<u64>().is_err())
        || (numeric && t.parse::<f64>().is_ok_and(f64::is_infinite))
}
