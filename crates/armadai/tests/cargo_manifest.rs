//! Nothing in CI runs under Windows: this test is the only guard of the manifest line that
//! bundles the time zone database there (without it the local time is UTC, #576).

#[test]
fn the_windows_build_reads_the_bundled_time_zones() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let mut lines = manifest.lines();
    assert!(
        lines.any(|l| l == "[target.'cfg(windows)'.dependencies]"),
        "Cargo.toml lost its [target.'cfg(windows)'.dependencies] section"
    );
    assert_eq!(
        lines.next(),
        Some(
            r#"jiff = { version = "1.0.1", default-features = false, features = ["tzdb-bundle-platform"] }"#
        )
    );
}
