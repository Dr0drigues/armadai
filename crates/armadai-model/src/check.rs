//! Semantic layer: symbol table and cross-references.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::TARGETS;
use crate::diag::{
    Diagnostic, Severity, key_end, key_start, line_col, locate, locate_from, locate_key,
    locate_pair,
};
use crate::load::{Kind, Origins, Project, load_project};
use crate::types::Cap;

const MAX_SKILL_DESCRIPTION: usize = 1024;

/// Agents a target provides that a delegation can reach (official docs, read 2026-10-28):
/// a free agent named here is not reported. Claude Code: `code.claude.com/docs/en/sub-agents.md`,
/// "Built-in subagents". OpenCode: `opencode.ai/docs/agents`, "Built-in" (`build` and `plan` are
/// primary agents, not delegation targets).
// The OpenCode adapter's own `BUILTIN_SUBAGENTS` (`compile/opencode.rs`) also lists `scout`,
// which the docs do not name: keep the two in step when the docs settle it.
const BUILTIN_SUBAGENTS: [(&str, &[&str]); 2] = [
    (
        "claude",
        &[
            "Explore",
            "Plan",
            "general-purpose",
            "claude",
            "statusline-setup",
            "claude-code-guide",
        ],
    ),
    ("opencode", &["general", "explore"]),
];

/// Names of the built-in commands and skills of the targets, sorted. Sources: Claude Code
/// `code.claude.com/docs/en/commands.md` (read on 2026-10-21); OpenCode
/// `packages/web/src/content/docs/tui.mdx` at commit 681156c8.
pub const BUILTIN_COMMANDS: &[&str] = &[
    "add-dir",
    "adddir",
    "advisor",
    "agents",
    "allowed-tools",
    "android",
    "app",
    "artifacts",
    "autocompact",
    "autofix-pr",
    "background",
    "bashes",
    "batch",
    "bg",
    "branch",
    "btw",
    "bug",
    "cd",
    "checkpoint",
    "checkup",
    "chrome",
    "claude-api",
    "claude-in-chrome",
    "clear",
    "code-review",
    "color",
    "compact",
    "config",
    "connect",
    "context",
    "continue",
    "copy",
    "cost",
    "debug",
    "deep-research",
    "design",
    "desktop",
    "details",
    "diff",
    "doctor",
    "editor",
    "effort",
    "exit",
    "export",
    "extra-usage",
    "fast",
    "feedback",
    "fewer-permission-prompts",
    "focus",
    "fork",
    "goal",
    "heapdump",
    "help",
    "hooks",
    "ide",
    "import",
    "init",
    "insights",
    "install-github-app",
    "install-slack-app",
    "ios",
    "keybindings",
    "list-agents",
    "login",
    "logout",
    "loop",
    "mcp",
    "memory",
    "mobile",
    "model",
    "models",
    "new",
    "output-style",
    "passes",
    "peers",
    "permissions",
    "plan",
    "plugin",
    "powerup",
    "pr-comments",
    "privacy-settings",
    "proactive",
    "q",
    "quit",
    "radio",
    "rate-limit-options",
    "rc",
    "recap",
    "redo",
    "release-notes",
    "reload-plugins",
    "reload-skills",
    "remote-control",
    "remote-env",
    "rename",
    "reset",
    "resume",
    "review",
    "rewind",
    "routines",
    "run",
    "sandbox",
    "schedule",
    "scroll-speed",
    "security-review",
    "sessions",
    "settings",
    "setup-bedrock",
    "setup-vertex",
    "share",
    "simplify",
    "skill-doctor",
    "skills",
    "stats",
    "status",
    "statusline",
    "stickers",
    "stop",
    "subtask",
    "summarize",
    "tasks",
    "team-onboarding",
    "teleport",
    "terminal-setup",
    "theme",
    "themes",
    "thinking",
    "tp",
    "tui",
    "ultraplan",
    "ultrareview",
    "undo",
    "update-config",
    "upgrade",
    "usage",
    "usage-credits",
    "verify",
    "vim",
    "voice",
    "web-setup",
    "workflows",
];

pub fn has_errors(ds: &[Diagnostic]) -> bool {
    ds.iter().any(|d| d.severity == Severity::Error)
}

/// Loader diagnostics plus, when a project could be loaded, the semantic ones.
pub fn validate(root: &Path) -> Vec<Diagnostic> {
    checked(root).2
}

fn checked(root: &Path) -> (Option<Project>, Origins, Vec<Diagnostic>) {
    let loaded = load_project(root);
    let mut ds = loaded.diagnostics;
    if let Some(p) = &loaded.project {
        ds.extend(check(p, &loaded.origins));
    }
    (loaded.project, loaded.origins, ds)
}

/// The project at `root`, or every diagnostic when at least one is an error
/// (warnings alone do not refuse).
pub fn load_checked(root: &Path) -> Result<(Project, Origins), Vec<Diagnostic>> {
    match checked(root) {
        (Some(p), origins, ds) if !has_errors(&ds) => Ok((p, origins)),
        (_, _, ds) => Err(ds),
    }
}

/// `[a-z0-9][a-z0-9-]{0,63}`
pub fn is_valid_id(id: &str) -> bool {
    let mut cs = id.chars();
    id.len() <= 64
        && cs
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && cs.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Optimal string alignment distance (a swap of two letters costs 1).
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let sub = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + sub);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

/// First words of a `Bash` rule that run whatever they are given: any command through them is let
/// through. Compared after `first_word` (base name, lowercase, no version suffix). Incomplete by
/// construction (`make`, `npm run`, `cargo run`, `git` are not listed): a warning, not a boundary
/// (D16).
const BROAD_RUNNERS: &[&str] = &[
    "python", "node", "ruby", "perl", "sh", "bash", "zsh", "env", "xargs", "eval", "exec", "sudo",
    "npx", "timeout", "nice", "nohup",
];
/// Copy and move tools: broad only with a `*` in the rule.
const BROAD_WHEN_GLOB: &[&str] = &["cp", "mv", "rsync", "ln", "tar"];

