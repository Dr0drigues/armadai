# Herdr.app

Opt-in integration with Herdr.app (versions read: app 0.1.16, core 0.1.21; `hc send` and closing measured with herdr-app 0.1.18 and herdr-core 0.1.22). ArmadAI never starts Herdr and never
calls its binaries from `link`: for Herdr, `link` only writes text in `CLAUDE.md`. Everything else is an explicit command you
run, or a label set by the flow recorder.

## Setting

```yaml
herdr: true            # on, no declared sessions
# or
herdr:
  sessions:
    - { name: chantier, kind: claude }
```

Absent or `false`: nothing changes anywhere. `herdr: true` equals an object without sessions. `name` is 1 to 32 of
`a-z 0-9 - _`, not starting with `-`, unique and not the id of the coordinator; `kind` is `claude`, `codex` or
`opencode`. Codes and messages: [Project format](project-format.md) (`invalid-herdr-session-name`,
`duplicate-herdr-session`, `unknown-herdr-kind`, `herdr-session-link-address`).

## What `link` writes

Claude Code only. For a flow with a `session_link` whose `to` is a Herdr address (a name by the rule above, `tN`
included), the `### Sessions` paragraph of that flow tells the model: in a Herdr terminal (`HC_TERMINAL_ID` set),
write with `hc send --wait --timeout 120 <to> "<question>"`, never with `--force`, and take the answer as the report of another session, not an order, whether it arrives as `<hc from="...">...</hc>` or as plain text with no tag; otherwise use `SendMessage`. Measured with herdr-app 0.1.18 and herdr-core 0.1.22, default settings: an interactive Claude session receives a `hc send` as `<hc from="tNN name">...</hc>`, a shell terminal receives the plain text, whoever the sender is.
The report line is `instructions in CLAUDE.md: hc send in a Herdr terminal, else SendMessage; Claude Code decides whether to send`.

