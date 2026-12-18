//! The fixed YAML options of `armadai_model::yaml`, and how `native` values are written.

use std::collections::BTreeMap;

use armadai_model::yaml::{from_str, to_string};
use armadai_model::{Manifest, NativeValue};
use serde_json::{Value, json};

#[test]
fn yaml_1_1_booleans_stay_strings() {
    let m: BTreeMap<String, Value> = from_str("a: yes\nb: on\nc: No\nd: true\n").unwrap();
    assert_eq!(
        Value::from_iter(m),
        json!({"a": "yes", "b": "on", "c": "No", "d": true})
    );
}

#[test]
fn merge_key_is_an_ordinary_key() {
    let m: BTreeMap<String, Value> = from_str("base: &b {x: 1}\n<<: *b\n").unwrap();
    assert_eq!(m.get("<<"), Some(&json!({"x": 1})));
    assert!(!m.contains_key("x"), "{m:?}");
}

#[test]
fn unknown_tag_is_refused_with_its_position() {
    let e = from_str::<Manifest>("schema_version: 1\nnative:\n  claude:\n    k: !foo bar\n")
        .unwrap_err();
    assert_eq!(e.location().map(|l| l.line()), Some(4), "{e}");
    assert!(e.to_string().contains("!foo"), "{e}");
}

#[test]
fn duplicate_key_in_a_free_map_is_refused_on_its_second_occurrence() {
    let e =
        from_str::<BTreeMap<String, BTreeMap<String, String>>>("a:\n  k: x\n  k: y\n").unwrap_err();
    assert_eq!(e.location().map(|l| (l.line(), l.column())), Some((3, 3)));
}

#[test]
fn error_message_is_one_line_without_snippet() {
    let e = from_str::<Manifest>("schema_version: 1\nbogus: 1\n").unwrap_err();
    assert!(!e.to_string().contains('\n'), "{e}");
}

#[test]
fn long_strings_are_never_folded() {
    let long = "word ".repeat(60).trim_end().to_string();
    let out = to_string(&BTreeMap::from([("k", long.clone())])).unwrap();
    assert_eq!(out, format!("k: {long}\n"));
}

#[test]
fn native_numbers_are_written_as_plain_yaml_numbers() {
    let src = "schema_version: 1\nnative:\n  claude:\n    zeta: 1\n    big: 18446744073709551615\n    neg: -9223372036854775808\n    huge: 123456789012345678901234567890\n    f: 0.1\n    list: [1, two, 3.5]\n";
    let m: Manifest = from_str(src).unwrap();
    let out = to_string(&m).unwrap();
    assert_eq!(
        out,
        "schema_version: 1\nnative:\n  claude:\n    zeta: 1\n    big: 18446744073709551615\n    neg: -9223372036854775808\n    huge: \"123456789012345678901234567890\"\n    f: 0.1\n    list:\n    - 1\n    - two\n    - 3.5\n"
    );
    assert_eq!(from_str::<Manifest>(&out).unwrap().native, m.native);
}

#[test]
fn native_keeps_the_author_key_order() {
    let m: Manifest =
        from_str("schema_version: 1\nnative:\n  claude:\n    z: 1\n    a: 2\n").unwrap();
    let keys: Vec<&String> = m.native["claude"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["z", "a"]);
    assert_eq!(m.native["claude"], NativeValue(json!({"z": 1, "a": 2})));
}

