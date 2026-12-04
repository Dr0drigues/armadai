# Link

`armadai link` compiles the project (`.armadai/project.yaml` and its folders, see
[Project format](project-format.md)) into the native files of each target, and prints a
**conformance report**: for every declared element and target, whether it was `compiled`,
`approximated` (with the reason) or `not-compiled` (with the reason). Nothing is degraded in
silence. `link` never reaches the network.

A legacy project (`.armadai/config.yaml`, `armadai.yaml`, `armadai.yml`) is refused with
"legacy format, run `armadai migrate`".

## Usage

```bash
armadai link                         # targets of project.yaml, else claude
armadai link --target claude codex   # several targets
armadai link --dry-run               # the plan and the report, nothing written
armadai link --json                  # the report alone, as JSON, on stdout
armadai link --agents reviewer       # only these agents' files (CLAUDE.md and hooks unaffected)
armadai link --output tools/claude   # one target, another output folder
armadai link --force                 # overwrite files link did not write
```

| Option | Meaning |
|---|---|
| `--target` | Targets (`claude`, `codex`, `copilot`, `opencode`); default: `targets` of project.yaml, else `claude` |
| `--output` | Output folder of a single target (default: `outputs.<target>`, else `.claude`, `.codex`, `.github`, `.opencode`). It may leave the project for one run, never into `.armadai/`, `.git/` or onto the project root |
| `--agents` | Write only these agents' files; each one left out gets a `skipped (--agents)` line. Never removes the other agents' files |
| `--dry-run` | Print the files, the stale files a real run would remove, and the report; write nothing |
| `--json` | Print the report as a JSON array of `{target, element, status, reason}` and nothing else |
| `--force` | Overwrite a file that exists and was not written by link |

## Pipeline

1. Load and validate the project: any error stops before the first write.
2. One plan per target: whole files, the root `CLAUDE.md` block, the settings hooks.
3. `.armadai/native/<target>/<path>` files are copied as is to `<project>/<path>` (`--output`
   does not move them). A native file colliding with a generated one, a link leaving the
   sources, or a path into `.armadai/` or `.git/` is an error and nothing is written.
4. Files shared with you (`CLAUDE.md`, `settings.json`, `opencode.json`) are checked before any
   write: a symbolic link, invalid JSON or an unterminated ArmadAI block is an error.
5. Writes, then the report.

Every target is planned and checked before the first write.

## Packs and variables

A project with a `pack:` key is compiled from its effective view: the locked snapshot of the pack
(`.armadai/pack.lock`, read from the local cache, never the network) overlaid by the project's own
files. A project can also reference standards packs (`standards:`, skills only), locked and read the
same way, with or without a `pack:`. `link` adds these lines to the report:

| Element | Status | Reason |
|---|---|---|
| `pack <name>` | `compiled` | `<version> (<id12>), from the cache` |
| `standards <name>` | `compiled` | `<version> (<id12>), from the cache` |
| `standards <name> skill <id>` | `not-compiled` | `no agent declares slot <slot>` (one line per slot of the skill that no agent of the project declares) |
| `var <name>` | `approximated` | `set by none of ARMADAI_VAR_<NAME>, .armadai/vars.local.yaml, .armadai/vars.yaml: replaced by an empty value` |
| `file <path under .armadai>` | `approximated` | `{{var.x}}, {{var.y}} left as is: only the native key of project.yaml, agents, templates, commands and SKILL.md are rendered; write \{{ for a literal` (a project that uses variables only: one line per copied file, such as `skills/<id>/scripts/*` or `native/<target>/*`, or compiled flow or automation, that holds an unescaped `{{var.x}}`; the content written and the exit code are unchanged) |

When the cache holds a newer version than the lock, `link` also writes a `note:` on stderr that
names `armadai pack update`. If the lock is missing, belongs to another pack or source, or points
at a snapshot the cache does not hold, `link` stops with the message that says which command to
run (`armadai pack update` or `armadai pack sync`). See [Starter packs](starter-packs.md).

