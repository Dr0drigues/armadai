# Team documents

A team that works with ArmadAI produces documents: step deliverables, a page that describes the
team, notes on what was learned. `docs` in `.armadai/project.yaml` gives them one folder and one
header, and ArmadAI keeps them in line with it:

- `armadai link` writes the page that describes the team (`team.md`) and compiles the
  doc-writing instruction into the agents that write deliverables;
- `armadai validate` checks the header, the name and the state of every document of the folder.

The feature is opt-in. Without `docs`, `link` and `validate` do exactly what they did before and
read no document.

## Turning it on

```yaml
# .armadai/project.yaml
schema_version: 1
coordinator: lead        # the agent that gets the short version of the instruction
targets: [claude, opencode, codex, copilot]
docs: {}                 # the default folder, docs/team, and no exclusion
```

```markdown
---
description: Writes the step deliverables
docs: write              # this agent receives the doc-writing instruction
---
```

Then run `armadai link`. With a coordinator and the four targets above, the report gains these
lines (sorted by target; without a coordinator, the Claude Code line says
`full text in the agents marked docs: write; no coordinator: no short text`):

```
claude: docs instruction: compiled (full text in the agents marked docs: write, short text in CLAUDE.md)
codex: docs instruction: not-compiled (Claude Code and OpenCode only)
copilot: docs instruction: not-compiled (Claude Code and OpenCode only)
docs: team page: compiled (docs/team/team.md)
opencode: docs instruction: compiled (full text in the agents marked docs: write, short text in .opencode/armadai-team.md)
```

