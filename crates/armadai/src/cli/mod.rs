mod config;
mod docs;
pub(crate) mod flow;
mod grant;
mod graph;
pub mod init;
mod inspect;
mod journal;
mod link;
mod link_docs;
mod list;
mod migrate;
mod models;
pub(crate) mod native_pack;
pub(crate) mod new;
mod new_target;
mod new_wizard;
mod pack;
mod pack_test;
pub(crate) mod setup;
mod skills;
pub(crate) mod style;
mod term;
pub(crate) mod unlink;
mod update;
mod validate;

use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "armadai",
    about = "Declarative agent teams, compiled for Claude Code, Codex, OpenCode and Copilot",
    long_about = "Declarative agent teams — describe them once, compile them for Claude Code, Codex, \
        OpenCode and Copilot.\n\n\
        A project is a `.armadai/` folder: project.yaml, one Markdown file per agent (YAML \
        frontmatter, prompt as the body), skills, flows and automations.\n\
        `armadai link` writes the native configuration files of each target assistant and a \
        conformance report; ArmadAI does not run agents itself. A legacy project is converted \
        once with `armadai migrate`.",
    version,
    arg_required_else_help = true,
    after_help = "Examples:\n  \
        armadai init --project\n  \
        armadai new agent my-agent --template dev-review --stack rust\n  \
        armadai init --pack rust-dev\n  \
        armadai new flow review --template review-loop --agents dev,reviewer\n  \
        armadai graph review\n  \
        armadai link --target claude\n  \
        armadai flow status --watch\n\n\
        Documentation: https://github.com/Dr0drigues/armadai"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create an agent, a flow, an automation, a skill or a command
    #[command(
        long_about = "Create an agent, a flow, an automation, a skill or a command in the project of the \
            current directory (armadai init --project first).\n\n\
            Each command writes one file under .armadai/, then validates the project: a \
            creation that would introduce an error is undone and nothing is left behind. \
            Ids are lowercase letters, digits and hyphens. Without a kind, a guided menu \
            opens (a terminal is needed); `-i` asks for every value of one kind.\n\n\
            Agent templates: basic, dev-review, dev-test, planning, security-review, debug, \
            tech-debt, tdd-red, tdd-green, tdd-refactor, tech-writer (built into the binary; a \
            same-named file in ./templates or ~/.config/armadai/templates overrides one, and \
            adds your own). Flow templates: pipeline, review-loop, plan-build-verify, fan-out.",
        after_help = "Examples:\n  \
            armadai new agent reviewer --template dev-review --stack rust\n  \
            armadai new flow review --template review-loop --agents dev,reviewer\n  \
            armadai new automation fmt --event after-tool --run \"cargo fmt\"\n  \
            armadai new skill release-notes --description \"Write release notes\"\n  \
            armadai new command brief --description \"Refine an idea\""
    )]
    New {
        #[command(subcommand)]
        what: Option<new::NewCommand>,
    },
    /// List the project's agents, skills, flows, automations, commands and slots
    #[command(after_help = "Examples:\n  \
        armadai list\n  \
        armadai list --tags dev review")]
    List {
        /// Only agents carrying one of these tags
        #[arg(long, num_args = 1..)]
        tags: Option<Vec<String>>,
    },
    /// Show one agent of the project
    #[command(long_about = "Show one agent of the project.\n\n\
            Displays its frontmatter (description, tier, tags, skills, slots and the skills \
            filling them, capabilities, native targets), the flows it takes part in, and its prompt.")]
    Inspect {
        /// Agent id (its file name under .armadai/agents/)
        agent: String,
    },
    /// Keep and read the journal of a lot (decisions and state, shared between worktrees)
    #[command(
        long_about = "Keep and read the journal of a lot: decisions and state that every session \
            of the project can read, including a session in another git worktree. Entries are \
            appended as JSON lines to .armadai/state/journal-<lot>.jsonl of the main checkout; \
            an entry without --lot goes to journal.jsonl and shows with every lot. Nothing is \
            edited or deleted."
    )]
    Journal {
        #[command(subcommand)]
        what: journal::JournalCommand,
    },
    /// Draw a flow, every flow, or the team (Mermaid, Markdown, DOT, JSON or ASCII)
    #[command(
        long_about = "Draw how the project works, on stdout and nothing else: redirect it to a \
            file or pipe it into a renderer.\n\n\
            What to draw (--view):\n  \
            flows  each flow's steps and links (default). Name a flow, or omit it to draw every flow.\n  \
            team   who may delegate to whom, as the delegation gate reads it. It draws the whole team, so it takes no flow id.\n\n\
            Output format (--format):\n  \
            mermaid  flowchart TD (default). Paste it into a Markdown ```mermaid block or a .mmd file.\n  \
            dot      Graphviz: armadai graph <flow> --format dot | dot -Tsvg > flow.svg\n  \
            json     nodes and edges. With --view flows it is always {\"flows\": [...]}, even for one flow; with --view team it is the team object.\n  \
            ascii    boxes for the terminal, without colour. A link the drawing cannot show is listed under `links not drawn:`: a link back to an earlier step, a second link between the same two steps, a link to an unknown step.\n\n\
            With --format md, each flow is printed as a `## <flow id>` heading (or `## team` for --view team) followed by a ```mermaid block, ready for GitHub, GitLab or VS Code.\n\n\
            Several flows are several drawings, each opened by a `%% flow: <id>` comment (`// flow: <id>` in DOT, `flow: <id>` in ASCII) and separated by a blank line: Mermaid and Graphviz render one drawing per document, so take them one at a time. Conditional links are labelled with their state; failure paths (`when: failed`, `on_failure`) are dotted in Mermaid and dashed in DOT.",
        after_help = "Examples:\n  \
            armadai graph review > review.mmd\n  \
            armadai graph review --format dot | dot -Tsvg > review.svg\n  \
            armadai graph review --format ascii\n  \
            armadai graph --format md > flows.md\n  \
            armadai graph --view team\n  \
            armadai graph"
    )]
    Graph {
        /// Flow id (its file name under .armadai/flows/); every flow when omitted
        flow: Option<String>,
        /// Output format: mermaid, md (a heading and a mermaid block), dot (Graphviz), json (nodes and edges), ascii (boxes for the terminal)
        #[arg(long, value_enum, default_value_t = graph::GraphFormat::Mermaid)]
        format: graph::GraphFormat,
        /// What to draw: each flow's steps, or the team's delegations
        #[arg(long, value_enum, default_value_t = graph::GraphView::Flows)]
        view: graph::GraphView,
        /// Open the Mermaid diagram in mermaid.live, in your browser (step and agent names leave this machine)
        #[arg(long)]
        open: bool,
    },
    /// Show where each flow of a Claude Code session stands
    #[command(after_help = "Examples:\n  \
        armadai flow status\n  \
        armadai flow status deliver --watch\n  \
        armadai flow status --list")]
    Flow {
        #[command(subcommand)]
        what: flow::FlowCommand,
    },
    /// Switch a named permission level (policy.grants) on for a while, or list the levels
    #[command(
        long_about = "Switch a permission level of `policy.grants` on for a while, or list the \
            levels and their state. A level is a set of native permission rules that `armadai \
            link` turned into hooks, inactive until you run this command. A bound is required: \
            --until <step> (a delegation to the step ends the level; needs the delegation \
            markers of `link`), --for <duration>, --until-time <HH:MM> (local time, tomorrow \
            when it has passed), or `until:` in the level. The state is \
            kept in the git directory of this checkout (<git dir>/armadai/grants.yaml; \
            .armadai/state/grants.yaml outside git): a level opened in one worktree is not \
            open in another. A grant never lifts a `deny` rule: a level whose rule is \
            a deny rule of .claude/settings.json or settings.local.json is refused. Run it \
            yourself in a terminal: an agent is stopped from running it.",
        after_help = "Examples:\n  \
            armadai grant\n  \
            armadai grant auto-until-mr --until publish\n  \
            armadai grant read-logs --for 2h\n  \
            armadai grant read-logs --until-time 18:00"
    )]
    Grant {
        /// Level to switch on (a key of policy.grants); the levels and their state when omitted
        level: Option<String>,
        /// End the level once a delegation to this step is recorded (<flow>/<step>, or a step of one flow)
        #[arg(long, requires = "level", value_name = "STEP")]
        until: Option<String>,
        /// End the level after this long: 30m, 2h, 1h30m
        #[arg(
            long = "for",
            requires = "level",
            conflicts_with = "until_time",
            value_name = "DURATION"
        )]
        span: Option<String>,
        /// End the level at this local time (tomorrow when it has passed)
        #[arg(long, requires = "level", value_name = "HH:MM")]
        until_time: Option<String>,
    },
    /// Switch permission levels off (one, or all)
    #[command(
        group(clap::ArgGroup::new("what").required(true).args(["level", "all"])),
        after_help = "Examples:\n  \
            armadai revoke auto-until-mr\n  \
            armadai revoke --all"
    )]
    Revoke {
        /// The level to switch off
        level: Option<String>,
        /// Switch every active level off
        #[arg(long)]
        all: bool,
    },
    /// Validate the project (.armadai/) or a starter pack
    #[command(
        long_about = "Validate the project (.armadai/project.yaml and its folders) or a \
            starter pack (pack.yaml). A legacy project must be migrated first \
            (armadai migrate).",
        after_help = "Examples:\n  \
            armadai validate\n  \
            armadai validate crates/armadai-core/starters/rust-dev\n  \
            armadai validate /path/to/project"
    )]
    Validate {
        /// Path to pack or project directory (default: current directory)
        path: Option<std::path::PathBuf>,
        /// Print the diagnostics of a new-format project as a JSON array
        #[arg(long)]
        json: bool,
    },
    /// Convert a legacy project to the new .armadai/project.yaml format
    #[command(
        long_about = "Convert a legacy project to the new .armadai/project.yaml format.\n\n\
            Reads the legacy config (.armadai/config.yaml, armadai.yaml or armadai.yml), its \
            agents, declared agents, prompts and skills, and writes the new format under \
            .armadai/. The legacy files are first copied to .armadai/.migrated/<timestamp>/, \
            then removed: .armadai/ legacy content and the config file that was read (a root \
            armadai.yaml/armadai.yml is removed when it is the one read). Other files are left \
            in place and reported. The report lists \
            the files written, every dropped field with its reason, and the warnings.\n\n\
            Then run 'armadai link' to compile the migrated project.",
        after_help = "Examples:\n  \
            armadai migrate --dry-run\n  \
            armadai migrate\n  \
            armadai migrate --path /path/to/project --force"
    )]
    Migrate {
        /// Project directory (default: current directory)
        #[arg(long)]
        path: Option<std::path::PathBuf>,
        /// Convert and validate without writing anything; print the report
        #[arg(long)]
        dry_run: bool,
        /// Migrate again although .armadai/project.yaml already exists; the legacy
        /// project must first be restored (e.g. from .armadai/.migrated/<timestamp>/)
        #[arg(long)]
        force: bool,
    },
    /// Manage the user configuration (custom starter pack directories)
    #[command(after_help = "Examples:\n  \
            armadai config starters-dir list\n  \
            armadai config starters-dir add ~/my-starters\n  \
            armadai config starters-dir remove ~/my-starters")]
    Config {
        #[command(subcommand)]
        action: config::ConfigAction,
    },
    /// Check model deprecations, show the tier table, sync the models cache
    #[command(
        subcommand,
        long_about = "Model deprecations, the built-in tier table and the models cache.\n\n\
            Check the model ids agents pin in `native.<target>.model` for deprecated ones, \
            and replace them in place (agents otherwise carry a tier); `tiers` shows the \
            tier table built into armadai; `sync` downloads the models.dev catalog into the \
            local models cache (network; `link` never reads it). \
            Projects are auto-registered when you run `armadai link`.",
        after_help = "Examples:\n  \
            armadai models check\n  \
            armadai models check --all --prune\n  \
            armadai models update\n  \
            armadai models update --all\n  \
            armadai models list\n  \
            armadai models tiers\n  \
            armadai models sync"
    )]
    Models(models::ModelsAction),
    /// Compile the project (.armadai/) into native config files for AI assistants
    #[command(
        long_about = "Compile the project into native config files for AI assistants.\n\n\
            Reads .armadai/project.yaml and its folders (agents, skills, flows, \
            automations), validates them, and writes each target's files (e.g. \
            .claude/agents/*.md, CLAUDE.md and .claude/settings.json hooks for Claude Code). \
            Prints a conformance report: what each target compiled, approximated or \
            could not compile. A legacy project must be migrated first (armadai migrate).",
        after_help = "Examples:\n  \
            armadai link\n  \
            armadai link --target claude --dry-run\n  \
            armadai link --target claude codex\n  \
            armadai link --target claude --agents reviewer tester\n  \
            armadai link --json"
    )]
    Link {
        /// Targets (default: `targets` of project.yaml, else claude)
        #[arg(long, short, value_enum, num_args = 1..)]
        target: Vec<crate::linker::LinkTarget>,
        /// Preview generated files and the report without writing
        #[arg(long)]
        dry_run: bool,
        /// Overwrite existing files that differ from what link writes
        #[arg(long)]
        force: bool,
        /// Output directory (one target only; overrides `outputs` of project.yaml)
        #[arg(long, short)]
        output: Option<std::path::PathBuf>,
        /// Only write these agents' files (ids); CLAUDE.md and hooks are unaffected
        #[arg(long, num_args = 1..)]
        agents: Option<Vec<String>>,
        /// Print the conformance report as JSON on stdout, and nothing else
        #[arg(long)]
        json: bool,
        /// Take over the hooks already in .claude/settings.json that are identical to the ones link adds (a clone or a worktree without .armadai/link-manifest.yaml), so unlink removes them
        #[arg(long)]
        adopt_hooks: bool,
        /// Write the team page even over a team.md that armadai link did not write, or through a symbolic link
        #[arg(long)]
        confirm_docs: bool,
    },
    /// Write the run sheets and the index of the team documents
    Docs {
        /// Write nothing; exit 1 if a file would change
        #[arg(long)]
        check: bool,
        /// Replace a run sheet even when the local records hold fewer events than it rests on, or when it is closed
        #[arg(long)]
        force: bool,
        /// Write the index only, no run sheet
        #[arg(long)]
        index_only: bool,
        /// Only the lots matching this pattern (* and ?); repeatable
        #[arg(long, value_name = "PATTERN")]
        lot: Vec<String>,
        /// Write the sheet of this lot as closed (state: final, closed: true); repeatable
        #[arg(long, value_name = "LOT")]
        close: Vec<String>,
        /// Write even over an INDEX.md armadai docs did not write, or through a symbolic link
        #[arg(long)]
        confirm_docs: bool,
    },
    /// Remove what `link` wrote (reverse of link)
    #[command(
        long_about = "Remove what `armadai link` wrote.\n\n\
            Reads the link manifest (.armadai/link-manifest.yaml): removes the files link \
            wrote that are still unchanged, and only the ArmadAI hooks and CLAUDE.md block \
            from files shared with you. Without a manifest, removes only files whose content \
            still equals what link would write now.",
        after_help = "Examples:\n  \
            armadai unlink\n  \
            armadai unlink --target copilot --dry-run\n  \
            armadai unlink --target claude --agents reviewer tester"
    )]
    Unlink {
        /// Targets (default: `targets` of project.yaml, else claude)
        #[arg(long, short, value_enum, num_args = 1..)]
        target: Vec<crate::linker::LinkTarget>,
        /// Preview what would be removed without deleting
        #[arg(long)]
        dry_run: bool,
        /// Output directory (must match the one used during link)
        #[arg(long, short)]
        output: Option<std::path::PathBuf>,
        /// Only unlink these agents' files (ids)
        #[arg(long, num_args = 1..)]
        agents: Option<Vec<String>>,
    },
    /// Initialize ArmadAI configuration
    #[command(
        long_about = "Initialize ArmadAI configuration.\n\n\
            Creates ~/.config/armadai/ with default config.yaml, \
            skills/ (the built-in authoring skills, and skills installed by \
            `armadai skills add`) and registry/ (the cache for remote starter packs).\n\n\
            Use --project to create an empty project: .armadai/project.yaml, agents/, \
            skills/, flows/, automations/ and .armadai/.gitignore.\n\n\
            Use --pack to create the project from a starter pack instead. A native pack \
            (`format: 1` in its pack.yaml) is validated, then copied by a white list: \
            project.yaml, agents/*.md, templates/*.md, commands/*.md, skills/** (each skill \
            folder whole), flows/*.yaml and automations/*.yaml; any other file is left out \
            and reported (warning ignored-pack-file); its automations are listed (they \
            become hooks). A pack without `format` is the legacy format, converted like \
            `armadai migrate`. With --force, a pack is merged into an existing project: an \
            existing file is kept, and so is the existing project.yaml.\n\n\
            After --pack, `armadai link` can run at once: --link runs it without asking, \
            --no-link skips it; with neither, a terminal is asked and anything else is not \
            linked. If the link fails, the project stays created and the exit code is not 0.",
        after_help = "Examples:\n  \
            armadai init\n  \
            armadai init --project\n  \
            armadai init --pack rust-dev\n  \
            armadai init --pack ./my-pack\n  \
            armadai init --pack fullstack --force\n  \
            armadai init --pack rust-dev --link"
    )]
    Init {
        /// Overwrite existing config files
        #[arg(long)]
        force: bool,
        /// Create an empty project (.armadai/project.yaml and its folders) here
        #[arg(long)]
        project: bool,
        /// Create the project from this starter pack (name, or a directory holding pack.yaml)
        #[arg(long)]
        pack: Option<String>,
        /// After --pack, run `armadai link` without asking
        #[arg(long, requires = "pack", conflicts_with = "no_link")]
        link: bool,
        /// After --pack, do not run `armadai link` and do not ask
        #[arg(long, requires = "pack")]
        no_link: bool,
    },
    /// Manage composable skills
    #[command(
        subcommand,
        long_about = "Manage composable skills.\n\n\
            Skills follow the SKILL.md open standard — structured knowledge with \
            scripts, references and assets. Each skill lives in a directory \
            containing a SKILL.md file.\n\n\
            Discover and install skills from GitHub repos with sync/search/add.",
        after_help = "Examples:\n  \
            armadai skills list\n  \
            armadai skills show docker-compose\n  \
            armadai skills sync\n  \
            armadai skills search \"testing\"\n  \
            armadai skills add anthropics/skills/webapp-testing\n  \
            armadai skills info webapp-testing"
    )]
    Skills(skills::SkillsAction),
    /// Install, refresh, update and create starter packs
    #[command(
        long_about = "Install, refresh, update and create starter packs.\n\n\
            A pack can be copied into the project (armadai init --pack) or referenced: pack add \
            writes a pack: key in .armadai/project.yaml and a lock in .armadai/pack.lock, and \
            link compiles the locked version of the pack from the local cache with your own \
            files laid over it. Only pack sync, pack add and pack update reach the network; \
            link, list, inspect and pack status never do.\n\n\
            Ranges: latest, an exact version (1.2.3), or a semver range (^1.3, ~1.2).\n\
            Variables: {{var.name}} in the native block of project.yaml and in agent, template, \
            command and skill bodies is set by ARMADAI_VAR_<NAME>, .armadai/vars.local.yaml, \
            then .armadai/vars.yaml.",
        after_help = "Examples:\n  \
            armadai pack sync\n  \
            armadai pack add demo\n  \
            armadai pack add demo@^1.3 --source https://example.com/packs.git\n  \
            armadai pack status\n  \
            armadai pack update\n  \
            armadai pack update 1.4.0\n  \
            armadai pack new demo --empty\n  \
            armadai pack new demo --from-project\n  \
            armadai pack test\n  \
            armadai pack test ./my-pack"
    )]
    Pack {
        #[command(subcommand)]
        what: pack::PackCommand,
    },
    /// Self-update to the latest release
    #[command(long_about = "Self-update to the latest release.\n\n\
            Downloads the latest binary from GitHub Releases and replaces the current one.")]
    Update,
    /// Generate shell completion scripts
    #[command(after_help = "Examples:\n  \
        armadai completion bash > ~/.local/share/bash-completion/completions/armadai\n  \
        armadai completion zsh > ~/.zfunc/_armadai\n  \
        armadai completion fish > ~/.config/fish/completions/armadai.fish")]
    Completion {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Internal: called by the Claude Code `PreToolUse` hook on the Agent
    /// tool. Reads the hook JSON from stdin and enforces the declared
    /// delegation topology. Hidden from help.
    #[command(hide = true, name = "__claude-policy-gate")]
    ClaudePolicyGate,
    /// Internal: called by the Claude Code `PermissionRequest` hook of a
    /// permission level (`policy.grants`). Reads the hook JSON from stdin and
    /// allows the call only while the level is active. Hidden from help.
    #[command(hide = true, name = "__claude-grant")]
    ClaudeGrant {
        /// The permission level
        level: String,
    },
    /// Internal: called by the Claude Code sub-agent hooks. Reads the hook
    /// JSON from stdin and appends the event to the session log under
    /// `.armadai/state/claude/`. Hidden from help.
    #[command(hide = true, name = "__record-flow-event")]
    RecordFlowEvent,
    /// Internal: silent, kept one version for settings.json written by older
    /// versions (#626). Hidden from help.
    #[command(hide = true, name = "__claude-statusline")]
    ClaudeStatusline,
    /// Internal: silent, kept one version for settings.json written by older
    /// versions (#626). Hidden from help.
    #[command(hide = true, name = "__claude-subagent-statusline")]
    ClaudeSubagentStatusline,
}