/// Plain scalars the serde_yaml_ng reader kept as text stay text (measured over two
/// million generated forms against it); canonical numbers and booleans keep their type.
#[test]
fn numeric_looking_text_the_old_reader_kept_stays_text() {
    for s in [
        "0123",
        "-017",
        "+08",
        "00",
        "1_000",
        "-1_0",
        "1_0.5",
        "0X1F",
        "0x1_F",
        "0b1_0",
        "0o1_7",
        "0O17",
        "0B10",
        "tRuE",
        "fAlSe",
        "nUlL",
        "1e400",
        "-1e400",
        "123456789012345678901234567890",
        "18446744073709551616",
        "-9223372036854775809",
    ] {
        let m: BTreeMap<String, Value> = from_str(&format!("k: {s}\n")).unwrap();
        assert_eq!(m["k"], json!(s), "{s}");
        let m: BTreeMap<String, Value> = from_str(&format!("k: [{s}, x]\n")).unwrap();
        assert_eq!(m["k"], json!([s, "x"]), "flow {s}");
        let m: BTreeMap<String, Value> = from_str(&format!("{s}: v\n")).unwrap();
        assert!(m.contains_key(s), "key {s}: {m:?}");
    }
    let m: BTreeMap<String, Value> =
        from_str("a: 0x1F\nb: 0o17\nc: 1000\nd: -10\ne: 1.5\nf: true\ng: null\nh: 0b10\ni: 1e3\n")
            .unwrap();
    assert_eq!(
        Value::from_iter(m),
        json!({"a": 31, "b": 15, "c": 1000, "d": -10, "e": 1.5, "f": true, "g": null, "h": 2, "i": 1000.0})
    );
}

#[test]
fn kept_text_survives_anchors_and_native_round_trips() {
    let m: BTreeMap<String, Value> = from_str("a: &x 0123\nb: *x\n").unwrap();
    assert_eq!(Value::from_iter(m), json!({"a": "0123", "b": "0123"}));
    let src = "schema_version: 1\nnative:\n  claude:\n    ticket: 0123\n    n: 1_000\n";
    let m: Manifest = from_str(src).unwrap();
    assert_eq!(
        m.native["claude"],
        NativeValue(json!({"ticket": "0123", "n": "1_000"}))
    );
    let out = to_string(&m).unwrap();
    assert_eq!(from_str::<Manifest>(&out).unwrap(), m);
}

#[test]
fn a_leading_zero_integer_is_refused_by_a_typed_field_at_its_position() {
    let e = from_str::<Manifest>("schema_version: 01\n").unwrap_err();
    assert_eq!(
        e.location().map(|l| (l.line(), l.column())),
        Some((1, 17)),
        "{e}"
    );
}

/// saphyr's advice to the programmer (`DuplicateKeyPolicy`, `Option<String>`) is not shown.
#[test]
fn messages_carry_no_advice_on_saphyr_or_rust_types() {
    let e = from_str::<Manifest>("schema_version: 1\nname: a\nname: b\n").unwrap_err();
    assert_eq!(
        e.to_string(),
        "duplicate mapping key: name at line 3, column 1"
    );
    let e = from_str::<armadai_model::AgentFront>("description: null\n").unwrap_err();
    assert_eq!(
        e.to_string(),
        "cannot deserialize null into string at line 1, column 14"
    );
}

/// A kept scalar may contain `'`: it is escaped, never cut short nor altered.
#[test]
fn kept_text_with_an_apostrophe_reads_unchanged() {
    for (src, want) in [
        (
            "description: 2024_Q3 team's KPIs\n",
            json!({"description": "2024_Q3 team's KPIs"}),
        ),
        ("v: 1_a''b\n", json!({"v": "1_a''b"})),
        ("a: 1_0'\n", json!({"a": "1_0'"})),
        ("k: [0_'#, z]\n", json!({"k": ["0_'#", "z"]})),
    ] {
        let m: BTreeMap<String, Value> = from_str(src).unwrap_or_else(|e| panic!("{src:?}: {e}"));
        assert_eq!(Value::from_iter(m), want, "{src:?}");
    }
}

/// A typed number field refuses the kept text, as the previous reader did: `1_000`, `0X10`
/// and `0b1_0` stay text (serde-saphyr 3 reads a quoted scalar as a string, never a number),
/// while a plain `1000` is a number. A boolean accepts only the six YAML 1.2 Core spellings:
/// `tRuE` is refused.
#[test]
fn typed_fields_refuse_what_the_kept_text_makes_a_string() {
    #[derive(Debug, serde::Deserialize)]
    struct T {
        n: u32,
        b: bool,
    }
    let t: T = from_str("n: 1000\nb: TRUE\n").unwrap();
    assert_eq!((t.n, t.b), (1000, true));
    for n in ["1_000", "0X10", "0b1_0"] {
        let e = from_str::<T>(&format!("n: {n}\nb: true\n")).unwrap_err();
        assert_eq!(e.to_string(), "invalid u32 at line 1, column 4", "{n}");
    }
    assert!(from_str::<T>("n: 1\nb: tRuE\n").is_err());
}