Codex and Copilot do not receive the instruction yet (tracked in issue #631); `validate` checks
the documents whatever the target.

A pack may declare `docs` too. The merge replaces the key as a whole: if the project has a `docs`
key, it replaces the pack's, `exclude` included; otherwise the pack's applies.

`validate` reads the documents only when the project itself is valid: a `docs` that does not
validate (`invalid-docs-dir`, `invalid-docs-exclude`) is reported and its folder is not read until
you fix it.

## The folder

`docs.dir` names the folder, relative to the real folder that holds `.armadai` (the link of
`.armadai` is followed, so every checkout that shares one `.armadai` reaches the same folder). The
default is `docs/team`. The path must be on one line, relative, without a `..` segment, and
outside `.armadai/` and `.git/` (`invalid-docs-dir`).

`team.md`, at the root of the folder, is written by `armadai link` from `.armadai/` (agents,
delegation, flows, commands). Do not edit it: the next `link` regenerates it. A page that is
already up to date is left as it is (`up-to-date` in the output).

**When `link` asks.** `link` replaces `team.md` without asking when it wrote it and nobody
edited it. It asks first in three cases, with a default answer of no:

- a `team.md` that `armadai link` did not write;
- a `team.md` edited since the last `link`;
- a docs folder reached through a symbolic link.

In a terminal, `link` asks. Without a terminal (a script, a CI job, an agent, `--dry-run`), it
writes nothing for the page, reports `docs: team page: not-compiled (...)` with the reason, and
compiles the rest. `armadai link --confirm-docs` accepts these cases without a terminal.
`--force` does not confirm the team page: it keeps its meaning for the files of the targets.
Whatever the answer, `link` never writes into `.git/` or `.armadai/`.

`docs.dir` may itself be a symbolic link. `validate` reads the folder through it; only `link`
asks before writing through it.

**What `validate` reads.** Every `*.md` under the folder, subfolders included. A symbolic link to
a `.md` file is read as that file; a symbolic link to a folder is never entered (so a link back
to a parent cannot loop). A file or folder that cannot be read is reported by its own path
(`doc-missing-header`, `<path> cannot be read: <system error>`) and the other documents are still
checked.

### Turning it off

`armadai unlink` removes the page with the last target (not under `--agents`, and not while
another target is still linked). It removes `team.md` only if it is still what `link` wrote, and
the folders `link` created only if they are empty, so your deliverables are never touched:

```
docs: removed docs/team/team.md
docs: would remove docs/team/team.md
docs: kept docs/team/team.md (edited since link wrote it)
```

(`would remove` is the `--dry-run` line.) Removing `docs` from `project.yaml`, or changing
`docs.dir`, makes the next `link` retire the old page the same way.

### Known limits

- Two checkouts that share one `.armadai` (a main checkout and a worktree) share the record of
  the page. `unlink` in a worktree removes the page of the main checkout too, because the record
  is shared.
- With a shared `.armadai`, empty `docs/` folders can stay behind after `unlink`: delete them by
  hand.
- If you move `.armadai` by hand to a shared folder, the old page stays where it was, with no
  report line: delete it by hand.
- A `link` that fails in the middle of the docs step can lose the page; the next `link` writes it
  again.
- A record whose root is not this project (a manifest copied from elsewhere, or edited by hand) is
  not trusted. Nothing is removed, and the report says
  `docs: stale <path>: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)`. That line shows the path as it is recorded, not relative to the project.

## Not versioned? Pick a folder outside the application

To keep the documents outside the application, make `docs.dir` a symbolic link to a folder
elsewhere: `validate` reads through the link, and `link` asks before writing through it. (The path
`docs.dir` itself must stay inside the folder that holds `.armadai`, with no `..` segment; you can
also add the folder to your ignore rules.)

Choose a folder outside the application if the documents must not be versioned in it: ArmadAI never ignores or commits the docs folder.

## The header

Every document starts with a YAML header between two `---` lines. The keys are English.

| Key | Used by | Meaning |
|---|---|---|
| `type` | every document | `run`, `team`, `index` or `deliverable` |
| `state` | every document | `draft`, `final` or `obsolete` |
| `lot` | deliverable | the lot the document belongs to (1 to 40 letters, digits, `.` or `-`) |
| `lots` | deliverable, optional | every lot the document serves, `lot` first |
| `run` | deliverable, optional | `<flow>#<lot>`, the run that produced it |
| `date` | deliverable | the creation date, `YYYY-MM-DD`; keep it when you edit the document |
| `kind` | any, optional | a free label |
| `sources`, `generated` | any, optional | free; not checked |

For `run`, `team` and `index`, only `type` and `state` are checked. Other keys are ignored.

```markdown
---
type: deliverable
lot: normes-docs
run: plan#normes-docs
state: draft
date: 2026-12-18
---

# Plan
```

## Names

A deliverable is named `<date>-<lot>-<slug>.md`, with the `date` and the `lot` of its header and a
slug in `a-z`, `0-9` and `-`: `2026-12-18-normes-docs-plan.md`. A name that does not match is
`doc-bad-name`. The other types are not named by a rule.

## Who writes what

- **Agents marked `docs: write`** (in their frontmatter, like `journal: write`) receive the full
  instruction in their file: where to write, the name, the header, `run` taken from the delegation
  marker `[<flow>/<step>#<lot>]` without the step, `state: draft` unless told otherwise, and not
  to edit `team.md`.
- **The coordinator** gets a short version in the block of `CLAUDE.md` (Claude Code) or in
  `.opencode/armadai-team.md` (OpenCode). A coordinator that is itself marked `docs: write` gets
  the full instruction as well, worded for it (`run` is the run it coordinates, it chooses the
  cross-lot id and gives it to the agents, it sets `final` itself): in `CLAUDE.md` as a `## Docs`
  section after `### Marking delegations`, in its own agent file under OpenCode.
- **`team.md`** is written by `armadai link`, never by an agent.
- `docs` without any agent marked `docs: write` gives the warning `docs-without-writer`.

An agent that writes documents does not need a shell: giving it none is a good habit, since
`validate` checks every document whoever wrote it, but nothing forces it.

## What validate checks

| Code | Severity | What it says |
|---|---|---|
| `invalid-docs-dir` | error | `docs.dir` is not a relative path on one line, without `..`, outside `.armadai/` and `.git/` |
| `invalid-docs-exclude` | error | a `docs.exclude` pattern is empty, on several lines, absolute, has `..`, a wildcard other than `*`, `**`, `?`, or `**` inside a segment |
| `docs-without-writer` | warning | `docs` is declared and no agent is marked `docs: write` |
| `doc-missing-header` | error | no `---` header, a header that is not a readable mapping, or a path that cannot be read |
| `doc-unknown-type` | error | `type` missing or not one of `run`, `team`, `index`, `deliverable` |
| `doc-bad-state` | error | `state` missing or not one of `draft`, `final`, `obsolete` |
| `doc-bad-run` | error | `run` is not `<flow>#<lot>`, or names a lot that is neither `lot` nor in `lots` |
| `doc-bad-lot` | error | a deliverable has no `lot`, an invalid lot, or a `lot` missing from `lots` |
| `doc-bad-date` | error | a deliverable has no `date`, or one that is not `YYYY-MM-DD` |
| `doc-bad-name` | error | the file name of a deliverable does not match its header |

The messages name the file and the line and say what to fix. The full text of each code, with its
fix, is in the [table of codes](project-format.md#diagnostic-codes). An error exits `validate` with a
non-zero code.

Example:

```
docs/team/bad.md:1: error[doc-bad-state]: the header has no state; expected one of: draft, final, obsolete
  hint: header keys are English: type, lot, lots, run, state, date, kind, sources, generated
```

## Excluding files

`docs.exclude` lists patterns, relative to `docs.dir`, for files and folders `validate` skips:

```yaml
docs:
  exclude: [INDEX.md, old, "archive/*.md"]
```

Only three wildcards exist: `*` (within one path segment), `?` (one character) and `**` (any
number of folders, as a whole segment). A pattern also excludes everything under a folder it
matches, so `old` excludes the folder `old` and all it holds. A leading `./` and a trailing slash are dropped:
`./old/` means `old`. `team.md` at the root of the folder is never excluded.

To exclude a whole folder, write its name (`data`), not `data/**`. `data/**` skips what is under
`data`, but not the folder `data` itself, which stays open: if it cannot be read, `validate`
reports it. The name alone skips the folder without opening it.

## Adopting an existing folder

A team that already keeps documents in the folder can adopt the norm in four steps:

1. Declare `docs` and exclude what is not a team document yet:

   ```yaml
   docs:
     exclude: [INDEX.md, decisions, data, scripts, runs]
   ```

2. Run `armadai validate`. Each document without a header or with a wrong one is an error with a
   line number.
3. Migrate the headers. ArmadAI knows only the English keys (`type`, `state`, ...): a header with
   keys in another language gets `doc-unknown-type` or `doc-bad-state`, the same as a missing key.
   Rename the keys once, when you turn `docs` on.
4. Map the old statuses to `state` with this table:

| Old status | state |
|---|---|
| planned | draft |
| todo | draft |
| in progress | draft |
| in review | draft |
| blocked | draft |
| held (committed, not pushed) | draft |
| done | final |
| merged | final |
| abandoned | obsolete |
| cancelled | obsolete |
| closed | ambiguous: choose per document |

`closed` has no single target. A pull request closed without being merged is `obsolete`; a
finished pilot that was closed is `final`. Decide for each document.

`state` is not the status of your task board: keep the board status in the body of the document.

## Lessons in the journal

A lesson learned goes in the lot journal, as an entry of kind `lesson`:

```bash
armadai journal add --lot <lot> --kind lesson "<one line>"
armadai journal show --kind lesson
```

A pack that already keeps its own decision journal says where lessons go, so agents write them in one place. The journal is local and not versioned: a lesson stays in the journal and does not appear in the docs folder.