/// The program a specifier runs, as spelled in many ways: a trailing legacy `:*` removed, leading
/// `VAR=val` words skipped, the base name of a path, lowercase, without a `[0-9.]+` version suffix
/// (`FOO=1 /usr/bin/Python3.12 x` -> `python`).
fn first_word(spec: &str) -> String {
    let spec = spec.strip_suffix(":*").unwrap_or(spec);
    let is_assignment = |w: &str| {
        w.split_once('=').is_some_and(|(k, _)| {
            k.chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    };
    let word = spec
        .split_whitespace()
        .find(|w| !is_assignment(w))
        .unwrap_or("");
    let base = word.rsplit('/').next().unwrap_or("").to_lowercase();
    // `python3.13t` (free-threaded): a `t` right after a digit belongs to the version
    let base = match base.strip_suffix('t') {
        Some(b) if b.ends_with(|c: char| c.is_ascii_digit()) => b,
        _ => &base,
    };
    base.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.')
        .to_string()
}

/// A `Bash` rule that lets through far more than one command, judged on its text alone.
fn is_broad_bash_rule(rule: &str) -> bool {
    let Some(spec) = rule.strip_prefix("Bash(").and_then(|r| r.strip_suffix(')')) else {
        return false;
    };
    let first = first_word(spec);
    spec.starts_with('*')
        || BROAD_RUNNERS.contains(&first.as_str())
        || (BROAD_WHEN_GLOB.contains(&first.as_str()) && spec.contains('*'))
}

/// The steps a flow starts from: `start` when the flow declares it. Otherwise a
/// heuristic: a candidate is a step no unconditional link
/// (`when` absent or `done`) leads to: a conditional link (`when: rejected`,
/// `when: failed`) and `on_failure` never make a step a non-entry by themselves.
/// Among the candidates, one another candidate reaches (by any edge) without being
/// reached back is not an entry: `ship`, reached from `write` only `when:
/// approved`, is where a review loop ends, not where it starts.
/// Links naming an unknown step are ignored (reported elsewhere).
pub fn entry_steps(flow: &crate::load::Flow) -> Vec<String> {
    // a declared start is the entry, and the only one (an unknown one: none)
    if let Some(s) = &flow.start {
        return flow
            .steps
            .contains_key(s)
            .then(|| s.clone())
            .into_iter()
            .collect();
    }
    let known = |l: &&crate::types::Link| {
        flow.steps.contains_key(&l.from) && flow.steps.contains_key(&l.to)
    };
    let into: BTreeSet<&str> = (flow.links.iter().filter(known))
        .filter(|l| l.when.as_deref().is_none_or(|w| w == "done"))
        .map(|l| l.to.as_str())
        .collect();
    let edges: Vec<(&str, &str)> = (flow.links.iter().filter(known))
        .map(|l| (l.from.as_str(), l.to.as_str()))
        .chain(flow.steps.iter().filter_map(|(sid, s)| {
            (s.on_failure.as_deref())
                .filter(|t| flow.steps.contains_key(*t))
                .map(|t| (sid.as_str(), t))
        }))
        .collect();
    let reach = |from: &str| -> BTreeSet<&str> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![from];
        while let Some(s) = todo.pop() {
            for (_, to) in edges.iter().filter(|(f, _)| *f == s) {
                if seen.insert(*to) {
                    todo.push(to);
                }
            }
        }
        seen
    };
    let candidates: Vec<&str> = (flow.steps.keys().map(String::as_str))
        .filter(|s| !into.contains(s))
        .collect();
    let reached: BTreeMap<&str, BTreeSet<&str>> =
        candidates.iter().map(|c| (*c, reach(c))).collect();
    (candidates.iter())
        .filter(|c| {
            !candidates
                .iter()
                .any(|d| d != *c && reached[d].contains(*c) && !reached[*c].contains(d))
        })
        .map(|c| c.to_string())
        .collect()
}

/// "did you mean" when an id is within edit distance 2, else the known ids.
pub(crate) fn hint_for(token: &str, known: &BTreeSet<&str>) -> Option<String> {
    // closest id (ties: alphabetical, the set is sorted), within a bound that grows with length
    let bound = (token.chars().count() / 3).max(1);
    let best = known
        .iter()
        .map(|k| (edit_distance(token, k), *k))
        .min_by_key(|(d, _)| *d);
    if let Some((_, near)) = best.filter(|(d, _)| *d <= bound) {
        return Some(format!("did you mean `{near}`?"));
    }
    if known.is_empty() {
        return None;
    }
    Some(format!(
        "known: {}",
        known.iter().copied().collect::<Vec<_>>().join(", ")
    ))
}

struct Out<'a> {
    origins: &'a Origins,
    ds: Vec<Diagnostic>,
}

impl<'a> Out<'a> {
    /// Emit a diagnostic of `kind`/`id`, positioned on the first whole-word `token`
    /// (`key` = locate it as a mapping key instead).
    fn emit(
        &mut self,
        (kind, id): (Kind, &str),
        severity: Severity,
        code: &'static str,
        token: Option<(&str, bool)>,
        message: String,
        hint: Option<String>,
    ) {
        // A diagnostic without a known origin is kept, just without a position.
        let origin = self.origins.files.get(&(kind, id.to_string()));
        let pos = match (origin, token) {
            (Some((_, text)), Some((t, false))) => locate(text, t),
            (Some((_, text)), Some((t, true))) => locate_key(text, t),
            _ => (None, None),
        };
        self.emit_pos((kind, id), severity, code, pos, message, hint);
    }

    /// (line, column) of byte `at` of `body`, when `body` is the end of the file of `kind`/`id`.
    fn body_pos(
        &self,
        (kind, id): (Kind, &str),
        body: &str,
        at: usize,
    ) -> (Option<usize>, Option<usize>) {
        let Some((_, text)) = self.origins.files.get(&(kind, id.to_string())) else {
            return (None, None);
        };
        let start = text.len().checked_sub(body.len());
        let Some(start) = start.filter(|&s| text.get(s..) == Some(body)) else {
            return (None, None);
        };
        let before = &text[..start + at];
        let line = before.matches('\n').count() + 1;
        let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        (Some(line), Some(col))
    }