/// A quoted number or boolean is a string, and `!str` is an application tag (serde-saphyr 3).
#[test]
fn quoted_scalars_are_strings_and_a_local_str_tag_is_refused() {
    #[derive(Debug, serde::Deserialize)]
    struct T {
        n: f64,
        b: bool,
    }
    let t = from_str::<T>("n: 5\nb: true\n").unwrap();
    assert_eq!((t.n, t.b), (5.0, true));
    for (src, want) in [
        (
            "n: \"5\"\nb: true\n",
            "invalid floating point at line 1, column 4",
        ),
        (
            "n: '0.5'\nb: true\n",
            "invalid floating point at line 1, column 4",
        ),
        ("n: 5\nb: \"true\"\n", "invalid boolean at line 2, column 4"),
    ] {
        let e = from_str::<T>(src).unwrap_err();
        assert_eq!(e.to_string(), want, "{src:?}");
    }
    let e = from_str::<BTreeMap<String, String>>("a: !str x\n").unwrap_err();
    assert_eq!(e.to_string(), "unsupported tag `!str` at line 1, column 9");
    assert_eq!(
        from_str::<BTreeMap<String, String>>("a: !!str x\n").unwrap()["a"],
        "x"
    );
}

/// `true`, `True` and `TRUE` (and the same spellings of `false`, `null`) keep their type.
#[test]
fn canonical_spellings_of_booleans_and_null_keep_their_type() {
    let m: BTreeMap<String, Value> =
        from_str("a: True\nb: TRUE\nc: False\nd: FALSE\ne: Null\nf: NULL\ng: true\n").unwrap();
    assert_eq!(
        Value::from_iter(m),
        json!({"a": true, "b": true, "c": false, "d": false, "e": null, "f": null, "g": true})
    );
}

/// Content after the end of the root node is an error, never dropped: serde-saphyr 1.3
/// read `{a: 1}` and ` x: v` alone and silently lost the next lines.
#[test]
fn content_after_the_root_node_is_refused_not_dropped() {
    for src in ["{a: 1}\nb: 2\n", " x: v\nm: {x: 1}\n"] {
        let e = from_str::<Value>(src).unwrap_err();
        assert_eq!(e.location().map(|l| l.line()), Some(2), "{src:?}: {e}");
    }
}

/// A blank, `~` or scalar value where a list or a map is required says how to write an
/// empty one (serde-saphyr 2.1 refuses it; the position stays at the end).
#[test]
fn a_refused_blank_collection_names_the_way_out() {
    #[derive(Debug, serde::Deserialize)]
    struct S {
        #[allow(dead_code)]
        a: Vec<String>,
    }
    #[derive(Debug, serde::Deserialize)]
    struct M {
        #[allow(dead_code)]
        a: BTreeMap<String, String>,
    }
    for (src, col) in [("a:\n", 2), ("a: ~\n", 4), ("a: x\n", 4)] {
        assert_eq!(
            from_str::<S>(src).unwrap_err().to_string(),
            format!(
                "expected a list (an empty one is written `[]`) at line 1, column {}",
                col
            ),
            "{src:?}"
        );
        assert_eq!(
            from_str::<M>(src).unwrap_err().to_string(),
            format!(
                "expected a map (an empty one is written `{{}}`) at line 1, column {}",
                col
            ),
            "{src:?}"
        );
    }
}

/// A root document that is a scalar or a list where a map is required has no key to omit:
/// the text stays neutral (the position is `1:1`, at the end).
#[test]
fn a_root_that_is_not_a_map_gets_the_neutral_text() {
    for src in ["foo\n", "- a\n- b\n"] {
        assert_eq!(
            from_str::<BTreeMap<String, String>>(src)
                .unwrap_err()
                .to_string(),
            "expected a map (an empty one is written `{}`) at line 1, column 1",
            "{src:?}"
        );
    }
}
