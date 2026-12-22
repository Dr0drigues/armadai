# Team documents

A team that works with ArmadAI produces documents: step deliverables, a page that describes the
team, notes on what was learned. `docs` in `.armadai/project.yaml` gives them one folder and one
header, and ArmadAI keeps them in line with it:

- `armadai link` writes the page that describes the team (`team.md`) and compiles the
  doc-writing instruction into the agents that write deliverables;
- `armadai validate` checks the header, the name and the state of every document of the folder;
- `armadai docs` writes a run sheet per lot, rebuilt from the session recordings, and the index
  of the folder (see [Run sheets and index](#run-sheets-and-index)).

The feature is opt-in. Without `docs`, `link` and `validate` do exactly what they did before and
read no document, and `armadai docs` refuses to run.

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

## Run sheets and index

`armadai docs` writes two kinds of generated file in the docs folder:

- `runs/<lot>.md`, one run sheet per lot: what each flow of the lot did, step by step, rebuilt
  from the local session recordings of Claude Code (`.armadai/state/claude/`, the same source as
  `armadai flow status`);
- `INDEX.md`, the index of the folder, grouped by type.

```bash
armadai docs                  # write the sheets, then the index
armadai docs --check          # write nothing; exit 1 if a file would change
armadai docs --force          # replace a sheet even if the records are shorter, or it is closed
armadai docs --confirm-docs   # write over an INDEX.md it did not write, or through a symbolic link
armadai docs --index-only     # write the index only, no run sheet
armadai docs --lot 'v1*'      # only the lots matching a pattern (repeatable)
armadai docs --close menu     # write the sheet of a lot as closed (repeatable)
```

It needs a `docs` block in `project.yaml` (`docs: {}` is enough). Without one:

```
Error: armadai docs needs a docs block in .armadai/project.yaml (docs: {} turns it on)
```

and the exit code is 1, with nothing written. It never touches `team.md`, the deliverables or the
link manifest, and `armadai unlink` never removes a sheet or the index.

A run needs a lot to get a sheet: start each delegation with `[flow/step#lot]` (see
[flow status](flow-status.md)). Runs without a lot are left out, and one line counts them.

### Index only

`armadai docs --index-only` writes `INDEX.md` and no run sheet, and reads no recording. To make
that the default, set `runs: false` under `docs` in `project.yaml`:

```yaml
docs:
  runs: false    # optional, default true: false writes the index only
```

A project that keeps its run sheets elsewhere, or none, uses this to get the index alone. The
sheets already in the folder are left as they are. Under either of the two causes, `--lot`,
`--close` and `--force` have nothing to act on, so the command refuses them, writes nothing and
exits 1:

```
Error: --lot and --force cannot be used with --index-only
Error: --close cannot be used while docs.runs is false in .armadai/project.yaml
```

The options named are the ones you passed, in the order `--lot`, `--close`, `--force`. armadai
1.0.0-rc.19 and older refuse a `project.yaml` that has `docs.runs`: do not set it in a project
that an older binary still reads.

### Choosing lots

`--lot <pattern>` writes the sheets of the lots that match, and only those. The pattern is
matched against the whole lot name and is case-sensitive: `v1*` matches `v1-a` and not `V1-a`,
`a?` matches `a1` and not `a12`. `*` stands for any characters and `?` for one. Repeat the option
to select several lots; the index is rebuilt in full either way.

A pattern that matches no lot of the local records refuses the run, with exit code 1 and nothing
written (the message lists every pattern that matched nothing). A malformed pattern is refused the
same way, with the reason of the pattern library:

```
Error: no lot matches v1x*, zz
Error: --lot pattern [ is refused: invalid range pattern
```

With no recording at all, `--lot` finds no lot and refuses too.

### Closing a lot

`armadai docs --close <lot>` writes the sheet of a lot as closed: `state: final` and
`closed: true` in the header. The lot is named exactly (no pattern), and `--close` may be repeated.
`--lot` and `--close` together select both. A lot that is not in the local records is refused with
exit code 1, nothing written; all the unknown lots are listed on one line:

```
Error: --close menu: no lot of that name in the local records
Error: --close a, b: no lot of that name in the local records
```

Once closed, the sheet is kept by later runs, even when the lot gets new runs:

```
docs: run sheet runs/menu.md: written (closed)
docs: run sheet runs/menu.md: kept (closed)
```

(`would write (closed)` under `--check`; a kept sheet is no difference for `--check`.) A run sheet
is also kept as closed, with the same `kept (closed)` line, in two more cases:

- it carries `closed: true`, set by hand;
- its `state: final` was set by hand. That is the case of a sheet without a `generated: armadai`
  line, and of a sheet armadai wrote when its text is exactly what armadai rebuilds from the
  local records, except that the rebuilt sheet says `draft`. A `final` that armadai infers itself
  (every flow of the lot finished) is not a closure, and neither is a `final` sheet whose lot has
  moved on since (more events, another run, or a deliverable that names a run of the lot was
  added): such a sheet is updated normally.

A sheet written by armadai 1.0.0-rc.19 (it has no `counted: lot` line) whose `state` you set to
`final` is recognised the same way, its `events` line aside; it is replaced as described in the
rc.19 transition below once the lot moves on.

`--force` rebuilds a closed sheet, open without `--close`, closed with it. A sheet armadai wrote
whose `state` you set to `final` and whose text you also changed is not recognised as hand-set:
use `--close`.

When a lot named by `--close` gets no sheet (`not-written`: the lot cannot name a sheet, the sheet is a
symbolic link, a folder on the way is one without `--confirm-docs`, damaged free-block markers), the other files are written and the
command exits 1.

`--close` obeys the `events` guard (see below): a sheet that the local records are too short to
rebuild is not closed without `--force`.

```
Error: --close menu: local records hold 3 events, the sheet rests on 5; --force to close it anyway
Error: --close menu: sheet written by rc.19 from sessions this machine does not have; --force to close it anyway
```

A lot whose sheet is in `runs/archive/` (see [Archived runs](#archived-runs)) keeps its sheet
untouched: `--close` never rewrites an archive. The exit code says whether the lot is closed
afterwards. An archived sheet counts as closed when it has `closed: true`, `state: final` or
`state: obsolete`:

```
docs: run sheet runs/archive/menu.md: kept (archived, already closed)
```

with exit code 0. Otherwise (`state: draft`, or no closing field) the archive is not written, the
other files are, and the command exits 1, under `--check` too:

```
docs: run sheet runs/archive/menu.md: not-written (archived sheet is not closed: set its state by hand)
```

Without `--close` for that lot, the line stays `kept (archived)`.

### The sheet

The name is the lot, case kept: `runs/menu.md` for lot `menu`, `runs/Y2.md` for lot `Y2`. Two
lots that differ only by case (`Y2` and `y2`) would name one file on a case-insensitive disk, so
names are compared in lower case and the later one takes a suffix: `runs/Y2.md` and
`runs/y2_2.md` (then `_3`, and so on). A lot that already has a sheet keeps the name of that file,
found by the `lot:` of its header, so a name never changes after the first write; the sheets that
rc.19 wrote in lower case (`runs/y2.md` for lot `Y2`) are not renamed.

A sheet for a project with one flow and three steps, as written:

```markdown
---
type: run
lot: menu
state: final
generated: armadai
events: 9
counted: lot
---

# Runs of lot menu

<!-- armadai:free:start -->
Notes of the team: kept as written when `armadai docs` regenerates this sheet.
<!-- armadai:free:end -->

## deliver: finished

### Session 3f2a9c (2026-12-18 09:15:00 to 2026-12-18 09:17:10 UTC)

| Step | Agent | Mark | State | REF |
|---|---|---|---|---|
| design | architect | done | done |  |
| build | dev | done | done | feature/menu |
| guard | qa | done | approved |  |

| Time (UTC) | From | To | State |
|---|---|---|---|
| 2026-12-18 09:15:41 | design | build | done |
| 09:16:41 | build | guard | done |

Documents of this run: [plans/2026-12-18-menu-plan.md](../plans/2026-12-18-menu-plan.md)
```

- The header has `type: run`, the `lot`, a `state` and `generated: armadai`, so `validate` accepts
  the sheet. `state` is `final` when the last run of each flow of the lot is finished (or when
  you closed the lot), `draft` otherwise; a closed sheet also has `closed: true`. `events` is the
  number of `mark` lines of this lot (the `[flow/step#lot]` delegations) in the recordings the
  sheet rests on, over every session, so a lot is not charged for the other lots of its sessions;
  unreadable lines are skipped (see the guard below). `counted: lot` says that `events` is counted
  that way.
- There is one section per flow (`in progress`, `finished` or `interrupted`, as in
  `flow status`), then one block per run, with its session (short id, first and last event of the
  session, UTC), the steps with their mark, state and `REF`, the links taken more than once, and
  the timed transitions. A second run of the same flow in a session is titled `, run 2`.
- `Documents of this run` lists the documents whose header says `run: <flow>#<lot>`.
- A sheet is written only for a lot that has at least one marked run on this machine. Two lots
  that differ only by case get two files (see above). A lot that does not start with a letter or
  a digit cannot name a sheet: its line says so, and one summary line counts them after the index
  (the number is the one in the line):

```
docs: run sheet for lot -x: not-written (a lot must start with a letter or a digit to name a sheet)
docs: 1 lot has no sheet (a lot must start with a letter or a digit to name a sheet)
docs: 2 lots have no sheet (a lot must start with a letter or a digit to name a sheet)
```

### Sheets written by rc.19

Before this change `events` counted every event of the sessions a lot appeared in, and the header
had no `counted` key. The first `armadai docs` that meets such a sheet replaces it once, with the
count of the lot's own marks and `counted: lot` (the free block is kept):

```
docs: run sheet runs/menu.md: written (events now count the lot's own events)
```

If that sheet cites a session this machine does not have (it was written on a machine that held
more runs), it is kept, since a rebuild here would lose them. `--force` replaces it:

```
docs: run sheet runs/menu.md: kept (sheet written by rc.19 from sessions this machine does not have; --force to replace it)
```

### Archived runs

A sheet you move to `runs/archive/` is archived: `armadai docs` never rewrites it, even with
`--force`, and the lot it names takes no sheet in `runs/`. The lot is read from the `lot:` of the
header (the exact id, not the file name, so `MENU.md` can hold lot `menu`), and the file must be
a run sheet (`type: run`). Each archived sheet whose lot is in the records gets a line, and the
index lists them under `## Archived runs`, after `## Runs`:

```
docs: run sheet runs/archive/MENU.md: kept (archived)
```

A sheet armadai wrote (`generated: armadai`) in `runs/` that names an archived lot is kept as it
is, with this line (a hand-written file is kept too, without a line):

```
docs: run sheet runs/menu.md: kept (lot menu already has its sheet runs/archive/MENU.md)
```

The same line, with the owner's name, is printed for a second file of `runs/` that names a lot
whose sheet is elsewhere. `docs.exclude` on `runs/archive` (or on a pattern that covers it) only
keeps the archive out of the index and of `validate`: the lot stays archived, and its sheet is
neither listed nor rewritten.

### The free block

Everything between `<!-- armadai:free:start -->` and `<!-- armadai:free:end -->` is yours:
`armadai docs` keeps it as written each time it regenerates the sheet. Edit the rest and the next
run overwrites it. If a marker is missing or damaged, the sheet is not written, so that your text
cannot be lost:

```
docs: run sheet runs/menu.md: not-written (the free block markers are missing; restore them or delete the sheet)
```

A sheet written by hand (no `generated: armadai`) is taken over on the first run: its whole body
moves into the free block, its old header is kept there as a code block, and nothing is deleted.
A second run does not move it again.

```
docs: run sheet runs/menu.md: written (hand-written text moved into the free block)
```

### The guard on `events`

The sheet is versioned and its sources are not, so a machine with fewer recordings must not
replace a fuller sheet. When the local recordings hold fewer events than the sheet's `events`,
the sheet is kept as it is, with exit code 0 (`events` counts the marks of the lot, as above):

```
docs: run sheet runs/menu.md: kept (local records hold 9 events, the sheet rests on 90; --force to replace it)
```

`--force` replaces the sheet (the free block is kept), and also a closed one. Without any local recording of the lot the
sheet is also kept:

```
docs: run sheet runs/menu.md: kept (no local record of this lot)
```

`--force` lifts this guard only. It is never an agreement to replace an `INDEX.md` or to write
through a symbolic link: only `--confirm-docs` is.

### The index

`INDEX.md` lists the documents of the folder that `docs.exclude` does not exclude and whose
header can be read: the deliverables by `kind` (`(no kind)` last), then the runs, then the
archived runs (`runs/archive/`), then the team page. Links are plain relative Markdown links, the
title is the first `# ` line of the document (its file name otherwise), and the output is the same from one run to the next. The index does
not list itself.

```markdown
---
type: index
state: final
generated: armadai
---

# Index

## Deliverables

### plan

- [plans/2026-12-18-menu-plan.md](plans/2026-12-18-menu-plan.md): Plan of the menu (2026-12-18, lot menu, final)

## Runs

- [runs/menu.md](runs/menu.md): Runs of lot menu (lot menu, final)
```

A document without a readable header is not listed, and one line counts them
(`armadai validate` gives the detail):

```
docs: 1 document has no readable header and is not indexed (armadai validate lists them)
```

An `INDEX.md` that `armadai docs` did not write is never replaced silently. In a terminal the
command asks (`docs/team/INDEX.md exists and was not written by armadai docs. Replace it?`,
default no). Without a terminal it writes nothing for the index and says how to accept:

```
docs: index INDEX.md: not-written (INDEX.md exists and was not written by armadai docs; --confirm-docs replaces it, or exclude it with docs.exclude)
```

The same goes for a docs folder reached through a symbolic link (the question is
`docs/team goes through a symbolic link at docs. Write the run sheets and the index there?`), and
a sheet or an index that is itself a symbolic link is never written through. Nothing is ever
written into `.git/` or `.armadai/`.

### `--check` in CI

`armadai docs --check` writes nothing, creates no folder, and compares byte for byte. It exits 1
with this line on stderr when a file would be written or differs, and 0 otherwise:

```
docs: 1 file is different or missing (run armadai docs to write it)
```

A lot that cannot name a sheet adds a line on stderr, and makes `--check` exit 1 on its
own: `docs: 1 lot has no sheet` (`docs: 3 lots have no sheet`). The count of files does not
include it.

A CI job has no local recording (`.armadai/state/` is not versioned), so the sheets cannot be
rebuilt there: with no recording, `--check` judges the index only and says so. `--index-only`
(or `docs.runs: false`) does the same on purpose, without that line.

```
$ armadai docs --check
docs: no recording found under .armadai/state/claude: run sheets are not written or checked
docs: index INDEX.md: would write (2 documents)
docs: 1 file is different or missing (run armadai docs to write it)
```

Run `armadai docs` before you commit documents, then `armadai docs --check` in CI keeps the index
from going stale.

### Limits of run sheets

- **The records are local.** `.armadai/state/` is not versioned and only Claude Code is recorded
  (OpenCode, Codex and Copilot leave nothing): the sheet can only be rebuilt on the machine that
  holds the recordings.
- **The versioned sheet is a snapshot.** It is never replaced by a machine that has fewer events
  than the sheet rests on (the guard above), and never deleted. Two machines that each ran
  different runs of one lot do not merge: each machine keeps the sheet it has until its own
  recordings hold at least as many events, and `--force` is the only way to replace a fuller
  sheet. The guard compares counts, not content: a machine whose recordings hold at least as many marks
  of the lot, but for other runs, replaces the sheet, and the runs that only the replaced sheet
  described are no longer in it.
- **The sheet is versioned content.** It carries agent names, step names, lots, `REF` values
  (branches, merge requests) and session ids into a folder that may be pushed. Read it before you
  push it to a public repository, as you would the journal.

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

`docs.exclude` lists patterns, relative to `docs.dir`, for files and folders `validate` skips and
`armadai docs` does not list in the index:

```yaml
docs:
  exclude: [INDEX.md, old, "archive/*.md"]
```

Only three wildcards exist: `*` (within one path segment), `?` (one character) and `**` (any
number of folders, as a whole segment). A pattern also excludes everything under a folder it
matches, so `old` excludes the folder `old` and all it holds. A leading `./` and a trailing slash are dropped:
`./old/` means `old`. `team.md` at the root of the folder is never excluded.

The files `armadai docs` generates are written whether `docs.exclude` names them or not: the
exclusion only decides what the index lists. One exception, for a hand-written `INDEX.md` that
`docs.exclude` names: it is left alone, with no line, and `--check` does not count it. A generated
`INDEX.md` that is excluded is still written.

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

   Once you use `armadai docs`, drop `INDEX.md` and `runs` from `exclude`: the generated index
   and sheets carry a valid header, and an excluded file is not listed in the index. A
   hand-written `INDEX.md` that stays excluded is left alone (see
   [Excluding files](#excluding-files)); remove it, or remove it from `exclude` and answer yes
   in a terminal or use `--confirm-docs`, to let `armadai docs` write the index.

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
