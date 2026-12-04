# Starter Packs

A starter pack is a ready-made project: agents, skills, flows and automations in the
[Project format](project-format.md), next to a `pack.yaml`. `armadai init --pack <name>` validates
it, then copies it into `.armadai/` of the current directory; `armadai link` compiles it for your
assistant.

## Usage

```bash
armadai init --pack rust-dev                 # a built-in pack, by name
armadai init --pack ./path/to/my-pack        # a pack folder
armadai init --pack fullstack --force        # merge into an existing project
armadai init --pack rust-dev --link          # then run `armadai link` without asking
armadai validate && armadai link
```

After a pack install, `init` offers to run `armadai link` (the project's targets, no dry run):
`--link` does it without asking, `--no-link` skips it, and with neither a terminal is asked
(default yes) while a non-interactive run does not link. If the link fails, the project stays
created, the error is prefixed `the project was created, but link failed:` and the exit code
is not 0. Both flags require `--pack`.

What `init --pack` does with a native pack (`format: 1`):

1. Refuses a folder that already holds `.armadai/project.yaml`, unless `--force`.
2. Refuses a pack holding any symbolic link.
3. Validates the pack in a scratch project: an error stops it, nothing is written (diagnostics
   point into the pack).
4. Copies, by a white list: `project.yaml`, `agents/*.md`, `templates/*.md`, `commands/*.md`,
   `skills/**`, `flows/*.yaml`, `automations/*.yaml`. `pack.yaml`, a README, `.armadai-version`, `link-manifest.yaml`,
   `.migrated/` and `.gitignore` stay behind.
5. Keeps an existing file (one warning each). Under `--force`, an existing `project.yaml` wins
   over the pack's, and the warning says its targets, coordinator and policy are not applied.
6. Writes `project.yaml` (`schema_version: 1`, `targets: [claude]`) when neither has one, and
   `.armadai/.gitignore`.
7. Lists every automation of the pack, with its command: it becomes a hook the target runs.
8. Undoes everything it wrote if the result has an error the project did not have.

A pack without `format` in its `pack.yaml` is the **legacy format** (an `agents:` list,
`prompts/`): it is still converted at install, like `armadai migrate`, whatever its origin, and
`init` says "legacy pack converted". Another `format` value is refused.

## Two modes: copy and reference

| | Copy (`init --pack`) | Reference (`pack add`) |
|---|---|---|
| What the project holds | the pack's files, in `.armadai/` | only your own files, plus `pack:` in `project.yaml` and `.armadai/pack.lock` |
| Who changes the pack's files | you (they are yours) | nobody here: the pack's version lives in the cache, read-only |
| Updating | `armadai pack update` replaces what you did not edit | `armadai pack update` moves the lock |
| Network | at install and at `pack update` | `pack sync`, `pack add`, `pack update` only |

Nothing converts one mode into the other on its own. `pack add` in a project that already has
files is allowed: they become the overlay on the pack.

## Building on a pack by reference

```bash
armadai pack sync                      # refresh every source of registries.yaml (network)
armadai pack add demo                  # the newest version, range ^<that version>
armadai pack add demo@^1.3 --source https://example.com/packs.git
armadai pack status                    # the pack, its lock, the cache (no network)
armadai pack update                    # the best cached version of the range, then link
armadai pack update 1.4.0              # an exact version inside the range
```

`pack add <name>[@<range>] [--source <url>]` builds the project on the pack: it writes the
`pack:` key at the end of `.armadai/project.yaml` (your comments stay; a new file gets
`schema_version: 1`), writes `.armadai/pack.lock`, records the project in the registry of
referents, and runs `armadai link`. `--source` names the source when more than one of your
`registries.yaml` holds the pack. If the project is already invalid, or the pack would make it
invalid, nothing is changed. If the link fails, the lock, the key and the files link had written
are put back.

```
Added pack demo 1.3.0 (0123456789ab): .armadai/project.yaml (version: ^1.3.0) and .armadai/pack.lock
```

**Ranges** (`pack.version`): `latest` (the newest version without a pre-release), an exact version
(`1.2.3` means exactly that one, a pre-release only this way), or a semver range (`^1.3`, `~1.2`,
`1`). Without `@`, `pack add` writes `^<resolved version>`, so `pack update` never jumps a major
version. A range no cached version matches is an error that names the cached versions and says to
run `armadai pack sync`, or to change `pack.version`.

**The lock.** `.armadai/pack.lock` (versioned) records the version, its tag and its commit (an
archive source: its digest). The commit is what counts: `link` reads the snapshot of that commit
and nothing else, so a tag that moves changes nothing. Only `pack update` advances the lock;
`pack update <version>` must stay inside the range. `pack sync` never writes it: it warns when
the tag now points elsewhere (`  warn: tag demo-v1.3.0 of pack demo now points to <new12>, .armadai/pack.lock says <old12>: the lock is kept (link uses its commit)`) or no longer exists (under a [pin](#pinning-a-pack-per-checkout) the two warnings name the pin instead). When the cache holds a
newer version than the lock, `pack sync`, `list`, `inspect` and `link` print

```
note: pack demo 1.4.0 is in the cache (locked: 1.3.0): run `armadai pack update`
```

A project that references a pack with no lock, or a lock for another pack or source, is refused
by every command that reads the project (`link`, `list`, `inspect`, `graph`, `flow`, `validate`,
`new`, `skills`, `unlink`), with a message that names the cure
(`armadai pack update`).

**The cache.** `pack sync` clones each git source (`--depth 1` first, then the whole history and
every tag, so any version can be extracted) or downloads each archive, and writes
`~/.config/armadai/registry/packs/<key>/versions.yaml`. A git source needs git 2.31 or later:
`pack sync` gives git the URL of the source through its environment, and keeps only the masked URL
in the cache's `.git/config`. Each version used is extracted once into
`<key>/<pack>/<commit>/` and never rewritten; its files are read-only. `link` and the other
commands read the cache without the network or `git`. A source's folder keeps a readable name; a
URL that contains an uppercase letter gets a name followed by a long digest, so that two sources
that differ only by case never share a folder on a case-insensitive disk. A snapshot missing from the cache is
``pack demo 1.3.0 (0123456789ab) is not in the local cache: run `armadai pack sync` ``.
`pack sync` also keeps a reference `refs/armadai/locked/<commit>` in the clone to the commit of each
locked entry and of each pack installed by copy, so a tag deleted at the source or a `git gc` cannot
drop it. When a commit is already gone from the clone and its snapshot too, `pack sync` says so
(`  warn: pack demo 1.3.0: commit 0123456789ab is no longer in the cache of <source> and its snapshot
is gone; run armadai pack update to lock a version the source still has`) and exits non-zero.
A pack installed by copy has no snapshot: as soon as its commit is missing from the clone it gets the same line (the word `pack`, the version of the manifest's record), and `pack sync` exits non-zero too.
A source whose history was rewritten at the origin (amended commit, forced branch) is followed: the
cache is reset to it and `pack sync` says `  warn: the history of <source> was rewritten at the source;
its cache was reset to it`. The cache keeps nothing of its own, and the `refs/armadai/locked/*` references stay.

**The overlay.** The project the commands read is the pack's snapshot with your files laid over
it: a file of yours replaces the pack's file **at the same path**, and your other files are added.
`project.yaml` is merged key by key, recursively: a map is completed, a list gets the pack's items
then yours that it lacks, any other value is yours. The `pack:` key of your file never reaches the
merge. A pack whose own `project.yaml` has a `pack:` key is refused. The merge happens in a
scratch copy: `.armadai/` is never rewritten, and a pack's list is never shortened by yours.
`armadai models` sees only your overlay (it rewrites files and must never touch a snapshot).

**Other projects on the same pack.** `~/.config/armadai/pack-referents.yaml` lists the projects
that reference a pack (a `pack-referents.yaml.lock` file beside it serializes writers and stays).
After a `pack update` that moved the lock, the command lists the others and changes none of them:

```
Other projects referencing pack demo (not changed; run `armadai pack update` in each):
  /path/to/other-project
```

## Pinning a pack per checkout

`.armadai/pack.lock` is versioned, so a `pack update` committed in one checkout moves every other
checkout of the repository on its next pull. A checkout that must stay on the version it has (a
worktree holding a long piece of work, say) pins it:

```
$ armadai pack pin
pinned pack demo 1.3.0 for this checkout; pack update is refused here until armadai pack unpin
$ armadai pack unpin
unpinned pack demo (was 1.3.0); this checkout follows .armadai/pack.lock (1.3.0) again
```

`pack pin` copies the committed lock to `<git dir>/armadai/pack.lock`: the git directory of this
checkout (`.git/worktrees/<name>/` for a linked worktree, `.git/` for the main one). Git never
lists that folder, so `git status` stays clean, it is not shared with another checkout, and
`git worktree remove` deletes it with the worktree. From then on every command that reads the lock
(`link`, `list`, `inspect`, `graph`, `validate`, `flow`, `pack test`, the policy
gate and the `grant` hook) reads the pin instead, whatever `.armadai/pack.lock` says. The pin is
never set by another command, and `pack unpin` removes only that file.

- A project with only `standards:` pins too: `pack pin` prints one `pinned standards <name> <version> for this checkout; …` line per standards entry (after the `pinned pack` line when there is one), `pack unpin` one `unpinned standards <name> (was <version>); …` line each, and `pack status` shows `pinned (worktree): <version> (<at>)` under each `Standards` block (`pinned (worktree): no entry (run armadai pack unpin)` when the pin has none).
- `pack update` and `pack add` are refused before any network access: `refused: this checkout pins pack demo 1.3.0 (armadai pack pin); run armadai pack unpin first`. A second `pack pin` says `this checkout already pins pack demo 1.3.0; run armadai pack unpin first`, and `pack unpin` without a pin `this checkout pins no pack`.
- `pack status` adds a line under `locked:`, `  pinned (worktree): 1.3.0 (tag demo-v1.3.0, 0123456789ab)`, with the suffix ` (not in cache: run armadai pack sync)` when the snapshot is missing. `locked:` still shows `.armadai/pack.lock`. Without a pin the output does not change.
- `pack sync` lays the snapshot of the pin, and the "newer version" note is not printed (its advice, `pack update`, is refused). Its tag warnings read `  warn: tag demo-v1.3.0 of pack demo now points to <new12>, the pack pin of this checkout says <old12>: the pin is kept (link uses its commit)` and `  warn: tag demo-v1.3.0 of pack demo no longer exists, the pack pin of this checkout keeps <old12>`.
- A pin whose snapshot is not in the cache is refused like a lock is, naming the cure (`armadai pack sync`); a pin for another pack or source than `project.yaml` says so and names `armadai pack unpin`.
- A pin that is a symbolic link (or sits in a symbolic link) is refused, not read through.
- A worktree whose `.claude` or `.armadai` is a symbolic link leading out of the checkout (into another checkout already linked) is refused by `link` and `unlink` once it is pinned: see [Link](link.md#packs-and-variables). Give a pinned worktree its own `.claude/`.
- Not concerned: a pack installed by copy (the files are in the checkout; `pack pin` says so). Limit: outside a git checkout there is nowhere to keep a pin, `pack pin` refuses with `pack pin needs a git checkout: the pin is kept in its git directory, and there is no .git above <root>`.
- A checkout whose nearest `.git` leads nowhere (a worktree whose `.git` file points at a folder that is gone, an empty or dangling `.git`) has no place to keep a pin, and the pin of the checkout above is never borrowed: `pack pin` and `pack unpin` refuse (`pack pin refused: <dir>/.git does not lead to a git directory, where this checkout keeps its pack pin; repair it (git worktree repair) and run the command again`, and the same with the prefix `pack unpin refused: …`), nothing is created, and every command that reads the lock of a project that references a pack (`link`, `list`, the policy gate, `pack status`, ...) stops with the same message minus the prefix (the gate denies, the `grant` hook gives no opinion), except `unlink`, which warns with that message and goes on with the project alone (unless the project references a pack and its `.claude` or `.armadai` is a symbolic link out of the checkout: then it refuses). Run `git worktree repair`. A project that references neither `pack:` nor `standards:` is not concerned (a project with only `standards:` is: it has a lock too).
- Limit: the pin is kept per git directory, so two `.armadai` projects in one git checkout (a monorepo, say) share the one `<git dir>/armadai/pack.lock`; `pack pin` in one of them is read by the other.

## Standards packs

A standards pack holds skills only: the rules a team shares (code conventions, security) without
the agents that apply them. A project references one or more of them next to, or without, its
team pack, and the agents receive their skills through [slots](project-format.md#slots).

**`kind` and content.** The `pack.yaml` of a standards pack says `kind: standards` (`kind: team`
is the default, and what every pack written before this key is):

```yaml
format: 1
name: rust-std
kind: standards
description: "Rust conventions and security rules"
```

A standards pack is read through the white list of the project format: `skills/`, and the files
outside it that the format would read (`project.yaml`, `agents/*.md`, `templates/*.md`,
`commands/*.md`, `flows/*.yaml`, `automations/*.yaml`). Each of those outside `skills/` is the error
`standards-foreign-file`: ``a standards pack holds only skills: `<rel>` is not under skills/``.
`pack.yaml`, a README and any other file are not read, so they are fine; a file in a
subfolder that the white list does not name gets the existing warning `ignored-pack-file` from
`validate <pack>`. A skill that fills no slot
is the warning `standards-skill-no-slot` (`validate <pack>` reports it). Each skill says what it
fills with `metadata: { armadai-slot: code-standards }`. `armadai pack new <name> --kind standards`
writes the minimal pack (`pack.yaml` and `skills/.gitkeep`, description `A standards pack` by
default, `--empty` for no questions):

```
Created pack rust-std in <dir>/rust-std: pack.yaml, skills/
```

**`standards:` in `project.yaml`.** A list of entries with the fields of `pack:` (`name`,
`source`, `version`; same ranges). Layers stack in this order: the team pack (`pack:`), then each
standards pack in the order of the list (skills only), then your own files. Between pack sources
the skills are told apart by their folder: your `skills/<id>/` replaces the folder of the same id
**whole** (never file by file), and two pack sources holding the same skill id are the error
`duplicate-standards-skill` (``skill <id> comes from both <a> and <b>``, each naming its source as
`pack <name>` or `standards <name>`, in layer order), cured by removing one of the two packs or by putting your own
`skills/<id>/` in `.armadai/`. For the team pack the rule is unchanged: files merge by path.

A pack named in `standards:` that is a team pack (its `pack.yaml` has no `kind: standards`) is
refused with `standards-wrong-kind` (`standards <name> is a team pack (its pack.yaml has no kind:
standards): reference it with pack:, not standards:`) **and**, since its agents, flows and
`project.yaml` are not skills, one `standards-foreign-file` per file outside `skills/`. The other
way round is accepted: a `kind: standards` pack referenced by `pack:` is a team pack that holds
only skills.

**Commands.**

```bash
armadai pack add rust-std --standards            # a pack of skills, into standards:
armadai pack add rust-std@^1.2 --standards --source https://example.com/standards.git
armadai pack update                              # the team pack and every standards entry
armadai pack status                              # one block per entry
armadai pack new rust-std --kind standards --empty
```

- `pack add <name>[@<range>] --standards` needs a project that has an
  `.armadai/project.yaml`: in a folder without one it fails (`missing-manifest`,
  `standards <name> <version> would make the project invalid; nothing was changed`), where `pack add`
  of a team pack creates the file. It adds the entry at the end of the block list of
  `standards:` (a new block when there is none; your comments stay), locks it, and links:
  `Added standards rust-std 1.0.0 (0123456789ab): .armadai/project.yaml (version: ^1.0.0) and
  .armadai/pack.lock`. It does not register the project as a referent (see the limits below). A name
  already in `standards:` is ``.armadai/project.yaml already references standards <name>: use
  `armadai pack update` ``. A `standards:` that is not a block list (`[]`, an inline list, an empty key)
  is never rewritten: ``.armadai/project.yaml has a standards: key that pack add cannot extend (not a
  block list): add the entry by hand, then run `armadai pack update` ``. A team pack given to
  `--standards` prints `standards-wrong-kind` and its `standards-foreign-file` lines, then
  `standards <name> <version> would make the project invalid; nothing was changed`.
- `pack update` moves the team pack and every `standards:` entry in one lock write, one check and
  one `link`: `Standards <name>: <old> -> <new> (<id12>), .armadai/pack.lock updated` (`(none)` when
  the entry was not locked yet) or `Standards <name> is up to date: <version> (<id12>)`. A project
  whose team pack was installed by copy gets the copy update first, then its standards, then a
  single `link`; if the link fails, both are put back (the message is the one of the copy:
  `pack <name> <version> was not applied: link failed, so the files of .armadai/, the record of the
  pack and the files link had written are back as they were`). When only standards moved and the link
  fails: `standards <name> <version> was not applied: link failed, so .armadai/pack.lock, the
  referent record and the files link had written are back as they were`.
  `pack update <version>` moves the `pack:` only: with none (and no pack installed by copy) it
  stops with `pack update <version> moves the pack: of .armadai/project.yaml, and this project has
  none; armadai pack update alone moves its standards`. A range no cached version matches reads
  `no cached version of standards <name> matches <range> (cached: …): run `armadai pack sync`, or
  change the version of standards <name> in .armadai/project.yaml`.
- A standards pack removed from `standards:` leaves the lock on the next `pack update` or
  `pack add` (the lock keeps only what the project still references); with nothing referenced any
  more, `pack update` empties the entries and leaves `format: 1`.
- `pack sync` syncs the source of each entry and lays its snapshot. A source that is not in your
  `registries.yaml` is said: `note: <url> comes from .armadai/project.yaml (standards <name>), not from
  your registries.yaml`. The tag warnings read like the team pack's: `  warn: tag <tag> of standards
  <name> now points to <new12>, .armadai/pack.lock says <old12>: the lock is kept (link uses its
  commit)` and `  warn: tag <tag> of standards <name> no longer exists, .armadai/pack.lock keeps <old12>`.
  When the cache holds a newer version than the lock, `pack sync`, `list`, `inspect` and `link`
  print one note, ``note: standards <name> <version> is in the cache (locked: <old>): run `armadai pack update` ``:
  the team pack's note when it has one, else the one of the first entry of `standards:`, in list
  order, that has a newer version; none for referenced packs under a [pin](#pinning-a-pack-per-checkout). A team
  pack installed by copy keeps its own note, which comes first and is printed under a pin too.
- `pack status` shows one block per entry after the `Pack … (reference)` block, each separated by a
  blank line (and before a `Pack … (copy)` block):

  ```
  Standards rust-std (reference)
    source:    https://example.com/standards.git
    range:     ^1.0.0
    locked:    1.0.0 (tag rust-std-v1.0.0, 0123456789ab)
    in cache:  1.0.0 matches the range (newest: 1.1.0)
  ```

  There is no `Projects referencing it:` section for a standards entry.
- `pack pin` and `pack unpin` take the whole lock: see [Pinning](#pinning-a-pack-per-checkout). A
  project with only `standards:` pins too (`pinned standards <name> <version> for this checkout; pack
  update is refused here until armadai pack unpin`, one line per entry after the team pack's).
  Under such a pin `pack update` is refused before any network access (`refused: this checkout pins
  standards <name> <version> (armadai pack pin); run armadai pack unpin first`), and `pack status` marks
  each entry (`  pinned (worktree): <version> (<at>)`, or `  pinned (worktree): no entry (run armadai
  pack unpin)`).
- `pack new --from-project` refuses a project that references `standards:`: `this project references
  standards <name>: its .armadai/ is an overlay, not a pack; create the pack from its source instead`
  (the first name of the list).
- `list` and `inspect` name the pack of a skill of a standards pack in a slot line
  (`code-standards: project-standards, rust-conventions from rust-std`), `skills show` its origin
  (`standards rust-std, skills/rust-conventions`), and `link` its report lines
  (see [Link](link.md#packs-and-variables)).

**What stops, and says what to do.** Like the team pack, a standards entry that is not locked is
refused by every command that reads the project, with the cure named:

- no lock at all: ``.armadai/project.yaml references standards <name> but .armadai/pack.lock is
  missing: run `armadai pack update` ``;
- a lock without the entry: the same with `has no entry for it`; under a pin,
  `… but the pack pin of this checkout has no entry for it: run armadai pack unpin, then armadai pack
  update`;
- a lock or a pin for another source: ``.armadai/pack.lock is for standards <name> from <lock source>,
  but .armadai/project.yaml references <name> from <source>: run `armadai pack update` `` (the pin:
  `the pack pin of this checkout is for standards …: run armadai pack unpin`);
- a snapshot missing from the cache: ``standards <name> <version> (<id12>) is not in the local cache:
  run `armadai pack sync` ``;
- the same name twice: `.armadai/project.yaml references standards <name> twice: keep one entry`;
- a team pack whose own `project.yaml` has `standards:`: `pack <name>: its own project.yaml
  references standards packs (standards:), which is not supported`;
- an entry whose name, source or version is not usable (`bad-id`, `standards-empty-source`,
  `standards-empty-version`) is left to `armadai validate`: `pack status`, `pack pin` and
  `pack update` skip it, and when it is all `standards:` holds (and there is no `pack:`) they say
  `.armadai/project.yaml has a standards: entry that is not complete: fix the errors `armadai validate`
  reports in standards:, then run `armadai pack <status|pin|update>` again`;
- an unreadable committed `pack.lock`: `pack add` stops with the read error (the message begins with `Error:
  .armadai/pack.lock: …`, for example `unknown field `branch``) and writes nothing; it never overwrites a lock it
  cannot read;
- a `.git` that leads nowhere (the lot-14 rule): `pack pin` and `pack unpin` refuse with `pack pin
  refused: …` and `pack unpin refused: …`, and every command that reads the lock of a project with
  `standards:` stops with the same message minus the prefix, as for `pack:`.

**`rust-standards`.** The pack of this name ships embedded (see [Available Packs](#available-packs)):
`rust-conventions` (slot `code-standards`) and `rust-security` (slot `security`). It is installed by
copy like the others (`armadai init --pack rust-standards`), so its two skills land in
`.armadai/skills/`, and any team that declares those slots receives them: on `concept-to-code`,
`implementer` gets both. On a project that already holds a `rust-conventions` skill (the `rust-dev`
pack ships one) the install keeps yours and says `  warn: skills/rust-conventions exists, kept (the
pack's skill is not mixed in)` (two spaces in front); `rust-security` is still added. Publish it in a source of your own
and reference it with `standards:` to have it by reference instead.

**Limits.**

- Standards packs are not in `pack-referents.yaml` (the registry reads `pack:` only): `pack status`
  has no `Projects referencing it:` for an entry, and `pack update` does not list the other projects
  on the same standards pack.
- `pack test` without a folder tests the team pack only. A standards pack is tested with `armadai
  pack test <dir>`; a project with only `standards:` gets `this project references no pack: give a pack
  folder, armadai pack test <dir>`.
- A binary older than this key reads a `kind: standards` pack as a team pack that holds only skills
  (harmless), but it cannot read a project that uses the feature: a `project.yaml` with `standards:` and
  a `pack.lock` with a `standards:` list are refused by it (their types reject unknown keys). The
  project is refused, not corrupted: upgrade the binary.
- Two standards packs fill one slot together: both skills reach the agent, each named in the link
  report (`a-rule from std-b, b-rule from std-a`); they do not replace each other.

## Pack commands

| Command | Does |
|---|---|
| `armadai pack sync [--source <url>]` | Refresh the sources now (network): the ones of `registries.yaml`, and the project's own, registered or not. Prints `Synced <url>: <n> pack(s), <v> version(s)` per source; a source that fails is a warning and a non-zero exit |
| `armadai pack add <name>[@<range>] [--source <url>] [--standards]` | Reference mode: see above; `--standards` adds a [standards pack](#standards-packs) |
| `armadai pack status` | Locked and newest cached versions, and the projects referencing the pack (no network). In copy mode: the installed version and what is in the cache |
| `armadai pack update [<version>]` | Reference: sync the source, move the lock to the best version of the range (or the one given), and the lock entry of each standards pack to the best version of its own range, link. Copy: apply the new version of the pack to the files (below), link |
| `armadai pack pin` | Keep this checkout on the pack version it locks now, even when `.armadai/pack.lock` moves (above) |
| `armadai pack unpin` | Follow `.armadai/pack.lock` again |
| `armadai pack new <name> [--empty \| --from-project] [--kind team\|standards] [--description …] [--dir …]` | Create a native pack folder |
| `armadai pack test [<dir>]` | Run the scripts the pack lists under `tests:` (the project's locked snapshot, or a folder; no network access of its own) |

`pack status` in reference mode:

```
Pack demo (reference)
  source:    https://example.com/packs.git
  range:     ^1.3.0
  locked:    1.3.0 (tag demo-v1.3.0, 0123456789ab)
  in cache:  1.3.0 matches the range (newest: 1.4.0)
```

**Updating a copy.** `init --pack` records in the link manifest, per file, the digest of what it
wrote (the `packs:` section). `pack update` then replaces the files you did not edit
(`  updated .armadai/<file>`), adds the pack's new ones (`  added`), removes the ones the pack
dropped and you did not edit (`  removed .armadai/<file> (no longer in the pack)`), and keeps the
rest with a warning each: edited since the install, removed by hand (not added back), not
installed by the pack, dropped by the pack but edited. An edited `project.yaml` is merged: your
keys stay, the pack's are added (`  merged .armadai/project.yaml (your keys kept, the pack's added)`);
if your file's comments, key order or inline forms cannot survive the canonical form, the
warning says it was rewritten. An embedded pack and a folder have no versions: the update
compares their content. If the update would make the project invalid, or the link fails, the files
and the record are put back.

**Creating a pack.**

```bash
armadai pack new demo                       # guided: name, description (needs a terminal)
armadai pack new demo --empty               # no questions
armadai pack new demo --from-project        # this project's .armadai/, as a pack
armadai pack new demo --dir ../packs        # in another parent folder
```

`--kind standards` (with `--empty`, or in the guide) writes a pack of skills only: `pack.yaml` (`format: 1`, `kind: standards`, the description, `A standards pack` by default) and `skills/.gitkeep`. `--from-project` refuses a project that references `standards:` (its `.armadai/` is an overlay, not a pack).

`--empty` writes `pack.yaml` (`format: 1`, the description, `A starter pack` by default), a minimal
`project.yaml`, and `agents/`, `skills/`, `flows/`, `automations/` each holding a `.gitkeep` (the
pack readers ignore it). `--from-project` copies the same white list as an install, and leaves out
`link-manifest.yaml`, `state/`, `pack.lock` and the vars files; a project that references a pack is
refused (its `.armadai/` is an overlay, not a pack). The pack is validated first: an invalid one
writes nothing. An existing folder of that name is refused (`<dir> already exists: choose another
name, or --dir`), and a failed write removes what the command created.

**Testing a pack.** A pack lists scripts in `pack.yaml`, relative paths inside the pack:

```yaml
tests:
  - tests/permissions.sh
  - tests/mr-rules.sh
```

`armadai pack test` runs them with `bash`, in a copy of the pack, with `HOME`, `CLAUDE_CONFIG_DIR`
and `ARMADAI_CONFIG_DIR` pointing at temporary folders; without a folder it takes the snapshot the
project locks from the local cache (`the locked snapshot of <name> <version> is not in the cache;
run armadai pack sync` when it is not there), with one it takes that folder. Each test may run 60
seconds, then it is killed with its child processes. The output is one line per test (`ok`, or `FAIL`
with the exit code and what the script printed) and the counts; the exit code is 1 when a test
fails, and a pack that lists none says so (`pack <name> declares no test (tests: in pack.yaml)`).
When the exit status of a test cannot be read (the line says `exit status lost`), no process of its group is
killed, and `pack test` waits for the output of a grandchild that keeps it open no longer than the time
limit of that test, counted from the start of the test; the output of such a reader is then dropped.
Only `pack test` runs a pack's scripts: `link`, `init` and `pack sync` never do.

`pack test` runs the pack's scripts with your permissions, in an isolated copy and with a temporary
`HOME`; it does not isolate the network. Only three variables are replaced (`HOME`,
`CLAUDE_CONFIG_DIR` and `ARMADAI_CONFIG_DIR`): every other
variable of the caller passes through as it is (`PATH`, `XDG_CONFIG_HOME`, tokens in the
environment), so a script sees them. A script can reach whatever your account can reach, so run
the tests of a pack you have read. A path in `tests:` is used as written (no `~` or `$HOME`
expansion, no trimming); an absolute path (a leading `/` or `\`, or a drive letter such as `C:x.sh`, on every platform), a `..` component, an empty one or one holding a NUL byte
is the validation error `pack-test-path-escapes`, and a symbolic link anywhere in the pack is
refused. A file listed under `tests:` is not reported as `ignored-pack-file`.

## Variables

A pack is written once and used by many projects, so what differs per project or per machine is a
variable: `{{var.name}}` (or `{{ var.name }}`), `name` an id (`[a-z0-9][a-z0-9-]{0,63}`). `link`
replaces it, in the files it compiles:

- in the body (after the frontmatter) of agents, templates, commands and `SKILL.md`;
- in the text values **and the keys** of the `native` block of `project.yaml`;
- in the text values of `vars:` of an agent that is a template instance (`from:`): a value is
  written back as a string, so it is never parsed again as YAML (`a: b # c` stays that text).

Frontmatters (except `vars:` of an instance), `scripts/`, `references/` and `native/<target>/`
files are never substituted.
`\{{` is kept as it is, backslash included, and starts no variable; `{{name}}` without `var.`
belongs to agent templates. A value is inserted as it is, never rendered again.

Three layers give the value, the first that sets it wins:

1. the environment variable `ARMADAI_VAR_<NAME>` (name in capitals, `-` written `_`:
   `home-dir` is `ARMADAI_VAR_HOME_DIR`);
2. `.armadai/vars.local.yaml`, on this machine only (`link` adds it to `.armadai/.gitignore`);
3. `.armadai/vars.yaml`, versioned with the project.

Both files are a flat map (`name: value`); a bad name or bad YAML is an error that names the file.

```yaml
# .armadai/vars.yaml
home-dir: /srv/app
```

A name no layer sets becomes an empty value, and the report says so, as `approximated`:

```
var home-dir: approximated (set by none of ARMADAI_VAR_HOME_DIR, .armadai/vars.local.yaml, .armadai/vars.yaml: replaced by an empty value)
```

In a key of `native`, a variable is a rule selector: if no layer sets it, or a layer sets it to an
empty value, `link` stops before writing anything (a key `"{{var.data-dir}}/**"` would otherwise
become `"/**"`):

```
Error: project.yaml: under native, the key "{{var.data-dir}}/**" uses variable data-dir, which is empty or set by none of ARMADAI_VAR_DATA_DIR, .armadai/vars.local.yaml, .armadai/vars.yaml: a key never takes an empty value
```

Two keys of one object that render the same text stop it too:

```
Error: project.yaml: under native, the keys "{{var.a}}/**" and "/srv/data/**" both render as "/srv/data/**"
```

A value is more lenient: a variable that is empty or not set gives an empty value, and only a
variable that no layer sets (not one set to an empty value) adds the `approximated` line. The same
goes for a text value of `vars:` of an instance.

In an instance, `link` rewrites the `vars:` entry of the frontmatter, written as a block or as an
object on the same line (`vars: {dir: "{{var.d}}"}`). If the frontmatter has no such entry at the
start of a line (for instance a whole frontmatter in flow style, `{from: t, vars: {...}}`), `link`
stops with `agents/<id>.md: vars holds a pack variable but is not a "vars:" block at the start of a
frontmatter line: write it that way`. A diagnostic about a key of `vars:` points at the `vars:`
line, not at the entry.

A variable in `scripts/`, in `references/` or in `native/<target>/` files stays as written: in a
project that uses variables, `link` adds an `approximated` line per such file (`file <path>`), and
`\{{` makes a literal. A variable in a frontmatter outside `vars:` also stays as written, with no
signal yet ([#583](https://github.com/Dr0drigues/armadai/issues/583)).

The substitution happens at `link` only, on the effective view: the files of `.armadai/` and the
snapshots keep `{{var.name}}`.

## Sources, versions and secrets

A source is a git repository or an archive (see [Remote starter registries](#remote-starter-registries)).
It lists its packs in `armadai-packs.yaml` at its root:

```yaml
format: 1
packs:
  - name: demo
    path: packs/demo          # the folder of the pack, with its pack.yaml
    version: 1.3.0            # the version of its content at the current commit
```

For a git source, the history comes from the tags `<pack>-vX.Y.Z` (`demo-v1.3.0`); the version of
the index at the current commit is offered too when no tag carries it. An archive has no tags: it
needs the index to have versions at all, and keeps in the cache the versions of its earlier syncs
(each identified by a digest). A source without an index lists its packs with no version, so a
range cannot be used with it. A source is cloned with `git clone --depth 1`, then completed with
`git fetch --unshallow --force --prune --prune-tags`: submodules are not initialized, so a pack
cannot rely on one.

`.armadai/project.yaml`, `.armadai/pack.lock` and `pack-referents.yaml` are versioned or shared:
a source that carries a secret (`user:pass@`, a token in the userinfo of an `https` URL, a query, a fragment)
is written there masked (`https://***`, `?***`, `#***`), as in messages. `pack sync`, `pack add` and `pack update`
find the real entry again in your `registries.yaml` (`the source <masked> matches none of your
sources (registries.yaml): add it there, with its credentials` otherwise). An SSH URL
(`git@host:org/repo.git`) carries no secret and is written as it is.

A project added before the fragment was masked may still hold a token in clear, in
`.armadai/pack.lock` and in the `source:` of `.armadai/project.yaml` (`pack:` or `standards:`).
No reader rewrites them (`link`, the gate and the `grant` hook only mask what they show, and
`link` compares the two sources in their masked form): `pack sync` does, source by source, and
only for a source whose real URL, with its credentials, your `registries.yaml` gives back.
Masking any other would destroy the only copy of the credentials. For that source `pack sync`
leaves both files as they are and warns (a warning, not a failure: the exit code is not
changed):

```
  warn: <file> shows a secret of <masked source> in clear that your registries.yaml does not give back, so pack sync leaves it as it is (masking it would lose it): add this source with its credentials, once, to your registries.yaml, then run armadai pack sync again
```

In `project.yaml` it works on the text, not on the YAML: it rewrites the whole value of a
`source:` key, keeping its quotes, and leaves the rest of the file as it is. A `source: <source>`
inside a comment is rewritten too. A value behind an anchor (`&a`) or an alias (`*a`), or
written on another line than its key, is not rewritten, and `pack sync` says so (again a
warning, not a failure):

```
  warn: .armadai/project.yaml shows a secret of <masked source> in clear in a form pack sync does not rewrite (an anchor, an alias or a value on another line than its key): replace that value by '<masked source>' yourself
```

When it masks, it says what it did, one line per file and source:

```
  .armadai/pack.lock: the secret in the source <masked source> is now masked
  .armadai/project.yaml: the secret in the source <masked source> is now masked
```

Under a pin of this checkout it writes neither file and refuses, once per file and source
(a failure of `pack sync`), with the commands to run: `armadai pack unpin`,
`armadai pack sync`, then `armadai pack pin`:

```
  warn: <file> shows a secret of <masked source> in clear and this checkout pins its pack, so pack sync does not rewrite it: run armadai pack unpin, armadai pack sync, then armadai pack pin
```

## Limits of pack management

- The link manifest keeps in clear a value resolved from a variable when it is written into a
  managed array (accepted and documented, not masked).
- A binary older than pack management that rewrites `.armadai/link-manifest.yaml` erases its
  `packs:` section: a copied pack then answers `the origin of this project's pack is unknown
  here` to `pack update`.
- That message is also what a fresh clone gets (the manifest is not versioned), and so does a
  project that never installed a pack but holds agents, skills or flows of its own: the command
  cannot tell them apart, so it guesses nothing. Only a project with nothing but a `project.yaml`
  gets "this project references no pack and records no installed pack: use `armadai pack add
  <name>` or `armadai init --pack <name>`".
- Two packs installed by copy in one project: `pack update` refuses and changes nothing.
- `vars.yaml` and `vars.local.yaml` are read through a symbolic link. The effective view copies the
  files it compiles and does not follow links. In a project with `pack:`, every command that
  reads the project refuses a symbolic link among the listed files (agents, templates, commands,
  skills, flows, automations): `<file> is a symbolic link, refused`, whether or not that file
  holds a variable. Without `pack:`, only `link` refuses, and only once any file holds a
  `{{var.…}}`.
- The undo of a failed `link` after `pack add` or `pack update` does not cover the process being
  interrupted (Ctrl-C) between the writes and the end of the link.
- For the policy gate (see [Policy gate](policy-gate.md)), a view that does not open is refused:
  missing cache, missing or foreign lock, a nested `pack:` in the pack, an unreadable pack
  `project.yaml`. A view that opens but whose merged project has errors leaves it with no opinion.
- Whole snapshot files lose their write bits, folders keep theirs: a file can be added to a
  snapshot by hand, none edited.
- A tag deleted in the source, followed by a `gc` of the local clone, can make a lock
  irreparable: the commit is gone with the tag. Tracked in [#540](https://github.com/Dr0drigues/armadai/issues/540).
- The `scripts/` and `references/` files of a skill are not substituted; `link` reports each one
  that holds a variable. The frontmatters (except `vars:` of an instance) are not substituted
  either, with no signal ([#583](https://github.com/Dr0drigues/armadai/issues/583)).
- A key at the top of `native.<target>` is checked once rendered: an error about it names the
  rendered key (for OpenCode: ``native.opencode key `<key>` contains a `.`: armadai cannot own it
  in opencode.json``).

## Available Packs

The nine packs below ship embedded in the binary, all native.

| Pack | Agents | Flows | Skills |
|---|---|---|---|
| `rust-dev` | `code-reviewer`, `test-writer`, `debug` | none | `rust-conventions` |
| `fullstack` | `test-writer`, `code-reviewer`, `doc-generator` | `review` (review loop: tests, review, docs) | none |
| `code-analysis-rust` | `lead-analyst` (coordinator), `rust-reviewer`, `rust-test-analyzer`, `rust-doc-writer`, `rust-security` | `analysis` (fan-out) | `analysis-standards` |
| `code-analysis-web` | `lead-analyst` (coordinator), `web-reviewer`, `web-test-analyzer`, `web-doc-writer`, `web-security` | `analysis` (fan-out) | `analysis-standards` |
| `armadai-dev` | `dev-lead` (coordinator), `schema-specialist`, `adapter-specialist`, `cli-specialist`, `qa-specialist`, `release-manager` | `delivery` (fan-out), `release` (QA approves, then the release manager) | `rust-conventions` |
| `armadai-authoring` | `authoring-lead` (coordinator), `authoring-architect`, `agent-builder`, `skill-builder`, `starter-builder`, `authoring-reviewer`, `authoring-tester` | `authoring` (fan-out), `pack` (plan, build, review loop, test) | `armadai-conventions` |
| `pirate-crew` | `capitaine` (coordinator), `vigie`, `charpentier`, `cartographe` | `mission` (fan-out) | `code-nautique` |
| `concept-to-code` | `lead` (coordinator), `analyst`, `framer`, `designer`, `architect`, `implementer`, `coach`, `guardian`, `validator` | `deliver`, `guide` | `briefing`, `cadre`, `standards-setup`, `mockups`, `diagrams`, `previewing` |
| `rust-standards` | none (a standards pack: skills only) | none | `rust-conventions` (slot `code-standards`), `rust-security` (slot `security`) |

`fullstack` has no coordinator, on purpose: a coordinator becomes the main session itself
(`CLAUDE.md` for Claude Code), and making `code-reviewer` that would turn every conversation in
the repository into a code review. Its `review` flow is therefore guidance only (`link` reports
it `not-compiled`): set `policy.delegation: strict` to have Claude Code enforce it (the main
session then starts at `test-writer`), or add a lead agent of your own as `coordinator`.

In the packs, an agent whose step a flow follows by state (`approved`, `rejected`) ends its
answer with that state on a last line: `code-reviewer` (fullstack), `qa-specialist`
(armadai-dev, for a release), `authoring-reviewer`. The authoring skills
(`armadai-agent-authoring`, ...) are not in `armadai-authoring`: they are built into ArmadAI and
installed in `~/.config/armadai/skills/` by `armadai init`; copy one into `.armadai/skills/` to
give it to the agents.

## The `concept-to-code` pack

From a vague idea to clean code, with you at every decision. Targets: Claude Code and OpenCode
(`policy.delegation: strict`, so the flows are enforced). `lead` is the only agent that talks
with you: the others return their questions to it.

**Team.** `analyst` writes the brief (problem, users, success criteria, non-goals); `framer`
finds the stack, conventions, security rules and infrastructure in place and records what is
decided and what you must still decide (it is called `framer`, not `scout`, because OpenCode
already has a built-in agent named `scout`); `designer` proposes three mockup variants;
`architect` designs components, interfaces and data, with diagrams; `implementer` writes the
code; `coach` guides you while you write it; `guardian` checks each change against the frame;
`validator` runs the tests and checks every success criterion.

**Two flows**, same steps except the build:

- `deliver`: the team writes the code (`implementer`).
- `guide`: you write the code, `coach` explains, proposes and reviews, and never writes a file.

Both run `refine` (brief), `frame`, `mockup`, `design`, `build`, `guard`, `validate`. `guard`
(`approved` / `rejected`) and `validate` (`approved` / `rejected` / `scope_changed`) end with a
state: a rejection goes back to `build`, a changed scope back to `refine`. `lead` asks you which
flow you want. Follow a run with `armadai flow status --watch` (Claude Code).

**Commands** (typed in the tool, `/<name> text`; each loads a skill):

| Command | Skill | Does |
|---|---|---|
| `/brief <idea>` | `briefing` | refines an idea into the brief, one question at a time |
| `/mockup <screen>` | `mockups` | three variants in one HTML file, you choose |
| `/iterate <feedback>` | `mockups` | three new variants built on the one you chose |
| `/init-standards` | `standards-setup` | analyses the repository, settles conventions with you, writes the project standards skill, then links |
| `/preview [file \| stop]` | `previewing` | serves `mockups/` and `docs/` on `127.0.0.1` and gives the link to a mockup or a diagram (the latest `.html` under `mockups/` or `docs/` with no argument), offers to open the browser; `stop` stops that server |

`/preview` always goes through a local server (`python3 -m http.server`, started in the
background on the first free port from 8765, bound to `127.0.0.1` only, reused if one already
serves the project), so every file gets the same kind of link,
`http://127.0.0.1:<port>/mockups/…` or `/docs/…`, which Claude Code opens on Cmd/Ctrl+click.
It never serves the project root: `http.server` does not check the `Host` header, so a web page
could read what it serves by DNS rebinding (a `.env`, `.armadai/`, the code). It serves
`.armadai/preview/` instead, a folder holding only the links `docs -> ../../docs` and
`mockups -> ../../mockups` and a marker `.project` (a random token written once, used to find
a running server); the skill adds `preview/` to `.armadai/.gitignore`. A file outside `docs/`
and `mockups/` is refused, with its `file://` path. While it runs, any program of the machine
can read those two folders: stop it with `/preview stop` once done. Without `python3` (or on
Windows), `/preview` gives the `file://` path. `lead` offers `/preview <file>` whenever
`designer` or `architect` produces an `.html` file, and the `mockups` and `diagrams` skills
offer it after writing one.

**Shortcuts.** Claude Code reads key bindings from `~/.claude/keybindings.json`, a user file
(not per project), so the pack does not install one. To bind `/preview` to Ctrl+X then P, add
to it:

```json
{
  "bindings": [
    { "context": "Chat", "bindings": { "ctrl+x p": "command:preview" } }
  ]
}
```

`command:<name>` is the documented action for a slash command; that it runs a project command
(one in `.claude/commands/`) and not only a built-in one is not verified yet. OpenCode has no
binding to a custom command: `ctrl+p` opens the command palette, where `preview` is listed.

**Slots.** The agents declare slots that your project fills: `code-standards` and `security`
(`framer`, `implementer`, `coach`, `guardian`; `validator` takes `code-standards` alone, for
the test command), `infra-docs` (`framer`, `architect`),
`ux-guidelines` (`designer`). An empty slot is not an error (`link` reports it `not-compiled`).
Fill them with `/init-standards`, which writes `.armadai/skills/project-standards/SKILL.md`, or
with a skill of your own whose frontmatter has `metadata: { armadai-slot: code-standards }`
(several slots: `"code-standards, security"`), then run `armadai link`.

**Where documents go.** The decisions live in `.armadai/docs/` (`brief.md`, `cadre.md`,
`design-decisions.md`); mockups in `mockups/<subject>/v<n>.html` (no dependency, open them in a
browser); lasting documentation in `docs/functional/` and `docs/technical/`. Diagrams rendered
as HTML load Mermaid from a CDN, so they need the network.

**Limits.** A write permission cannot be restricted to a folder: `write: allow` lets an agent
write anywhere, so the folders above are instructions, not enforcement. `coach`, `validator`
and the guardian have no write (`deny`). `lead` has `write: ask`; under OpenCode it also
executes commands. The shell is denied to `framer`, `architect` and `guardian`, and asked for
`implementer`, `coach` and `validator`.

## Pack Format

```
<pack-name>/
├── pack.yaml              # format: 1, name, description
├── project.yaml           # optional: targets, coordinator, policy
├── agents/<id>.md
├── templates/<id>.md     # agent templates (see Project format)
├── skills/<id>/SKILL.md   # and the rest of each skill folder
├── flows/<id>.yaml
└── automations/<id>.yaml
```

```yaml
# pack.yaml
format: 1
name: rust-dev
description: "Rust development agents: code review, test writing and debugging"
tests:                  # optional: scripts for `armadai pack test`
  - tests/review.sh
```

`armadai validate <pack-dir>` validates a native pack as the project it installs (the default
`project.yaml` when it ships none). A legacy pack is checked as before (its agents and prompts
exist and parse).

## Embedded Versioning

The packs embedded in the binary are extracted to `~/.config/armadai/starters/<pack>/`, and the
built-in skills to `~/.config/armadai/skills/<skill>/` by `armadai init`. Each extracted folder
holds a `.armadai-version` marker: the binary version and a fingerprint of the embedded content
on a first line, and the name of the folder on a second. One rule decides who owns a folder of an
embedded name:

- **Absent**: extracted fresh.
- **Ours** (a two-line marker naming that very folder): replaced whole when the binary's content
  differs (extracted next to it, then swapped in by renames, so it is never missing). Do not keep
  files of your own there.
- **Extracted by an older ArmadAI** (a one-line marker): moved aside once, whole, to
  `<name>.armadai-legacy-<seconds>` next to it, then extracted fresh; one line says where. Nothing
  is lost and nothing stale stays. Such a folder is never offered as a pack nor loaded as a skill;
  delete it by hand once checked.
- **Yours** (no marker, a symbolic link, or a marker naming another folder, as in a renamed copy):
  ArmadAI never writes, marks, replaces nor removes it. It **masks** the embedded pack or skill of
  the same name: `init --pack <name>` installs your folder, and `armadai config starters-dir list`
  says which embedded packs are masked. Rename or remove it to get the embedded one back.

A built-in skill a newer binary no longer ships is removed only if ArmadAI recorded it as
extracted (`~/.config/armadai/skills/.armadai-extracted`) **and** it is still ours by the rule
above. The marker is never copied into a project.

## Creating Custom Packs

1. Build the team in a scratch project: `armadai init --project`, `armadai new agent ...`,
   `armadai new flow ...`, `armadai validate`, `armadai link`.
2. Copy its `.armadai/` content (`project.yaml`, `agents/`, `templates/`, `skills/`,
   `flows/`, `automations/`) into a pack folder and add `pack.yaml` with `format: 1`: or let
   `armadai pack new <name> --from-project` do it (see [Pack commands](#pack-commands)).
3. Check it: `armadai validate <pack-dir>`, then `armadai init --pack <pack-dir>` in a scratch
   folder.
4. Put it in one of the starter directories below, or share its folder.

The `armadai-authoring` pack and the `armadai-starter-authoring` skill help with each step.

## Custom Starter Directories

### Priority order

`armadai init --pack <name>` takes a path (it holds `/`, or starts with `.` or `~`:
`./my-pack`, `../packs/x`, `/abs/x`, `~/packs/x`, a leading `~` being your home directory;
`~user` is not expanded) as a pack folder, and says `<folder> holds no pack.yaml` when it
holds none; an empty or blank name is refused. A bare name is never read from the
current directory: it is looked up in your own places first, then in the project's:

1. **Your starter folders**, the last one holding the pack wins: the built-in packs
   (embedded in the binary), then `~/.config/armadai/starters/`, then
   `ARMADAI_STARTERS_DIRS` (colon-separated paths), then `starters_dirs` in
   `~/.config/armadai/config.yaml`.
2. **Your remote sources**: the `starters:` of `~/.config/armadai/registries.yaml`.
3. **The project's sources**: `.armadai/starters/` in the current directory, and the
   `registries.starters` of a legacy project config. A pack taken from one of them is
   announced (`note: pack '<name>' comes from a project source ...`, with the source's URL
   masked).

A project source never masks one of yours: a pack found only in project sources is
installed only once all your sources synced without it; if one of them fails to sync
(offline, 404, broken archive), `init` stops and names it: retry once it can be reached,
or install a project's pack with the command the message prints for each candidate. A pack name matches a
folder name exactly, case included, whatever the file system; for a non-ASCII name, type
it as it is written on disk (the same accented letter can be stored in two Unicode forms),
as the `Available packs` list of the "not found" error shows it. A relative entry of `ARMADAI_STARTERS_DIRS` or
`starters_dirs` would be read from the current directory: it is ignored, with a warning
(`armadai config starters-dir add` refuses one). Two of your remote sources holding the
same pack is an error that names them; so are two project sources (`.armadai/starters/` and
a project registry included), once your sources are synced: install one by its folder
with the `armadai init --pack '<folder>'` command the message prints for each one (quoted
for the shell, it runs as pasted), or remove the other source. Only the caches of the sources declared now are read. Control characters of a
project's URL or path, and of the folder names in the `Available packs` list, are shown
escaped (`\u{1b}`).

### Environment variable

```bash
export ARMADAI_STARTERS_DIRS=/path/to/starters1:/path/to/starters2
```

### Config file

Add custom directories to `~/.config/armadai/config.yaml`:

```yaml
starters_dirs:
  - /path/to/my-starters
  - /shared/team-starters
```

Or use the CLI:

```bash
armadai config starters-dir add /path/to/my-starters
armadai config starters-dir list
armadai config starters-dir remove /path/to/my-starters
```

### Remote starter registries

When `armadai init --pack <name>` finds no local pack of that name, it syncs the remote starter
registries once, then retries: the top-level `starters:` list of `~/.config/armadai/registries.yaml`
(no `registries:` wrapper there), plus the `registries.starters` of a legacy project's config. A
migrated project has none (see [Project format](project-format.md#migrating-a-legacy-project)). A
pack found in your own folders or sources does not trigger a sync for lack of a pack; one found only
in a project source does, so that one of your sources not synced yet still wins.

A pack of a source that lists a version for it in `armadai-packs.yaml` is installed at the commit
of that version's tag (`<pack>-vX.Y.Z`; an archive: its digest), not at the head of the clone, as
`pack update` would do.
If the cache does not know that version yet (`versions.yaml` lacks it, as before a first
`pack sync`), `init --pack` syncs the source then, even though the pack was found locally. A failed
sync is only a warning; the pack is then installed from the clone as it stands.

```yaml
# ~/.config/armadai/registries.yaml
starters:
  - url: https://github.com/acme/starters.git        # git clone
  - url: https://example.com/packs/starters.tar.gz   # archive (.tar.gz, .tgz or .zip)
    kind: archive                                     # optional: inferred from the extension
```

An archive source is downloaded with the `curl` program, which must be in `PATH` (it ships
with macOS, Windows 10+ and most Linux distributions), then extracted with `tar` or `unzip`:

- the URL must use `https://`, and so must every redirect;
- a download is capped at 300 seconds and 100 MiB;
- curl's environment applies (the proxy variables such as `https_proxy` and `no_proxy`, and
  `CURL_CA_BUNDLE`; other variables such as `SSL_CERT_FILE` depend on curl's version and TLS
  backend), but `.curlrc` files are ignored;
- `{}` and `[]` in the URL are sent as-is, never expanded;
- the `user:pass@` part of the URL and its query (`?token=…`) are masked in messages (a URL
  with an `@` after its host shows as `https://***`), and never appear in the cache directory
  name;
- an archive URL may end in a query (`…/starters.tar.gz?token=…`): the extension before it
  decides the kind;
- the archive is extracted and checked (no entry or link may point outside it, no dangling
  link, at most 100,000 entries, names of at most 4096 bytes and 64 MiB in total, and 1 GiB
  of files) before it replaces the previous copy: a
  failed sync keeps the previous copy, and never leaves a partial one;
- the names `tar` lists are decoded from its escaping (`\303\251` for `é` in the C locale, `\t`, `\\`) before these checks, so a non-ASCII name is accepted whatever the locale; a real `\` in a name is still refused;
- an encrypted zip is refused, never prompted for.

Known limit: named pipes (FIFOs) in an archive are extracted into the cache.

## See Also

- [Getting Started](getting-started.md) — installation and first steps
- [Project format](project-format.md) — the `.armadai/` files a pack holds
- [Templates](templates.md) — creating agents from templates
- [Link](link.md) — compiling a pack's agents for your assistant
