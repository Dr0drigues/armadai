use armadai_model::*;
use tempfile::TempDir;

fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (p, c) in files {
        let path = dir.path().join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, c).unwrap();
    }
    dir
}

const M: (&str, &str) = (".armadai/project.yaml", "schema_version: 1\n");
const DEV: (&str, &str) = (
    ".armadai/agents/dev.md",
    "---\ndescription: dev\n---\nBody\n",
);
const REV: (&str, &str) = (
    ".armadai/agents/rev.md",
    "---\ndescription: rev\n---\nBody\n",
);

fn diags(files: &[(&str, &str)]) -> Vec<Diagnostic> {
    let dir = project(files);
    validate(dir.path())
}

/// The single diagnostic with `code`; asserts severity and position.
fn expect(ds: &[Diagnostic], code: &str, sev: Severity, pos: (usize, usize)) -> Diagnostic {
    let hits: Vec<_> = ds.iter().filter(|d| d.code == code).collect();
    assert_eq!(hits.len(), 1, "`{code}` in {ds:?}");
    let d = hits[0];
    assert_eq!(d.severity, sev, "{code}");
    assert_eq!(
        (d.line, d.column),
        (Some(pos.0), Some(pos.1)),
        "{code}: {d:?}"
    );
    d.clone()
}

fn err(ds: &[Diagnostic], code: &str, pos: (usize, usize)) -> Diagnostic {
    expect(ds, code, Severity::Error, pos)
}

fn only(ds: &[Diagnostic], code: &str) -> Diagnostic {
    let hits: Vec<_> = ds.iter().filter(|d| d.code == code).collect();
    assert_eq!(hits.len(), 1, "`{code}` in {ds:?}");
    hits[0].clone()
}

#[test]
fn targets_list_is_the_supported_one() {
    assert_eq!(TARGETS, ["claude", "codex", "copilot", "opencode"]);
}

#[test]
fn unknown_agent_in_a_step_is_positioned_on_its_token() {
    let ds = diags(&[
        M,
        (".armadai/flows/f.yaml", "steps:\n  a: { agent: ghost }\n"),
    ]);
    let d = err(&ds, "unknown-agent", (2, 15));
    assert!(d.message.contains("ghost"));
}

#[test]
fn unknown_coordinator_is_an_error_unknown_free_agent_a_warning() {
    let ds = diags(&[(
        ".armadai/project.yaml",
        "schema_version: 1\ncoordinator: boss\npolicy:\n  free_agents: [inconnu]\n",
    )]);
    let d = err(&ds, "unknown-agent", (2, 14));
    assert!(d.message.contains("boss"));
    let w = expect(&ds, "unknown-free-agent", Severity::Warning, (4, 17));
    assert!(
        w.hint
            .as_deref()
            .unwrap()
            .starts_with("nor a built-in agent of a declared target (claude: Explore, Plan"),
        "{w:?}"
    );
    assert!(
        !ds.iter()
            .any(|d| d.code == "unknown-agent" && d.message.contains("inconnu"))
    );
}

#[test]
fn a_built_in_free_agent_does_not_refuse_the_project() {
    let dir = project(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\npolicy:\n  free_agents: [Explore, general-purpose]\n",
        ),
        DEV,
    ]);
    let (p, _) = load_checked(dir.path()).unwrap();
    assert_eq!(
        p.manifest.policy.free_agents,
        ["Explore", "general-purpose"]
    );
}

#[test]
fn a_free_agent_close_to_a_project_agent_gets_a_did_you_mean() {
    let ds = diags(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\npolicy:\n  free_agents: [dve]\n",
        ),
        DEV,
    ]);
    assert_eq!(
        only(&ds, "unknown-free-agent").hint.as_deref(),
        Some("did you mean `dev`?")
    );
}

#[test]
fn near_miss_gets_a_did_you_mean_hint() {
    let ds = diags(&[
        M,
        DEV,
        (".armadai/flows/f.yaml", "steps:\n  a: { agent: dve }\n"),
    ]);
    assert_eq!(
        only(&ds, "unknown-agent").hint.as_deref(),
        Some("did you mean `dev`?")
    );
}

#[test]
fn bad_id_is_an_error() {
    let ds = diags(&[
        M,
        (".armadai/agents/Dev_X.md", "---\ndescription: d\n---\n"),
    ]);
    let d = only(&ds, "bad-id");
    assert_eq!(d.severity, Severity::Error);
    assert!(d.file.ends_with("Dev_X.md"));
}

#[test]
fn unknown_target_in_manifest_outputs_and_native() {
    let ds = diags(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ntargets: [claude, gemini]\noutputs:\n  cursor: x\nnative:\n  zed: {}\n",
        ),
        (
            ".armadai/agents/dev.md",
            "---\ndescription: d\nnative:\n  vim: {}\n---\n",
        ),
        (
            ".armadai/automations/a.yaml",
            "event: on-stop\nrun: x\nnative:\n  emacs: {}\n",
        ),
    ]);
    let got: Vec<_> = ds
        .iter()
        .filter(|d| d.code == "unknown-target")
        .map(|d| (d.line.unwrap(), d.column.unwrap(), d.message.clone()))
        .collect();
    assert_eq!(got.len(), 5, "{ds:?}");
    for (line, col, token) in [(2, 19, "gemini"), (4, 3, "cursor"), (6, 3, "zed")] {
        assert!(
            got.iter()
                .any(|g| (g.0, g.1) == (line, col) && g.2.contains(token)),
            "{token}: {got:?}"
        );
    }
    assert!(
        got.iter()
            .any(|g| (g.0, g.1) == (4, 3) && g.2.contains("vim"))
    );
    assert!(
        got.iter()
            .any(|g| (g.0, g.1) == (4, 3) && g.2.contains("emacs"))
    );
}

#[test]
fn unknown_skill_in_an_agent() {
    let ds = diags(&[
        M,
        (
            ".armadai/agents/dev.md",
            "---\ndescription: d\nskills: [nope]\n---\n",
        ),
    ]);
    err(&ds, "unknown-skill", (3, 10));
}

#[test]
fn unknown_step_in_links_and_on_failure() {
    let ds = diags(&[
        M,
        DEV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, on_failure: zzz }\nlinks:\n  - { from: a, to: yyy }\n",
        ),
    ]);
    let hits: Vec<_> = ds.iter().filter(|d| d.code == "unknown-step").collect();
    assert_eq!(hits.len(), 2, "{ds:?}");
    assert_eq!((hits[0].line, hits[0].column), (Some(2), Some(20)));
    assert_eq!((hits[1].line, hits[1].column), (Some(4), Some(16)));
}

#[test]
fn unknown_state_outside_done_failed_and_declared() {
    let ds = diags(&[
        M,
        DEV,
        REV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, states: [approved] }\n  b: { agent: rev }\nlinks:\n  - { from: a, to: b, when: bogus }\n",
        ),
    ]);
    err(&ds, "unknown-state", (5, 23));
}

#[test]
fn declared_state_and_failed_are_accepted() {
    let ds = diags(&[
        M,
        DEV,
        REV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, states: [approved] }\n  b: { agent: rev }\n  c: { agent: rev }\nlinks:\n  - { from: a, to: b, when: approved }\n  - { from: a, to: c, when: failed }\n",
        ),
    ]);
    assert!(!ds.iter().any(|d| d.code == "unknown-state"), "{ds:?}");
}

#[test]
fn duplicate_failure_path() {
    let ds = diags(&[
        M,
        DEV,
        REV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, on_failure: b }\n  b: { agent: rev }\nlinks:\n  - { from: a, to: b, when: failed }\n",
        ),
    ]);
    err(&ds, "duplicate-failure-path", (2, 3));
}

#[test]
fn self_link() {
    let ds = diags(&[
        M,
        DEV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: b, to: b }\n",
        ),
    ]);
    err(&ds, "self-link", (3, 3)); // shortcut: first occurrence of the step id
}

#[test]
fn empty_flow() {
    let ds = diags(&[M, (".armadai/flows/f.yaml", "description: nothing\n")]);
    let d = only(&ds, "empty-flow");
    assert_eq!(d.severity, Severity::Error);
}

#[test]
fn empty_command() {
    let ds = diags(&[
        M,
        (
            ".armadai/automations/a.yaml",
            "event: on-stop\nrun: \"  \"\n",
        ),
    ]);
    err(&ds, "empty-command", (2, 1));
}

#[test]
fn skill_name_mismatch() {
    let ds = diags(&[
        M,
        (
            ".armadai/skills/s/SKILL.md",
            "---\nname: other\ndescription: d\n---\n",
        ),
    ]);
    err(&ds, "skill-name-mismatch", (2, 7));
}