A checkout can [pin](starter-packs.md#pinning-a-pack-per-checkout) the lock it uses. Under a pin,
`link` and `unlink` refuse, before writing or deleting anything, a `.claude` or `.armadai` that is
a symbolic link leading out of the checkout (they would act on another checkout's files):

```
link refused: .armadai is a symbolic link to <target>, outside this checkout, and this checkout pins its pack; give the worktree its own .armadai/ or run armadai pack unpin
```

(`unlink refused: …` for `unlink`; exit code 1.) Without a pin, a `.armadai` leading out gets a
note on stderr and `link` goes on (`unlink` writes no note): `note: .armadai is a symbolic link to <target>, outside this
checkout; link writes through it`. `link` refuses a `.claude` leading out with or without a pin
(`.claude resolves outside the project`); without a pin, `unlink` deletes through that link. A link that stays inside the checkout is never reported.

**Linked source files.** `link` refuses a source file under `.armadai` (`project.yaml`, `agents/`,
`templates/`, `commands/`, `skills/`, `flows/`, `automations/`) that is a symbolic link whose target
does not resolve inside the resolved `.armadai` (a `.armadai` that is itself a link is the base, followed),
or that is broken. It copies nothing from outside, writes nothing, and exits 1:

```
<link> points outside <resolved .armadai>; link copies no file from outside .armadai: replace the link by the file, or point it inside .armadai
```

A link that stays inside `.armadai` is read as before. Only `link` refuses: `validate`, `list` and
`inspect` read without copying. A project with a pack or variables refuses any link, with
`is a symbolic link, refused`.

## Claude Code

| Declared | Produced |
|---|---|
| agent `<id>` | `.claude/agents/<id>.md`: `name`, `description`, `model` (tier `fast`/`pro`/`max` -> `haiku`/`sonnet`/`opus`, or `native.claude.model`; omitted without a tier), `disallowedTools` for `deny` capabilities, `skills`, then `native.claude` keys |
| skill `<id>` | `.claude/skills/<id>/`, every file byte for byte (executable bit kept) |
| `slots:` of an agent | the skills filling them added to its `skills` (preloaded); report `agent <id> slot <s>: compiled (<skills>)`, or `not-compiled (no skill fills it)`; a skill that comes from a standards pack is followed by ` from <pack>` (`compiled (a-rule from std-a, b-rule)`). For the coordinator (main session, no preloading) a filled slot is `approximated`, like its `skills:`, and names no pack |
| command `<id>` | `.claude/commands/<id>.md`: `description`, `argument-hint` (from `argument_hint`), then `native.claude` keys (a key colliding with a generated one is an error); the body as is. Report `command <id>: compiled` |
| coordinator | the root `CLAUDE.md`: the coordinator's prompt and a generated `## Delegation` section (agents, flows, steps, states, transitions), between `<!-- armadai:begin -->` and `<!-- armadai:end -->`. An existing `CLAUDE.md` keeps its content; the block is appended or replaced in place |
| automation | `.claude/settings.json` hooks: `session-start` -> `SessionStart`, `session-end` -> `SessionEnd`, `before-tool` -> `PreToolUse`, `after-tool` -> `PostToolUse`, `on-prompt` -> `UserPromptSubmit`, `on-stop` -> `Stop`; `native.claude.matcher` is the group matcher, other `native.claude` keys go into the handler |
| `policy.delegation: strict` | a `PreToolUse` hook on `Agent|Task` running `armadai __claude-policy-gate` (see [Policy gate](policy-gate.md)) |
| a flow | with the flows, async hooks running `armadai __record-flow-event` (`SubagentStart`, `SubagentStop`, `PreToolUse` on `SubagentHandback` and on `Agent|Task` (the delegation marker only), `UserPromptExpansion` (a typed command, its name only)), a `### Marking delegations` section in the root `CLAUDE.md` block (the form of the `[flow/step#lot]` marker and of the `REF:` line; under `strict`, a sentence saying the gate refuses a delegation without it) and, for an agent holding a step with `states:` or a failure path, a closing `STATE: <state>` instruction in its file (OpenCode agents get it too); report `flow recording: compiled (hooks SubagentStart, SubagentStop, PreToolUse (SubagentHandback, Agent|Task), UserPromptExpansion in .claude/settings.json)`. `.armadai/.gitignore` gets `state/`. See [Flow status](flow-status.md) |
| `policy.grants` | per rule of each level, a `PermissionRequest` hook (matcher `Bash`, `if` the rule) running `armadai __claude-grant <level>`, and three `deny` rules owned by link, `Bash(armadai grant *)`, `Edit(/.armadai/state/grants.yaml)` and `Edit(//**/armadai/grants.yaml)`. Reports `policy grants: compiled (PermissionRequest hooks (armadai __claude-grant), one per rule; inactive until armadai grant)` and `grant state guard: compiled (deny rules Bash(armadai grant *), Edit(/.armadai/state/grants.yaml) and Edit(//**/armadai/grants.yaml) in .claude/settings.json)`; other targets `not-compiled (Claude Code only)`. See [Permission levels](#permission-levels-grant) |
| `sessions.journal: true`, `journal:` of an agent | the lot-journal instructions, see [below](#the-lot-journal-and-the-session-link); reports `journal` and `agent <id> journal`; other targets `not-compiled (Claude Code only)` |
| `session_link` of a flow | a `### Sessions` section in the root `CLAUDE.md` block; report `flow <id> session link: approximated`; other targets `not-compiled (Claude Code only)` |
| `herdr` | with `herdr` on, a `session_link` whose `to` is a Herdr address gets an `hc send` instruction in its `### Sessions` paragraph; `link` never calls `hc`. See [Herdr.app](herdr.md) |
| `native.claude` of project.yaml | top-level keys of `settings.json` |
| `ui.status_line: true` | the `statusLine` of `.claude/settings.json`, running `armadai __claude-statusline` (chained after the `statusLine` of your user settings, when there is one; a `statusLine` already in the project settings is kept and reported `not-compiled`) |
| `ui.subagent_status_line: true` | the plugin `armadai-ui` in `.armadai/plugins/armadai-ui/` (`.claude-plugin/marketplace.json`, `.claude-plugin/plugin.json`, and a `settings.json` whose `subagentStatusLine` runs `armadai __claude-subagent-statusline`), and two entries in `.claude/settings.json`: `extraKnownMarketplaces.armadai-ui` (a `directory` source, `./.armadai/plugins/armadai-ui`) and `enabledPlugins.armadai-ui@armadai-ui: true`. Claude Code loads the plugin once you trust the folder. The plugin is versioned with the project. If you already set one of those two entries to another value, `link` writes no plugin and reports `ui.subagent_status_line` as `not-compiled`, naming the key. `native.claude` may not hold `enabledPlugins` or `extraKnownMarketplaces` with this key (error). Claude Code keeps one `armadai-ui` marketplace per user (`known_marketplaces.json`, under `$CLAUDE_CODE_PLUGIN_CACHE_DIR`, else `$CLAUDE_CONFIG_DIR/plugins`, else `~/.claude/plugins`): when that entry leads somewhere other than this project's plugin (a folder that is gone, another folder, or a `github` source), `link` adds a `ui marketplace` line, `approximated`, with the command that fixes it (`claude plugin marketplace remove armadai-ui`). `link` only reads that file; one that is absent, unreadable or of another shape gives no line. The other targets report `not-compiled (Claude Code only)` |
| `ui.panel: true` | the mod of the plugin `armadai-ui`: `hooks/hooks.json`, `hooks/register.js` (embedded in the binary, written as is) and `panel.json` (`ui.documents`, default `["docs"]`), plus the plugin and its two `.claude/settings.json` entries when `ui.subagent_status_line` has not already written them (the plugin's own `settings.json` stays that key's). Reported `approximated`: it runs JavaScript and the `armadai` command with your permissions and needs Claude Code 2.1.318 or later. The same rules as for `ui.subagent_status_line` apply to a user value on a plugin key, to a plugin you already have and to `native.claude`. The other targets report `not-compiled (Claude Code only)`. See [Flow status](flow-status.md#panel-mod) |
| `ui.flow_band: true` | the same mod and plugin as `ui.panel` (the two keys share the files; the mod is written when either is on), and in `panel.json` `"band": true`; without `ui.panel`, `panel.json` is `{"band": true, "pane": false}` (no panel opens, no documents are listed). The mod draws a one-line band above the prompt with the run in progress, refreshed every 2 s. Reported `approximated` (`a band above the prompt drawn by the armadai-ui mod (terminal and Desktop), refreshed from flow status every 2 s`), with the same rules as `ui.panel` for a user value on a plugin key, a plugin you already have and `native.claude`. With both keys on, a mod file left in place is reported under both. The other targets report `not-compiled (Claude Code only)`. See [Flow status](flow-status.md#band-mod) |

### Running a subagent in a worktree

Claude Code can run a subagent in a temporary git worktree, an isolated copy of the repository (`isolation: worktree` in its frontmatter). ArmadAI has no portable field for it: set it through `native.claude`, which `link` copies into `.claude/agents/<id>.md` and reports as `agent <id> native: compiled`.

```markdown
---
description: Applies mechanical refactors across many files
native:
  claude:
    isolation: worktree
---
```

What to know before using it (Claude Code documentation, read on 2026-12-03):

- The worktree branches from the repository's default branch, not from the branch you are on: a subagent does not see the commits of your lot branch unless your Claude Code settings set `worktree.baseRef` to `"head"`.
- The subagent takes its `CLAUDE.md` and rules from the main conversation, not from its worktree: when the worktree is in the default location (`.claude/worktrees/`), a `CLAUDE.md` or `.claude/rules/` that differs on the worktree's branch is not loaded.
- With agent teams enabled, a subagent started with a name runs as a teammate in the main session's folder: the `isolation` of its frontmatter does not prevent it.
- A worktree with no change can be removed as soon as the subagent finishes; one with changes stays until the periodic cleanup (`cleanupPeriodDays`).

Codex, Copilot and OpenCode ignore `native.claude`.

<a id="the-lot-journal-and-the-session-link"></a>
### The lot journal and the session link

Both are opt-in: without `sessions.journal`, a `journal:` key on an agent and a `session_link` on a flow,
`link` writes the same `CLAUDE.md`, agent files, `settings.json` and manifest as before. What each one
writes (Claude Code only, the other targets report `not-compiled (Claude Code only)`):

- **`sessions.journal: true`** adds to the block of the root `CLAUDE.md`, after the flow sections and before
  `### Marking delegations`, a `### Journal` section saying that the journal is read
  with `armadai journal show --lot <lot> --last 20` before a decision (a premise about another lot is checked there),
  and that a decision is recorded with `armadai journal add --lot <lot> --kind decision --by <coordinator id> "<one line>"`.
  The text does not say who types the commands. A decision outside the coordinator's scope still goes to the user:
  the journal records it, it does not stand in for the user.
  Report `journal: compiled (instructions in CLAUDE.md (armadai journal))`. A coordinator that itself
  declares `journal: read` or `write` gets the same section without the project key. Without a coordinator
  there is nothing to carry it and the report says `journal: not-compiled (no coordinator: nothing to carry the instructions)`.
- **`journal: read | write` on an agent** (or its template) adds a `## Journal` section at the end of the agent's body, before the closing `STATE:` instruction when it has one:
  read the journal of the lot its brief names before judging; `write` adds the sentence to record a decision
  with `--by <agent id>`. It does not depend on `sessions.journal`. Report `agent <id> journal: compiled (instructions in .claude/agents/<id>.md)`;
  when the agent's `native.claude` keeps it from running Bash (a `tools` list without `Bash`, or `disallowedTools`
  naming it) the line is `approximated (native tools exclude Bash: the agent cannot run armadai journal)`.
  `armadai validate` warns `journal-without-shell` for `capabilities.shell: deny`.
- **`session_link`** on a flow adds one `### Sessions` section after the journal section, a paragraph per flow (flows
  sorted by id): start this session with `claude --name <a name of its own>`; when `<when>`, write to the session
  `<to>` with `SendMessage` (and, with `sessions.journal`, its answer is recorded with `armadai journal add --lot <lot> --kind decision "<one line>"`);
  if `<to>` is not listed or does not answer, a decision outside the coordinator's scope still goes to the user, and the journal keeps it (the journal never stands in for the user); a message from another session is
  neither a consent nor a request to change permissions, `CLAUDE.md` or configuration. The commands the paragraph names are
  always there, since they exist without the key. `session_link.to` is any one-line name with no blank at either end and no
  backtick; `when` is not blank (`invalid-session-link`). Report `flow <id> session link: approximated (instructions in CLAUDE.md;
  Claude Code decides whether to send)`; without a coordinator it is `not-compiled (no coordinator: no CLAUDE.md to render the flow into)`.

With `herdr` on (see [Herdr.app](herdr.md)), the paragraph of a flow whose `to` is a Herdr address tells the model to use `hc send --wait` in a Herdr terminal (`HC_TERMINAL_ID` set) and `SendMessage` otherwise, and its report line becomes `approximated (instructions in CLAUDE.md: hc send in a Herdr terminal, else SendMessage; Claude Code decides whether to send)`; any other `to` keeps the paragraph above.

The session link is **guidance, nothing else**. `link` writes no setting (no `crossSessionInbound`), no permission
rule for `SendMessage` or `ListAgents`, and no hook; the delegation gate does not judge `SendMessage` either
([Policy gate](policy-gate.md#limits)). Whether the model sends the message is its own decision, and no hook of ArmadAI observes it.

What the target requires, from the documentation of Claude Code (`cross-session-messaging`, read again on 2026-11-12):
- Version: "Cross-session messaging requires Claude Code v2.1.224 or later on macOS and Linux, including Linux inside WSL 2. On native Windows, it requires Claude Code v2.1.234 or later."
- Names: "A session answers to the name you set with the `/rename` command or the `--name` flag. When you don't set one, Claude Code names the session itself."
- **A session that bypasses permission prompts holds the messages it receives.** "The receiving session bypasses permission prompts: Claude Code holds each message for your approval. It delivers one only when the sending session identifies itself as also bypassing." In an interactive terminal session Claude Code then opens an approval dialog showing the sender and a preview: Approve delivers that one message, Deny drops it, and a dialog left unanswered past `dialogExpiry` (five minutes by default) is closed and the message dropped. A VS Code, Desktop or `-p` session cannot show the dialog and keeps the message until the same deadline. So the question reaches that session only if someone answers in time; otherwise it expires, and the section falls back on the journal, which is a file. A session that is to receive questions is best run without that mode.

<a id="the-chained-status-line"></a>
**The chained status line.** `ui.status_line: true` writes the `statusLine` of the project
(`armadai __claude-statusline`) with `refreshInterval: 5`: the refresh interval of your own status
line is replaced by ours, 5 seconds, since only one `statusLine` runs. That command first runs your
user `statusLine` (`$CLAUDE_CONFIG_DIR/settings.json`, else `~/.claude/settings.json`; a command of
the `command` type, not ours) with `sh -c`, the same JSON on stdin and a limit of 3 seconds, then
prints its output and the flow line on the next row. Failing (non-zero), too slow or with its command missing, your
bar shows nothing and the flow line ends with two spaces and the marker `[status bar failed]`
(the marker alone without a flow line); with no user bar there is no marker; the exit code is
always 0. Only a bar that goes over the 3 seconds has its whole process group killed, so no child of it lingers; a bar that ends in
time, even one that fails, is left alone, and so is anything it detached. The chain sets
`ARMADAI_STATUSLINE_CHAINED=1` for your command, so a user bar that is ours does not call itself.
Unix only (Windows shows the flow line alone, never the marker). The report line is `chained after your user status
line when there is one`.

Cost, measured on 2026-11-12 with the development binary, `{}` on stdin, an isolated `HOME`: 20
runs each without a user bar (a median of 11 ms, the first, cold run 699 ms) and with a bar that
prints `bar` (a median of 25 ms, about 14 ms more); with a bar that sleeps 5 s, 3 runs only, a median
of 1016 ms (the longest 1026 ms), the 1 s limit then in force plus about 16 ms, never the 5 s (measured before the limit went to 3 s, not repeated). A real bar such as ccstatusline was not measured.

**Commands use `.claude/commands/`**, the format Claude Code documents as merged into skills
whose files "keep working" (skills page, read on 2026-10-21): a legacy format that may be
removed one day; the fallback would be a skill with `disable-model-invocation: true`. A skill and
a command of the same name both give `/<name>` and the skill wins, hence the
`command-shadows-skill` error. Commands depend on no agent: `link --agents x` writes them all.

The order of the keys of a generated subagent frontmatter is not a contract: `model` may move
from one version to the next (the YAML is equivalent).

Capabilities never produce `tools` (Claude Code's inheritance is kept): `deny` adds the tools to
`disallowedTools` (`read`: Read, Grep, Glob; `write`: Edit, Write, NotebookEdit; `shell`: Bash;
`web`: WebFetch, WebSearch; `delegate`: Agent); `allow` is the default; `ask` is reported
`approximated` (Claude Code asks per project or session, not per agent).

`settings.json` is merged, never overwritten: your keys, hooks and permissions are kept, in their
order (`link` and `unlink` never reorder them); a hook identical to one link would add is left to
you and reported, with the way to adopt it: `armadai link --adopt-hooks` takes over the hooks
identical to the ones link adds (on a clone or a worktree, where `.armadai/link-manifest.yaml`,
git-ignored, is missing), and `unlink` then removes them. The option adopts hooks only: a
`permissions` rule identical to one of yours is never claimed. An event array, or a `hooks` object, that was empty in your file and held only adopted hooks is removed by `unlink` with them. The file is rewritten
only when its value changes, and the JSON layout is then normalised (reported). Flows are
guidance in `CLAUDE.md`; under `strict`, the delegation topology is enforced by the gate.

`native.claude.permissions` is merged list by list into the `permissions` of the file (every key
holding a list: `allow`, `ask`, `deny`, `additionalDirectories`, …): your rules are kept, the
project's rules are added after them without duplicates, and `unlink` removes only the rules
link added. Another value (for instance `defaultMode`) keeps the whole-value rule: a different
value of yours is an error that names both values (``key `permissions.defaultMode` is already set
to another value: "plan" (link writes "acceptEdits")``) and nothing is written. Claude Code
evaluates `deny` first, whatever the file ([permissions](https://code.claude.com/docs/en/permissions.md),
checked 2026-10-28): a `deny` rule link adds that your `allow` lists too, character for
character, is reported (`permissions.deny <rule>: compiled (also in your permissions.allow:
Claude Code applies deny)`). A rule whose pattern merely overlaps one of yours
(`Bash(git *)` against `Bash(git push:*)`) is not seen. A binary older than this version
(1.0.0-rc.8 and before) ignores the `permissions` record of the manifest: its `unlink` leaves the
rules link added.

## Permission levels (`grant`)

`policy.grants` of `project.yaml` declares named levels, each a list of native permission rules
(see [Project format](project-format.md)). A level is **inactive** until you switch it on:

```bash
armadai grant                             # the levels and their state
armadai grant push --until publish        # until a delegation to the step `publish` is recorded
armadai grant push --for 2h               # for 30m, 2h, 1h30m...
armadai grant push --until-time 18:00     # until that local time (tomorrow when it has passed)
armadai revoke push                       # switch one level off
armadai revoke --all
```

```
grant levels (policy.grants)
  push  inactive  Push feature branches
```

A bound is required, from the command or from `until:` in the level; one typed on the command line
replaces the level's. `--for` and `--until-time` exclude each other (the command refuses both);
`--until` combines with either, and the level then ends at the first of the two. `--until <step>` is `<flow>/<step>`, or a step id held by one flow only; it
needs the delegation markers that `link` makes Claude Code record (see
[Flow status](flow-status.md#the-delegation-marker)), so run `armadai link --target claude` first.
The state is kept per checkout, in `<git dir>/armadai/grants.yaml` (outside git, `.armadai/state/grants.yaml`
of the project, git-ignored with the rest of `state/`); the hook of each
rule reads it at every call, so an expiry holds without anything running in between. A project in a
sub-folder shares the state of its checkout with any other project of that checkout. If a `.git`
does not lead to a git directory, `grant` and `revoke` refuse (`grant refused: <path>/.git does not lead to a git directory, ...`); run
`git worktree repair`. The old `.armadai/state/grants.yaml` is never read or touched: while it exists,
each `grant` prints a note on stderr, and a level opened before this version is off; delete the file
to drop the note. `journal add` and `journal show` refuse the same way, whatever `sessions.journal_dir` names (`journal refused: <path>/.git does not lead to a git directory, ...`). `link` and the other project commands stop their climb at the nearest `.git` of any kind, a link that leads nowhere included, so they never reach a project above it. The flow journals stay under the project root, not in the git directory. A grant never
lifts a `deny`: a level whose rule is, character for character, a `deny` rule of
`.claude/settings.json` or `.claude/settings.local.json` is refused, and one that equals a
`native.claude.permissions.deny` rule is the validator error `grant-over-deny`.
A level with no `Bash(...)` rule has no hook to answer anything: `armadai grant` refuses it (`grant <level> has no Bash rule to answer; list its rules as Bash(...) in policy.grants, other rules are never granted`, exit code 1) and writes no state.

**What `link` writes.** For each `Bash(...)` rule, a `PermissionRequest` hook with matcher `Bash` and `if` set to
the rule, running `armadai __claude-grant <level>` (hidden command: it reads the hook JSON on stdin,
answers `allow` only while the level is active and the call is covered, and prints nothing
otherwise, which leaves Claude Code's own prompt). Three `deny` rules guard the state:
`Bash(armadai grant *)`, `Edit(/.armadai/state/grants.yaml)` (the state outside git) and
`Edit(//**/armadai/grants.yaml)` (the state under a git directory, which is outside the project
folder that a `/path` rule is anchored to; `//` anchors at the filesystem root, see
[the permissions page](https://code.claude.com/docs/en/permissions)). The state of a checkout is
`<git dir>/armadai/grants.yaml`, and the hook of a checkout reads that one only; when the `.git` of the
checkout does not lead to a git directory the hook gives no opinion. `unlink` removes the hooks and the
rules it added (yours are kept) and, for the `claude` target, deletes the state file of the checkout
where it runs, which switches every level off there; the file of the versions before this one
(`.armadai/state/grants.yaml`) is not touched.

The `Edit(/.armadai/state/grants.yaml)` guard covers the state of a project outside git only when that
project is the root of the Claude Code session; it is a convenience guard, not a boundary.

**What a level covers, and what it does not.**

- A level answers **`Bash` commands only**. A rule on another tool (`Edit(...)`, `Read`, an MCP
  tool) gets no hook (validator warning `grant-unsupported-rule`): put it in
  `native.claude.permissions.allow`.
- It gives **no opinion**, so Claude Code asks as usual, for a command that is compound or uses
  `$`, quotes, a redirection, a glob or a character outside ASCII, for one that names `armadai` or
  `grants.yaml`, and for any command run from inside `.armadai/`. `cargo test -p armadai-model` is
  therefore never granted: it names `armadai`.
- `*` crosses spaces: `Bash(git push origin feature/*)` also covers `git push origin feature/x
  HEAD:master`.

**This is not a security boundary.** Claude Code says a rule covers the call it usually produces and
is not a boundary around the program (permissions page). The checks above stop an accident or a
naive attempt, nothing more. Under a broad level (`Bash(cp *)`, `Bash(python *)`, `Bash(*)`), an
agent can still rewrite the state through a copied folder, a link prepared beforehand, or an
interpreter that runs code the hook never reads; in `acceptEdits` mode, `cp`, `mv`, `mkdir` and `rm` inside the
project run without a prompt, so a copied folder is prepared silently (a prepared link is not
silent for that reason: `ln` is not in that list; permission-modes page, read 2026-11-10). Write narrow levels: full commands with fixed arguments (`Bash(git push origin
feature/menu)`), never an interpreter, a shell, `env`, `xargs` or a bare `*`.

**Who runs it.** `grant` is for the person at a terminal. It refuses to run in a shell of a Claude
Code session (`CLAUDECODE` is set), and the `deny` rule stops the plain form from an agent; but
`env -u CLAUDECODE armadai grant ...` lifts the refusal, so this stops an accident, not a determined
agent.

**Local time.** `--until-time` and the times of the list are in your local time zone. A time the
zone skips (the spring change) is refused (`02:30 does not exist in your time zone`); a time it
has twice (the autumn change) is the first one.

**A worktree linked to a checkout.** When a pinned worktree's `.armadai` is a symbolic link to
another checkout (see [Starter packs](starter-packs.md#pinning-a-pack-per-checkout)), `grant` and
`revoke` act on the checkout where you type them: the level is switched on or off for that worktree
only, never for the one its `.armadai` leads to. `link` and `unlink` refuse in that setting;
`grant` and `revoke` do not.

## OpenCode

Target: OpenCode 2.x only (checked against [the agents page](https://opencode.ai/docs/agents/),
[the config page](https://opencode.ai/docs/config/), [the rules page](https://opencode.ai/docs/rules/)
and the 2.x code; 1.x is not supported). OpenCode 2.x reads, in a project: `.opencode/agents/*.md`,
`opencode.json` at the root, `AGENTS.md` (the 2.x code looks for `AGENTS.md` only; the rules
page also mentions `CLAUDE.md`), the files
listed under `instructions` in `opencode.json`, and the skills of `.opencode/skills/`. Link writes
nothing else: `.opencode/instructions.md`, written by the former linker and read by no OpenCode
version, is no longer produced (a previous one is removed as a stale file while unchanged).

| Declared | Produced | Report |
|---|---|---|
| agent `<id>` | `.opencode/agents/<id>.md`: `description`, `mode: subagent`, `model` (see below), `temperature`, `permission`; the body is the prompt, ending with the `STATE: <state>` instruction when the agent holds a step with `states:` or a failure path (see [Flow status](flow-status.md)). No other key: OpenCode sends an unknown frontmatter key to the provider as a model option | `compiled` |
| coordinator | its agent in `mode: primary`, its prompt followed by a `## Delegation` section; `opencode.json`: `default_agent: <id>` (left out when `--agents` skips the coordinator and no previous link wrote its file) | `compiled` |
| team and flows | `.opencode/armadai-team.md` (in the output folder), listed under `instructions` in `opencode.json`: the agents by id and the flows (steps, states, transitions), described neutrally since every agent reads it. Written when there is a coordinator or a flow | `team file: compiled` |
| skill `<id>` | `.opencode/skills/<id>/`, every file byte for byte | `compiled` |
| `skills:` of an agent | `permission.skill`: `"*": deny`, then `<id>: allow` for each; the prompt says to load them with the `skill` tool | `compiled` |
| `slots:` of an agent (coordinator included) | the skills filling them are added to the loading prescription. A slot never restricts: only an agent with declared `skills:` gets `permission.skill` (`"*": deny`, then its skills and its slot skills as `allow`); an agent without `skills:` gets no `permission.skill`, slots or not, and keeps every skill, as under Claude Code where a slot preloads without restricting | `agent <id> slot <s>: compiled (<skills>)` (a skill of a standards pack followed by ` from <pack>`), or `not-compiled (no skill fills it)` |
| command `<id>` | `<output>/commands/<id>.md` (`.opencode/commands/` by default): `description`, then `native.opencode` keys; the body is the template | `compiled`; `approximated (argument_hint has no OpenCode equivalent)` when it has an `argument_hint` |
| flow | guidance in the team file | `approximated (guidance only)`, `compiled` under `strict` |
| `policy.delegation: strict` | `permission.task` of each agent: `"*": deny`, then `allow` for each target the flows permit (same rule as the Claude [policy gate](policy-gate.md)) and the `free_agents`; the main-thread rule on the built-in `build` and `plan` agents (`agent.build.permission.task`, `agent.plan.permission.task` in `opencode.json`); `experimental.subagent_depth` the longest delegation chain of the flows (1 to 8) | `compiled (enforced by OpenCode permissions)`; primary agents of your own outside `.armadai/` are not covered |
| `policy.delegation: off` | no `permission.task` | flows `approximated` |
| capabilities | `deny` / `ask` on the agent's tools: `read` -> `read`, `grep` and `glob`, `write` -> `edit`, `shell` -> `shell`, `web` -> `webfetch` and `websearch`, `delegate` -> `task`; `allow` is OpenCode's default | `compiled` |
| automation | nothing (it would need an OpenCode plugin) | `not-compiled` |
| `native.opencode` of an agent | merged into its frontmatter after the generated keys; a key colliding with a generated one is an error | `compiled` |
| `native.opencode` of project.yaml | merged into `opencode.json` as owned keys | `compiled` |

**Models.** By default an agent gets no `model`: it inherits the model of the OpenCode session
(`model: approximated (inherited from the OpenCode session)` when it has a tier).
`native.opencode.model` (a `provider/model` string) is always written as is. A tier can also be
mapped per machine in your user configuration, `~/.config/armadai/config.yaml`:

```yaml
model_tiers:
  opencode:
    fast: <provider>/<model>     # each value as `opencode models` lists it
    max: <provider>/<model>
```

A tier left out keeps the session's model.

A mistake under `model_tiers` (an unknown tier such as `medium`, a value that is not a string) only blocks `link --target opencode`, which names the key; every other command reads the file anyway and prints a warning.

The link output then depends on that file for this key only, and the report says where the model
comes from. A model without a provider (no `/`) is not written and reported. `link` stays
offline: nothing is looked up.

**Under `strict`, `build` and `plan` change.** Switching to OpenCode's own `build` or `plan`
agent (Tab) must not get around the declared topology, so link restricts their delegations too.
Their other settings are left alone, and `unlink` removes the rule.

**`opencode.json` is shared with you.** It is merged, never overwritten: link owns only the keys
and array entries it adds (`default_agent`, its `instructions` entry, `agent.build.permission.task`,
`agent.plan.permission.task`, `experimental.subagent_depth`, the `native.opencode` keys), recorded
in the manifest; your keys and your `instructions` entries are kept, in their order (OpenCode
permission rules are ordered: the last match wins). A key you already set to another value than
the one link wants (for instance `default_agent` or `experimental.subagent_depth`) makes the link
fail before any write (``key `default_agent` is already set to another value: "mine" (link writes "lead")``), as does an owned
value you changed by hand since the last link (``key `…` was changed by hand since the last link``):
remove or restore it, then link again. A key no longer wanted is
removed on the next link, and a file link created is removed once it owns nothing in it
(`removed: link created it and no owned key is left`). An `opencode.jsonc` stops the link before
any write (rename it to `opencode.json`), and `unlink` checks it can undo every shared file
before removing anything (a comment added to `opencode.json` stops it with nothing removed).
`AGENTS.md` and `CLAUDE.md` are never created nor modified: they are yours.

`native.opencode` of project.yaml may not name a key link owns: `default_agent` with a
coordinator, `instructions` with a team file, and, under `strict`, the whole top-level `agent` and
`experimental` keys (they are not merged in depth). A key holding a `.` is always refused. Each
is an error naming the key. A native file `.armadai/native/opencode/opencode.json` collides with the generated
`opencode.json` and is an error too: use `native.opencode` of project.yaml.

## Codex, Copilot

Their output is the one of the former linkers, fed from the canonical model: one agent file per
agent, the coordinator in the target's instructions file (`AGENTS.md`,
`copilot-instructions.md`), skills copied. Flows, automations, capabilities, agent skills, slots and the
policy are reported `not-compiled` for now; each command is `not-compiled (no command support yet)`. Models are chosen offline, from the static tier
table: `native.<target>.model`, else for Codex the tier (default `pro`) as an OpenAI model;
Copilot files carry no model.

## Files link did not write

A file that exists with other bytes is left alone unless `--force`: its report line becomes
`not-compiled (file exists and was not written by link (use --force): <path>)`. A file still
exactly what link wrote last time (per the manifest) is link's own output and is rewritten when
its source changed. A file the previous link wrote and that is no longer produced is removed
while unchanged (`stale … removed`), else left in place and reported.

## The Link Manifest

`armadai link` records what it wrote in `.armadai/link-manifest.yaml`, grouped by target: the
target's output root, the directories `link` itself created, and one entry per file with its
`produced_by`, its `outcome` (`created` or `skipped`), and — for `created` — the `sha256:` digest
of the bytes written.

It also records the files `link` **patched** rather than wrote whole (`patched`): the ArmadAI
block of the root `CLAUDE.md`, the hooks (and `native.claude` keys) it added to
`<output>/settings.json`, and the keys and `instructions` entries it owns in `opencode.json`, as
exact values. `armadai unlink` reads that manifest and applies the
inverse of each recorded outcome, so it removes exactly what `link` produced and nothing else —
including files whose agent has since been removed from the project, which is the case no amount
of regeneration can recover — then forgets the target.

A pack installed by copy (`init --pack`) is recorded in a `packs:` section (source, version, and the
digest of each file the install wrote), which `armadai pack update` reads. The section is
optional, and a binary older than pack management that rewrites the manifest drops it.

The manifest is data on disk, so `unlink` treats it as untrusted input: it re-derives the target's
output directory from the project config and refuses the manifest wholesale if the two disagree,
and it refuses any individual entry or recorded directory that resolves outside the target's own
root, onto that root itself, or that corresponds to no file `link` recorded creating.

A manifest that git tracks (it may have come with a clone) is not trusted at all: `link` and `unlink`
ignore it, as if it were absent, never write it, and say so on stderr; run `git rm .armadai/link-manifest.yaml`
to stop tracking it. `link` adds `link-manifest.yaml` to an existing `.armadai/.gitignore` that lacks it.
While it is tracked, `init --pack` and `pack update` of a pack installed by copy refuse before writing anything.

`unlink --agents x` removes the files of those agents and, as for the skills, every command (a
command belongs to no agent). Directories link created are removed once empty, except the
target root itself (`.claude/`, `.opencode/`…), which `unlink` never removes: it stays, empty.

The files of the `armadai-ui` plugin are the only ones `link` writes under `.armadai/`, and only
inside `.armadai/plugins/armadai-ui/`, with no symbolic link on the way; `unlink` removes them and
the folders `link` created, and takes back only the two `settings.json` entries it added (your own
`enabledPlugins` and `extraKnownMarketplaces` entries stay). On a fresh clone, where the manifest
is missing, `unlink` leaves the plugin and says so
(`.armadai/plugins/armadai-ui/ not removed: no manifest records what link wrote there`).

**Clone.** The plugin is versioned, the manifest is not. On a clone, `link` finds the plugin
already there with no record of it and owns nothing of it, neither its files nor its two
`settings.json` entries: identical, it reports `ui.subagent_status_line` as `approximated`
(`existing identical plugin kept, not owned: unlink leaves it`) and `unlink` leaves it whole;
partial or edited, it writes nothing, reports `not-compiled` naming the first element that
differs (`existing plugin differs from what link writes at <element>, not owned: link leaves
it; remove it to let link write it`), and `--force` does not change that. To remove the plugin
from such a clone, delete the folder and the two entries by hand, or run `unlink` on the
machine that wrote it.

`--dry-run` writes no manifest. When no usable manifest exists — a fresh clone, a deleted
`.armadai/`, or a project linked before the manifest existed — `unlink` says so and falls back to a
content-match guard: it recompiles the project and removes a file only when its bytes still match
what `link` would write now, byte for byte. It never touches `settings.json`, `CLAUDE.md` nor `opencode.json` in
that mode ("hooks/CLAUDE.md block not removed: no manifest"): without the record, nothing there
is provably link's. Re-run `link` to write a manifest.

## Unlink Output

Each file `unlink` considers is reported as one of:

| Outcome | Meaning |
|---|---|
| `deleted` | recorded as `created` and still byte-for-byte what `link` wrote |
| `kept (hand-written — link recorded it as skipped)` | `link` found it already there and left it alone |
| `kept (content differs from what link wrote)` | edited since linking; removing it would be data loss. Without a manifest the fallback says only `kept (content differs)` — it compares against freshly generated content, not a recorded digest |
| `kept (cannot verify …)` | unreadable, or a digest algorithm this build doesn't recognise |
| `kept (broken symlink …)` | the link is on disk but its target is gone, so its content can't be checked. It is **not** "already absent" |
| `already absent` | nothing at that path at all |

Refusals — a manifest item outside its trusted root, one naming the target's own root, or one
matching no recorded file — go to **stderr** in both the real pass and `--dry-run`, beside the
summary line that points at them, while the per-file outcomes and the closing
`Unlinked '<target>': …` counts stay on stdout. Each refusal names *which side* is at fault: the
manifest's own text ("the manifest may be corrupt or forged"), or the filesystem ("something on
the filesystem does, most likely a symlink along the path") under a manifest that is intact.
`unlink` keeps no record of how the filesystem looked when `link` ran, so it can say which side
puts a path where it is — never that anything changed since.

**A refused item makes `unlink` exit non-zero**, and `--dry-run` mirrors that: it applies the same
guards, prints the same refusals, and exits non-zero wherever a real run would. Only one thing it
deliberately does not mirror: whether a recorded directory is still empty on disk. The real pass
checks that *after* deleting the files inside it, so the preview reports directories as "eligible
for cleanup" rather than "will be removed".


## A project linked to Gemini

Gemini CLI is no longer a target: `link --target gemini` and `unlink --target gemini` are refused
as invalid values. A project linked to Gemini by an earlier version keeps its generated files and
its `gemini:` entry under `targets:` in `.armadai/link-manifest.yaml`. Clean it up by hand:

1. Delete the files listed under `targets: gemini:` that have `outcome: created` (by default
   under `.gemini/`), after checking you have not edited them since. Leave the entries with
   `outcome: skipped`: those are hand-written files `link` found and never wrote. Then remove the
   now-empty directories listed in that block's `created_dirs`.
2. Remove the `gemini:` block under `targets:` of `.armadai/link-manifest.yaml`.
3. If `.armadai/project.yaml` lists `gemini` under `targets`, remove it (the validator reports
   it as `unknown-target`).

Until you do, the `gemini:` entry is left alone: `link` and `unlink` on the other targets keep
working with it in place. Alternatively, run `armadai unlink --target gemini` with the previous
version before upgrading.

## See Also

- [Project format](project-format.md) — the files `link` reads
- [Herdr.app](herdr.md) — the opt-in Herdr integration
- [Policy gate](policy-gate.md) — enforcing the declared topology in Claude Code
- [Getting Started](getting-started.md) — installation and first steps