    /// Emit a diagnostic of `kind`/`id` at a known position.
    fn emit_pos(
        &mut self,
        (kind, id): (Kind, &str),
        severity: Severity,
        code: &'static str,
        (line, column): (Option<usize>, Option<usize>),
        message: String,
        hint: Option<String>,
    ) {
        let origin = self.origins.files.get(&(kind, id.to_string()));
        let file = origin.map_or_else(|| PathBuf::from(id), |(f, _)| f.clone());
        // a template error is met once per instance: report it once
        let seen = |d: &Diagnostic| {
            (d.code, &d.file, d.line, d.column, &d.message) == (code, &file, line, column, &message)
        };
        if kind == Kind::Template && self.ds.iter().any(seen) {
            return;
        }
        self.ds.push(Diagnostic {
            severity,
            code,
            file,
            path: String::new(),
            line,
            column,
            message,
            hint,
        });
    }

    fn set_last_path(&mut self, path: String) {
        if let Some(d) = self.ds.last_mut() {
            d.path = path;
        }
    }

    fn err(
        &mut self,
        at: (Kind, &str),
        code: &'static str,
        token: Option<(&str, bool)>,
        message: String,
        hint: Option<String>,
    ) {
        self.emit(at, Severity::Error, code, token, message, hint);
    }

    fn unknown_ref(
        &mut self,
        at: (Kind, &str),
        code: &'static str,
        what: &str,
        token: &str,
        known: &BTreeSet<&str>,
    ) {
        self.err(
            at,
            code,
            Some((token, false)),
            format!("unknown {what} `{token}`"),
            hint_for(token, known),
        );
    }

    /// Like [`Out::unknown_ref`], at a known position.
    fn unknown_ref_at(
        &mut self,
        at: (Kind, &str),
        code: &'static str,
        what: &str,
        token: &str,
        known: &BTreeSet<&str>,
        pos: (Option<usize>, Option<usize>),
    ) {
        self.emit_pos(
            at,
            Severity::Error,
            code,
            pos,
            format!("unknown {what} `{token}`"),
            hint_for(token, known),
        );
    }

    /// Text of the file of `kind`/`id`, when known.
    fn text(&self, (kind, id): (Kind, &str)) -> Option<&'a str> {
        let origins: &'a Origins = self.origins;
        origins
            .files
            .get(&(kind, id.to_string()))
            .map(|(_, t)| t.as_str())
    }

    /// Position of the `n`-th `key: value` pair of the `links:` list of the flow `at`.
    fn link_pos(
        &self,
        at: (Kind, &str),
        key: &str,
        value: &str,
        n: usize,
    ) -> (Option<usize>, Option<usize>) {
        let Some(text) = self.text(at) else {
            return (None, None);
        };
        key_end(text, "links").map_or((None, None), |from| locate_pair(text, from, key, value, n))
    }

    fn native_keys<'k>(&mut self, at: (Kind, &str), keys: impl Iterator<Item = &'k String>) {
        for k in keys.filter(|k| !TARGETS.contains(&k.as_str())) {
            self.unknown_target(at, k);
        }
    }

    fn unknown_target(&mut self, at: (Kind, &str), t: &str) {
        self.err(
            at,
            "unknown-target",
            Some((t, false)),
            format!("unknown target `{t}`"),
            Some(format!("supported: {}", TARGETS.join(", "))),
        );
    }
}

/// A folder `link` or the panel may use: relative, inside the project, never the root,
/// never `.armadai/` nor `.git/` (any case: a case-insensitive file system aliases them).
fn bad_folder(out: &str) -> bool {
    use std::path::Component;
    let p = Path::new(out);
    let first = p.components().next();
    p.is_absolute()
        || p.components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        || p.components().all(|c| matches!(c, Component::CurDir))
        || first.is_some_and(|c| {
            c.as_os_str().eq_ignore_ascii_case(".armadai")
                || c.as_os_str().eq_ignore_ascii_case(".git")
        })
}