#[test]
fn skill_missing_description() {
    let ds = diags(&[M, (".armadai/skills/s/SKILL.md", "---\nname: s\n---\n")]);
    assert_eq!(
        only(&ds, "skill-missing-description").severity,
        Severity::Error
    );
    let ds = diags(&[
        M,
        (
            ".armadai/skills/s/SKILL.md",
            "---\nname: s\ndescription: \"\"\n---\n",
        ),
    ]);
    err(&ds, "skill-missing-description", (3, 1));
}

#[test]
fn skill_description_too_long() {
    let long = "x".repeat(1025);
    let ok = "x".repeat(1024);
    let ds = diags(&[
        M,
        (
            ".armadai/skills/s/SKILL.md",
            &format!("---\nname: s\ndescription: {long}\n---\n"),
        ),
    ]);
    err(&ds, "skill-description-too-long", (3, 1));
    let ds = diags(&[
        M,
        (
            ".armadai/skills/s/SKILL.md",
            &format!("---\nname: s\ndescription: {ok}\n---\n"),
        ),
    ]);
    assert!(ds.is_empty(), "{ds:?}");
}

#[test]
fn empty_agent_description() {
    let ds = diags(&[
        M,
        (".armadai/agents/dev.md", "---\ndescription: \"\"\n---\n"),
    ]);
    err(&ds, "empty-description", (2, 1));
}

#[test]
fn non_finite_temperature() {
    for v in [".nan", ".inf"] {
        let body = format!("---\ndescription: d\ntemperature: {v}\n---\n");
        let ds = diags(&[M, (".armadai/agents/dev.md", &body)]);
        err(&ds, "invalid-temperature", (3, 1));
    }
    let ds = diags(&[
        M,
        (
            ".armadai/agents/dev.md",
            "---\ndescription: d\ntemperature: 0.4\n---\n",
        ),
    ]);
    assert!(ds.is_empty(), "{ds:?}");
}

#[test]
fn duplicate_step_state() {
    let ds = diags(&[
        M,
        DEV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, states: [done] }\n",
        ),
    ]);
    err(&ds, "duplicate-step-state", (2, 29));
    let ds = diags(&[
        M,
        DEV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, states: [x, x] }\n",
        ),
    ]);
    only(&ds, "duplicate-step-state");
}

fn flow(body: &str) -> Vec<Diagnostic> {
    diags(&[M, DEV, (".armadai/flows/f.yaml", body)])
}

#[test]
fn unreachable_step_is_a_warning() {
    let ds = flow(
        "steps:\n  a: { agent: dev }\n  b: { agent: dev }\n  c: { agent: dev }\n  d: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: c, to: d }\n  - { from: d, to: c }\n",
    );
    let got: Vec<_> = ds
        .iter()
        .filter(|d| d.code == "unreachable-step")
        .map(|d| (d.severity, d.line, d.column))
        .collect();
    assert_eq!(
        got,
        [
            (Severity::Warning, Some(4), Some(3)),
            (Severity::Warning, Some(5), Some(3))
        ]
    );
}

#[test]
fn pure_loop_has_no_entry_step() {
    let ds = flow(
        "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: b, to: a }\n",
    );
    assert_eq!(only(&ds, "no-entry-step").severity, Severity::Warning);
    assert!(!ds.iter().any(|d| d.code == "unreachable-step"));
}

fn flow_of(body: &str) -> Flow {
    load_project(project(&[M, DEV, (".armadai/flows/f.yaml", body)]).path())
        .project
        .unwrap()
        .flows
        .remove("f")
        .unwrap()
}

/// An entry found by the heuristic only (every step has an incoming link) is
/// ambiguous: warned, and `start:` settles it.
#[test]
fn a_failure_path_back_makes_the_entry_ambiguous_until_start_is_declared() {
    for body in [
        "steps:\n  a: { agent: dev }\n  b: { agent: dev, on_failure: a }\nlinks:\n  - { from: a, to: b }\n",
        "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: b, to: a, when: failed }\n",
    ] {
        let ds = flow(body);
        let d = only(&ds, "ambiguous-entry");
        assert_eq!(d.severity, Severity::Warning);
        assert!(d.message.contains("declare `start:`"), "{d:?}");
        assert_eq!(ds.len(), 1, "{ds:?}");
        assert_eq!(entry_steps(&flow_of(body)), ["a"]);
        let ds = flow(&format!("start: a\n{body}"));
        assert!(ds.is_empty(), "{ds:?}");
    }
    // a step with no incoming link at all is an entry beyond doubt
    let ds = flow("steps:\n  a: { agent: dev, on_failure: c }\n  c: { agent: dev }\n");
    assert!(ds.is_empty(), "{ds:?}");
}

/// The review-loop shape: the heuristic finds the author, `start` makes it certain.
#[test]
fn a_review_loop_has_its_author_as_entry() {
    let body = "steps:\n  write: { agent: dev }\n  review: { agent: dev, states: [approved, rejected] }\n  ship: { agent: dev }\nlinks:\n  - { from: write, to: review }\n  - { from: review, to: write, when: rejected }\n  - { from: review, to: ship, when: approved }\n";
    only(&flow(body), "ambiguous-entry");
    assert_eq!(entry_steps(&flow_of(body)), ["write"]);
    let started = format!("start: write\n{body}");
    assert!(flow(&started).is_empty(), "{:?}", flow(&started));
    assert_eq!(entry_steps(&flow_of(&started)), ["write"]);
}

/// The counter-example of the review: a cycle holding an unconditional link. The
/// heuristic picks `fix`; `start` says where the flow really begins.
#[test]
fn start_overrides_the_heuristic() {
    let body = "steps:\n  write: { agent: dev }\n  review: { agent: dev, states: [rejected] }\n  fix: { agent: dev }\nlinks:\n  - { from: write, to: review }\n  - { from: review, to: fix, when: rejected }\n  - { from: fix, to: write }\n";
    only(&flow(body), "ambiguous-entry");
    assert_eq!(entry_steps(&flow_of(body)), ["fix"]);
    let started = format!("start: write\n{body}");
    assert!(flow(&started).is_empty(), "{:?}", flow(&started));
    assert_eq!(entry_steps(&flow_of(&started)), ["write"]);
}

/// An isolated step does not hide the ambiguity: the heuristic also takes `x`,
/// which has an incoming link, as an entry (the gate would start there, not at `w`).
#[test]
fn an_entry_with_an_incoming_link_is_ambiguous_even_beside_a_clean_one() {
    let body = "steps:\n  w: { agent: dev }\n  r: { agent: dev, states: [rejected] }\n  x: { agent: dev }\n  i: { agent: dev }\nlinks:\n  - { from: w, to: r }\n  - { from: r, to: x, when: rejected }\n  - { from: x, to: w }\n";
    assert_eq!(entry_steps(&flow_of(body)), ["i", "x"]);
    let d = only(&flow(body), "ambiguous-entry");
    assert!(d.message.contains('x'), "{d:?}");
    assert!(
        flow(&format!("start: w\n{body}"))
            .iter()
            .all(|d| d.code != "ambiguous-entry")
    );
}

/// `start` must name a step of the flow.
#[test]
fn an_unknown_start_is_an_error_on_its_token() {
    let ds = flow("start: wirte\nsteps:\n  write: { agent: dev }\n");
    let d = err(&ds, "unknown-step", (1, 1));
    assert!(d.hint.unwrap().contains("did you mean `write`"));
    assert!(entry_steps(&flow_of("start: wirte\nsteps:\n  write: { agent: dev }\n")).is_empty());
}

/// Two steps linked to each other only conditionally: either may start the flow.
#[test]
fn mutually_conditional_steps_are_both_entries() {
    let body = "steps:\n  a: { agent: dev, states: [x] }\n  b: { agent: dev, states: [y] }\nlinks:\n  - { from: a, to: b, when: x }\n  - { from: b, to: a, when: y }\n";
    only(&flow(body), "ambiguous-entry");
    assert_eq!(entry_steps(&flow_of(body)), ["a", "b"]);
}

/// A loop of unconditional links, even with `done` spelled out, never starts.
#[test]
fn a_done_loop_has_no_entry_step() {
    let ds = flow(
        "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b, when: done }\n  - { from: b, to: a }\n",
    );
    only(&ds, "no-entry-step");
}

#[test]
fn loop_is_allowed() {
    let ds = flow(
        "steps:\n  a: { agent: dev }\n  r: { agent: dev, states: [ok, ko] }\n  c: { agent: dev }\nlinks:\n  - { from: a, to: r }\n  - { from: r, to: c, when: ko }\n  - { from: c, to: r }\n",
    );
    assert!(ds.is_empty(), "{ds:?}");
}

#[test]
fn locate_requires_whole_word() {
    assert_eq!(
        locate("a: ghostly\nb: ghost\n", "ghost"),
        (Some(2), Some(4))
    );
    assert_eq!(locate("x", "y"), (None, None));
    assert_eq!(locate("é: ghost", "ghost"), (Some(1), Some(4)));
}