/// Names of the subcommands marked `hide = true`, taken from clap itself
/// rather than from a naming convention.
fn hidden_subcommand_names() -> Vec<String> {
    Cli::command()
        .get_subcommands()
        .filter(|s| s.is_hide_set())
        .map(|s| s.get_name().to_string())
        .collect()
}

/// Remove hidden subcommands from a generated completion script.
///
/// `hide = true` keeps a subcommand out of `--help`, but clap_complete 4.6.8
/// still emits it into the generated script, so `armadai <TAB>` offers
/// internal commands like `__claude-policy-gate` — described, ironically, as
/// "Hidden from help".
///
/// Only the *offered candidates* are stripped. The per-command handling blocks
/// further down are left alone: they are unreachable unless someone types the
/// full internal name, and removing them would break the surrounding
/// case/switch syntax.
///
/// Matching is on exact names, never on a `__` prefix — fish's own helper
/// functions are called `__fish_armadai_*`, and a prefix filter would gut the
/// script.
fn strip_hidden_subcommands(script: &str, hidden: &[String]) -> String {
    if hidden.is_empty() {
        return script.to_string();
    }
    let mut out = String::with_capacity(script.len());
    'lines: for line in script.lines() {
        let trimmed = line.trim_start();
        for name in hidden {
            // zsh: `'<name>:description' \`
            if trimmed.starts_with(&format!("'{name}:")) {
                continue 'lines;
            }
            // fish: `... -f -a "<name>" -d '...'`
            if line.contains(&format!("-a \"{name}\"")) {
                continue 'lines;
            }
            // elvish: `cand <name> 'description'`
            if trimmed.starts_with(&format!("cand {name} ")) {
                continue 'lines;
            }
            // powershell: `[CompletionResult]::new('<name>', ...)`
            if line.contains(&format!("[CompletionResult]::new('{name}'")) {
                continue 'lines;
            }
        }
        // bash: `opts="new ... <name> ... help"`, and fish's
        // `not __fish_seen_subcommand_from ... <name> ...` guard lists.
        let mut kept = line.to_string();
        if kept.contains("opts=\"") || kept.contains("__fish_seen_subcommand_from") {
            for name in hidden {
                kept = kept
                    .replace(&format!(" {name} "), " ")
                    .replace(&format!(" {name}\""), "\"");
            }
        }
        out.push_str(&kept);
        out.push('\n');
    }
    out
}