/// `policy.grants`: ids, non-empty `allow`, resolvable `until`, no rule that a native
/// `deny` already names (a grant never lifts a `deny`).
fn check_grants(o: &mut Out, project: &Project) {
    let man = (Kind::Manifest, "project");
    let denied: Vec<&str> = project
        .manifest
        .native
        .get("claude")
        .and_then(|c| c.get("permissions")?.get("deny")?.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    // every `<flow>/<step>`, and who holds each bare step
    let mut qualified = BTreeSet::new();
    let mut holders: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (fid, f) in &project.flows {
        for sid in f.steps.keys() {
            qualified.insert(format!("{fid}/{sid}"));
            holders.entry(sid).or_default().push(fid);
        }
    }
    for (name, g) in &project.manifest.policy.grants {
        if !is_valid_id(name) {
            o.err(
                man,
                "bad-id",
                Some((name, true)),
                format!("grant id `{name}` is not a valid id"),
                Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
            );
        }
        if g.allow.is_empty() {
            o.err(
                man,
                "grant-empty-allow",
                Some((name, true)),
                format!("grant `{name}` allows nothing"),
                Some("list at least one native rule in `allow`, e.g. `Bash(git push *)`".into()),
            );
        }
        // an empty rule would become an empty `if`/matcher of a hook
        for _ in g.allow.iter().filter(|r| r.trim().is_empty()) {
            o.err(
                man,
                "grant-empty-allow",
                Some((name, true)),
                format!("grant `{name}` has an empty rule in `allow`"),
                Some("write a native rule such as `Bash(git push *)`, or remove the entry".into()),
            );
        }
        for rule in g.allow.iter().filter(|r| denied.contains(&r.as_str())) {
            o.err(
                man,
                "grant-over-deny",
                Some((rule, false)),
                format!(
                    "grant `{name}` allows `{rule}`, which `native.claude.permissions.deny` denies"
                ),
                Some("a grant never lifts a `deny`: drop the rule from one of them".into()),
            );
        }
        // only a `Bash` rule is answered by the hook: the request of a file tool carries
        // a path that a rule must be anchored and resolved against, which a hook does not
        for rule in g.allow.iter().filter(|r| {
            // `Bash(<pattern>)` exactly: a bare `Bash` or ` Bash(x)` is never granted either
            !r.trim().is_empty() && !(r.starts_with("Bash(") && r.ends_with(')'))
        }) {
            o.emit(
                man,
                Severity::Warning,
                "grant-unsupported-rule",
                Some((rule, false)),
                format!("grant `{name}` lists `{rule}`, and a level answers `Bash` rules only"),
                Some(
                    "the rule is never granted: write a `Bash(...)` rule, or put it in \
                     native.claude.permissions.allow"
                        .into(),
                ),
            );
        }
        for rule in g.allow.iter().filter(|r| is_broad_bash_rule(r)) {
            o.emit(
                man,
                Severity::Warning,
                "grant-broad-rule",
                Some((rule, false)),
                format!(
                    "grant `{name}` rule `{rule}` is broad: it lets through any command it \
                     matches"
                ),
                Some(
                    "a grant is a convenience, not a boundary; name the exact command, such as \
                     `Bash(python3 scripts/release.py)`"
                        .into(),
                ),
            );
        }
        let Some(until) = g.until.as_deref() else {
            continue;
        };
        if until.contains('/') {
            if !qualified.contains(until) {
                let known: BTreeSet<&str> = qualified.iter().map(String::as_str).collect();
                o.unknown_ref(man, "unknown-step", "step", until, &known);
            }
        } else {
            match holders.get(until).map_or(0, Vec::len) {
                0 => {
                    let known: BTreeSet<&str> = holders.keys().copied().collect();
                    o.unknown_ref(man, "unknown-step", "step", until, &known);
                }
                1 => {}
                _ => o.err(
                    man,
                    "grant-ambiguous-until",
                    Some((until, false)),
                    format!(
                        "`until: {until}` of grant `{name}` is a step of several flows ({})",
                        holders[until].join(", ")
                    ),
                    Some(format!("write `<flow>/{until}`")),
                ),
            }
        }
    }
}

/// The text of `invalid-journal-dir`, also the refusal of `armadai journal`.
pub const JOURNAL_DIR_RULE: &str =
    "sessions.journal_dir must name a folder: one line, not empty, no blank at either end";

/// Whether `sessions.journal_dir` can name a folder: one line, not empty, no blank at either end.
pub fn is_valid_journal_dir(d: &str) -> bool {
    !(d.is_empty() || d.contains(['\n', '\r']) || d.trim() != d)
}

/// The text of `invalid-docs-dir`.
pub const DOCS_DIR_RULE: &str =
    "docs.dir must be a relative path on one line, without .., outside .armadai/ and .git/";

/// Longest `lot` accepted, in characters.
pub const MAX_LOT: usize = 40;

/// A lot is a free name: 1 to `MAX_LOT` ASCII letters (either case), digits, `.` or `-`.
/// `Y2` and `y2` are two lots (no normalization).
pub fn is_valid_lot(l: &str) -> bool {
    (1..=MAX_LOT).contains(&l.len())
        && l.chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-".contains(c))
}

/// A drive prefix such as `C:`.
fn has_drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

fn is_absolute(p: &str) -> bool {
    p.starts_with(['/', '\\']) || has_drive(p)
}

/// Whether `docs.dir` can name a folder: relative, one line, no blank at either end, no `..`
/// segment, at least one real segment (`.` and empty segments do not count: `.`, `./` name
/// nothing), and not inside `.armadai/` or `.git/` (first real segment, any case).
pub fn is_valid_docs_dir(d: &str) -> bool {
    let mut real = d.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".");
    !(d.is_empty()
        || d.contains(['\n', '\r'])
        || d.trim() != d
        || is_absolute(d)
        || d.split(['/', '\\']).any(|s| s == "..")
        || real
            .next()
            .is_none_or(|f| f.eq_ignore_ascii_case(".armadai") || f.eq_ignore_ascii_case(".git")))
}

/// Why a `docs.exclude` pattern is refused (`None`: valid). Wildcards: `*`, `**` (a whole
/// path segment) and `?`.
pub fn docs_exclude_problem(p: &str) -> Option<&'static str> {
    if p.is_empty() {
        Some("it is empty")
    } else if p.contains(['\n', '\r']) {
        Some("it spans several lines")
    } else if is_absolute(p) {
        Some("it is absolute")
    } else if p.split(['/', '\\']).any(|s| s == "..") {
        Some("it contains ..")
    } else if p.contains(['[', ']', '{', '}']) {
        Some("only *, ** and ? are wildcards")
    } else if p.split('/').any(|s| s.contains("**") && s != "**") {
        Some("** must be a whole path segment")
    } else {
        None
    }
}