#[test]
fn valid_project_has_no_diagnostic() {
    let ds = diags(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\nname: demo\ntargets: [claude, opencode]\noutputs: { claude: .claude }\ncoordinator: lead\npolicy:\n  delegation: strict\n  free_agents: [explorer]\nnative: { claude: {} }\n",
        ),
        (
            ".armadai/agents/lead.md",
            "---\ndescription: coordinates\ntier: max\n---\nLead\n",
        ),
        (
            ".armadai/agents/explorer.md",
            "---\ndescription: explores\ntier: fast\n---\nX\n",
        ),
        (
            ".armadai/agents/developpeur.md",
            "---\ndescription: Writes code\ntitle: Dev\ntier: pro\ntemperature: 0.4\ntags: [dev]\nskills: [conventions-rust]\ncapabilities: { read: allow, write: ask, shell: ask, web: deny, delegate: allow }\nnative: { claude: { model: claude-sonnet-4-5 } }\n---\nBody\n",
        ),
        (
            ".armadai/agents/relecteur.md",
            "---\ndescription: reviews\n---\nR\n",
        ),
        (
            ".armadai/agents/livreur.md",
            "---\ndescription: ships\n---\nL\n",
        ),
        (
            ".armadai/skills/conventions-rust/SKILL.md",
            "---\nname: conventions-rust\ndescription: Rust conventions\nlicense: MIT\n---\nBody\n",
        ),
        (
            ".armadai/flows/delivery.yaml",
            "description: Code to delivery\nsteps:\n  premier-jet: { agent: developpeur }\n  revue: { agent: relecteur, states: [approved, rejected], on_failure: corrections }\n  corrections: { agent: developpeur }\n  livraison: { agent: livreur }\nlinks:\n  - { from: premier-jet, to: revue }\n  - { from: revue, to: corrections, when: rejected }\n  - { from: corrections, to: revue }\n  - { from: revue, to: livraison, when: approved }\n",
        ),
        (
            ".armadai/automations/check.yaml",
            "event: before-tool\nrun: ./scripts/check.sh\ndescription: guard\nnative: {}\n",
        ),
    ]);
    assert!(ds.is_empty(), "{ds:?}");
}

#[test]
fn id_length_limit_is_64() {
    let ok = "a".repeat(64);
    let bad = "a".repeat(65);
    let body = "---\ndescription: d\n---\n";
    let ds = diags(&[M, (&format!(".armadai/agents/{ok}.md"), body)]);
    assert!(ds.is_empty(), "{ds:?}");
    let ds = diags(&[M, (&format!(".armadai/agents/{bad}.md"), body)]);
    only(&ds, "bad-id");
}

#[test]
fn on_failure_to_its_own_step_is_a_self_link() {
    let ds = flow("steps:\n  a: { agent: dev, on_failure: a }\n");
    err(&ds, "self-link", (2, 20));
}

#[test]
fn did_you_mean_picks_the_closest_within_a_proportional_bound() {
    let agent = |n: &str| {
        (
            format!(".armadai/agents/{n}.md"),
            "---\ndescription: d\n---\n".to_string(),
        )
    };
    let (a1, b1) = agent("reviewer");
    let (a2, b2) = agent("reviewers");
    let ds = diags(&[
        M,
        (&a1, &b1),
        (&a2, &b2),
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: reviewerz }\n",
        ),
    ]);
    // `reviewers` is at distance 1, `reviewer` at 1 too: tie -> alphabetical
    assert_eq!(
        only(&ds, "unknown-agent").hint.as_deref(),
        Some("did you mean `reviewer`?")
    );
    let ds = diags(&[
        M,
        (&a1, &b1),
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: reviewxx }\n",
        ),
    ]);
    // distance 2 > max(1, 8/3) = 2? equal: accepted
    assert_eq!(
        only(&ds, "unknown-agent").hint.as_deref(),
        Some("did you mean `reviewer`?")
    );
    let ds = diags(&[
        M,
        (&a1, &b1),
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: rexxxxxx }\n",
        ),
    ]);
    assert!(
        only(&ds, "unknown-agent")
            .hint
            .unwrap()
            .starts_with("known:")
    );
    // short token: bound is 1, so distance 2 is refused
    let (a3, b3) = agent("dev");
    let ds = diags(&[
        M,
        (&a3, &b3),
        (".armadai/flows/f.yaml", "steps:\n  a: { agent: xyv }\n"),
    ]);
    assert!(
        only(&ds, "unknown-agent")
            .hint
            .unwrap()
            .starts_with("known:")
    );
}

#[test]
fn a_diagnostic_without_origin_is_kept_without_position() {
    let loaded = load_project(
        project(&[
            M,
            DEV,
            (".armadai/flows/f.yaml", "steps:\n  a: { agent: ghost }\n"),
        ])
        .path(),
    );
    let ds = check(&loaded.project.unwrap(), &Origins::default());
    let d = only(&ds, "unknown-agent");
    assert_eq!((d.line, d.column), (None, None));
}

#[test]
fn identical_links_are_a_duplicate() {
    let ds = flow(
        "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: a, to: b, when: done }\n",
    );
    only(&ds, "duplicate-link");
    let ds = flow(
        "steps:\n  a: { agent: dev }\n  b: { agent: dev }\nlinks:\n  - { from: a, to: b }\n  - { from: a, to: b, when: failed }\n",
    );
    assert!(!ds.iter().any(|d| d.code == "duplicate-link"), "{ds:?}");
}

#[test]
fn step_ids_follow_the_id_pattern() {
    let ds = flow("steps:\n  Bad_Step: { agent: dev }\n");
    let d = err(&ds, "bad-id", (2, 3));
    assert!(d.message.contains("Bad_Step"));
}

#[test]
fn did_you_mean_prefers_the_nearest_over_the_first() {
    let body = "---\ndescription: d\n---\n";
    let ds = diags(&[
        M,
        (".armadai/agents/pipe-a.md", body),
        (".armadai/agents/pipelinx.md", body),
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: pipeline }\n",
        ),
    ]);
    assert_eq!(
        only(&ds, "unknown-agent").hint.as_deref(),
        Some("did you mean `pipelinx`?")
    );
}

#[test]
fn load_checked_refuses_a_project_with_an_error() {
    // `ghost` is not a declared agent: a semantic (check) error, not a loader one
    let dir = project(&[
        (
            ".armadai/project.yaml",
            "schema_version: 1\ncoordinator: ghost\n",
        ),
        DEV,
    ]);
    let ds = load_checked(dir.path()).unwrap_err();
    assert!(has_errors(&ds), "{ds:?}");
}

#[test]
fn load_checked_refuses_a_missing_manifest() {
    let dir = project(&[DEV]);
    let ds = load_checked(dir.path()).unwrap_err();
    assert!(ds.iter().any(|d| d.code == "missing-manifest"), "{ds:?}");
}

#[test]
fn load_checked_accepts_a_project_with_warnings_only() {
    let dir = project(&[M, DEV, (".armadai/flows/x.yml", "sequence: [dev]\n")]);
    assert!(!validate(dir.path()).is_empty(), "the fixture must warn");
    let (p, origins) = load_checked(dir.path()).unwrap();
    assert!(p.agents.contains_key("dev"));
    assert!(origins.files.contains_key(&(Kind::Agent, "dev".into())));
}

#[test]
fn an_output_outside_the_project_or_into_its_sources_is_an_error() {
    for bad in [
        "/etc/claude",
        "../elsewhere",
        ".armadai/out",
        ".git/hooks",
        ".GIT/hooks",
        ".Armadai/out",
        ".",
    ] {
        let ds = diags(&[(
            ".armadai/project.yaml",
            &format!("schema_version: 1\noutputs:\n  claude: '{bad}'\n"),
        )]);
        let d = err(&ds, "bad-output", (3, 12));
        assert!(d.message.contains(bad), "{d:?}");
    }
    let ds = diags(&[(
        ".armadai/project.yaml",
        "schema_version: 1\noutputs:\n  claude: tools/claude\n",
    )]);
    assert!(!ds.iter().any(|d| d.code == "bad-output"), "{ds:?}");
}

// ---- commands ----

const IDS: &str = "ids match [a-z0-9][a-z0-9-]{0,63}";

fn command(text: &str) -> Vec<Diagnostic> {
    diags(&[M, (".armadai/commands/brief.md", text)])
}

fn body(b: &str) -> Vec<Diagnostic> {
    command(&format!("---\ndescription: d\n---\n{b}"))
}

fn said(
    d: &Diagnostic,
) -> (
    Severity,
    &str,
    Option<usize>,
    Option<usize>,
    &str,
    Option<&str>,
) {
    (
        d.severity,
        d.file.file_name().unwrap().to_str().unwrap(),
        d.line,
        d.column,
        d.message.as_str(),
        d.hint.as_deref(),
    )
}

#[test]
fn a_valid_command_has_no_diagnostic() {
    assert_eq!(
        command("---\ndescription: d\nargument_hint: <idea>\n---\nRefine: $ARGUMENTS\n"),
        []
    );
}