pub fn handle(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::New { what } => new::execute(what),
        Command::List { tags } => list::execute(tags),
        Command::Inspect { agent } => inspect::execute(agent),
        Command::Graph {
            flow,
            format,
            view,
            open,
        } => graph::execute(flow, format, view, open),
        Command::Flow { what } => flow::execute(what),
        Command::Journal { what } => journal::execute(what),
        Command::Grant {
            level,
            until,
            span,
            until_time,
        } => grant::execute_grant(level, until, span, until_time),
        Command::Revoke { level, all: _ } => grant::execute_revoke(level),
        Command::Validate { path, json } => validate::execute(path, json),
        Command::Migrate {
            path,
            dry_run,
            force,
        } => migrate::execute(path, dry_run, force),
        Command::Config { action } => config::execute(action),
        Command::Models(action) => models::execute(action),
        Command::Skills(action) => skills::execute(action),
        Command::Link {
            target,
            dry_run,
            force,
            output,
            agents,
            json,
            adopt_hooks,
            confirm_docs,
        } => link::execute(
            target,
            dry_run,
            force,
            output,
            agents,
            json,
            adopt_hooks,
            confirm_docs,
        ),
        Command::Docs {
            check,
            force,
            index_only,
            lot,
            close,
            confirm_docs,
        } => docs::execute(check, force, confirm_docs, index_only, lot, close),
        Command::Unlink {
            target,
            dry_run,
            output,
            agents,
        } => unlink::execute(target, dry_run, output, agents),
        Command::Init {
            force,
            project,
            pack,
            link,
            no_link,
        } => init::execute(force, project, pack, link, no_link),
        Command::Pack { what } => pack::execute(what),
        Command::Update => update::execute(),
        Command::Completion { shell } => {
            let mut buf = Vec::new();
            clap_complete::generate(shell, &mut Cli::command(), "armadai", &mut buf);
            let script = String::from_utf8_lossy(&buf);
            print!(
                "{}",
                strip_hidden_subcommands(&script, &hidden_subcommand_names())
            );
            Ok(())
        }
        Command::ClaudePolicyGate => crate::claude_adapter::policy_gate::gate_from_stdin(),
        Command::ClaudeGrant { level } => {
            crate::claude_adapter::grant_hook::grant_from_stdin(&level)
        }
        Command::RecordFlowEvent => crate::flow_status::record::record_from_stdin(),
        Command::ClaudeStatusline => flow::statusline_main(),
        Command::ClaudeSubagentStatusline => flow::subagent_statusline_main(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Generate a completion script the way the `completion` handler does.
    fn completion(shell: clap_complete::Shell) -> String {
        let mut buf = Vec::new();
        clap_complete::generate(shell, &mut Cli::command(), "armadai", &mut buf);
        strip_hidden_subcommands(&String::from_utf8_lossy(&buf), &hidden_subcommand_names())
    }

    /// The help line of `link --adopt-hooks` (text validated by Dimitri, 2026-10-28).
    #[test]
    fn link_help_names_adopt_hooks() {
        let cmd = Cli::command();
        let link = cmd.find_subcommand("link").unwrap();
        let arg = link
            .get_arguments()
            .find(|a| a.get_long() == Some("adopt-hooks"))
            .expect("link has --adopt-hooks");
        assert_eq!(
            arg.get_help().unwrap().to_string(),
            "Take over the hooks already in .claude/settings.json that are identical to the ones link adds (a clone or a worktree without .armadai/link-manifest.yaml), so unlink removes them"
        );
    }

    /// The white list sentence of `init --pack` (text validated by Dimitri, 2026-10-28).
    #[test]
    fn init_help_lists_the_whole_pack_white_list() {
        let cmd = Cli::command();
        let init = cmd.find_subcommand("init").unwrap();
        let long = init.get_long_about().unwrap().to_string();
        let want = "A native pack (`format: 1` in its pack.yaml) is validated, then copied by a white list: project.yaml, agents/*.md, templates/*.md, commands/*.md, skills/** (each skill folder whole), flows/*.yaml and automations/*.yaml; any other file is left out and reported (warning ignored-pack-file); its automations are listed (they become hooks).";
        assert!(long.contains(want), "{long}");
    }

    #[test]
    fn there_are_hidden_subcommands_to_strip() {
        // If this ever empties, the filter below stops proving anything.
        let hidden = hidden_subcommand_names();
        for name in [
            "__claude-policy-gate",
            "__claude-grant",
            "__record-flow-event",
            "__claude-statusline",
            "__claude-subagent-statusline",
        ] {
            assert!(
                hidden.iter().any(|n| n == name),
                "expected {name} among hidden subcommands: {hidden:?}"
            );
        }
    }

    /// `hide = true` keeps a subcommand out of `--help`, but clap_complete
    /// 4.6.8 still emits it into the generated script — so `armadai <TAB>`
    /// offered `__claude-policy-gate`, described as "Hidden from help".
    #[test]
    fn completion_scripts_do_not_offer_hidden_subcommands() {
        use clap::ValueEnum;
        // Every shell clap_complete supports, not a hand-picked three: the
        // filter shipped covering bash/zsh/fish while elvish and powershell
        // still offered the internal commands, and a hard-coded list could
        // not see it.
        for shell in clap_complete::Shell::value_variants() {
            let mut raw = Vec::new();
            clap_complete::generate(*shell, &mut Cli::command(), "armadai", &mut raw);
            let raw = String::from_utf8_lossy(&raw).to_string();
            let filtered = strip_hidden_subcommands(&raw, &hidden_subcommand_names());

            // The filter must actually remove something. Without this, a
            // clap_complete syntax change would make the filter a no-op AND
            // the assertions below vacuously true — the name would stay in
            // the script and nothing would notice.
            // Not "fewer lines": for bash the filter edits the `opts=` line
            // in place rather than dropping it. What must hold is that it
            // changed something.
            assert_ne!(
                filtered, raw,
                "{shell}: the filter changed nothing, so it has stopped working"
            );

            for name in hidden_subcommand_names() {
                for offered in [
                    format!("'{name}:"),                         // zsh
                    format!("-a \"{name}\""),                    // fish
                    format!("cand {name} "),                     // elvish
                    format!("[CompletionResult]::new('{name}'"), // powershell
                ] {
                    assert!(
                        !filtered.contains(&offered),
                        "{shell} still offers {name} via {offered:?}"
                    );
                }
                // bash/fish word lists.
                for line in filtered
                    .lines()
                    .filter(|l| l.contains("opts=\"") || l.contains("__fish_seen_subcommand_from"))
                {
                    assert!(
                        !line.split_whitespace().any(|w| w.trim_matches('"') == name),
                        "{shell} word list still contains {name}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_kept_command_has_a_help_description() {
        use clap::CommandFactory;
        let root = Cli::command();
        let help = root.clone().render_help().to_string();
        for cmd in [
            "new",
            "list",
            "inspect",
            "graph",
            "flow",
            "journal",
            "grant",
            "revoke",
            "validate",
            "config",
            "models",
            "skills",
            "link",
            "unlink",
            "init",
            "pack",
            "update",
            "completion",
        ] {
            let sub = root
                .find_subcommand(cmd)
                .unwrap_or_else(|| panic!("`{cmd}` missing from top-level help:\n{help}"));
            // Without an explicit short description clap silently falls back
            // to the first line of `long_about`, so check `about` itself.
            let about = sub.get_about().map(|a| a.to_string()).unwrap_or_default();
            assert!(
                !about.trim().is_empty(),
                "`{cmd}` has no short description (doc comment) in --help:\n{help}"
            );
        }
        let pack = root.find_subcommand("pack").expect("pack");
        for cmd in [
            "sync", "status", "add", "update", "pin", "unpin", "new", "test",
        ] {
            let sub = pack
                .find_subcommand(cmd)
                .unwrap_or_else(|| panic!("`pack {cmd}` missing from `pack --help`"));
            let about = sub.get_about().map(|a| a.to_string()).unwrap_or_default();
            assert!(
                !about.trim().is_empty(),
                "`pack {cmd}` has no short description (doc comment) in --help"
            );
        }
    }

    #[test]
    fn pack_help_texts_are_pinned_line_for_line() {
        use clap::CommandFactory;
        let root = Cli::command();
        let pack = root.find_subcommand("pack").expect("pack");
        assert_eq!(
            pack.get_about().map(|a| a.to_string()).as_deref(),
            Some("Install, refresh, update and create starter packs")
        );
        let long = pack.get_long_about().expect("long_about").to_string();
        let want = "Install, refresh, update and create starter packs.\n\n\
A pack can be copied into the project (armadai init --pack) or referenced: pack add writes a pack: key in .armadai/project.yaml and a lock in .armadai/pack.lock, and link compiles the locked version of the pack from the local cache with your own files laid over it. Only pack sync, pack add and pack update reach the network; link, list, inspect and pack status never do.\n\n\
Ranges: latest, an exact version (1.2.3), or a semver range (^1.3, ~1.2).\n\
Variables: {{var.name}} in the native block of project.yaml and in agent, template, command and skill bodies is set by ARMADAI_VAR_<NAME>, .armadai/vars.local.yaml, then .armadai/vars.yaml.";
        assert_eq!(
            long.lines().collect::<Vec<_>>(),
            want.lines().collect::<Vec<_>>()
        );
        let examples = pack.get_after_help().expect("after_help").to_string();
        assert_eq!(
            examples.lines().collect::<Vec<_>>(),
            [
                "Examples:",
                "  armadai pack sync",
                "  armadai pack add demo",
                "  armadai pack add demo@^1.3 --source https://example.com/packs.git",
                "  armadai pack status",
                "  armadai pack update",
                "  armadai pack update 1.4.0",
                "  armadai pack new demo --empty",
                "  armadai pack new demo --from-project",
                "  armadai pack test",
                "  armadai pack test ./my-pack",
            ]
        );
        let about = |c: &str| {
            let sub = pack.find_subcommand(c).expect(c);
            sub.get_about().map(|a| a.to_string()).unwrap_or_default()
        };
        assert_eq!(
            about("sync"),
            "Refresh the pack sources now (network), and the snapshot the project locks"
        );
        assert_eq!(
            about("status"),
            "Show the project's pack, its locked and newest cached versions (no network)"
        );
        assert_eq!(
            about("add"),
            "Build the project on a pack of a source, by reference (cache and lock)"
        );
        assert_eq!(
            about("update"),
            "Move the pack to the best cached version of its range (or the one given), then link"
        );
        assert_eq!(
            about("pin"),
            "Keep this checkout on the pack version it locks now, even when .armadai/pack.lock moves"
        );
        assert_eq!(about("unpin"), "Follow .armadai/pack.lock again");
        assert_eq!(
            about("new"),
            "Create a native pack: guided, minimal (--empty) or from this project (--from-project)"
        );
        assert_eq!(
            about("test"),
            "Run the scripts a pack lists under tests: in an isolated copy (no network isolation)"
        );
    }

    #[test]
    fn completion_scripts_keep_the_real_commands() {
        // The filter must not be a blunt instrument.
        let zsh = completion(clap_complete::Shell::Zsh);
        for cmd in ["migrate", "link", "unlink", "completion"] {
            assert!(
                zsh.contains(&format!("'{cmd}:")),
                "zsh completion lost the {cmd} command"
            );
        }
    }

    #[test]
    fn fish_helper_functions_survive_the_filter() {
        // fish names its own helpers `__fish_armadai_*`. Filtering on a `__`
        // prefix rather than on exact subcommand names would gut the script.
        let fish = completion(clap_complete::Shell::Fish);
        assert!(
            fish.matches("__fish_armadai").count() > 50,
            "the fish helpers were stripped along with the hidden commands"
        );
    }
}