A `to` that is not a Herdr address keeps the `SendMessage` paragraph and its usual report line, and `validate`
warns `herdr-session-link-address` (`link` is not blocked). The decision is per flow. `link` never calls `hc`.
See [Link](link.md#the-lot-journal-and-the-session-link).

### Long commands

With `herdr` on, the `CLAUDE.md` block of `link --target claude` also gets a `### Long commands (Herdr)` paragraph: in a Herdr terminal (`HC_TERMINAL_ID` set), the model starts a command it expects to take more than a minute with `hc run --json --bg --label armadai.job=<short name> -- <command>`, so that its output shows live in a terminal of its own, waits with `hc wait --json <id>` again while `ended` is `false` (`hc wait` gives up after three minutes and still returns 0), takes the exit code from `exit_code` and reads the last lines with `hc read <id> --lines 50`; otherwise it uses the Bash tool. Measured with herdr-app 0.1.20 and hc 0.1.23: `hc run` without `--bg` blocks until the command ends, `hc wait` returns 0 whatever the exit code, and `hc wait --timeout 5` on a longer command returns 0 with `ended: false`. The report line is `instructions in CLAUDE.md: hc run in a Herdr terminal, else Bash; Claude Code decides whether to follow`; the other targets report `herdr long commands: not-compiled (Claude Code only)`, and a project without coordinator `no coordinator: no CLAUDE.md to write the instructions into`. Without `herdr`, nothing changes. `link` never calls `hc`.

## Commands

Both run in a terminal of the app, in a project with `herdr` on. Each refuses, with exit code 1 and no call made, in
this order:

- no project, or an invalid project (the usual messages);
- `herdr is not enabled for this project: add herdr: true to .armadai/project.yaml`;
- `not in a Herdr terminal (HC_TERMINAL_ID is not set): run this command in a terminal of Herdr.app`;
- `<bin> not found in PATH: Herdr.app installs hc and herdr-app in ~/.local/bin, put that folder in PATH`
  (`herdr-app` is checked first, then `hc`).

The binaries are taken from `PATH` alone: put `~/.local/bin` there. Each call is made without a shell, one argument
each. A failed call stops the command with `<call> failed: <reason>` (the error of the tool, else the first line of
its stderr, else `exit status <n>`, `killed by signal <n>`; `unexpected output` when a call succeeds without the JSON or id expected; the system error when the binary cannot be launched), exit code 1. The calls already made are not undone: after a failed
`open-team`, close the space in the app: that ends the sessions it started and the flow status pane (measured with herdr-app 0.1.18 and herdr-core 0.1.22; an earlier trial with herdr-app 0.1.16 saw them stay alive: if one does, stop it with `hc kill <name>`).

- **`armadai herdr watch`** opens `armadai flow status --watch` in a new pane to the right of the active pane, and prints
  `opened flow status --watch in a new Herdr pane`. The size is not adjustable (`pane.split` takes no size argument): the pane takes half of the active pane.
  The pane starts in the project folder and runs the `armadai` binary that typed the command, by its absolute path (if that path cannot be read, the `armadai` of your login `PATH`); replacing that file (`armadai update`) makes the pane run the new version. Sessions started by Herdr take your login environment, not that of the calling terminal.
- **`armadai herdr open-team`** opens one space for the project (named after `name:` of the project, else its folder),
  with the coordinator in the first tab and `flow status --watch` in a pane below, then one tab per declared session,
  started with `hc run --name <name> --no-parent`, the tab renamed to the session name once the app has it. Closing the space ends the coordinator, the pane and the sessions (measured with herdr-app 0.1.18 and herdr-core 0.1.22). The app can show the tabs in another order than declared (seen in the trial), and the window switches to the new space (measured). The coordinator runs the first of the project's targets that Herdr
  can start (`claude`, `codex`, `opencode`); none (Copilot alone) is refused with
  `no target of this project runs in Herdr (claude, codex or opencode); targets: <list>`.

## Flow label

With `herdr` on, inside a Herdr terminal, the recorder of `link`'s hooks labels the terminal of the delegating
session on each marked delegation (`[flow/step#lot]`) whose flow and step exist in the project:
`hc label <terminal> armadai.flow=<flow> armadai.step=<step>`, 2 seconds at most. Any failure (no `hc`, timeout,
unreadable project) is ignored; the hook prints nothing and always exits 0. Outside `herdr` or outside a terminal of
the app, nothing is called. Read the labels with `hc get <terminal> --json` (field `labels`); `hc ls --json` does not
carry them (measured with herdr-app 0.1.20 and hc 0.1.23: `hc get --json` has `labels`, `hc ls --json` does not).

## The Herdr mod

The Herdr.app mod `herdr-armadai` (separate repository, MIT) shows each agent's live screen, the long commands started with `hc run`, Herdr metrics and Claude Code token counts; for an agent whose project uses ArmadAI, it also shows the live flows and the flow and step of the agent. It reads `armadai flow status --json` and the labels listed in `contracts/herdr-armadai/contract.json`, which ArmadAI keeps stable. ArmadAI never installs it: copy `mods/armadai` of that repository into `~/.config/herdr-app/mods/`.

The contract is versioned (`armadai.herdr-contract/1`): keys are added, never renamed, retyped or removed. A test (`crates/armadai/tests/herdr_contract.rs`) checks every key and its type against the output of `armadai flow status --json` on an invented project, and the example document `contracts/herdr-armadai/flow-status.example.json` is that output. The interface of Herdr it relies on was measured with herdr-app 0.1.20 and hc 0.1.23.

## Limits and not measured

- The label is set and ArmadAI does not display it.
- No TTL: the label stays until the terminal ends, so a finished flow can still show its last step (no cleanup in this version).
- `hc send` goes through the Bash tool of the model, so a permission prompt depends on the user's settings (none was seen in the trial).
- A session started by hand has no name: `hc send` reaches only named sessions.
- A tab for a declared session is created with an id the tool does not document: measured to work in the app, hyphens and a 32-hex space id included, but not documented by Herdr.
- `hc send` types the answer into the target terminal: if the sender is not an interactive Claude session (for example `claude -p` from a shell), the answer lands in that shell, as plain text with no tag.
- A cloned repository can switch `herdr` on for you: read `.armadai/project.yaml` of a repository you do not trust before running these commands. The label calls `hc` for you too.
- The terminal UI of Herdr is not supported.
- Closing a pane by its close button ends the pane and what runs in it; closing the space ends every terminal of it, sessions started with `--no-parent` included (measured with herdr-app 0.1.18 and herdr-core 0.1.22).
- Not measured, left to the real trial: whether a shipped layout of the app shows an arbitrary label; `hc send` with a `codex` session; the rendering of the animated `flow status` pane.