#[test]
fn command_id_follows_the_id_pattern() {
    let ds = diags(&[
        M,
        (
            ".armadai/commands/Bad_Id.md",
            "---\ndescription: d\n---\nB\n",
        ),
    ]);
    assert_eq!(
        said(&only(&ds, "bad-id")),
        (
            Severity::Error,
            "Bad_Id.md",
            None,
            None,
            "`Bad_Id` is not a valid id",
            Some(IDS)
        )
    );
}

#[test]
fn command_empty_description() {
    let ds = command("---\ndescription: \"  \"\n---\nB\n");
    assert_eq!(
        said(&only(&ds, "command-empty-description")),
        (
            Severity::Error,
            "brief.md",
            Some(2),
            Some(1),
            "command description is empty",
            None
        )
    );
}

#[test]
fn command_empty_argument_hint() {
    for hint in ["\"\"", "\"   \""] {
        let ds = command(&format!(
            "---\ndescription: d\nargument_hint: {hint}\n---\nB\n"
        ));
        assert_eq!(
            said(&only(&ds, "command-empty-argument-hint")),
            (
                Severity::Error,
                "brief.md",
                Some(3),
                Some(1),
                "command `argument_hint` is empty",
                Some("remove it, or describe the expected input, such as `<idea>`")
            ),
            "{hint}"
        );
    }
}

#[test]
fn command_empty_body() {
    for b in ["", " \n\t\n"] {
        let ds = body(b);
        assert_eq!(
            said(&only(&ds, "command-empty-body")),
            (
                Severity::Error,
                "brief.md",
                None,
                None,
                "command body is empty",
                Some("write the text the command sends, citing `$ARGUMENTS`")
            ),
            "{b:?}"
        );
    }
}

const POSITIONAL_HINT: &str =
    "only `$ARGUMENTS` is portable: rephrase the text (an amount: `5 USD`)";

fn positional(t: &str) -> String {
    format!(
        "`{t}` would be replaced by both Claude Code and OpenCode \
         (`$<digit>` is a positional argument, indexed from 0 in one and from 1 in the other)"
    )
}

#[test]
fn command_positional_arguments_are_refused() {
    for (b, token, column) in [("Take $1 now\n", "$1", 6), ("It costs $5.\n", "$5", 10)] {
        let ds = body(b);
        assert_eq!(
            said(&only(&ds, "command-positional-argument")),
            (
                Severity::Error,
                "brief.md",
                Some(4),
                Some(column),
                positional(token).as_str(),
                Some(POSITIONAL_HINT)
            ),
            "{b}"
        );
    }
}

#[test]
fn an_indexed_argument_is_refused_with_its_own_message() {
    let ds = body("First: $ARGUMENTS[0]\n");
    assert_eq!(
        said(&only(&ds, "command-positional-argument")),
        (
            Severity::Error,
            "brief.md",
            Some(4),
            Some(8),
            "`$ARGUMENTS[0]` means something else in each target: Claude Code reads the argument \
             at index 0, OpenCode replaces `$ARGUMENTS` with the whole input and keeps `[0]`",
            Some(POSITIONAL_HINT)
        )
    );
}

#[test]
fn a_positional_argument_is_located_in_the_body_not_in_the_description() {
    let ds = command("---\ndescription: costs $5\n---\nIt costs $5.\n");
    let d = only(&ds, "command-positional-argument");
    assert_eq!((d.line, d.column), (Some(4), Some(10)));
}

#[test]
fn each_distinct_positional_argument_is_reported_once() {
    let ds = body("$1 and $2 and $1 again\n");
    let got: Vec<_> = (ds.iter())
        .filter(|d| d.code == "command-positional-argument")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(got, [positional("$1"), positional("$2")]);
}

#[test]
fn command_shell_expansion_is_refused() {
    let shell_hint = Some("remove it: ArmadAI never compiles shell execution at command time");
    for (b, line, column, message) in [
        (
            "Attention !\nDiff: !`git diff`\n",
            Some(5),
            Some(7),
            "`!` before a backtick runs a shell command when the command is typed",
        ),
        (
            "Context:\n```!\ngit status\n```\n",
            Some(5),
            Some(1),
            "a line starting with ```! runs a shell block when the command is typed",
        ),
        (
            "Context:\n  ```!\ngit status\n  ```\n",
            Some(5),
            Some(3),
            "a line starting with ```! runs a shell block when the command is typed",
        ),
    ] {
        let ds = body(b);
        assert_eq!(
            said(&only(&ds, "command-shell-expansion")),
            (
                Severity::Error,
                "brief.md",
                line,
                column,
                message,
                shell_hint
            ),
            "{b}"
        );
    }
}

/// `${CLAUDE_…}` substitutions (Claude Code skills doc, 2026-10-22) stay literal
/// under OpenCode: refused, positioned in the body.
#[test]
fn command_claude_variables_are_refused() {
    let hint = Some("only `$ARGUMENTS` is portable: remove it, or put it in a native file");
    for (b, line, column, token) in [
        (
            "Session: ${CLAUDE_SESSION_ID}\n",
            4,
            10,
            "${CLAUDE_SESSION_ID}",
        ),
        (
            "Read\n  ${CLAUDE_SKILL_DIR}/a.md\n",
            5,
            3,
            "${CLAUDE_SKILL_DIR}",
        ),
        ("In ${CLAUDE_PROJECT_DIR}.\n", 4, 4, "${CLAUDE_PROJECT_DIR}"),
    ] {
        let ds = body(b);
        let message =
            format!("`{token}` is replaced by Claude Code only: OpenCode would send it as is");
        assert_eq!(
            said(&only(&ds, "command-target-variable")),
            (
                Severity::Error,
                "brief.md",
                Some(line),
                Some(column),
                message.as_str(),
                hint
            ),
            "{b}"
        );
    }
    // `$ARGUMENTS` and a shell-style `${HOME}` are not Claude substitutions
    let ds = body("Do $ARGUMENTS in ${HOME}\n");
    assert!(
        ds.iter().all(|d| d.code != "command-target-variable"),
        "{ds:?}"
    );
}

#[test]
fn a_command_cannot_share_its_id_with_a_skill() {
    let ds = diags(&[
        M,
        (".armadai/commands/lint.md", "---\ndescription: d\n---\nB\n"),
        (
            ".armadai/skills/lint/SKILL.md",
            "---\nname: lint\ndescription: d\n---\nB\n",
        ),
    ]);
    assert_eq!(
        said(&only(&ds, "command-shadows-skill")),
        (
            Severity::Error,
            "lint.md",
            None,
            None,
            "command `lint` has the same id as skill `lint`",
            Some("Claude Code would run the skill and ignore the command: rename one of them")
        )
    );
}

#[test]
fn a_command_named_like_a_builtin_is_a_warning() {
    let ds = diags(&[
        M,
        (
            ".armadai/commands/review.md",
            "---\ndescription: d\n---\nB\n",
        ),
    ]);
    assert_eq!(
        said(&only(&ds, "command-shadows-builtin")),
        (
            Severity::Warning,
            "review.md",
            None,
            None,
            "command `review` has the name of a built-in command of Claude Code or OpenCode",
            Some("one of them hides the other: pick another name")
        )
    );
}

#[test]
fn builtin_commands_are_sorted_and_unique() {
    let mut sorted = check::BUILTIN_COMMANDS.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted, check::BUILTIN_COMMANDS);
    assert_eq!(check::BUILTIN_COMMANDS.len(), 141);
}

// ---- slots ----

#[test]
fn a_slot_name_follows_the_id_pattern() {
    let ds = diags(&[
        M,
        (
            ".armadai/agents/dev.md",
            "---\ndescription: d\nslots: [Bad Slot]\n---\nB\n",
        ),
    ]);
    assert_eq!(
        said(&only(&ds, "bad-id")),
        (
            Severity::Error,
            "dev.md",
            Some(3),
            Some(9),
            "slot name `Bad Slot` is not a valid id",
            Some(IDS)
        )
    );
}

fn skill_slot(value: &str) -> Vec<Diagnostic> {
    diags(&[
        M,
        (
            ".armadai/skills/std/SKILL.md",
            &format!(
                "---\nname: std\ndescription: d\nmetadata:\n  armadai-slot: {value}\n---\nB\n"
            ),
        ),
    ])
}

#[test]
fn an_empty_armadai_slot_is_an_error() {
    for v in ["\"\"", "\"  \""] {
        assert_eq!(
            said(&only(&skill_slot(v), "bad-slot")),
            (
                Severity::Error,
                "SKILL.md",
                Some(5),
                Some(3),
                "`armadai-slot` is empty",
                Some("name the slots this skill fills, such as `armadai-slot: code-standards`")
            ),
            "{v}"
        );
    }
}