pub fn check(project: &Project, origins: &Origins) -> Vec<Diagnostic> {
    let mut o = Out {
        origins,
        ds: Vec::new(),
    };
    let agents: BTreeSet<&str> = project.agents.keys().map(String::as_str).collect();
    let skills: BTreeSet<&str> = project.skills.keys().map(String::as_str).collect();

    for (kind, ids) in [
        (Kind::Agent, project.agents.keys().collect::<Vec<_>>()),
        (Kind::Skill, project.skills.keys().collect()),
        (Kind::Flow, project.flows.keys().collect()),
        (Kind::Automation, project.automations.keys().collect()),
        (Kind::Command, project.commands.keys().collect()),
    ] {
        for id in ids.into_iter().filter(|id| !is_valid_id(id)) {
            o.err(
                (kind, id),
                "bad-id",
                None,
                format!("`{id}` is not a valid id"),
                Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
            );
        }
    }

    // manifest
    let m = &project.manifest;
    let man = (Kind::Manifest, "project");
    for t in m.targets.iter().filter(|t| !TARGETS.contains(&t.as_str())) {
        o.unknown_target(man, t);
    }
    // an output is written and unlinked by link: inside the project, never into its
    // sources (`.armadai/`) nor `.git/`, never the project root itself
    for out in m.outputs.values() {
        let bad = bad_folder(out);
        if bad {
            o.err(
                man,
                "bad-output",
                Some((out, false)),
                format!("output `{out}` must be a folder inside the project, outside `.armadai/` and `.git/`"),
                Some("use a relative path such as `.claude` or `tools/claude`; `--output` can point elsewhere for one run".into()),
            );
        }
    }
    for t in m.outputs.keys().filter(|t| !TARGETS.contains(&t.as_str())) {
        o.unknown_target(man, t);
    }
    if let Some(d) = &m.sessions.journal_dir
        && !is_valid_journal_dir(d)
    {
        o.err(
            man,
            "invalid-journal-dir",
            Some(("journal_dir", true)),
            JOURNAL_DIR_RULE.into(),
            Some(
                "a path relative to the folder that holds .armadai, such as ../lot-journal".into(),
            ),
        );
    }
    if let Some(docs) = &m.docs {
        if let Some(d) = &docs.dir
            && !is_valid_docs_dir(d)
        {
            o.err(
                man,
                "invalid-docs-dir",
                Some(("dir", true)),
                DOCS_DIR_RULE.into(),
                Some(
                    "a folder relative to the folder that holds .armadai, such as docs/team".into(),
                ),
            );
        }
        for p in &docs.exclude {
            if let Some(why) = docs_exclude_problem(p) {
                o.err(
                    man,
                    "invalid-docs-exclude",
                    Some((p, false)),
                    format!("docs.exclude pattern `{p}` is invalid: {why}"),
                    Some("a pattern relative to docs.dir, such as journal/** or old/*.md".into()),
                );
            }
        }
        if !project.agents.values().any(|a| a.front.docs.is_some()) {
            o.emit(
                man,
                Severity::Warning,
                "docs-without-writer",
                Some(("docs", true)),
                "docs is declared but no agent is marked docs: write, so no agent receives the doc-writing instruction".into(),
                Some("add docs: write to the agents that write deliverables".into()),
            );
        }
    }
    if let Some(p) = &m.pack {
        // positioned inside the `pack:` block, so a top-level `name:` is not matched
        let at = |o: &Out, key: &str| {
            o.text(man).map_or((None, None), |t| {
                key_end(t, "pack").map_or((None, None), |from| {
                    key_start(t, from, key).map_or((None, None), |i| line_col(t, i))
                })
            })
        };
        if !is_valid_id(&p.name) {
            let pos = at(&o, "name");
            o.emit_pos(
                man,
                Severity::Error,
                "bad-id",
                pos,
                format!("`{}` is not a valid id", p.name),
                Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
            );
        }
        for (key, value, code, hint) in [
            (
                "source",
                &p.source,
                "pack-empty-source",
                "the URL of the pack's source, as in registries.yaml",
            ),
            (
                "version",
                &p.version,
                "pack-empty-version",
                "latest, a version such as 1.2.3, or a range such as ^1.3",
            ),
        ] {
            if value.trim().is_empty() {
                let pos = at(&o, key);
                o.emit_pos(
                    man,
                    Severity::Error,
                    code,
                    pos,
                    format!("`pack.{key}` is empty"),
                    Some(hint.into()),
                );
            }
        }
    }
    for (i, p) in m.standards.iter().enumerate() {
        // positioned on the i-th `key:` after `standards:` (every entry has all three keys)
        let at = |o: &Out, key: &str| {
            o.text(man)
                .and_then(|t| nth_key_after(t, "standards", key, i))
                .map_or((None, None), |(t, idx)| line_col(t, idx))
        };
        if !is_valid_id(&p.name) {
            let pos = at(&o, "name");
            o.emit_pos(
                man,
                Severity::Error,
                "bad-id",
                pos,
                format!("`{}` is not a valid id", p.name),
                Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
            );
            o.set_last_path(format!("standards[{i}].name"));
        }
        for (key, value, code, hint) in [
            (
                "source",
                &p.source,
                "standards-empty-source",
                "the URL of the pack's source, as in registries.yaml",
            ),
            (
                "version",
                &p.version,
                "standards-empty-version",
                "latest, a version such as 1.2.3, or a range such as ^1.3",
            ),
        ] {
            if value.trim().is_empty() {
                let pos = at(&o, key);
                o.emit_pos(
                    man,
                    Severity::Error,
                    code,
                    pos,
                    format!("`standards[{i}].{key}` is empty"),
                    Some(hint.into()),
                );
                o.set_last_path(format!("standards[{i}].{key}"));
            }
        }
    }
    for (present, key) in [(m.ui, "ui"), (m.herdr, "herdr")] {
        if present {
            o.emit(
                man,
                Severity::Warning,
                if key == "ui" {
                    "ignored-ui-key"
                } else {
                    "ignored-herdr-key"
                },
                Some((key, true)),
                format!(
                    "{key}: this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml"
                ),
                None,
            );
        }
    }
    check_grants(&mut o, project);
    o.native_keys(man, m.native.keys());
    for a in m
        .coordinator
        .iter()
        .filter(|a| !agents.contains(a.as_str()))
    {
        o.unknown_ref(man, "unknown-agent", "agent", a, &agents);
    }
    // a free agent may be one the target provides itself (Claude Code's `Explore`, ...)
    let declared: Vec<&str> = if m.targets.is_empty() {
        vec!["claude"]
    } else {
        m.targets.iter().map(String::as_str).collect()
    };
    let provided: Vec<(&str, &[&str])> = BUILTIN_SUBAGENTS
        .iter()
        .copied()
        .filter(|(t, _)| declared.contains(t))
        .collect();
    for a in (m.policy.free_agents.iter()).filter(|a| {
        !agents.contains(a.as_str()) && !provided.iter().any(|(_, l)| l.contains(&a.as_str()))
    }) {
        let hint = hint_for(a, &agents)
            .filter(|h| h.starts_with("did you mean"))
            .unwrap_or_else(|| {
                let lists: Vec<String> = provided
                    .iter()
                    .map(|(t, l)| format!("{t}: {}", l.join(", ")))
                    .collect();
                if lists.is_empty() {
                    "nor a built-in agent of a declared target".into()
                } else {
                    format!(
                        "nor a built-in agent of a declared target ({})",
                        lists.join("; ")
                    )
                }
            });
        let pos = o.text(man).map_or((None, None), |t| {
            key_end(t, "free_agents").map_or((None, None), |from| locate_from(t, from, a))
        });
        o.emit_pos(
            man,
            Severity::Warning,
            "unknown-free-agent",
            pos,
            format!("free agent `{a}` is not an agent of this project"),
            Some(hint),
        );
    }

    for id in project
        .templates
        .keys()
        .filter(|id| agents.contains(id.as_str()))
    {
        o.err(
            (Kind::Template, id),
            "template-agent-collision",
            None,
            format!("template `{id}` has the same id as agent `{id}`"),
            Some("rename the template or the agent".into()),
        );
    }

    // agents
    for (id, a) in &project.agents {
        // an instance's key it does not set itself comes from (and is reported on) its template
        let at = |key: &str| match &a.instance {
            Some(i) if !i.front.contains_key(key) => (Kind::Template, i.from.as_str()),
            _ => (Kind::Agent, id.as_str()),
        };
        if a.front.description.trim().is_empty() {
            o.err(
                at("description"),
                "empty-description",
                Some(("description", true)),
                "agent description is empty".into(),
                None,
            );
        }
        if let Some(t) = a.front.temperature.filter(|t| !t.is_finite()) {
            o.err(
                at("temperature"),
                "invalid-temperature",
                Some(("temperature", true)),
                format!("temperature must be a finite number, got {t}"),
                None,
            );
        }
        if let (Some(j), Some(Cap::Deny)) = (a.front.journal, a.front.capabilities.shell) {
            o.emit(
                at("journal"),
                Severity::Warning,
                "journal-without-shell",
                Some(("journal", true)),
                format!(
                    "agent `{id}` declares journal: {} but shell: deny, so it cannot run \
                     armadai journal",
                    j.as_str()
                ),
                Some("allow shell (ask or allow), or drop journal".into()),
            );
        }
        for s in a
            .front
            .skills
            .iter()
            .filter(|s| !skills.contains(s.as_str()))
        {
            o.unknown_ref(at("skills"), "unknown-skill", "skill", s, &skills);
        }
        for s in a.front.slots.iter().filter(|s| !is_valid_id(s)) {
            o.err(
                at("slots"),
                "bad-id",
                Some((s, false)),
                format!("slot name `{s}` is not a valid id"),
                Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
            );
        }
        o.native_keys(at("native"), a.front.native.keys());
    }

    // skills
    for (id, s) in &project.skills {
        let at = (Kind::Skill, id.as_str());
        if let Some(n) = s.front.name.as_deref().filter(|n| n != id) {
            o.err(
                at,
                "skill-name-mismatch",
                Some((n, false)),
                format!("skill name `{n}` differs from its folder `{id}`"),
                Some(format!("use `name: {id}`")),
            );
        }
        match s.front.description.as_deref() {
            None => o.err(
                at,
                "skill-missing-description",
                None,
                "skill has no description".into(),
                None,
            ),
            Some(d) if d.trim().is_empty() => o.err(
                at,
                "skill-missing-description",
                Some(("description", true)),
                "skill description is empty".into(),
                None,
            ),
            Some(d) if d.chars().count() > MAX_SKILL_DESCRIPTION => o.err(
                at,
                "skill-description-too-long",
                Some(("description", true)),
                format!(
                    "skill description has {} characters (max {MAX_SKILL_DESCRIPTION})",
                    d.chars().count()
                ),
                None,
            ),
            Some(_) => {}
        }
        let slot_key = Some(("armadai-slot", true));
        let slots = crate::slots::filled_by(s);
        if slots == [""] {
            o.err(
                at,
                "bad-slot",
                slot_key,
                "`armadai-slot` is empty".into(),
                Some(
                    "name the slots this skill fills, such as `armadai-slot: code-standards`"
                        .into(),
                ),
            );
        } else {
            if slots.contains(&"") {
                o.err(
                    at,
                    "bad-slot",
                    slot_key,
                    "`armadai-slot` has an empty slot name (two commas in a row, or a comma at an end)".into(),
                    Some("separate slot names with single commas, such as `armadai-slot: code-standards, security`".into()),
                );
            }
            for n in (slots.into_iter()).filter(|n| !n.is_empty() && !is_valid_id(n)) {
                o.err(
                    at,
                    "bad-slot",
                    slot_key,
                    format!("slot name `{n}` in `armadai-slot` is not a valid id"),
                    Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
                );
            }
        }
    }

    // flows
    for (id, f) in &project.flows {
        let at = (Kind::Flow, id.as_str());
        if let Some(l) = &f.session_link {
            if l.to.is_empty() || l.to.contains(['\n', '\r', '`']) || l.to.trim() != l.to {
                o.err(
                    at,
                    "invalid-session-link",
                    Some(("to", true)),
                    format!(
                        "session_link.to `{}` is not a session name: one line, no blank at either end, no backtick",
                        l.to.escape_debug()
                    ),
                    Some("name the session as you start it: claude --name <name>".into()),
                );
            }
            if l.when.trim().is_empty() {
                o.err(
                    at,
                    "invalid-session-link",
                    Some(("when", true)),
                    format!(
                        "session_link.when is empty: say when to write to session `{}`",
                        l.to
                    ),
                    None,
                );
            }
        }
        if f.steps.is_empty() {
            o.err(at, "empty-flow", None, "flow has no step".into(), None);
            continue;
        }
        let steps: BTreeSet<&str> = f.steps.keys().map(String::as_str).collect();
        for (sid, s) in &f.steps {
            if !agents.contains(s.agent.as_str()) {
                o.unknown_ref(at, "unknown-agent", "agent", &s.agent, &agents);
            }
            let mut seen = BTreeSet::new();
            for st in &s.states {
                if matches!(st.as_str(), "done" | "failed") || !seen.insert(st) {
                    o.err(
                        at,
                        "duplicate-step-state",
                        Some((st, false)),
                        format!("state `{st}` of step `{sid}` is built in or repeated"),
                        None,
                    );
                }
            }
            if let Some(t) = s.on_failure.as_deref().filter(|t| !steps.contains(t)) {
                let pos = o.text(at).map_or((None, None), |text| {
                    let from = key_end(text, "steps").and_then(|e| key_start(text, e, sid));
                    from.map_or((None, None), |f| locate_pair(text, f, "on_failure", t, 0))
                });
                o.unknown_ref_at(at, "unknown-step", "step", t, &steps, pos);
            }
            if s.on_failure.as_deref() == Some(sid.as_str()) {
                o.err(
                    at,
                    "self-link",
                    Some(("on_failure", true)),
                    format!("step `{sid}` has itself as `on_failure`"),
                    None,
                );
            }
            if !is_valid_id(sid) {
                o.err(
                    at,
                    "bad-id",
                    Some((sid, false)),
                    format!("step id `{sid}` is not a valid id"),
                    Some("ids match [a-z0-9][a-z0-9-]{0,63}".into()),
                );
            }
        }

        // failure paths: on_failure + links `when: failed`, per source step
        let mut failure: BTreeMap<&str, usize> = BTreeMap::new();
        for (sid, s) in &f.steps {
            if s.on_failure.is_some() {
                *failure.entry(sid).or_default() += 1;
            }
        }
        let mut seen_links = BTreeSet::new();
        for (i, l) in f.links.iter().enumerate() {
            let prior = &f.links[..i];
            let key = (&l.from, &l.to, l.when.as_deref().unwrap_or("done"));
            if !seen_links.insert(key) {
                o.err(
                    at,
                    "duplicate-link",
                    Some((&l.from, false)),
                    format!("link `{}` -> `{}` is declared twice", l.from, l.to),
                    None,
                );
            }
            let ends = [
                (
                    "from",
                    &l.from,
                    prior.iter().filter(|p| p.from == l.from).count(),
                ),
                ("to", &l.to, prior.iter().filter(|p| p.to == l.to).count()),
            ];
            for (key, end, n) in ends {
                if !steps.contains(end.as_str()) {
                    let pos = o.link_pos(at, key, end, n);
                    o.unknown_ref_at(at, "unknown-step", "step", end, &steps, pos);
                }
            }
            if l.from == l.to {
                o.err(
                    at,
                    "self-link",
                    Some((&l.from, false)),
                    format!("step `{}` links to itself", l.from),
                    None,
                );
            }
            if let (Some(w), Some(src)) = (l.when.as_deref(), f.steps.get(&l.from)) {
                if w != "done" && w != "failed" && !src.states.iter().any(|s| s == w) {
                    let known: BTreeSet<&str> = ["done", "failed"]
                        .into_iter()
                        .chain(src.states.iter().map(String::as_str))
                        .collect();
                    let n = prior
                        .iter()
                        .filter(|p| p.when.as_deref() == Some(w))
                        .count();
                    let pos = o.link_pos(at, "when", w, n);
                    o.unknown_ref_at(at, "unknown-state", "state", w, &known, pos);
                }
                if w == "failed" {
                    *failure.entry(&l.from).or_default() += 1;
                }
            }
        }
        for (sid, n) in failure.into_iter().filter(|(_, n)| *n > 1) {
            o.err(
                at,
                "duplicate-failure-path",
                Some((sid, false)),
                format!("step `{sid}` has {n} failure paths (at most one)"),
                Some("keep either `on_failure` or one `when: failed` link".into()),
            );
        }

        // reachability from the entry steps; every edge counts, `on_failure` included
        let mut edges: Vec<(&str, &str)> = f
            .links
            .iter()
            .filter(|l| steps.contains(l.from.as_str()) && steps.contains(l.to.as_str()))
            .map(|l| (l.from.as_str(), l.to.as_str()))
            .collect();
        for (sid, s) in &f.steps {
            if let Some(t) = s.on_failure.as_deref().filter(|t| steps.contains(t)) {
                edges.push((sid, t));
            }
        }
        if let Some(s) = f.start.as_deref().filter(|s| !steps.contains(s)) {
            let pos = o
                .text(at)
                .map_or((None, None), |t| locate_pair(t, 0, "start", s, 0));
            o.unknown_ref_at(at, "unknown-step", "step", s, &steps, pos);
            continue;
        }
        let entry_ids = entry_steps(f);
        let entries: Vec<&str> = entry_ids.iter().map(String::as_str).collect();
        if entries.is_empty() {
            o.emit(
                at,
                Severity::Warning,
                "no-entry-step",
                None,
                "every step has an incoming unconditional link: the flow can never start".into(),
                None,
            );
        } else {
            for e in &entries {
                if f.steps.get(*e).is_some_and(|s| s.optional) {
                    o.err(
                        at,
                        "optional-start-step",
                        Some((e, true)),
                        format!("step `{e}` is optional but the flow starts there"),
                        Some(
                            "a flow must begin with a step that runs; make another step the \
                             start, or drop optional"
                                .into(),
                        ),
                    );
                }
            }
            // an entry the heuristic took although a link leads to it: only a guess
            if f.start.is_none() && entries.iter().any(|e| edges.iter().any(|(_, to)| to == e)) {
                o.emit(
                    at,
                    Severity::Warning,
                    "ambiguous-entry",
                    None,
                    format!(
                        "an entry step has an incoming link: the flow is taken to begin at {}; \
                         declare `start:` to say where the flow begins",
                        entries.join(", ")
                    ),
                    None,
                );
            }
            let mut reached: BTreeSet<&str> = entries.iter().copied().collect();
            let mut todo = entries;
            while let Some(s) = todo.pop() {
                for (_, to) in edges.iter().filter(|(from, _)| *from == s) {
                    if reached.insert(to) {
                        todo.push(to);
                    }
                }
            }
            for s in steps.difference(&reached) {
                o.emit(
                    at,
                    Severity::Warning,
                    "unreachable-step",
                    Some((s, false)),
                    format!("step `{s}` is not reachable from any entry step"),
                    None,
                );
            }
        }
    }

    // automations
    for (id, a) in &project.automations {
        let at = (Kind::Automation, id.as_str());
        if a.run.trim().is_empty() {
            o.err(
                at,
                "empty-command",
                Some(("run", true)),
                "`run` is empty".into(),
                None,
            );
        }
        o.native_keys(at, a.native.keys());
    }

    // commands
    for (id, c) in &project.commands {
        check_command(&mut o, id, c, &skills);
    }
    o.ds
}