#[test]
fn a_malformed_armadai_slot_element_is_an_error() {
    assert_eq!(
        said(&only(&skill_slot("\"ok, Not Ok\""), "bad-slot")),
        (
            Severity::Error,
            "SKILL.md",
            Some(5),
            Some(3),
            "slot name `Not Ok` in `armadai-slot` is not a valid id",
            Some(IDS)
        )
    );
}

#[test]
fn an_empty_armadai_slot_element_is_an_error() {
    assert_eq!(
        said(&only(&skill_slot("\"a,,b\""), "bad-slot")),
        (
            Severity::Error,
            "SKILL.md",
            Some(5),
            Some(3),
            "`armadai-slot` has an empty slot name (two commas in a row, or a comma at an end)",
            Some(
                "separate slot names with single commas, such as `armadai-slot: code-standards, security`"
            )
        )
    );
}

#[test]
fn several_slots_separated_by_commas_are_valid() {
    assert_eq!(skill_slot("\"a, b\""), []);
}

/// Diagnostics of `files`, each rendered with the project root written `<root>`.
fn rendered(files: &[(&str, &str)], code: &str) -> Vec<String> {
    let dir = project(files);
    let root = dir.path().to_str().unwrap().to_string();
    validate(dir.path())
        .iter()
        .filter(|d| d.code == code)
        .map(|d| d.render().replace(&root, "<root>"))
        .collect()
}

const AB: [(&str, &str); 3] = [
    M,
    (".armadai/agents/a.md", "---\ndescription: a\n---\nB\n"),
    (".armadai/agents/b.md", "---\ndescription: b\n---\nB\n"),
];

fn with_flow(flow: &str) -> Vec<(&str, &str)> {
    let mut v = AB.to_vec();
    v.push((".armadai/flows/y.yaml", flow));
    v
}

#[test]
fn an_unknown_state_points_at_its_link() {
    let flow = "description: y\nsteps:\n  a: { agent: a, states: [approved, rejected] }\n  b: { agent: b }\n  c: { agent: a }\nlinks:\n  - { from: a, to: b, when: approved }\n  - { from: b, to: c, when: rejected }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-state"),
        [
            "<root>/.armadai/flows/y.yaml:8:23: error[unknown-state]: unknown state `rejected`\n  hint: known: done, failed"
        ]
    );
}

#[test]
fn the_second_link_with_the_same_state_is_found() {
    let flow = "description: y\nsteps:\n  a: { agent: a, states: [rejected] }\n  b: { agent: b }\n  c: { agent: a }\nlinks:\n  - { from: a, to: b, when: rejected }\n  - { from: b, to: c, when: rejected }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-state"),
        [
            "<root>/.armadai/flows/y.yaml:8:23: error[unknown-state]: unknown state `rejected`\n  hint: known: done, failed"
        ]
    );
}

#[test]
fn an_unknown_step_in_a_link_points_at_its_key() {
    let flow = "description: zz\nsteps:\n  a: { agent: a }\nlinks:\n  - { from: a, to: zz }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-step"),
        [
            "<root>/.armadai/flows/y.yaml:5:16: error[unknown-step]: unknown step `zz`\n  hint: known: a"
        ]
    );
}

#[test]
fn an_unknown_step_in_a_link_from_points_at_its_key() {
    let flow = "description: zz\nsteps:\n  a: { agent: a }\nlinks:\n  - { from: zz, to: a }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-step"),
        [
            "<root>/.armadai/flows/y.yaml:5:7: error[unknown-step]: unknown step `zz`\n  hint: known: a"
        ]
    );
}

#[test]
fn the_second_link_with_the_same_unknown_to_is_found() {
    let flow = "description: y\nsteps:\n  a: { agent: a }\n  b: { agent: b }\nlinks:\n  - { from: a, to: zz }\n  - { from: b, to: zz }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-step"),
        [
            "<root>/.armadai/flows/y.yaml:6:16: error[unknown-step]: unknown step `zz`\n  hint: known: a, b",
            "<root>/.armadai/flows/y.yaml:7:16: error[unknown-step]: unknown step `zz`\n  hint: known: a, b"
        ]
    );
}

#[test]
fn the_second_link_with_the_same_unknown_from_is_found() {
    let flow = "description: y\nsteps:\n  a: { agent: a }\n  b: { agent: b }\nlinks:\n  - { from: zz, to: a }\n  - { from: zz, to: b }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-step"),
        [
            "<root>/.armadai/flows/y.yaml:6:7: error[unknown-step]: unknown step `zz`\n  hint: known: a, b",
            "<root>/.armadai/flows/y.yaml:7:7: error[unknown-step]: unknown step `zz`\n  hint: known: a, b"
        ]
    );
}

#[test]
fn an_unknown_on_failure_points_at_its_key() {
    let flow = "description: zz\nsteps:\n  a: { agent: a }\n  b: { agent: b, on_failure: zz }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-step"),
        [
            "<root>/.armadai/flows/y.yaml:4:18: error[unknown-step]: unknown step `zz`\n  hint: known: a, b"
        ]
    );
}

#[test]
fn an_unknown_start_points_at_its_key() {
    let flow = "description: zz\nstart: zz\nsteps:\n  a: { agent: a }\n";
    assert_eq!(
        rendered(&with_flow(flow), "unknown-step"),
        [
            "<root>/.armadai/flows/y.yaml:2:1: error[unknown-step]: unknown step `zz`\n  hint: known: a"
        ]
    );
}

fn free(targets: &str, agents: &str) -> Vec<String> {
    let m = format!("schema_version: 1\n{targets}policy:\n  free_agents: [{agents}]\n");
    rendered(&[(".armadai/project.yaml", &m)], "unknown-free-agent")
}

#[test]
fn a_free_agent_the_target_provides_is_not_reported() {
    let claude = "Explore, Plan, general-purpose, claude, statusline-setup, claude-code-guide";
    assert_eq!(free("targets: [claude]\n", claude), Vec::<String>::new());
    assert_eq!(free("", claude), Vec::<String>::new());
    assert_eq!(
        free("targets: [opencode]\n", "general, explore"),
        Vec::<String>::new()
    );
    let d = free("targets: [opencode]\n", "Explore");
    assert_eq!(d.len(), 1, "{d:?}");
}

#[test]
fn an_unknown_free_agent_points_at_its_list_entry() {
    assert_eq!(
        free("targets: [claude]\n", "inconnu-xyz"),
        [
            "<root>/.armadai/project.yaml:4:17: warning[unknown-free-agent]: free agent `inconnu-xyz` is not an agent of this project\n  hint: nor a built-in agent of a declared target (claude: Explore, Plan, general-purpose, claude, statusline-setup, claude-code-guide)"
        ]
    );
    // a word that also appears in `targets:` is found in the list, not there
    let d = free("targets: [codex]\n", "codex");
    assert!(d[0].contains("project.yaml:4:17:"), "{d:?}");
    assert!(
        d[0].ends_with("hint: nor a built-in agent of a declared target"),
        "{d:?}"
    );
    // two targets: each list, one per target
    assert_eq!(
        free("targets: [claude, opencode]\n", "zz")[0]
            .rsplit("hint: ")
            .next()
            .unwrap(),
        "nor a built-in agent of a declared target (claude: Explore, Plan, general-purpose, claude, statusline-setup, claude-code-guide; opencode: general, explore)"
    );
}

// ---- pack reference ----

fn manifest_diags(yaml: &str) -> Vec<Diagnostic> {
    diags(&[(".armadai/project.yaml", yaml)])
}

#[test]
fn pack_ref_roundtrips() {
    let text = "schema_version: 1\npack:\n  name: demo\n  source: https://example.com/packs.git\n  version: ^1.3\n";
    let m: Manifest = serde_saphyr_roundtrip(text);
    assert_eq!(render_manifest(&m), text);
}

fn serde_saphyr_roundtrip(text: &str) -> Manifest {
    let dir = project(&[(".armadai/project.yaml", text)]);
    let l = load_project(dir.path());
    assert!(!has_errors(&l.diagnostics), "{:?}", l.diagnostics);
    l.project.unwrap().manifest
}

#[test]
fn manifest_without_pack_writes_as_before() {
    let m = serde_saphyr_roundtrip("schema_version: 1\n");
    assert_eq!(render_manifest(&m), "schema_version: 1\n");
}

#[test]
fn pack_ref_refuses_an_unknown_key() {
    let ds = manifest_diags(
        "schema_version: 1\npack: { name: demo, source: s, version: \"1\", branch: x }\n",
    );
    let d = only(&ds, "invalid-yaml");
    assert!(d.message.contains("branch"), "{d:?}");
}

#[test]
fn pack_ref_diagnostics() {
    let top = "schema_version: 1\nname: other\npack:\n";
    let cases = [
        (
            format!("{top}  name: Bad Name\n  source: s\n  version: '1'\n"),
            ".armadai/project.yaml:4:3: error[bad-id]: `Bad Name` is not a valid id\n  hint: ids match [a-z0-9][a-z0-9-]{0,63}",
        ),
        (
            format!("{top}  name: demo\n  source: ''\n  version: '1'\n"),
            ".armadai/project.yaml:5:3: error[pack-empty-source]: `pack.source` is empty\n  hint: the URL of the pack's source, as in registries.yaml",
        ),
        (
            format!("{top}  name: demo\n  source: s\n  version: ' '\n"),
            ".armadai/project.yaml:6:3: error[pack-empty-version]: `pack.version` is empty\n  hint: latest, a version such as 1.2.3, or a range such as ^1.3",
        ),
    ];
    for (yaml, want) in cases {
        let ds = manifest_diags(&yaml);
        let got: Vec<String> = ds
            .iter()
            .map(|d| {
                d.render().replace(
                    &format!("{}/", d.file.parent().unwrap().parent().unwrap().display()),
                    "",
                )
            })
            .collect();
        assert_eq!(got, [want], "{yaml}");
    }
}

#[test]
fn standards_entries_are_checked() {
    let yaml = "schema_version: 1\nname: other\nstandards:\n  - name: Bad Name\n    source: s0\n    version: '1'\n  - name: ok-one\n    source: ''\n    version: '2'\n  - name: ok-two\n    source: s2\n    version: ' '\n";
    let ds = manifest_diags(yaml);
    let got: Vec<(String, String)> = ds
        .iter()
        .map(|d| {
            (
                d.render().replace(
                    &format!("{}/", d.file.parent().unwrap().parent().unwrap().display()),
                    "",
                ),
                d.path.clone(),
            )
        })
        .collect();
    let want = [
        (
            ".armadai/project.yaml:4:5: error[bad-id]: `Bad Name` is not a valid id\n  hint: ids match [a-z0-9][a-z0-9-]{0,63}",
            "standards[0].name",
        ),
        (
            ".armadai/project.yaml:8:5: error[standards-empty-source]: `standards[1].source` is empty\n  hint: the URL of the pack's source, as in registries.yaml",
            "standards[1].source",
        ),
        (
            ".armadai/project.yaml:12:5: error[standards-empty-version]: `standards[2].version` is empty\n  hint: latest, a version such as 1.2.3, or a range such as ^1.3",
            "standards[2].version",
        ),
    ];
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    assert_eq!(got, want);
}

// ---- policy.grants ----

fn grants(extra: &str, flows: &[(&str, &str)]) -> Vec<Diagnostic> {
    let m = format!("schema_version: 1\n{extra}");
    let mut files = vec![(".armadai/project.yaml", m.as_str()), DEV];
    files.extend_from_slice(flows);
    diags(&files)
}

const F1: (&str, &str) = (
    ".armadai/flows/f1.yaml",
    "steps:\n  publish: { agent: dev }\n  build: { agent: dev }\n",
);
const F2: (&str, &str) = (
    ".armadai/flows/f2.yaml",
    "steps:\n  publish: { agent: dev }\n",
);

#[test]
fn a_valid_grant_level_is_clean() {
    let ds = grants(
        "policy:\n  grants:\n    push:\n      allow: [\"Bash(git push *)\"]\n      until: build\n    qual:\n      allow: [\"Bash(git push *)\"]\n      until: f2/publish\n",
        &[F1, F2],
    );
    assert_eq!(ds, Vec::new());
}

#[test]
fn a_grant_key_must_be_a_valid_id() {
    let ds = grants(
        "policy:\n  grants:\n    Bad_Id:\n      allow: [\"Bash(ls)\"]\n",
        &[],
    );
    let d = err(&ds, "bad-id", (4, 5));
    assert_eq!(d.message, "grant id `Bad_Id` is not a valid id");
}

#[test]
fn a_grant_without_a_rule_is_an_error() {
    let ds = grants("policy:\n  grants:\n    nothing:\n      allow: []\n", &[]);
    let d = err(&ds, "grant-empty-allow", (4, 5));
    assert_eq!(d.message, "grant `nothing` allows nothing");
    let ds = grants(
        "policy:\n  grants:\n    nothing:\n      description: x\n",
        &[],
    );
    only(&ds, "grant-empty-allow");
}

#[test]
fn a_blank_rule_is_an_error_each_even_beside_a_good_one() {
    let msg = "grant `g` has an empty rule in `allow`";
    let ds = grants("policy:\n  grants:\n    g:\n      allow: [\"  \"]\n", &[]);
    assert_eq!(only(&ds, "grant-empty-allow").message, msg);
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\", \"   \", \"\"]\n",
        &[],
    );
    let all: Vec<_> = ds
        .iter()
        .filter(|d| d.code == "grant-empty-allow")
        .collect();
    assert_eq!(all.len(), 2, "{ds:?}");
    assert!(all.iter().all(|d| d.message == msg));
}

#[test]
fn an_unknown_until_step_is_reported_with_a_hint() {
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\"]\n      until: biuld\n",
        &[F1],
    );
    let d = err(&ds, "unknown-step", (6, 14));
    assert_eq!(d.message, "unknown step `biuld`");
    assert_eq!(d.hint.as_deref(), Some("did you mean `build`?"));
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\"]\n      until: f1/ghost\n",
        &[F1],
    );
    assert_eq!(only(&ds, "unknown-step").message, "unknown step `f1/ghost`");
}

#[test]
fn a_bare_until_held_by_two_flows_is_ambiguous() {
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\"]\n      until: publish\n",
        &[F1, F2],
    );
    let d = err(&ds, "grant-ambiguous-until", (6, 14));
    assert_eq!(
        d.message,
        "`until: publish` of grant `g` is a step of several flows (f1, f2)"
    );
    assert_eq!(d.hint.as_deref(), Some("write `<flow>/publish`"));
}

#[test]
fn a_grant_rule_that_is_not_bash_is_a_warning() {
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\", \"Edit(/src/*)\", \"Read\", \"Bashful(x)\", \"mcp__s__t\", \"Bash\", \" Bash(x)\"]\n",
        &[],
    );
    let hits: Vec<_> = ds
        .iter()
        .filter(|d| d.code == "grant-unsupported-rule")
        .collect();
    assert_eq!(
        hits.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(),
        [
            "grant `g` lists `Edit(/src/*)`, and a level answers `Bash` rules only",
            "grant `g` lists `Read`, and a level answers `Bash` rules only",
            "grant `g` lists `Bashful(x)`, and a level answers `Bash` rules only",
            "grant `g` lists `mcp__s__t`, and a level answers `Bash` rules only",
            "grant `g` lists `Bash`, and a level answers `Bash` rules only",
            "grant `g` lists ` Bash(x)`, and a level answers `Bash` rules only",
        ]
    );
    assert!(hits.iter().all(|d| d.severity == Severity::Warning));
    assert_eq!(
        hits[0].hint.as_deref(),
        Some(
            "the rule is never granted: write a `Bash(...)` rule, or put it in native.claude.permissions.allow"
        )
    );
    // a Bash-only level says nothing
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\", \"Bash(git *)\"]\n",
        &[],
    );
    assert!(
        ds.iter().all(|d| d.code != "grant-unsupported-rule"),
        "{ds:?}"
    );
}

#[test]
fn a_grant_rule_equal_to_a_native_deny_is_an_error() {
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(rm *)\", \"Bash(rm *) -f\", \"Bash(git push *)\"]\nnative:\n  claude:\n    permissions:\n      deny: [\"Bash(rm *)\", \"Bash(git push *) --force\"]\n",
        &[],
    );
    let d = err(&ds, "grant-over-deny", (5, 16));
    assert_eq!(
        d.message,
        "grant `g` allows `Bash(rm *)`, which `native.claude.permissions.deny` denies"
    );
}

const OPTIONAL_HINT: &str =
    "a flow must begin with a step that runs; make another step the start, or drop optional";

#[test]
fn optional_start_step_declared_and_guessed() {
    // declared start
    let ds = diags(&[
        M,
        DEV,
        REV,
        (
            ".armadai/flows/f.yaml",
            "start: a\nsteps:\n  a: { agent: dev, optional: true }\n  b: { agent: rev }\nlinks:\n  - { from: a, to: b }\n",
        ),
    ]);
    let d = err(&ds, "optional-start-step", (3, 3));
    assert_eq!(d.message, "step `a` is optional but the flow starts there");
    assert_eq!(d.hint.as_deref(), Some(OPTIONAL_HINT));
    // no `start:`: the entry is the one the heuristic finds
    let ds = diags(&[
        M,
        DEV,
        REV,
        (
            ".armadai/flows/f.yaml",
            "steps:\n  a: { agent: dev, optional: true }\n  b: { agent: rev }\nlinks:\n  - { from: a, to: b }\n",
        ),
    ]);
    err(&ds, "optional-start-step", (2, 3));
    // an optional step that is not an entry is fine
    let ds = diags(&[
        M,
        DEV,
        REV,
        (
            ".armadai/flows/f.yaml",
            "start: a\nsteps:\n  a: { agent: dev }\n  b: { agent: rev, optional: true }\nlinks:\n  - { from: a, to: b }\n",
        ),
    ]);
    assert!(ds.iter().all(|d| d.code != "optional-start-step"), "{ds:?}");
}