/// Tokens of `body` whose meaning differs between the targets: `$<digits>` and
/// `$ARGUMENTS[...]`, each distinct token once with its first byte offset, in order.
fn positional_tokens(body: &str) -> Vec<(usize, &str)> {
    let mut out: Vec<(usize, &str)> = Vec::new();
    for (i, _) in body.match_indices('$') {
        let rest = &body[i + 1..];
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let len = if digits > 0 {
            1 + digits
        } else if let Some(tail) = rest.strip_prefix("ARGUMENTS[") {
            // up to the closing `]` when there is one on the line
            let close = tail
                .find([']', '\n'])
                .filter(|&j| tail[j..].starts_with(']'));
            1 + "ARGUMENTS[".len() + close.map_or(0, |j| j + 1)
        } else {
            continue;
        };
        let t = &body[i..i + len];
        if !out.iter().any(|(_, u)| *u == t) {
            out.push((i, t));
        }
    }
    out
}

fn check_command(o: &mut Out, id: &str, c: &crate::load::Command, skills: &BTreeSet<&str>) {
    let at = (Kind::Command, id);
    if c.front.description.trim().is_empty() {
        o.err(
            at,
            "command-empty-description",
            Some(("description", true)),
            "command description is empty".into(),
            None,
        );
    }
    if c.front
        .argument_hint
        .as_deref()
        .is_some_and(|h| h.trim().is_empty())
    {
        o.err(
            at,
            "command-empty-argument-hint",
            Some(("argument_hint", true)),
            "command `argument_hint` is empty".into(),
            Some("remove it, or describe the expected input, such as `<idea>`".into()),
        );
    }
    if c.body.trim().is_empty() {
        o.err(
            at,
            "command-empty-body",
            None,
            "command body is empty".into(),
            Some("write the text the command sends, citing `$ARGUMENTS`".into()),
        );
    }
    for (i, t) in positional_tokens(&c.body) {
        let message = match t.strip_prefix("$ARGUMENTS[") {
            Some(rest) => format!(
                "`{t}` means something else in each target: Claude Code reads the argument \
                 at index {}, OpenCode replaces `$ARGUMENTS` with the whole input and keeps `[{rest}`",
                rest.trim_end_matches(']')
            ),
            None => format!(
                "`{t}` would be replaced by both Claude Code and OpenCode \
                 (`$<digit>` is a positional argument, indexed from 0 in one and from 1 in the other)"
            ),
        };
        let pos = o.body_pos(at, &c.body, i);
        o.emit_pos(
            at,
            Severity::Error,
            "command-positional-argument",
            pos,
            message,
            Some("only `$ARGUMENTS` is portable: rephrase the text (an amount: `5 USD`)".into()),
        );
    }
    let shell_hint =
        || Some("remove it: ArmadAI never compiles shell execution at command time".into());
    if let Some(i) = c.body.find("!`") {
        let pos = o.body_pos(at, &c.body, i);
        o.emit_pos(
            at,
            Severity::Error,
            "command-shell-expansion",
            pos,
            "`!` before a backtick runs a shell command when the command is typed".into(),
            shell_hint(),
        );
    }
    // byte offset of the first line opening a ```! block
    let block = (c.body.split_inclusive('\n'))
        .scan(0, |off, l| {
            let start = *off + l.len() - l.trim_start().len();
            *off += l.len();
            Some(start)
        })
        .find(|&i| c.body[i..].starts_with("```!"));
    if let Some(i) = block {
        let pos = o.body_pos(at, &c.body, i);
        o.emit_pos(
            at,
            Severity::Error,
            "command-shell-expansion",
            pos,
            "a line starting with ```! runs a shell block when the command is typed".into(),
            shell_hint(),
        );
    }
    // `${CLAUDE_SESSION_ID}`, `${CLAUDE_SKILL_DIR}`… (Claude Code skills doc, read on
    // 2026-10-22): substituted by Claude Code, literal text under OpenCode
    let mut seen = Vec::new();
    for (i, _) in c.body.match_indices("${CLAUDE_") {
        let rest = &c.body[i + 2..];
        let name = rest.len()
            - rest
                .trim_start_matches(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')
                .len();
        let end = i + 2 + name + usize::from(rest[name..].starts_with('}'));
        let token = &c.body[i..end];
        if seen.contains(&token) {
            continue;
        }
        seen.push(token);
        let pos = o.body_pos(at, &c.body, i);
        o.emit_pos(
            at,
            Severity::Error,
            "command-target-variable",
            pos,
            format!("`{token}` is replaced by Claude Code only: OpenCode would send it as is"),
            Some("only `$ARGUMENTS` is portable: remove it, or put it in a native file".into()),
        );
    }
    if skills.contains(id) {
        o.err(
            at,
            "command-shadows-skill",
            None,
            format!("command `{id}` has the same id as skill `{id}`"),
            Some(
                "Claude Code would run the skill and ignore the command: rename one of them".into(),
            ),
        );
    }
    if BUILTIN_COMMANDS.binary_search(&id).is_ok() {
        o.emit(
            at,
            Severity::Warning,
            "command-shadows-builtin",
            None,
            format!("command `{id}` has the name of a built-in command of Claude Code or OpenCode"),
            Some("one of them hides the other: pick another name".into()),
        );
    }
}

/// Byte offset of the `n`-th (0-based) `key:` after the `block:` key, with the text.
fn nth_key_after<'a>(t: &'a str, block: &str, key: &str, n: usize) -> Option<(&'a str, usize)> {
    let mut at = key_end(t, block)?;
    for _ in 0..n {
        at = key_start(t, at, key)? + key.len();
    }
    Some((t, key_start(t, at, key)?))
}