#[test]
fn a_broad_grant_rule_is_a_warning() {
    let hint = "a grant is a convenience, not a boundary; name the exact command, such as `Bash(python3 scripts/release.py)`";
    for rule in [
        "Bash(*)",
        "Bash(* --x)",
        "Bash(python3 x.py)",
        "Bash(xargs rm)",
        "Bash(cp * /tmp)",
        "Bash(python3:*)",
        "Bash(cp:*)",
        "Bash(/usr/bin/python3 *)",
        "Bash(python3.12 *)",
        "Bash(Python3 *)",
        "Bash(python3.13t x.py)",
        "Bash(/usr/bin/python3t *)",
        "Bash(sudo:*)",
        "Bash(FOO=1 python3 *)",
        "Bash(A=1 B=2 /opt/bin/Node18 x)",
    ] {
        let ds = grants(
            &format!("policy:\n  grants:\n    g:\n      allow: [\"Bash(ls)\", \"{rule}\"]\n"),
            &[],
        );
        let hits: Vec<_> = ds.iter().filter(|d| d.code == "grant-broad-rule").collect();
        assert_eq!(hits.len(), 1, "{rule}: {ds:?}");
        assert_eq!(
            hits[0].message,
            format!("grant `g` rule `{rule}` is broad: it lets through any command it matches")
        );
        assert_eq!(hits[0].hint.as_deref(), Some(hint));
        assert_eq!(hits[0].severity, Severity::Warning);
    }
    for word in [
        "python", "node", "ruby", "perl", "sh", "bash", "zsh", "env", "xargs", "eval", "exec",
        "sudo", "npx", "timeout", "nice", "nohup",
    ] {
        let ds = grants(
            &format!("policy:\n  grants:\n    g:\n      allow: [\"Bash({word} x)\"]\n"),
            &[],
        );
        assert!(ds.iter().any(|d| d.code == "grant-broad-rule"), "{word}");
    }
    for word in ["cp", "mv", "rsync", "ln", "tar"] {
        let broad = |spec: &str| {
            let ds = grants(
                &format!("policy:\n  grants:\n    g:\n      allow: [\"Bash({spec})\"]\n"),
                &[],
            );
            ds.iter().any(|d| d.code == "grant-broad-rule")
        };
        assert!(broad(&format!("{word} * /tmp")), "{word} with a glob");
        assert!(!broad(&format!("{word} a b")), "{word} without a glob");
    }
    let ds = grants(
        "policy:\n  grants:\n    g:\n      allow: [\"Bash(git push origin feature/*)\", \"Bash(cp a b)\", \"Bash(FOO=1 git status)\", \"Bash(/usr/bin/git push *)\", \"Bash(make test)\", \"Bash(test -f x)\", \"Bash(sht x)\", \"Bash(glab mr create *)\"]\n",
        &[],
    );
    assert!(ds.iter().all(|d| d.code != "grant-broad-rule"), "{ds:?}");
    // a bare `Bash` is never granted: unsupported, not broad
    let ds = grants("policy:\n  grants:\n    g:\n      allow: [\"Bash\"]\n", &[]);
    let codes: Vec<_> = ds
        .iter()
        .map(|d| d.code)
        .filter(|c| c.starts_with("grant-"))
        .collect();
    assert_eq!(codes, ["grant-unsupported-rule"], "{ds:?}");
}

#[test]
fn journal_without_shell_warns_only_for_shell_deny() {
    let agent = |extra: &str| format!("---\ndescription: d\n{extra}---\n");
    let run = |extra: &str| diags(&[M, (".armadai/agents/dev.md", &agent(extra))]);
    let d = only(
        &run("journal: read\ncapabilities: { shell: deny }\n"),
        "journal-without-shell",
    );
    assert_eq!(d.severity, Severity::Warning);
    assert_eq!(
        d.message,
        "agent `dev` declares journal: read but shell: deny, so it cannot run armadai journal"
    );
    assert_eq!(
        d.hint.as_deref(),
        Some("allow shell (ask or allow), or drop journal")
    );
    assert_eq!((d.line, d.column), (Some(3), Some(1)));
    let w = only(
        &run("journal: write\ncapabilities: { shell: deny }\n"),
        "journal-without-shell",
    );
    assert!(w.message.contains("journal: write"));
    for quiet in [
        "journal: read\ncapabilities: { shell: ask }\n",
        "journal: read\ncapabilities: { shell: allow }\n",
        "journal: read\n",
        "capabilities: { shell: deny }\n",
    ] {
        let ds = run(quiet);
        assert!(
            ds.iter().all(|d| d.code != "journal-without-shell"),
            "{quiet}: {ds:?}"
        );
    }
}

#[test]
fn journal_comes_through_a_template_and_an_instance() {
    let inst = (".armadai/agents/g.md", "---\nfrom: t\n---\n");
    let tpl =
        |extra: &str| format!("---\ndescription: d\ncapabilities: {{ shell: deny }}\n{extra}---\n");
    // a template that sets it passes it to its instance, which is warned on the template's line
    let t = tpl("journal: write\n");
    let ds = diags(&[M, (".armadai/templates/t.md", &t), inst]);
    let d = only(&ds, "journal-without-shell");
    assert!(d.message.contains("agent `g`") && d.message.contains("journal: write"));
    assert_eq!(d.line, Some(4));
    // an instance that sets it itself keeps it after rendering
    let t = tpl("");
    let ds = diags(&[
        M,
        (".armadai/templates/t.md", &t),
        (".armadai/agents/g.md", "---\nfrom: t\njournal: read\n---\n"),
    ]);
    assert!(
        only(&ds, "journal-without-shell")
            .message
            .contains("journal: read")
    );
    // neither sets it: no warning
    let ds = diags(&[M, (".armadai/templates/t.md", &t), inst]);
    assert!(
        ds.iter().all(|d| d.code != "journal-without-shell"),
        "{ds:?}"
    );
}

#[test]
fn invalid_session_link_names_the_faulty_key() {
    let link = |to: &str, when: &str| {
        let to = serde_json::to_string(to).unwrap();
        flow(&format!(
            "steps:\n  a: {{ agent: dev }}\nsession_link:\n  to: {to}\n  when: \"{when}\"\n"
        ))
    };
    let code = |ds: &[Diagnostic]| {
        ds.iter()
            .filter(|d| d.code == "invalid-session-link")
            .count()
    };
    for ok in ["chantier", "Chantier", "a_b", "release notes", "Release-61"] {
        assert_eq!(code(&link(ok, "scope question")), 0, "{ok}");
    }
    for (bad, shown) in [
        ("", ""),
        (" x", " x"),
        ("x ", "x "),
        ("a\nb", "a\\nb"),
        ("a\rb", "a\\rb"),
        ("\tx", "\\tx"),
        ("a`b", "a`b"),
    ] {
        let ds = link(bad, "scope question");
        let d = err(&ds, "invalid-session-link", (4, 3));
        assert_eq!(
            d.message,
            format!(
                "session_link.to `{shown}` is not a session name: one line, no blank at either end, no backtick"
            )
        );
        assert_eq!(
            d.hint.as_deref(),
            Some("name the session as you start it: claude --name <name>")
        );
    }
    let ds = link("chantier", "  ");
    let d = err(&ds, "invalid-session-link", (5, 3));
    assert_eq!(
        d.message,
        "session_link.when is empty: say when to write to session `chantier`"
    );
    // both wrong: two diagnostics
    assert_eq!(code(&link("", "")), 2);
}

#[test]
fn an_unknown_key_under_session_link_is_invalid_yaml() {
    let ds = flow("steps:\n  a: { agent: dev }\nsession_link: { to: x, when: y, bogus: 1 }\n");
    assert!(ds.iter().any(|d| d.code == "invalid-yaml"), "{ds:?}");
}

#[test]
fn invalid_journal_dir_names_the_key() {
    let ds_for = |v: &str| {
        let v = serde_json::to_string(v).unwrap();
        diags(&[(
            ".armadai/project.yaml",
            &format!("schema_version: 1\nsessions:\n  journal_dir: {v}\n"),
        )])
    };
    let count = |ds: &[Diagnostic]| {
        ds.iter()
            .filter(|d| d.code == "invalid-journal-dir")
            .count()
    };
    for ok in ["../journal", "/var/lot-journal", "lot journal", "a/b"] {
        assert_eq!(count(&ds_for(ok)), 0, "{ok}");
    }
    for bad in ["", "  ", "a\nb", "a\rb", " a", "a ", "\ta"] {
        let ds = ds_for(bad);
        assert_eq!(count(&ds), 1, "{bad:?}");
        let d = err(&ds, "invalid-journal-dir", (3, 3));
        assert_eq!(
            d.message,
            "sessions.journal_dir must name a folder: one line, not empty, no blank at either end"
        );
        assert_eq!(
            d.hint.as_deref(),
            Some("a path relative to the folder that holds .armadai, such as ../lot-journal")
        );
    }
}

fn docs_diags(extra: &str, agent: &str) -> Vec<Diagnostic> {
    let m = format!("schema_version: 1\n{extra}");
    diags(&[
        (".armadai/project.yaml", &m),
        (".armadai/agents/dev.md", agent),
    ])
}

const PLAIN: &str = "---\ndescription: dev\n---\nBody\n";

#[test]
fn docs_block_reads_with_defaults() {
    let read = |t: &str| -> Manifest { armadai_model::yaml::from_str(t).unwrap() };
    let d = read("schema_version: 1\ndocs: {}\n").docs.unwrap();
    assert_eq!((d.dir(), d.exclude.len()), ("docs/team", 0));
    let d = read("schema_version: 1\ndocs: {dir: notes, exclude: [a/**]}\n")
        .docs
        .unwrap();
    assert_eq!(
        (d.dir(), d.exclude.as_slice()),
        ("notes", ["a/**".to_string()].as_slice())
    );
    assert_eq!(read("schema_version: 1\n").docs, None);
}

#[test]
fn docs_runs_reads_back() {
    let read = |t: &str| -> Manifest { armadai_model::yaml::from_str(t).unwrap() };
    let off = read("schema_version: 1\ndocs: {runs: false}\n")
        .docs
        .unwrap();
    assert_eq!((off.runs, off.runs()), (Some(false), false));
    let on = read("schema_version: 1\ndocs: {runs: true}\n")
        .docs
        .unwrap();
    assert_eq!((on.runs, on.runs()), (Some(true), true));
    let absent = read("schema_version: 1\ndocs: {}\n").docs.unwrap();
    assert_eq!((absent.runs, absent.runs()), (None, true));
    // An absent key stays absent in the canonical form.
    let text = armadai_model::yaml::to_string(&absent).unwrap();
    assert_eq!(text.trim(), "{}");
}

#[test]
fn docs_runs_must_be_a_boolean() {
    let ds = docs_diags("docs: {runs: \"no\"}\n", PLAIN);
    let d = only(&ds, "invalid-yaml");
    assert_eq!(
        (d.line, d.column, d.message.as_str()),
        (Some(2), Some(14), "invalid boolean")
    );
}

#[test]
fn an_unknown_docs_key_is_refused() {
    let r: Result<Manifest, _> =
        armadai_model::yaml::from_str("schema_version: 1\ndocs: {dirr: x}\n");
    assert!(r.is_err());
}

#[test]
fn invalid_docs_dir_cases() {
    for bad in [
        "\"\"",
        "\" x\"",
        "\"a\\nb\"",
        "/abs",
        "\"C:x\"",
        "../x",
        "a/../b",
        ".armadai/d",
        ".GIT/d",
        "./.armadai/d",
        "./.git/d",
        "\".\\\\.armadai\\\\d\"",
        ".",
        "./",
        "\".\\\\\"",
        "././",
    ] {
        let ds = docs_diags(&format!("docs: {{dir: {bad}}}\n"), PLAIN);
        let d = only(&ds, "invalid-docs-dir");
        assert_eq!(d.severity, Severity::Error, "{bad}");
        assert_eq!(d.message, DOCS_DIR_RULE, "{bad}");
    }
    for ok in [
        "docs/team",
        "notes",
        "a.b/c",
        ".armadai-docs",
        ".github/docs",
        "docs/./team",
    ] {
        let ds = docs_diags(&format!("docs: {{dir: {ok}}}\n"), PLAIN);
        assert!(
            ds.iter().all(|d| d.code != "invalid-docs-dir"),
            "{ok}: {ds:?}"
        );
    }
}

#[test]
fn invalid_docs_exclude_cases() {
    for (bad, why) in [
        ("\"\"", "it is empty"),
        ("\"/a\"", "it is absolute"),
        ("\"../a\"", "it contains .."),
        ("\"a/../b\"", "it contains .."),
        ("\"[ab].md\"", "only *, ** and ? are wildcards"),
        ("\"{a,b}\"", "only *, ** and ? are wildcards"),
        ("\"a**\"", "** must be a whole path segment"),
        ("\"***\"", "** must be a whole path segment"),
    ] {
        let ds = docs_diags(&format!("docs:\n  exclude: [{bad}]\n"), PLAIN);
        let d = only(&ds, "invalid-docs-exclude");
        let p = bad.trim_matches('"');
        assert_eq!(
            d.message,
            format!("docs.exclude pattern `{p}` is invalid: {why}"),
            "{bad}"
        );
    }
    for ok in [
        "\"*\"",
        "\"**\"",
        "journal/**",
        "old/*.md",
        "old/",
        "\"a?.md\"",
    ] {
        let ds = docs_diags(&format!("docs:\n  exclude: [{ok}]\n"), PLAIN);
        assert!(
            ds.iter().all(|d| d.code != "invalid-docs-exclude"),
            "{ok}: {ds:?}"
        );
    }
}

#[test]
fn docs_without_writer_warns_only_without_a_writer() {
    let w = only(&docs_diags("docs: {}\n", PLAIN), "docs-without-writer");
    assert_eq!(w.severity, Severity::Warning);
    assert_eq!(
        w.message,
        "docs is declared but no agent is marked docs: write, so no agent receives the doc-writing instruction"
    );
    assert_eq!(
        w.hint.as_deref(),
        Some("add docs: write to the agents that write deliverables")
    );
    let writer = "---\ndescription: dev\ndocs: write\n---\nBody\n";
    let ds = docs_diags("docs: {}\n", writer);
    assert!(ds.iter().all(|d| d.code != "docs-without-writer"), "{ds:?}");
    let ds = docs_diags("", PLAIN);
    assert!(ds.iter().all(|d| d.code != "docs-without-writer"), "{ds:?}");
    // a writer that comes from a template counts
    let ds = diags(&[
        (".armadai/project.yaml", "schema_version: 1\ndocs: {}\n"),
        (
            ".armadai/templates/t.md",
            "---\ndescription: d\ndocs: write\n---\n",
        ),
        (".armadai/agents/g.md", "---\nfrom: t\n---\n"),
    ]);
    assert!(ds.iter().all(|d| d.code != "docs-without-writer"), "{ds:?}");
}

#[test]
fn docs_write_reads_and_rewrites() {
    let text = "---\ndescription: d\ndocs: write\n---\nBody\n";
    let dir = project(&[M, (".armadai/agents/a.md", text)]);
    let (p, _) = load_checked(dir.path()).unwrap();
    assert_eq!(p.agents["a"].front.docs, Some(DocsAccess::Write));
    assert_eq!(render_agent("a", &p.agents["a"]), text);
    let ds = diags(&[
        M,
        (
            ".armadai/agents/a.md",
            "---\ndescription: d\ndocs: read\n---\n",
        ),
    ]);
    assert!(has_errors(&ds), "{ds:?}");
}

#[test]
fn a_template_passes_docs_to_its_instance() {
    let dir = project(&[
        M,
        (
            ".armadai/templates/t.md",
            "---\ndescription: d\ndocs: write\n---\n",
        ),
        (".armadai/agents/g.md", "---\nfrom: t\n---\n"),
    ]);
    let (p, _) = load_checked(dir.path()).unwrap();
    assert_eq!(p.agents["g"].front.docs, Some(DocsAccess::Write));
}

#[test]
fn lot_names_moved_to_the_model() {
    assert!(is_valid_lot("Y2.a-b") && is_valid_lot(&"a".repeat(MAX_LOT)));
    assert!(!is_valid_lot("") && !is_valid_lot(&"a".repeat(MAX_LOT + 1)) && !is_valid_lot("a b"));
}

#[test]
fn docs_empty_block_is_rewritten_as_is() {
    let m: Manifest = armadai_model::yaml::from_str("schema_version: 1\ndocs: {}\n").unwrap();
    assert_eq!(render_manifest(&m), "schema_version: 1\ndocs: {}\n");
}

#[test]
fn docs_hints_and_multiline_reason() {
    let d = only(
        &docs_diags("docs: {dir: /abs}\n", PLAIN),
        "invalid-docs-dir",
    );
    assert_eq!(
        d.hint.as_deref(),
        Some("a folder relative to the folder that holds .armadai, such as docs/team")
    );
    let ds = docs_diags("docs:\n  exclude: [\"a\\nb\"]\n", PLAIN);
    let d = only(&ds, "invalid-docs-exclude");
    assert_eq!(
        d.message,
        "docs.exclude pattern `a\nb` is invalid: it spans several lines"
    );
    assert_eq!(
        d.hint.as_deref(),
        Some("a pattern relative to docs.dir, such as journal/** or old/*.md")
    );
}
