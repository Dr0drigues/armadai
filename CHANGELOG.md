## v1.0.0-rc.20 (2026-12-22)

Twentieth release candidate: run sheets by lot in `armadai docs` (#640) and the repository's own documents under the team norms (#639). Moving from rc.19: the first `armadai docs` replaces each run sheet once, because `events` now counts the lot's own marks (a sheet whose `state: final` was set by hand is kept); `docs.runs` in `project.yaml` is refused by rc.19 and older.

### Changed

- The design documents of the repository (specs, plans, archive) move to docs/design, each with a header and a name that follow the team documentation norms; docs/design/INDEX.md lists them. (#639)
- `armadai docs`: `--index-only` (or `docs.runs: false` in `project.yaml`, a key that rc.19 and older refuse) writes the index alone; `--lot <pattern>` writes only the lots that match (whole name, case-sensitive; a pattern that matches nothing is refused); `--close <lot>` writes a lot's sheet as closed, and a sheet with `closed: true` or a `state: final` set by hand is kept until `--force`. A sheet's `events` now counts the `mark` lines of its own lot (`counted: lot` in the header), so a sheet written by rc.19 is replaced once, unless it cites sessions the machine does not have. Sheet names keep the case of the lot (`runs/Y2.md`, `runs/y2_2.md` when two lots differ only by case); an existing sheet keeps its name. A sheet moved to `runs/archive/` is never rewritten and the index lists it under `Archived runs`. `docs: N lots have no sheet` summarizes the lots that cannot name one, and `--check` exits 1 for them, and so does `--close` when the lot's sheet cannot be written, or sits in `runs/archive/` without being closed (`closed: true`, `final` or `obsolete`). (#640)

## v1.0.0-rc.19 (2026-12-21)

Nineteenth release candidate: team documentation norms (#632, #636). Moving from rc.18: nothing changes in a project without a `docs` key in `project.yaml`; add `docs: {}` to turn on `team.md`, the doc-writing instruction, the checks of `validate` and `armadai docs`, and mark `docs: write` the agents that write documents. With serde-saphyr 3.0 (#625), a quoted number or boolean in `project.yaml`, an agent, a flow or a pack file is now refused: remove the quotes; write `!!str` for `!str`.

### Changed

- `docs` in `project.yaml` (opt-in, default folder `docs/team`): `armadai link` writes `team.md` there and compiles the doc-writing instruction into the agents marked `docs: write` (Claude Code, OpenCode); `armadai validate` checks the header, name and state of every document of the folder except those `docs.exclude` names. A `team.md` that link did not write, or a docs folder reached through a symbolic link, is replaced only after a yes in a terminal or with `armadai link --confirm-docs`. Without `docs`, nothing changes. (#632)
- `armadai docs` (needs `docs` in `project.yaml`): writes `runs/<lot>.md`, one run sheet per lot rebuilt from the local Claude Code recordings (with a free block it keeps, and a guard that never replaces a fuller sheet unless `--force`), and `INDEX.md`, the index of the folder. `--check` writes nothing and exits 1 if a file would change (the index only, where no recording exists, as in CI). An `INDEX.md` it did not write, or a docs folder reached through a symbolic link, is replaced only after a yes in a terminal or with `--confirm-docs`; a sheet or an index that is itself a symbolic link is never written. If your `docs.exclude` names `INDEX.md` and `runs`, remove them to see them in the index. (#636)
- `armadai journal add --kind lesson`. (#632)
- serde-saphyr is updated to 3.0, which changes four things you can see in `project.yaml`, agents, flows and pack files. (1) A quoted number or boolean is now a string, so a number or boolean field refuses it (`schema_version: "1"` gives `invalid u32`, `temperature: "0.5"` gives `invalid floating point`): remove the quotes. (2) A number field refuses `1_000`, `0X10` and `0b1_0`, as before the move to serde-saphyr; write the plain number. (3) `!str` is refused (`unsupported tag`): write `!!str`. (4) The error for an unknown key puts each expected name in backticks (`unknown field `bogus`, expected one of `description`, `title`, ...`); line and column are unchanged. (#625)

## v1.0.0-rc.18 (2026-12-17)

Eighteenth release candidate, a clean-up: the `ui` keys of `project.yaml` and the Herdr integration are removed (#626). Moving from rc.17: a project that still has a `ui:` or `herdr:` key keeps working; `validate`, `link` and `unlink` print one warning per key, so remove it from `.armadai/project.yaml`, and from the `project.yaml` of your packs; run `armadai link` once in each project that an earlier version linked with `ui` or `herdr` on, to remove the status line and the `armadai-ui` plugin it wrote and the Herdr instructions of `CLAUDE.md` (until then, the status line of that project shows nothing, not even your own status line that it chained; what you edited since stays and is named); `armadai herdr` no longer exists: delete the `herdr-armadai` mod by hand from your Herdr mods folder.

### Changed

- The `ui` keys of `project.yaml` (`status_line`, `subagent_status_line`, `panel`, `flow_band`, `documents`) and the Herdr integration (the `herdr` key, `armadai herdr watch|open-team`, the terminal label set by the flow recorder) are removed. A `ui:` or `herdr:` key, in the project or its pack, is now read and ignored with one warning per key (`ignored-ui-key`, `ignored-herdr-key`): remove it from `.armadai/project.yaml` or from the `project.yaml` of the pack. The next `armadai link` or `armadai unlink` removes the status line and the `armadai-ui` plugin an earlier version wrote, and the Herdr instructions in `CLAUDE.md`, except what you edited since, which it names. Delete the `herdr-armadai` mod by hand from your Herdr mods folder. The hidden status line commands print nothing and go in the next version. (#626)

## v1.0.0-rc.17 (2026-12-14)

Seventeenth release candidate, mostly security fixes for pack and starter sources, and the contract with the Herdr mod `herdr-armadai`. Most important: a `.armadai/link-manifest.yaml` tracked by git, such as one that came with a clone, is no longer trusted by `link` and `unlink` (#599); the cache of a git source no longer keeps a secret of its URL (#591); a git source holding a file whose name has a control character or could leave the cache is refused (#600); the messages of a source synchronisation no longer send control characters to your terminal (#594); serde_json is updated for two RustSec advisories; update now. Also: with `herdr` on, `link` asks the model to run long commands with `hc run` in a terminal of their own (#611), the refusal of a `registries:` key in `project.yaml`, already in rc.16, is now tested and documented (#479), and `.tar.gz` sources with non-ASCII names are read in the C locale (#501). Moving from rc.16: with `herdr` on, run `armadai link` to update `CLAUDE.md`; `link` and `unlink` ignore a tracked `.armadai/link-manifest.yaml` (unlink then removes only the files it recognises by content), and `link` adds `link-manifest.yaml` to an existing `.armadai/.gitignore`; while it is tracked, `init --pack` and `pack update` of a pack installed by copy refuse: untrack and remove it with `git rm .armadai/link-manifest.yaml`, as the warning says, then run `armadai link`; a git pack or starter source whose URL has a user part (such as `git@host:org/repo.git`), a query or a fragment now needs git 2.31 or later; `pack sync`, `pack add` and `init --pack` now refuse a source holding a file whose name has a control character or could leave the cache (or, in an archive, is not valid UTF-8): rename it at the source; run `armadai pack sync` once, and once more in each project whose pack source is not in your `registries.yaml`, to rewrite the URL that an earlier version left in the cache of a git source.

### Security

- `armadai link` and `armadai unlink` no longer trust a `.armadai/link-manifest.yaml` tracked by git, such as one that came with a clone: they ignore it, as when there is no manifest, and say so on stderr; `link` now adds `link-manifest.yaml` to an existing `.armadai/.gitignore`; while it is tracked, `init --pack` and `pack update` of a pack installed by copy refuse before writing anything (#599).
- The cache of a git pack or starter source no longer keeps a secret of its URL (credentials, query or fragment) in its `.git` folder: the remote is recorded masked, and the next `pack sync` rewrites the URL of a cache cloned by an earlier version (#591). A git pack or starter source whose URL has a user part (such as `git@host:org/repo.git`), a query or a fragment now needs git 2.31 or later.
- `pack sync`, `pack add` and `init --pack` refuse a git source holding a file whose name has a control character or could leave the cache, as for an archive; nothing of it is checked out or updated. An archive source holding a file whose name is not valid UTF-8, or a tar one holding a file whose name has a control character, is now refused too, and so is a git source (#600).
- The URLs, archive entry names and tool outputs (`curl`, `git`, `tar`, `unzip`) that the messages of a source synchronisation quote (`pack sync`, `pack add`, `init --pack`, `skills sync`, `skills add`, `update`, `models sync`) no longer send a control or bidirectional-text character to your terminal: each one is shown in the `\u{...}` form (a newline or a tab in a tool's output is kept). The stderr of `curl` is masked like the URL. The same goes for what `pack sync`, `pack add`, `pack update` and `init --pack` quote from a source or a project file: pack names, versions and commits read from an index, a `versions.yaml`, `.armadai/pack.lock`, `.armadai/project.yaml` or a `pack.yaml`. Not covered yet: `pack pin` and `pack unpin`, the summary lines of `pack update` and `pack add`, `pack update` of a pack installed by copy, the diagnostics printed by `validate` and `link`, the conformance report of `link` (also printed by `pack update`, which quotes the locked version as is), the pack variables file, the legacy-pack warnings of `init --pack`, and the I/O errors that name a file of a pack (#502, #594).
- serde_json is updated to 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

### Changed

- With `herdr` on, the block that `link --target claude` writes in `CLAUDE.md` asks the model to start a command it expects to last more than a minute with `hc run`, labelled `armadai.job=<name>`, so that its output shows in a terminal of its own instead of a silent Bash call. `armadai flow status --json` and the labels `armadai.flow`, `armadai.step` and `armadai.job` are now a contract (`contracts/herdr-armadai/contract.json`) kept stable for the Herdr mod `herdr-armadai`. Run `armadai link` to update `CLAUDE.md`. (#611)
- Project registries are not carried into the new format, on purpose (unchanged since rc.16, now tested and documented): `armadai validate` refuses a `registries:` key in `.armadai/project.yaml` (`invalid-yaml`, unknown field), `armadai migrate` reports each source it drops and, for skills and starters, the entries to paste, and registries are declared in your user `registries.yaml` (documented in `docs/wiki/project-format.md`) (#479).
- The panes opened by `armadai herdr watch` and `armadai herdr open-team` run the `armadai` binary you typed, by its absolute path, instead of the one found in your login `PATH`; if that path cannot be read, they run `armadai` from `PATH` as before.
- With `herdr` on, the `### Sessions` paragraph that `link --target claude` writes says that the answer of `hc send` arrives as `<hc from="…">…</hc>` or as plain text with no tag (a shell terminal receives plain text). Run `armadai link` to update `CLAUDE.md`.
- Closing the space opened by `armadai herdr open-team` ends its sessions and the flow status pane (measured with herdr-app 0.1.18 and herdr-core 0.1.22; nothing changes in ArmadAI): the limit noted in rc.15 was seen with herdr-app 0.1.16; if a session stays alive, `hc kill <name>` still stops it.
- `armadai migrate` no longer stops on a legacy `defaults:` section that holds a value the removed execution engine refused (for example `mode: not-a-mode`, or a negative `orchestration.max_rounds`): it reports the section as dropped, `project: defaults (the execution engine was removed)`, like any other `defaults:` section; such a legacy config file is no longer skipped when ArmadAI looks up its `registries:` (#458).

### Fixed

- A `.tar.gz` pack source with a non-ASCII file name is no longer refused when `tar` lists names in escaped form (the C locale, for example `LANG` empty): the escaping is decoded before the zip-slip guard, which is unchanged, so a real backslash in a name is still refused (#501).

## v1.0.0-rc.16 (2026-12-03)

Sixteenth release candidate, mostly security and robustness fixes ahead of 1.0.0. Most important: `link` and `unlink` could delete a file outside the project through a forged link manifest, for example one committed in a cloned repository (#367); update now. Also: `chrono` replaced by `jiff` and `rustix` upgraded (two RustSec advisories), tokens in the fragment of a source URL masked everywhere, `link` refusing source files linked outside `.armadai` and reporting pack variables left as is, safer `skills` sources, a project no longer found above a `.git` that leads nowhere, locked pack commits kept in the cache, rewritten git histories followed, a lock on `config.yaml`, longer cache folder names for source URLs with an uppercase letter, and the `herdr watch` pane opened to the right. Moving from rc.15: no `link` is needed; `link` now stops on a source file (agent, template, command, flow, automation) that is a symbolic link to a file outside `.armadai`: replace the link by the file, or point it inside `.armadai` (#541); otherwise nothing stops after the update; the cache folders of sources with an uppercase letter or a fragment change name and the old ones are read until the next `pack sync`; run `armadai pack sync` in each project that references a pack, then you may delete the old folders by hand (see below); `pack sync` also masks a token that rc.15 left in clear in `pack.lock` or `project.yaml`, when your `registries.yaml` gives it back.

### Security

- `rustix` 1.1.6 (RUSTSEC-2026-0486) (#561).
- `chrono` is replaced by `jiff`, which settles RUSTSEC-2026-0543. Nothing changes for you: dates keep the same forms, and a `grant` state written by rc.15 is read back. On Windows, the local time zone is now read from an embedded time zone database. Limit: a state whose end is absurd (year `+13434`) is no longer read; delete the file, as the message says (#576).
- The token in the fragment of a source URL (`#…`) is masked as `#***`, like a query, in the lock, in messages and in the name of the cache folder. For a source with a fragment, the cache folders therefore change name (same hash, no token in the readable part). Nothing stops after the update: until the first `pack sync` fetches the source again, `link` reads the old folder, never writes it; after that, once `pack sync` has run in every project that uses the source, the old folder is no longer used. Its name may hold the token, so delete it by hand once `pack sync` has run in every project that uses the source: it stays in `registry/packs/` and `registry/starters/` under your ArmadAI config folder (`ARMADAI_CONFIG_DIR` when set, else `$XDG_CONFIG_HOME/armadai`, else `~/.config/armadai`) (#544).
- `pack sync` masks the secret that an earlier version left in clear in `.armadai/pack.lock` and in a `source:` of `.armadai/project.yaml` only when your `registries.yaml` gives the real URL back. Otherwise it changes nothing and prints a warning (`… shows a secret of <source> in clear that your registries.yaml does not give back …`: add the source with its credentials to your `registries.yaml`, then run `pack sync` again), without failing. For a form it does not rewrite in `project.yaml` (an anchor, an alias or a value on another line than its key), it prints `… in a form pack sync does not rewrite …`: replace that value yourself. Under a pin, it refuses and says to run `armadai pack unpin`, `armadai pack sync`, then `armadai pack pin` (#544).
- `link` refuses a source file linked outside the resolved `.armadai` (`<link> points outside <.armadai>; link copies no file from outside .armadai: replace the link by the file, or point it inside .armadai`), and writes nothing. Links that stay inside `.armadai`, and a `.armadai` that is itself a link to a shared folder, keep working (#541).
- `link` reports a pack variable left as is outside the files that are rendered (`<target>: file <path>: approximated ({{var.x}} left as is: only the native key of project.yaml, agents, templates, commands and SKILL.md are rendered; write \{{ for a literal)`), only in a project that uses variables. The frontmatter, and `project.yaml` outside its `native` key, are not covered yet (#583) (#547).
- `skills sync` and `skills add` put `--` before the URL given to `git`, and refuse an invalid source before any `git` call (`Invalid source '<source>'. A source cannot start with '-'.`, or owner and repo outside letters, digits, `.`, `_` and `-`), with the source masked. `skills add` also names the three accepted forms (`owner/repo`, `owner/repo/skill-name` or a GitHub URL) (#543).
- `grant`: a duration whose end is out of range now stops with `the end of grant <level> is out of range`.
- `link` and `unlink` could delete a file outside the project when a forged link manifest, for example one committed in a cloned repository, held a path whose `..` follows a missing folder and then crosses a symbolic link; such an entry is now refused and nothing is deleted (#367).

### Changed

- `armadai herdr watch` opens its pane to the right of the active pane (was below).
- A source whose URL contains an uppercase letter (for example a GitHub owner with an uppercase letter) gets a longer cache folder name, so that two sources that differ only by case never share a folder on a case-insensitive disk. Nothing stops after the update: until the next `pack sync` fetches the source again, the old folder is read, never written. After that, once `pack sync` has run in every project that uses the source, the old folder is no longer used and can be deleted by hand from `registry/starters/` or `registry/packs/` under your ArmadAI config folder (#492).

### Fixed

- A project is no longer found above a `.git` that leads nowhere (a broken link, or a `gitdir:` to a missing folder): from a folder under such a `.git` with no `.armadai` of its own, every project command stops with `no ArmadAI project found` instead of acting on the project of a parent folder, and the delegation gate gives no opinion there. A project under a `.git` being repaired is therefore not found from such a subfolder until the `.git` is repaired (`git worktree repair`) (#573).
- `journal add` and `journal show` refuse a checkout whose `.git` leads nowhere, even when `sessions.journal_dir` names the folder (`journal refused: <path>/.git does not lead to a git directory, where this checkout keeps its journal; repair it (git worktree repair) and run the command again`), and write nothing in the main checkout (#573).
- `pack sync` keeps a reference, `refs/armadai/locked/<commit>`, to the commit of each entry of the lock of the checkout and of each pack installed by copy, in the clone of the pack cache: a tag deleted at the source no longer lets a `git gc` take that commit away (#540).
- When such a commit is already gone (taken by a `git gc` before this version), for a lock entry whose snapshot is missing or for a pack installed by copy, `pack sync` names it (`warn: <pack or standards> <name> <version>: commit <12 characters> is no longer in the cache of <source> and its snapshot is gone; run armadai pack update to lock a version the source still has`) instead of printing git's error, and exits non-zero. A lost commit stays lost (#540).
- A git source whose history was rewritten at the origin (amend, forced branch) is followed: `pack sync` resets its cache to the origin and warns once (`warn: the history of <source> was rewritten at the source; its cache was reset to it`), the source masked, instead of failing at every run. A network failure is still an error (#542).
- Two `config starters-dir add|remove` run at the same time no longer lose an addition: they take a lock on `config.yaml.lock`, a file that now appears in your ArmadAI config folder and that ArmadAI never deletes (#489).

### Known limits

- The `refs/armadai/locked/<commit>` references pile up in the clone of the pack cache, one per locked commit, and nothing deletes them (#540).

## v1.0.0-rc.15 (2026-11-19)

Fifteenth release candidate. ArmadAI now works with the Herdr.app desktop app (0.1.16), behind a new `herdr` project setting: `link --target claude` writes a session link that uses `hc send` in a Herdr terminal, a marked delegation labels the Herdr terminal of the session that makes it with the flow and step, and two new commands open things in the app, `armadai herdr watch` and `armadai herdr open-team`. Without `herdr`, nothing changes and no new `link` is needed. Also: `update` and `install.sh` say clearly when a release has no binary for your platform. Moving from rc.14: add `herdr: true` (or a `herdr:` map with `sessions`) to `.armadai/project.yaml` to use Herdr, then, for a flow with `session_link`, run `armadai link` again; `hc` and `herdr-app` must be in `PATH`; an older binary refuses a project with `herdr:`. See [Herdr.app](docs/wiki/herdr.md).

### Added

- `herdr` in `.armadai/project.yaml`: `true`, or a map with `sessions: [{ name, kind }]` (`kind` one of `claude`, `codex`, `opencode`). A Herdr name is 1 to 32 characters of `a-z 0-9 - _` and does not start with `-`. New diagnostics: `invalid-herdr-session-name`, `duplicate-herdr-session`, `unknown-herdr-kind`, and the warning `herdr-session-link-address` for a `session_link.to` that is not a Herdr name (#580).
- Under `herdr`, the `### Sessions` text that `link --target claude` writes in `CLAUDE.md` tells a session in a Herdr terminal (`HC_TERMINAL_ID` set) to write to the linked session with `hc send --wait --timeout 120`, and to use `SendMessage` elsewhere. This holds only for a `session_link.to` that is a Herdr name; any other value keeps the text of rc.14. `link` never runs `hc` (#580).
- The flow recorder labels the Herdr terminal that makes a marked delegation (`hc label <terminal> armadai.flow=<flow> armadai.step=<step>`), under `herdr`, in a Herdr terminal, and only for a flow and a step that the project declares. The call is bounded to 2 s, runs no shell, and a failure changes nothing (#580).
- `armadai herdr watch`: opens `armadai flow status --watch` in a new pane below the active pane of the app (#580).
- `armadai herdr open-team`: opens a new space for the project, with the coordinator and `flow status --watch` in its first tab, then one tab per declared session, named after it. A failed call stops the command and names the call; what was already opened is not undone (close the space in the app, and stop the named sessions with `hc kill <name>`) (#580).

### Changed

- `update` and `install.sh`: a release that has no binary for your platform is now reported as such (`v… has no binary for <platform>: build from source (cargo install --git …)`, then `or stay on v…` for `update`, `or install another version with VERSION=vX.Y.Z` for `install.sh`), instead of a download error. Any other failed download in `install.sh` now says `could not download …; check your network connection` (#579).
- Releases: the macOS Intel (x86_64) binary is now optional. When its build does not complete, the release is still published without it, and its notes say so; on an Intel Mac, build from source (#579).
- Compatibility: a `project.yaml` that has a `herdr:` key cannot be read by an older binary (it rejects unknown keys): the project is refused, not corrupted. Every checkout and every `armadai` in `PATH` (including the one the Herdr panes run) must be rc.15 or later (#580).

### Known limits

- The panes opened by `herdr watch` and `herdr open-team` run the `armadai` found in your login `PATH`, not the binary you typed: keep the installed `armadai` up to date (#580).
- Closing a Herdr space does not end the sessions that `open-team` started: stop them with `hc kill <name>` (#580).

## v1.0.0-rc.14 (2026-11-17)

Fourteenth release candidate. Standards packs: a project can now plug packs that hold only skills (code conventions, security rules) next to its team pack, with the new `standards:` key, and an embedded `rust-standards` pack shows how. It also fixes what a real use of rc.13 brought up: the lot journal can be shared by worktrees that each hold their own `.armadai` through `sessions.journal_dir`, a `grant` level now belongs to the checkout where it was opened, a `.git` that leads nowhere is refused instead of borrowing the state of a parent checkout, the chained status line waits 3 s and shows when it failed, and `link` warns about an `armadai-ui` marketplace that leads elsewhere. Moving from rc.13: run `armadai link` again, to get the new `### Journal` and `### Sessions` text in `CLAUDE.md` and, with `policy.grants`, the new deny rule that guards the grant state; a `grant` level opened with rc.13 is no longer read (open it again; the old `.armadai/state/grants.yaml` can be deleted); a checkout whose `.git` leads nowhere must be repaired (`git worktree repair`) before `grant`, `revoke`, a pack command or, for a project that references a pack, `link` works in it; a YAML key with no value where a list or a map is expected is now refused (write `[]` or `{}`, or leave the key out).

### Added

- Standards packs: packs that hold skills only. A standards pack declares `kind: standards` in its `pack.yaml`; a project lists it under the new `standards:` key of `.armadai/project.yaml` (same fields as `pack:`), with or without a team `pack:`. Layers stack as team pack, then each standards pack in the order of the list, then the project's own files; the project's `skills/<id>/` replaces a standards folder of the same id whole, and two pack sources holding the same skill id are an error (`duplicate-standards-skill`). A file that the project format reads and that sits outside `skills/` in a standards pack is refused (`standards-foreign-file`), and so is a team pack named in `standards:` (`standards-wrong-kind`). See [Starter packs](docs/wiki/starter-packs.md#standards-packs) (#575).
- `armadai pack add <name> --standards` adds an entry; `pack update`, `pack sync`, `pack status`, `pack pin` and `pack unpin` handle every entry of the lock (a team pack installed by copy and its standards are updated under one `link`, undone together if it fails); `pack new <name> --kind standards` creates a standards pack. An entry no longer in `standards:` leaves `pack.lock` on the next `pack update` or `pack add` (#575).
- `armadai link` reports each standards pack (`standards <name>: compiled (…)`), names the pack of each skill that fills a slot (`agent dev slot code-standards: compiled (a-rule from rust-std)`), and reports a standards skill whose slot no agent declares. `list`, `inspect` and `skills show` name the pack too (#575).
- A new embedded pack, `rust-standards`, ships `rust-conventions` (slot `code-standards`) and `rust-security` (slot `security`) (#575).
- `sessions.journal_dir` in `.armadai/project.yaml`: the folder that holds the journal files, relative to the real folder that holds `.armadai` (its link followed). Worktrees that each hold their own `.armadai` then write and read the same journal (worktrees that share a linked `.armadai` already did). The folder must exist; `journal add` does not create it. A value that is not one line, empty or with a blank at either end is `invalid-journal-dir`, and `journal add` and `journal show` refuse it too (#571).
- With `ui.subagent_status_line`, `ui.panel` or `ui.flow_band` on, `link` warns (`ui marketplace: approximated (…)`) when the `armadai-ui` marketplace that Claude Code knows leads to a folder that does not exist, to another folder than this project's plugin, or to a source that is not local; the registry is only read (#572).

### Changed

- `pack add` stops with the read error when `.armadai/pack.lock` cannot be read, instead of overwriting it (#575).
- Compatibility: a `pack.lock` that has a `standards:` list, and a `project.yaml` that has a `standards:` key, cannot be read by an older binary (both reject unknown keys): the project is refused, not corrupted, and works again once the binary is upgraded. An older binary reads a `kind: standards` `pack.yaml` as a team pack that holds only skills. A project without `standards:` is unchanged: `link` writes the same bytes, and `pack.lock` is read and rewritten byte for byte (#575).
- `grant`: the state of a level is kept in the git directory of each checkout (`<git dir>/armadai/grants.yaml`; `.armadai/state/grants.yaml` outside git), so a level opened in one worktree is not open in another, even when they share a linked `.armadai`; `unlink` removes the state of its own checkout only. A level opened with rc.13 is no longer read: `grant` says so at each call and leaves the old file alone (it can be deleted). `link` adds a third deny rule, `Edit(//**/armadai/grants.yaml)` (#572).
- serde-saphyr 2.1.1: a key with no value or `~` where a list, a map or a block is expected is now refused (`invalid-yaml`, "expected a list (an empty one is written `[]`)" / "expected a map (an empty one is written `{}`)") in `project.yaml`, agent frontmatter, `config.yaml` and legacy files; write `[]` or `{}`, or omit the key. A boolean accepts only `true`/`True`/`TRUE` and `false`/`False`/`FALSE`. `init --pack` of a legacy pack now writes `[]` for an empty list (#574).
- base64 0.23.1 (#557).

### Fixed

- A `.git` that leads nowhere (a broken link, or a `gitdir:` to a missing folder) is refused instead of falling back to a parent checkout: `grant`, `revoke`, `pack pin` and `pack unpin` refuse, every command that reads the pack lock (`link` included) refuses for a project that references a pack, the `grant` hook gives no opinion and the gate denies. A project that references no pack is not concerned (#572).
- The compiled `### Journal` and `### Sessions` text of `CLAUDE.md` no longer tells the coordinator to use the journal instead of asking the user, nor who runs the `armadai journal` commands: a decision outside its scope goes to the user, the journal records it. Run `armadai link` again to get it (#571).
- The chained user status line now gets 3 s (was 1 s), and a bar that fails, is missing or is too slow shows `[status bar failed]` after the flow line (Unix) instead of disappearing silently (#572).

## v1.0.0-rc.13 (2026-11-13)

Thirteenth release candidate. Two things for work that spreads over several sessions or several git worktrees. A checkout can now keep the pack version it locks (`armadai pack pin`, `pack unpin`), while `.armadai/pack.lock` moves on in the main checkout. And a lot gets a journal, `armadai journal add|show`, that every session of the project reads, worktrees included; `sessions.journal: true` and the agent key `journal: read | write` make `link --target claude` compile the instructions that use it, and `session_link` on a flow tells the coordinator which session to write to with `SendMessage`, the journal being the fallback. Everything is opt-in: without `pin`, without those keys and without `armadai journal`, nothing changes, and `link` writes the same files as in rc.12 (no new `link` is needed to move from rc.12). Cross-session messaging needs Claude Code 2.1.224 or later on macOS and Linux, 2.1.234 or later on Windows; below that the journal is the way to pass a message. Also fixed: the delegation gate no longer reads the `.armadai/` of the superproject from inside a git submodule.

### Added

- `armadai pack pin` and `armadai pack unpin`: a checkout (a git worktree, typically) keeps the pack version it locks now, in `<git dir>/armadai/pack.lock`, while `.armadai/pack.lock` moves on. Every command that reads the lock, the policy gate and the `grant` hook read the pin; `pack update` and `pack add` are refused under it before any network access; `pack status` adds a `pinned (worktree):` line; `pack sync` names the pin in its tag warnings and prints no update note. Under a pin, `link` and `unlink` refuse a `.claude` or `.armadai` that is a symbolic link leading out of the checkout; without a pin `link` notes a leaving `.armadai`. Nothing changes for a checkout that never pins (#567). See [Starter packs](docs/wiki/starter-packs.md#pinning-a-pack-per-checkout).
- The lot journal: `armadai journal add --lot <lot> --kind decision|state|note --by <name> "<text>"` and `armadai journal show [--lot <lot>] [--kind <kind>] [--last <n>] [--json]`. One JSONL file per lot (`armadai.journal/1`), `.armadai/state/journal-<lot>.jsonl` of the main checkout (the same project, relative to the worktree top, when run in a git worktree), plus `journal.jsonl` for entries that hold for every lot and are read with each one; the file name is lowercase, the case stays in the `lot` field. A text of at most 2000 characters on one line, a written line of at most 4096 bytes, one append per entry (two processes never mix lines), after a torn last line, the next entry starts on a new line (the torn line is skipped), a line of another schema version skipped and counted on stderr, no reading or writing through a symbolic link. See [Flow status](docs/wiki/flow-status.md#the-lot-journal) (#569).
- `sessions.journal: true` and the agent key `journal: read | write`: `link --target claude` compiles the journal instructions, a `### Journal` section in the `CLAUDE.md` block and a `## Journal` section in the agent file (`journal-without-shell` warns for an agent with `shell: deny`; an agent whose native tools exclude Bash is reported `approximated`). Other targets report `not-compiled (Claude Code only)`; without the keys, nothing changes (#569).
- `session_link: { to, when }` on a flow (`invalid-session-link`): `link --target claude` writes a `### Sessions` section telling the coordinator to write to the named session with `SendMessage` (Claude Code 2.1.224 or later), with the journal as the fallback; guidance only: no setting, no permission rule, no hook, and the gate does not judge `SendMessage`. A session that bypasses permission prompts holds the messages it receives for your approval, unless the sender also bypasses (a dialog in a terminal session; it expires after five minutes by default). See [Link](docs/wiki/link.md#the-lot-journal-and-the-session-link) (#569).

### Fixed

- Inside a git submodule the delegation gate no longer falls back to the superproject's `.armadai/`: a submodule is not a linked worktree (#567).

## v1.0.0-rc.12 (2026-11-12)

Twelfth release candidate, a fix release. A lot, the name after the `#` in a delegation marker (`[flow/step#lot]`), is now a free name of 1 to 40 ASCII letters, digits, `.` or `-`, so `Y2` and `v1.8.0` are accepted; `Y2` and `y2` are two distinct lots. Coming from rc.11, run `armadai link --target claude` again to get the new sentence of the `### Marking delegations` block in the root `CLAUDE.md`.

### Fixed

- The delegation marker accepts a free lot name: 1 to 40 ASCII letters (either case), digits, `.` or `-` (`[mr/revue-mr#Y2]`, `#v1.8.0`). Until now the gate refused a capitalized lot while accepting the same marker without a lot; `flow` and `step` stay lowercase ids. `Y2` and `y2` are two lots. The `### Marking delegations` block of `CLAUDE.md` and the gate's refusal now say which characters a lot may use; run `armadai link --target claude` again to refresh the block (#564).

## v1.0.0-rc.11 (2026-11-12)

Eleventh release candidate. A flow now has a vocabulary for what runs between steps: delegations carry a `[flow/step#lot]` marker, a step can be optional and shown skipped, `flow stats` says how a session went, `policy.grants` gives temporary permission levels, and the built-in model table becomes a versioned data file with newer model ids. Moving from rc.10: under `policy.delegation: strict` the gate refuses **at once**, as soon as this binary is installed and without any `link`, a delegation to an agent that holds a flow step when its `description` does not start with `[<flow>/<step>]` or `[<flow>/<step>#<lot>]`; run `armadai link --target claude` again so the root `CLAUDE.md` block carries the `### Marking delegations` instruction that tells the coordinator how (see [Policy gate](docs/wiki/policy-gate.md#the-delegation-marker)). The new opt-in keys are `ui.panel`, `ui.documents`, `ui.flow_band` (a band above the prompt), `policy.grants` (permission levels) and `tests:` in `pack.yaml`; without them `link` writes nothing for those keys. The model ids written for the tiers also change: the Codex target writes `model = "gpt-6-luna"` for `fast`, `"gpt-6.1-sol"` for `pro` and `"gpt-6-astra"` for `max`, where rc.10 wrote `gpt-4o-mini`, `gpt-4o` and `o3-pro`, so a relink changes those lines. Besides, the coordinator block of a project that has a flow gains the `### Marking delegations` section, and the sentence about optional steps when a flow has one.

### Added

- Delegation markers (#560). On Claude Code, the `description` of a delegation to an agent that holds a step starts with `[<flow>/<step>]` or `[<flow>/<step>#<lot>]`; under `policy.delegation: strict` the PreToolUse gate refuses a delegation without a good marker, with a reason that lists the steps the target holds (a resumption by `SendMessage`, free agents and agents that hold no step are spared). A sub-agent may end its reply with a `REF: <ref>` line after its `STATE:` line. `link` adds a `### Marking delegations` section to the root `CLAUDE.md` block. See [Policy gate](docs/wiki/policy-gate.md) and [Flow status](docs/wiki/flow-status.md).
- `armadai flow stats [<flow>]` (#560) reads the flow log and says how a session went: calls, durations, verdicts, loops, grouped with `--by agent|step|lot`, `--all` for every session, `--session` for another one. `--json` prints `armadai.flow-stats/1` (the schema only grows). See [Flow status](docs/wiki/flow-status.md#statistics-flow-stats).
- Permission levels (#560): `policy.grants` in `project.yaml` declares named levels, each a list of native rules; `armadai grant <level> [--until <step>] [--for <duration> | --until-time <hh:mm>]` switches one on and `armadai revoke` ends it. `link` compiles each `Bash(...)` rule into a `PermissionRequest` hook running the hidden command `armadai __claude-grant <level>`, inactive until `grant` writes `.armadai/state/grants.yaml`, and owns two `deny` rules that guard that state. A level is a convenience, not a security boundary: it never lifts a `deny` (`grant-over-deny`), `grant` refuses to run in a Claude Code shell (an accident stop, not a barrier against a determined agent), and a command that names `armadai` is never granted. New diagnostics `grant-empty-allow`, `grant-ambiguous-until`, `grant-over-deny` (errors) and `grant-unsupported-rule` (warning). See [Link](docs/wiki/link.md#permission-levels-grant).
- Optional steps (#562): `optional: true` on a flow step marks one a run may never reach. It shows `⤼ skipped` (JSON `mark: "skipped"`) once a later step has started or the run is over, does not hold a run open, and cannot be an entry step (`optional-start-step`). The coordinator instruction written for Claude Code (`CLAUDE.md`) and OpenCode (`.opencode/agents/<coordinator>.md`) says an optional step may be skipped and the step after it delegated directly.
- `flow status --line` names the agent that holds the current step and, for a `?` or `✗`, the reason (`deliver ? guard (qa: no STATE line) 2/4`); `flow status --json` gains `steps[].agent` (#562).
- The status bar of `ui.status_line` is chained after yours (#562): it runs your own `statusLine` command first, with the same stdin and at most 1 s, and prints its output above the flow line (Unix only; on Windows the flow line shows alone); if yours fails, is too slow or is absent, only the flow line shows.
- `ui.flow_band: true` (opt-in, Claude Code only, #562): a one-line band above the prompt, drawn by the `armadai-ui` plugin mod from `armadai flow status --json`; it works without `ui.panel`. See [Flow status](docs/wiki/flow-status.md#band-mod).
- `tests:` in `pack.yaml` lists scripts, and `armadai pack test [<dir>]` runs them with `bash` in an isolated copy of the pack, with a temporary `HOME` (#562). The scripts run with your permissions, the network is not isolated, only `HOME`, `CLAUDE_CONFIG_DIR` and `ARMADAI_CONFIG_DIR` are replaced (every other variable, tokens included, passes through), and each test is killed after 60 s. Only `pack test` runs a pack's scripts. New error `pack-test-path-escapes` for a `tests:` entry that is not a relative path inside the pack. See [Starter packs](docs/wiki/starter-packs.md).
- New warning `grant-broad-rule`: a grant's `Bash` rule that lets through far more than one command (`Bash(*)`, an interpreter such as `python` or `bash`, and the like); `link` now prints the `grant-*` warnings it finds (#562).
- The tier table, already built into the binary, is now a versioned data file (#559, `crates/armadai-core/data/models.json`, read by `model_table.rs`) refreshed on 2026-11-10: `armadai link` and `models` use it, offline. The Codex ids change as said above, and the aliases of `models check` too (`gemini-2.5-pro` now maps to `gemini-3.8-flash`). `armadai models tiers` shows it. `armadai models sync [--source <url>]` downloads the models.dev catalog (HTTPS only) into `<config dir>/models-cache.json`, atomically; `link` never reads that cache. `mise run models-refresh` proposes a refreshed table at release time (prints a diff, writes nothing). See [Models](docs/wiki/models.md).
- `ui.panel` and `ui.documents` in `project.yaml` (opt-in): the keys of the Claude Code panel mod, `documents` being the project folders it lists (default `docs`). A `documents` entry that is empty, absolute, climbs with `..`, is the project root or points into `.armadai/` or `.git/` is the error `bad-document-folder`. See [Project format](docs/wiki/project-format.md).
- `ui.panel: true` (opt-in, Claude Code only, #556): `link` adds a mod to the plugin `armadai-ui` (`hooks/hooks.json`, `hooks/register.js`, `panel.json`) that opens a panel beside the chat, redrawn every 2 s from `armadai flow status --json` (it refuses a `schema` other than `armadai.flow-status/1`) and listing the Markdown files of `ui.documents` (default `docs`) changed since the session began, 20 at most. The mod runs JavaScript and the `armadai` command with your permissions and needs Claude Code 2.1.318 or later, so the report line is `approximated`, never `compiled`. Without the key `link` writes no mod file; the plugin is written for either `ui.panel` or `ui.subagent_status_line`. See [Flow status](docs/wiki/flow-status.md).
- `armadai graph` draws more (#538): `--format dot|json|ascii` next to Mermaid, `--view team` for who may delegate to whom (the policy gate's own rule, `allowed_targets`, now lives in `armadai-model`), and `--open` to see the Mermaid in mermaid.live (step and agent names leave this machine). The nodes follow the flow from its start and the start and end steps are marked. `--format md` works with every view, the team view included (`## team`), and `--open` takes Mermaid only. In ASCII, `--view team` is a list that fits 80 columns (the main thread, then one entry per agent with its flows and the agents it delegates to), not boxes.
- `armadai flow status --watch` (#555) in a terminal draws the run in progress in boxes, each step with its mark (`✓ ● ○ ? ✗ ~ -`) and a spinner on the running step, redrawn within 250 ms of a new event without clearing the screen; the other runs are counted on one line under it, a run that does not fit the terminal is listed instead, and the image never scrolls the terminal. The cursor is hidden while watching and shown again on exit, Ctrl-C included. Outside a terminal the output is the list, as before, and no longer carries a clear-screen sequence, even with `--color always`. See [Flow status](docs/wiki/flow-status.md).

### Changed

- `registries.yaml` has only `skills:` and `starters:`: an `agents:` or `models:` key left in it is ignored, without error (#559).

### Fixed

- `bad-output` now ignores the case of `.armadai/` and `.git/` in an `outputs` value (`.ARMADAI/x` is refused), as `bad-document-folder` does: a case-insensitive file system aliases them.

## v1.0.0-rc.10 (2026-11-05)

Tenth release candidate. The state of a flow is now readable by a machine (`flow status --json`) and by a status bar (`--line`), flows and sessions have Markdown views, and Claude Code gets an opt-in status bar and one status row per subagent. Moving from rc.9: after adding the `ui` keys to `project.yaml`, run `armadai link --target claude` again; without them `link` writes nothing new.

### Added

- `armadai graph --format md` prints each flow as a Markdown heading and a mermaid block, to render on GitHub, GitLab or in VS Code (#551).
- `armadai flow status --json` prints a session as JSON (schema `armadai.flow-status/1`, which only grows) for other tools; see [Flow status](docs/wiki/flow-status.md) (#550).
- `armadai flow status --line` prints one line for a status bar (`deliver ● guard 2/4 (loops 1)`) and never fails; `--color auto|always|never` sets the colour of the text outputs of `flow status` (`--json` is never coloured) (#550).
- `ui.status_line: true` in `project.yaml` (opt-in, off by default): the key of the Claude Code status bar that `link` compiles into the Claude Code `statusLine` of `.claude/settings.json` (running `armadai __claude-statusline`; a `statusLine` you already have there is kept and reported `not-compiled`, and `native.claude.statusLine` together with the key is an error; other targets report `not-compiled`); a non-boolean value or an unknown key under `ui` is an `invalid-yaml` error. See [Project format](docs/wiki/project-format.md) (#552).
- `ui.subagent_status_line: true` in `project.yaml` (opt-in, off by default, Claude Code only): `link` writes the plugin `armadai-ui` in `.armadai/plugins/armadai-ui/` (versioned with the project) and enables it in `.claude/settings.json` (`extraKnownMarketplaces.armadai-ui`, `enabledPlugins.armadai-ui@armadai-ui`); its `subagentStatusLine` runs the new hidden command `armadai __claude-subagent-statusline`, which gives each subagent that holds a step of a running flow a row with that step and the progress. An entry of yours with another value on those two keys stops the plugin (`not-compiled`, naming the key); `unlink` removes the plugin and only the entries `link` added. A plugin already in the project that no earlier `link` recorded (a clone: the manifest is not versioned) is never owned: `link` keeps it and reports it `approximated` when identical, `not-compiled` when partial or edited, and `unlink` leaves it whole. A real trial confirmed that the project-relative `directory` marketplace path is resolved and the plugin loads in place, without any install in the user's configuration, but only in the Claude Code session that follows the first `link`, once the folder is approved (#553).
- `armadai flow status --format md` prints a session as a Markdown snapshot (headings and tables), for a pull request, an issue or VS Code; see [Flow status](docs/wiki/flow-status.md) (#551).

## v1.0.0-rc.9 (2026-11-04)

Ninth release candidate. Packs can now be managed, not only copied: a project references a pack of a registry (`pack:` in `project.yaml`, locked in `.armadai/pack.lock`) and the new `armadai pack add|sync|status|update|new` commands keep it up to date, with machine-local pack variables (`{{var.name}}`). Moving from rc.8: the `pack` commands are new, `link` adds `vars.local.yaml` to `.armadai/.gitignore`, and `link` itself still never touches the network.

### Added

- New diagnostic: `ignored-pack-file` (warning), a file of a pack folder that `init --pack` does not install: counted by `validate`, present in `--json`, printed the same way by `init --pack` (#525).
- New diagnostic: `skill-missing-path` (warning), a path under `scripts/` or `references/` that a `SKILL.md` names and its folder lacks (#524).
- `armadai link --adopt-hooks` takes over the hooks of `.claude/settings.json` that are identical to the ones link adds (a clone or a worktree without `.armadai/link-manifest.yaml`), so `unlink` removes them; the report says so where it said `not owned` (#534).
- Pack management (#539, #548). Two modes: copy (`armadai init --pack`, now recorded in a `packs:` section of the link manifest and updated by `pack update`) and reference (`pack: { name, source, version }` in `project.yaml`, with the lock `.armadai/pack.lock` that keeps the version, its tag and its commit). New commands `armadai pack add | sync | status | update | new` (`new`: guided, `--empty` or `--from-project`). A read-only snapshot of each version is cached once and shared by every project. A referencing project sees an effective view: a project file replaces the pack's file at the same path, and `project.yaml` is merged key by key. The projects that reference a pack are recorded in `~/.config/armadai/pack-referents.yaml`, so `pack update` lists the others without touching them. Pack variables `{{var.name}}` are read from `ARMADAI_VAR_<NAME>`, then `.armadai/vars.local.yaml` (ignored by git), then `.armadai/vars.yaml`, and rendered at `link`, in values and also in the keys of `native` and in the `vars:` of a template instance (#545, #546): two keys that render to the same text, a key whose variable is empty or set by no layer, and a `vars:` form that cannot be rewritten (a whole flow-style frontmatter) are errors and `link` writes nothing; the `.armadai/` source and diagnostic positions are unchanged. New diagnostics: `pack-empty-source`, `pack-empty-version` (`bad-id` now also covers `pack.name`). `link` still never touches the network (only `init --pack` on a local miss or an unknown version, `pack sync|add|update`, `skills sync|add` and `update` do). See [Starter packs](docs/wiki/starter-packs.md), [Project format](docs/wiki/project-format.md) and [Link](docs/wiki/link.md).

### Fixed

- `init --pack` keeps the executable bit of a pack's files, so a skill's scripts stay runnable (#521).
- The help of `init` and the starter-packs page list the whole white list of a pack, `templates/*.md` and `commands/*.md` included (#526).
- `native.claude.permissions` is merged list by list into an existing `permissions` of `.claude/settings.json` (`allow`, `ask`, `deny`, `additionalDirectories` and any other list): your rules are kept, `unlink` removes only the rules link added, a `deny` link adds that your `allow` lists is reported, and a conflicting value names both values (#522).
- `validate` positions `unknown-state`, `unknown-step` and `unknown-free-agent` on the faulty link, key or list entry instead of the first occurrence of the word (#523).
- `validate` no longer reports as `unknown-free-agent` an agent that a declared target provides (Claude Code, OpenCode), and its hint lists them (#517).
- `unlink` and a relink no longer reorder the keys of `.claude/settings.json`; numbers of hooks and keys recorded in the link manifest are plain YAML numbers (#505).
- A mistake under `model_tiers` of `config.yaml` (an unknown tier such as `medium`) no longer breaks `config starters-dir` nor hides your `starters_dirs` from the pack search: it is a warning there, and an error naming the key only for `link --target opencode`, which uses it (#506).

### Security

- `pulldown-cmark` upgraded to 0.13.6 to resolve RUSTSEC-2026-0433, a quadratic parse of nested image wikilinks (#536).

## v1.0.0-rc.8 (2026-10-27)

Eighth release candidate. `armadai flow status` now follows the flow you launched: the command you type (`/bugfix`, `/evolution`…) is recorded and decides the flow a run belongs to, so a team whose flows share an entry step is no longer shown under the wrong flow. Relink with `armadai link --target claude` to get the new recording hook.

### Fixed

- `flow status` attributes a run to the flow whose id is the command you typed (new `UserPromptExpansion` recording hook: relink with `armadai link --target claude`); overlapping background sub-agents no longer leave steps pending; a new flow command marks the previous run `interrupted`; the attribution ends when that run finishes, and later sub-agents are inferred again (#527).
- `link --target claude` no longer reports a hand-written `.claude/CLAUDE.md` as a stale file to remove by hand (#518): the line now appears only when the file carries the response-protocol markers (`<!--ARMADAI_`) of the former Claude linker. Known gap: files that linker wrote without markers (every release before v0.12.0, v0.1.0 to v0.11.0, and master from #459 to #468) are no longer flagged; a project migrated from those versions must delete `.claude/CLAUDE.md` by hand if it came from the old linker.

## v1.0.0-rc.7 (2026-10-23)

Seventh release candidate. Teams get reusable building blocks and visibility: agent templates (`from:`/`vars:`), commands (`.armadai/commands/`) and slots that let a pack be completed by another, a faithful OpenCode 2.x adapter, `armadai flow status` to see where each flow stands (Claude Code), `init --pack --link`, and the native `concept-to-code` pack that brings them together.

### Added

- Native starter pack `concept-to-code` (Claude Code and OpenCode): from a vague idea to clean
  code, with the user at every decision. Nine agents (`lead` coordinates), two flows (`deliver`:
  the team writes the code; `guide`: the user writes it with a `coach`), five commands
  (`/brief`, `/mockup`, `/iterate`, `/init-standards`, `/preview`: opens a mockup or a diagram
  through a local server bound to `127.0.0.1` that serves only `mockups/` and `docs/`) and slots (`code-standards`, `security`,
  `infra-docs`, `ux-guidelines`) filled by `/init-standards` or by your own skills. See
  [Starter packs](docs/wiki/starter-packs.md).
- Flow status (MVP, Claude Code only). `link` installs async hooks (`SubagentStart`,
  `SubagentStop`, `PreToolUse` on `SubagentHandback`) that append each sub-agent event to
  `.armadai/state/claude/<session>.jsonl` (ids and the `STATE:` word only), asks the agent
  holding a step with `states:` to end with `STATE: <state>`, adds `state/` to
  `.armadai/.gitignore` and reports `flow recording` (`not-compiled` for OpenCode, Codex and
  Copilot). `armadai flow status [<flow>] [--session <id>] [--watch] [--list]` rebuilds the runs:
  steps done, running and pending, `?` when the log does not say, `✗` for a state the step does
  not declare, loop counts and UTC transitions. Purge with `rm -r .armadai/state/`. See
  [Flow status](docs/wiki/flow-status.md).
- Commands and slots (MVP). `.armadai/commands/<id>.md` declares a command the user types
  (`/<id> text`): a `description`, an optional `argument_hint`, an optional `native`, and a body
  citing `$ARGUMENTS`, the only portable placeholder. `link` writes `.claude/commands/<id>.md`
  (the legacy commands format Claude Code still reads) and `.opencode/commands/<id>.md`
  (`argument_hint` reported `approximated`); Codex and Copilot report `not-compiled (no command
  support yet)`; `unlink` removes them, `unlink --agents` too. A slot lets a pack be completed
  by another: an agent declares `slots: [code-standards]`, a skill fills it with `metadata: {
  armadai-slot: code-standards }`, and `link` gives the agent those skills (preloaded under
  Claude Code, prescribed under OpenCode, never restricting its other skills; one report line
  per slot; an empty slot is `not-compiled`, never an error). New diagnostics:
  `command-empty-description`, `command-empty-argument-hint`, `command-empty-body`,
  `command-positional-argument`, `command-shell-expansion`, `command-target-variable`,
  `command-shadows-skill`, `command-shadows-builtin` (warning), `bad-slot`. `armadai new command
  <id> --description` writes one, `list` shows commands and slots, `inspect` shows an agent's
  slots, `init --pack` installs a pack's `commands/`, and `schemas/v1/command.schema.json`
  describes the file. Deferred: commands running in a subagent, positional arguments, Codex and
  Copilot commands (see [Project format](docs/wiki/project-format.md#commandsidmd) and
  [Link](docs/wiki/link.md)).
- Agent templates (MVP): `.armadai/templates/<id>.md` holds an agent written once with
  `{{var}}` variables, and an agent of `agents/` declares `from: <template>` and `vars:` to
  become an instance of it. The template is rendered at load time, so every target links an
  instance exactly like the same agent written by hand, and a changed template is relinked
  without `--force`. An instance key replaces the whole template key; the instance's prompt
  follows the template's; `\{{` writes a literal `{{`. New diagnostics: `unknown-template`,
  `missing-template-var`, `unused-template-var` (warning), `vars-without-template`,
  `nested-template`, `template-agent-collision`. `armadai new agent <id> --from <template>
  --var k=v` writes an instance, `list` and `inspect` show the template, a
  generated file `link` refuses (edited by hand) names it in the report, `init --pack`
  installs a pack's `templates/`, and `schemas/v1/template.schema.json` describes the file.
  Deferred: template inheritance, logic, templates of flows, skills or commands, agents
  generated from a list (see [Project format](docs/wiki/project-format.md#templatesidmd)).
- `armadai init --pack` offers to run `armadai link` once the pack is installed: `--link` runs
  it without asking, `--no-link` skips it, and with neither a terminal is asked (default yes)
  while a script is not linked. A failing link keeps the created project and exits non-zero
  (see [Starter Packs](docs/wiki/starter-packs.md)).

### Changed

- `armadai link --target opencode` now compiles for OpenCode 2.x from the canonical model
  (see [Link](docs/wiki/link.md#opencode)); OpenCode 1.x is not supported:
  - each agent file carries only keys OpenCode 2.x reads (`description`, `mode`,
    `temperature`, `permission`, `model` when chosen); capabilities become `deny`/`ask`
    permissions, an agent's `skills:` become `permission.skill` plus a loading prescription;
  - no model by default (the agent inherits the session's): `native.opencode.model`, or a
    tier mapped in `model_tiers` of `~/.config/armadai/config.yaml`; the former output wrote
    an Anthropic model without provider, which OpenCode 2.x ignored;
  - the coordinator is the default primary agent (`default_agent`), with its delegation in its
    own prompt; the team and the flows go to a generated `.opencode/armadai-team.md`, listed
    under `instructions` in `opencode.json`. `.opencode/instructions.md`, which no OpenCode
    version reads, is no longer written (a previous one is removed while unchanged);
  - under `policy.delegation: strict`, delegations are enforced by OpenCode permissions
    (`permission.task` of each agent and of the built-in `build` and `plan`,
    `experimental.subagent_depth`);
  - `opencode.json` is patched by owned keys, recorded in the manifest and removed by
    `unlink`; `AGENTS.md` and `CLAUDE.md` are never touched. Automations stay
    `not-compiled` (they need an OpenCode plugin).

### Fixed

- `armadai flow status` no longer reports "no run of a declared flow" when a session starts a
  flow mid-way (for example at `frame` once `/brief` was done before): when no flow holding the
  agent has a run open (or the last one finished), a step of the flow opens a run where it
  starts (an agent holding two steps of one flow: one run, both `?`). The steps
  before it show `-` (`not run in this session`), never done nor pending, and never hold the
  run open; the entry step started later opens a new run. Flows sharing that step show as one
  run `a | b` until they diverge. A step right after a coordinator's step in mid-flow still
  opens no run.
- `armadai flow status` no longer marks a step `?` (ambiguous step) when links of two open runs
  lead to it, for example `guard` after `build` in `guide` then in `deliver`: the run whose
  link is the most recent (its source stopped last) takes it, and a link older than one another
  run already took leads nowhere. Sources stopped in the same second still give `?`.

## v1.0.0-rc.6 (2026-10-21)

Sixth release candidate, and the first of the declarative refocus: ArmadAI no longer runs
agents. A team is described once in `.armadai/` (canonical model, `armadai validate`,
`armadai migrate`, guided `armadai new`, `armadai graph`), then compiled by `armadai link` into
the native files of Claude Code, Codex, OpenCode and Copilot.

Breaking: the runtime (`run`, the TUI, the web dashboard, the shell, the providers), Gemini and
`armadai config providers|secrets` are removed; a legacy project is converted with
`armadai migrate` (see the migration notes of step 0 below). Releases now publish a
`SHA256SUMS` file, checked by `install.sh` and `armadai update`, which refuse a release without
one: this is the first release they accept.

### Fixed

- The GitHub release notes are no longer empty: `release.yml` piped a failing `cz changelog`
  into `awk`, which hid the error (15 releases, v0.7.0 and v0.10.0 to v1.0.0-rc.5, shipped
  without notes). The notes are now the
  tag's `## vX.Y.Z` section of this file, and the release fails when that section is missing
  or empty (#497).
- YAML read by ArmadAI no longer loses the lines after a root node that ends early: a file
  starting with a flow mapping (`{a: 1}`) or with an indented first key (` x: v`) was read
  up to that node and the rest silently dropped; it is now an error at the first line that
  does not belong to it, as with the YAML reader before #467 (serde-saphyr 2.0.0).
- `armadai config starters-dir add|remove` now edits only the `starters_dirs` key of
  `config.yaml` (other keys and comments were all lost):
  - everything outside the key's items is kept byte for byte: other keys, comments, order,
    line endings, indentation. A removed item takes its own end-of-line comment with it; a
    list left empty keeps its key as `starters_dirs: []` when it holds a comment, and loses
    the key otherwise; a missing final newline is added before an appended item and not
    taken back by a later `remove`;
  - a null (`~`, `null`) or one-line flow (`[a, b]`) value becomes a block list, keeping
    its end-of-line comment;
  - refused with the file untouched: an anchor or alias, an item or flow list spanning
    several lines, a `#` inside a quoted flow item, a flow mapping as the root, a leading
    byte order mark; a file that does not open for writing (mode, ACL, immutable flag...);
    a file of another user; a file with several hard links (break the link first: the
    atomic rename would leave the other names on the old content);
  - the write is atomic and keeps the file's mode; its owner and group are kept when the
    system allows it, otherwise the file takes the group a new file gets in its directory
    (also for the files `link` patches, which never stop over ownership). A symbolic link `config.yaml` stays one: its target is
    written, and created with its directories when it does not exist yet (40 links at
    most); no directory outside the resolved target is created (#476).

### Removed (cleanup)

- Files left over from the removed surfaces: the root `agents/` (two legacy agents), `PRD.md`,
  the `Dockerfile`, `schemas/pack.schema.json`, `docs/archive/` (recoverable from the tag
  `pre-v1-declaratif`), the `examples/orchestration-patterns/` and `examples/demo-rust-team/`
  examples (legacy format), the storage database committed in `examples/demo-nextjs-shop/`.
- The built-in `zsh-env-authoring` skill, unrelated to ArmadAI, that `armadai init` installed:
  the next `armadai init` removes the copy it had installed in `~/.config/armadai/skills/`
  (even if you edited it: copy it elsewhere first if you want to keep it).
- `examples/demo-nextjs-shop` is now a canonical project (`.armadai/` from the `pirate-crew`
  pack); its tracked `.env` becomes a placeholder-only `.env.example`.
- **Breaking:** `armadai config providers` and `armadai config secrets` (`init`, `rotate`) are
  removed, with the `armadai-providers` and `armadai-secrets` crates: nothing reads provider
  settings any more. `config` keeps only `starters-dir`. A script that calls the removed
  commands now fails with `unrecognized subcommand`.
- `armadai init` no longer writes `providers.yaml`; an existing `providers.yaml`,
  `*.sops.yaml` or `.armadai/age-key.txt` is left in place and ignored.
- The hint about a `config/settings.yaml` file (it advised `armadai init`, which migrates
  nothing) is gone; the hint for a legacy `armadai.yaml` now advises `armadai migrate`.
- Dead code of the former engine removed from `armadai-core` (agent-source loaders, the
  orchestration config validator, the `./agents` and `./config` fallbacks, unused
  dependencies `dialoguer` and `thiserror`); `armadai update` and the workspace metadata
  point at `Dr0drigues/armadai`.
- `frozen/armadai-audit` vendors the small model-registry cache reader it needed from the
  removed `armadai-providers` crate (`src/vendored/model_registry.rs`).

### Changed (archive download)

- Starter archive sources are downloaded with the `curl` program (as `armadai update` already
  did) instead of `reqwest`; `reqwest`, `tokio` and their TLS stack leave the dependency tree
  (233 → 151 locked packages). `curl` must be in `PATH`; archive URLs must be `https://`
  (redirects too, scheme case-insensitive); a download is capped at 300 s and 100 MiB. curl's
  environment applies (proxy variables, `CURL_CA_BUNDLE`; others such as `SSL_CERT_FILE`
  depend on curl's version and TLS backend), but `.curlrc` is ignored (`-q`) and URL globbing
  is off. The download goes to a private (0700) temporary directory removed afterwards.
- A starter archive is extracted into a staging directory and checked (a symbolic link
  resolving outside the archive, or dangling, is refused; it may hold at most 100,000 entries
  and 1 GiB of files) before it replaces the cached copy: a failed sync now keeps the previous
  copy instead of deleting it and leaving a partial pack that `init` would use. A cache entry
  that is a symbolic link is replaced by a directory, not written through. Temporary
  directories a killed sync left behind (over an hour old, whatever the source) are removed by
  the next archive sync, which first puts back a copy set aside for a source whose cache is
  missing. `tar`, `unzip` and `curl` run with stdin closed, and an encrypted zip fails instead
  of asking for a password on the terminal.
- Credentials are masked in starter sync messages: the `user:pass@` part and the query of a
  source URL, including in the `git` command line and error a failed clone reports, with or
  without a scheme (`user:token@host:org/repo.git` shows as `***@host:org/repo.git`). A URL
  with an `@` after its host (in the path, or an unencoded password holding `/`) is shown as
  `https://***`, since its host cannot be shown reliably.
- An archive URL with a query (`…/starters.tar.gz?token=…`) is recognised as an archive
  without `kind: archive`.
- The starter cache directory name no longer contains the URL's `user:pass@` part nor, in
  clear, its query. A plain `scheme://host/path` URL of at most 60 characters keeps its
  directory: a lowercase scheme (letters only), then letters, digits, `.`, `-` and `/`, the
  first character after `://` a letter or digit, the last one a letter, digit or `-`. Any
  other source gets a new one, named with a 128-bit SHA-256 digest, and is synced again:
  credentials, query, `#`, `@`, `_`, `~`, `%`, a port (`:`), a scheme with a capital
  (`HTTPS://`), a digit or a `+` (`git+https://`), a host starting with `.` or `-`, a URL
  ending with `/` or `.`, a local path, a `git@host:` address, a longer URL. Before, two
  such URLs could be forged to share a directory (32-bit hash), letting one source replace
  another's packs. The old directory stays on disk: delete it by hand
  (`~/.config/armadai/registry/starters/`), as its name may hold credentials.
- The starter cache skips directories whose name starts with a dot (sync staging areas).
- Known limits: an archive's named pipes (FIFOs) are extracted into the cache like files; a
  git source's credentials (`https://user:token@…`) are stored in clear in its cache
  `.git/config`, as `git clone` writes them; `git` itself may still prompt for credentials.

### Changed (project registries, #479)

- `armadai migrate` reports each project registry source it drops (`registries.<type>: "<url>"`,
  with its delivery `kind:` when declared) instead of one `registries` line: the new format has no
  project registries, so a migrated project stops using them. For the `skills` and `starters`
  registry types, a warning gives the entries to paste into the top-level lists of the user
  `registries.yaml` (its real path is printed): starter entries keep their `kind`, skill entries
  carry the URL alone (a skill source's `kind` is not read, and only GitHub sources are
  fetched, which the warning says). URLs are quoted with control characters, U+FFFE/U+FFFF and
  bidirectional characters escaped, so a pasted entry reads back as the same URL. `agents` and
  `models` sources are read by no command. An empty url is reported as such; an empty
  `registries:` section is no longer reported.

### Changed (YAML library, #467)

- **YAML is read and written with serde-saphyr** instead of serde_yaml_ng, which pulled
  `unsafe-libyaml` (RUSTSEC-2024-0449). Values read the same, with these differences:
  - a duplicated key is refused everywhere, free maps (`native`, `metadata`, `steps`,
    `outputs`) included, and reported at its second occurrence;
  - an unknown tag (`!foo`, `!env`) is refused, also in `native`;
  - `.inf`/`.nan` and number literals beyond `f64` are refused in a free (`native`) value;
  - `null`/`~` where a string is required (e.g. `description: null`) is an error instead of
    the text `null`;
  - `!!binary` is base64-decoded; mappings nested deeper than 64 levels are refused (128
    before);
  - text the previous reader kept as text still is: `0123`, `1_000`, `0X1F`, `tRuE`, and
    integers beyond 64 bits (kept as their exact text, never rounded); a typed number or
    boolean field now accepts `1_000`, `0X10`, `0b1_0` and `tRuE` (refused before);
  - long descriptions are written double-quoted instead of single-quoted.
- `config starters-dir add|remove` refuses to rewrite a `config.yaml` that does not read
  (it used to replace it with defaults, dropping the configured directories); reading an
  unreadable `config.yaml` or `registries.yaml` warns once instead of
  silently using defaults.

### Changed (step 3: guided creation, native starters)

- **`armadai new` takes a kind**: `new agent|flow|automation|skill <id>` with options
  (`--template`, `--description`, `--stack`, `--tier`, `--skills`, `--agents`, `--event`,
  `--run`, `--force`), `-i` for one kind in a terminal, and a guided menu for `armadai new` alone.
  Every creation writes one file under `.armadai/` (strict id, Windows device names refused, no
  symbolic link followed, no overwrite without `--force`), then validates the project: a creation
  that introduces an error is undone. The former `armadai new <name>` is refused with "use
  `armadai new agent <name>`".
- **Agent templates are canonical** (11, a frontmatter with a default description): description,
  tier and skills are set on the parsed frontmatter, placeholders rendered in the body only; a
  template in the legacy format is a clear error. `new` no longer goes through `migrate`.
- **Starter packs are native** (`format: 1` in `pack.yaml`): `init --pack` validates the pack,
  copies it by a white list (any symbolic link refused), keeps existing files, lists the pack's
  automations, and undoes an install that would break the project. A pack without `format` is
  still converted (legacy). `validate <pack>` validates a native pack. The 7 built-in packs are
  rewritten (descriptions saying when to use each agent, prompts become skills given to the
  agents, real flows); `armadai-authoring` and the built-in authoring skills teach the canonical
  format.
- **Entry steps**: a step no unconditional link leads to (a `rejected` or `on_failure` way back
  does not count, the `approved` end of a loop is not an entry); one definition for the validator
  and the Claude Code gate, so a review loop no longer warns `no-entry-step`.
- The gate never offers the coordinator as a delegation target (it is no sub-agent).
- `link --dry-run` lists the files it would skip and the files already up to date apart from the
  ones it would generate.
- Re-extracted embedded packs replace the previous version instead of being written over.

### Added (step 3)

- `armadai graph [flow]`: the flow(s) as Mermaid on stdout (`flowchart TD`, one diagram per flow).
- Flow templates `pipeline`, `review-loop`, `plan-build-verify`, `fan-out` (`new flow --template`).
- `new flow` warns that a flow is guidance only when the project has neither a coordinator nor a
  strict policy.

### Removed (step 3)

- The `cli-generic` agent template, the `## Pipeline` sections of the TDD templates (documented
  as a flow), the three CLI relay agents of `fullstack` (`claude-cli-reviewer`, `echo-reviewer`,
  `gemini-reviewer`), the `prompt-builder` agent and `armadai-v012-updates` of
  `armadai-authoring`, the built-in `armadai-prompt-authoring` skill (a prompt is a skill now).

### Changed (step 2: link on the canonical model)

- **`armadai link` compiles `.armadai/project.yaml`** (see `docs/wiki/link.md`): one plan per
  target, every target checked before the first write, and a **conformance report** for each
  declared element (`compiled` / `approximated` / `not-compiled`, with the reason), as text or
  with `--json` (the report alone on stdout). `--dry-run` writes nothing, stale files included.
  A legacy project is refused: "legacy format, run `armadai migrate`".
- **Claude Code adapter**: subagents (`model` from the tier, `disallowedTools` for denied
  capabilities, `skills`), skills copied byte for byte, the coordinator in a block of the root
  `CLAUDE.md` (your content kept), automations as hooks merged into `.claude/settings.json` (your
  keys kept, nothing duplicated), `native` files and keys.
- **The delegation gate reads the flows** and is installed by `link` under
  `policy.delegation: strict` (see `docs/wiki/policy-gate.md`); `free_agents` may name Claude
  Code's own agents (`Explore`, `Plan`, `general-purpose`).
- Codex, Copilot and OpenCode keep their output, fed from the model; models come from the static
  tier table, never from a prompt or the local cache.
- `unlink` undoes the patched files too, and without a manifest never touches `settings.json`
  nor `CLAUDE.md`. Files link did not write are never overwritten without `--force`, and say so
  in the report; a file link still owns is rewritten when its source changed.
- The link manifest gains `patched` and a `native` kind: an older binary reads a manifest
  holding them as unusable and falls back to its content guard.
- `link`, `migrate` and `init` create `.armadai/.gitignore` (`link-manifest.yaml`,
  `.migrated/`): `.armadai/` is now meant to be versioned.
- `outputs` values must stay inside the project, outside `.armadai/` and `.git/`
  (`bad-output`).
- `models check` / `models update` read the canonical model: the deprecated ids agents pin in
  `native.<target>.model`, replaced in place (frontmatter only). `--all` covers the projects
  `link` registers (and `--prune` keeps them); a legacy project is reported "run migrate".
- `list`, `inspect` and `validate` read `.armadai/project.yaml` only; a legacy project gets
  "legacy format, run `armadai migrate`" (exit 1). `list` shows agents, skills, flows and
  automations (`--stack` and `--global` removed: no stacks in the model, no user library).
- `init --project` writes `.armadai/project.yaml`, `agents/`, `skills/`, `flows/`,
  `automations/` and `.armadai/.gitignore`; `init --pack` creates such a project from a starter
  pack (converted like `migrate`) instead of installing the pack into the user library.
- `new` writes the agent, converted, to `.armadai/agents/<name>.md` of the current project.
- `armadai init` (user configuration) no longer creates `agents/` and `prompts/` libraries in
  `~/.config/armadai/`; `migrate` still reads an existing one for a legacy project.

### Removed (step 2)

- `link --coordinator` and `link --model` (the coordinator and the tiers are declared in the
  project), `unlink --coordinator` and `unlink --with-config` (`project.yaml` is your source, not
  link output).
- The hand-written `schemas/armadai.schema.json` of the legacy `armadai.yaml` (#456): use the
  generated `schemas/v1/`.
- **`armadai extract`**: it extracted agents, prompts and skills out of the user library, which
  the canonical model no longer has (C11).
- **`armadai prompts`**: prompts are no longer a concept of the model (C6); `migrate` folds them
  into agent bodies.

### Added (step 1: canonical model)

- **`armadai-model` crate**: the new project format (`.armadai/project.yaml`, `agents/<id>.md`,
  `skills/<id>/SKILL.md`, `flows/<id>.yaml`, `automations/<id>.yaml`) as strict types, a loader
  with positioned diagnostics, a semantic validator with stable codes, and a canonical writer.
  Pure: no other workspace crate, no CLI, async or network dependency; CI builds it standalone.
- **JSON Schemas** of every file in `schemas/v1/`, generated from the types and checked for
  staleness by a test.
- **`armadai validate`** on the new format: `file:line:column: error[code]` diagnostics, exit
  code 1 on error, `--json`. A legacy project is validated as before, plus an invitation to
  migrate.
- **`armadai migrate`** (`--path`, `--dry-run`, `--force`): converts a legacy project, backs it up
  in `.armadai/.migrated/<timestamp>/` first, and reports written files, every dropped field and
  warnings; no text of an agent is lost. YAML comments are not preserved. `link` reads the new
  format only from step 2. See `docs/wiki/project-format.md`.

### Step 0: declarative refocus

ArmadAI becomes a declarative compiler: agents, prompts and
skills are described once and compiled by `armadai link` into the native files of Claude Code,
Codex, OpenCode and Copilot. Everything that executed agents is removed. The removed code is
recoverable from commit `9b02047`. Spec:
`docs/design/specs/2026-10-09-step0-retrait-surfaces-design.md`.

The step 0 parts below cover the refocus and the two security PRs (#436, #437) only; earlier
unreleased changes since rc.5 are not itemised here. Where a later step changed a step 0 entry,
the entry says so.

### Removed (step 0)

- **`armadai run`** and the event-sourced orchestration engine (Direct, Blackboard, Ring,
  Hierarchical, Auto), with `history`, `costs`, `projections`, `up`/`down`, `--pipe`,
  `--orchestrate`, `--resume` and `--replay` (#446, #450).
- **The conversational shell** and its setup wizard, and **the TUI** (#446).
- **The web dashboard** (#445).
- **SQLite storage** (`armadai-storage` crate) and the run event log (#446).
- **`armadai watch`** and the Workroom, the Claude Code session adapter and plugin (#445).
- **`armadai registry`** (awesome-copilot community agents) (#448).
- **Gemini CLI as a link target**: `link`/`unlink --target gemini` (#449).
- **The execution providers**: API (Anthropic, OpenAI, Google), CLI relay and proxy, rate
  limiting, and the online model-catalogue refresh (#450).
- **Cargo features** `providers-api`, `tui`, `web`, `storage` and `e2e-fake`; the
  `armadai-fake` crate (#444, #445, #446, #450).
- **The gaveldrop e2e suite** and the `run_*` integration tests (#444).
- `docker-compose.yml` (#446).
- The embedded starter pack `orchestration-demo` (a demo of the removed engine's patterns) and
  the built-in skill `armadai-shell-config` (the removed shell's configuration).
- **The response-marker protocol**: the `ARMADAI_DELEGATE` / `ARMADAI_END` / `ARMADAI_META` block
  that `link` wrote into the coordinator's instruction file (all four targets), and the built-in
  skill `armadai-protocol`. Nothing consumed the markers since the shell relay was removed.

### Changed (step 0)

- The coordinator files generated by `link` no longer ask the assistant to end every reply with a
  closing marker; the Team table and the delegation through each tool's native mechanism are
  unchanged.
- `armadai` without a subcommand prints the help and exits with code 2, instead of starting the
  shell (#446).
- `link` and `new` never touch the network (#450). Since step 2, `link` takes models from the
  static tier table only, never from the local model-catalogue cache, and `new` sets a tier, not a
  model id.
- CI runs a single configuration (one clippy, one test job) instead of nine feature-gated
  clippy/test runs.
- `audit` is removed from the binary and moved to `frozen/armadai-audit/`, a frozen crate outside
  the workspace and CI, not maintained (#447).
- The output of `link` for the four kept targets is pinned by a golden test (#443).
- The project's own agent team and instructions (`CLAUDE.md`, `.claude/`) are redefined around
  the declarative scope (#451).
- Documentation rewritten for the declarative scope; documents of the execution era moved to
  `docs/archive/` (deleted later in this release, see Removed (cleanup)).
- Content shipped in the binary aligned with the declarative scope: the `armadai-dev` pack follows
  the redefined team (`schema-specialist`, `adapter-specialist` replace `core-specialist`,
  `provider-specialist`; `ui-specialist` removed); the `armadai-authoring` pack and the built-in
  authoring skills no longer describe `run`, the shell or the engine patterns;
  `armadai-orchestration-patterns` describes the `orchestration:` block as a declaration for the
  policy gate. The top-level
  `--help` describes the declarative product. `scripts/migrate-v0-to-v1.sh` moved to
  `docs/archive/scripts/` (deleted with `docs/archive/`).
- `schemas/armadai.schema.json`: the `link.target` enum lists the supported targets (`codex`
  added, `gemini` removed), `orchestration.policy` and `orchestration.free_agents` are accepted,
  and the fields of the removed engine and shell are described as unused. The file itself was
  removed in step 2 (#456).

### Fixed (step 0)

- **`armadai new`** works out of the box: the agent templates are embedded in the binary
  (it used to fail with "no templates directory found" on a fresh install). `./templates` and
  `~/.config/armadai/templates` still take precedence over the embedded ones.
- **`armadai init --pack <pack> --project`** now writes `link.target` only when a supported
  target can be inferred (agents read in file-name order, `anthropic` mapped to `claude`),
  instead of copying an arbitrary agent provider such as `google` or `cli`; when none can be
  inferred it prints a hint and `armadai link --target <t>` is required. Superseded in step 2:
  `init --pack` creates a canonical project, whose targets come from the pack's `project.yaml`.
- **`examples/demo-nextjs-shop/DEMO.md`** step 1 no longer fails with "armadai.yaml already
  exists".

### Migration notes (step 0)

- **Files generated by an earlier `link`** still contain the `## ArmadAI Response Protocol`
  block until they are regenerated: `link` skips files that already exist, so run
  `armadai link --force` (or delete the block by hand).
- **A project linked to Gemini**: `link`/`unlink --target gemini` no longer exist. By hand,
  delete the files listed under `targets: gemini:` in `.armadai/link-manifest.yaml` with
  `outcome: created` (leave `outcome: skipped` entries, which `link` never wrote) and the
  now-empty `created_dirs`, then remove that `gemini:` block; or run `unlink --target gemini`
  with the previous version before upgrading. If `.armadai/config.yaml` sets
  `link.target: gemini`, change it to another target, or a bare `armadai link` fails. The other
  targets keep working with the manifest entry in place.
- **Model catalogue**: nothing refreshes the local catalogue cache any more. Since step 2 `link`
  no longer reads it either: tiers become models through the embedded table, whose content is
  dated (e.g. `claude-sonnet-4-5-20250929` for Anthropic Pro), and `migrate` turns `latest:*`
  into a tier.
- **Agent metadata** used only by the execution engine (`command`, `args`, `max_tokens`,
  `timeout`, `cost_limit`, `rate_limit`, `context_window`, `mode`, `## Pipeline`,
  `## Triggers`, `## Ring Config`) is still parsed, but nothing executes it. Since step 2 only
  `migrate` reads it, and drops it with a reason in its report (`inspect` and `validate` read the
  canonical model only).
- **Starters and skills extracted by earlier versions** (for example
  `~/.config/armadai/starters/orchestration-demo` or `~/.config/armadai/skills/armadai-shell-config`)
  are not removed by the update and stay usable; they describe removed features, so delete them
  by hand.
- **`~/.config/armadai/config.yaml`**: only `starters_dirs` is read. The `defaults`, `storage`,
  `rate_limits`, `costs` and `logging` keys written by earlier versions of `armadai init` are
  ignored (the file still loads), and `armadai config starters-dir add`/`remove` rewrites the file
  without them. `armadai init` now writes a commented `starters_dirs` example only.
- **Contributors**: the agent team and the project instructions were redefined (5 agents:
  `dev-lead`, `schema-specialist`, `adapter-specialist`, `cli-specialist`, `qa-specialist`);
  the build has no feature flags.

### Security

- `armadai init --pack <name>` no longer lets a project source mask one of yours (#490). A
  cloned repository could get its own pack of the same name installed: a source of its legacy
  config (`registries.starters`) whose cache folder `read_dir` listed first (5 tries out of 5),
  its `.armadai/starters/` (which outranked the built-in packs), a `starters/` folder of the
  current directory (taken for the built-in packs), a `<name>/` folder of the current
  directory (read before any source), or a relative `starters_dirs` entry (read from the
  current directory). Now:
  - your starter folders, then your `registries.yaml` sources, always come before the
    project's sources;
  - `--pack <name>` never reads the current directory: only a path (holding `/`, or starting
    with `.` or `~`, such as `./my-pack`) names a local folder;
  - a relative entry of `starters_dirs` or `ARMADAI_STARTERS_DIRS` is ignored with a warning,
    and `armadai config starters-dir add` refuses one;
  - a pack name matches folder names exactly, case included, on every file system;
  - a pack taken from a project source is announced, its URL masked and its control
    characters escaped; one found only there (or in several project sources) first syncs the
    sources, so that one of yours not synced yet still wins, and is refused when one of your
    sources fails to sync (the error names it, and gives each candidate folder as a command
    ready to paste, quoted for the shell);
  - `--pack ~/x` (quoted) is read from the home directory (`~user` is not expanded, and is
    said so); an empty or blank `--pack` is refused; a path without `pack.yaml` is reported
    as `<folder> holds no pack.yaml` instead of an unknown pack;
  - two of your sources holding the same pack is an error naming them, where one was picked
    in `read_dir` order; so are two project sources, which includes `.armadai/starters/` and
    a project registry holding the same name (`.armadai/starters/` was installed before);
  - only the caches of the sources declared now are read: a cache left by a source since
    removed, or by another project's source, is ignored.
- Listing a starter archive is bounded in memory and time (#493): its entry names are read as
  `tar`/`unzip` print them, and past 100,000 entries, a name of more than 4096 bytes or 64 MiB
  of names in total the lister is stopped and the archive refused, the message naming the
  bound. Before, the whole listing was read first: a 1 MB `.tar.gz` declaring 1,000 names of
  900 KB took 1.8 GB of memory and three minutes (debug build) before being refused.
- `armadai update` downloads with the same hardened `curl` call as starter archives (#488):
  it no longer reads `~/.curlrc` (where `insecure` would turn TLS checks off while fetching
  the new executable), stays on HTTPS through redirects, does not expand `{}`/`[]` in URLs,
  and is bounded in time and size.
- Releases publish a `SHA256SUMS` file, and both `armadai update` and `install.sh` check the
  downloaded binary against it before installing it. A release without `SHA256SUMS` (every
  release up to v1.0.0-rc.5), or without a line for the platform, is **refused**: install such
  a version by hand. This guards against a corrupted or altered download, not against a
  compromised GitHub account (the checksums come from the same place as the binaries).
- `install.sh` ignores the `~/.curlrc` of the user (`curl -q`), stays on HTTPS through
  redirects, and no longer exits in error after a successful install (its EXIT trap read a
  variable that was gone).
- `rustls` upgraded to 0.23.46 to resolve RUSTSEC-2026-0346 to 0349 (#478).
- `armadai config secrets init`, removed in this release, wrote the age private key to
  `.armadai/age-key.txt` and the generated `.armadai/.gitignore` did not exclude it. If your
  project has that file, make sure it was never committed (`git log --all -- .armadai/age-key.txt`);
  if it was, rotate the key and re-encrypt what it protected.
- `quinn-proto` upgraded to resolve RUSTSEC-2026-0338 to 0342 (#471).
- `rustls` upgraded to resolve RUSTSEC-2026-0285 (#437).
- The security audit workflow repaired (permissions and inputs) (#436).
- Removing `ratatui` drops `lru` from the dependency tree.

## v1.0.0-rc.5 (2026-07-27)

Fifth release candidate. Consolidates the reopened-scope work: the full
design-system rollout, the event-sourcing orchestration epic, real
rate-limiting, and end-to-end hierarchical delegation. Also adopts a
master-only branch model.

### Design system (final surface: Docs)

- **Docs surface** (#261): standalone brand assets (`assets/brand/`), an
  identity-forward README (fixed badges), and an mdBook site reusing
  `docs/wiki/` with a DS theme (oklch tokens, self-hosted IBM Plex) published
  to GitHub Pages. Completes the DS rollout across Web + TUI + CLI + Docs.

### Orchestration

- **OH1 Lot 6** (#264): `armadai run --resume <run_id>` (continue an
  interrupted event-sourced run) and `--replay <run_id>` (deterministic
  re-display, no effects), with the `run_id` surfaced for the CLI and the live
  Workroom. Closes the event-sourcing epic (Lots 1-6).
- **End-to-end hierarchical delegation** (#273): the coordinator prompt now
  delegates by default instead of stalling on a clarifying question, and the
  orchestrated per-call timeout is raised to 600s (with an
  `orchestration.agent_timeout_secs` override), so real delegated runs
  complete on the CLI fleet.
- **Live-run abort** (#275): Ctrl+C / q now abort a running orchestration
  cleanly (the CLI subprocess is killed on drop instead of being orphaned),
  and the Workroom footer advertises the real abort keys.

### Providers

- **Rate-limiting Lot 1** (#269): real proactive throttling via a
  `RateLimitedProvider` decorator covering every provider call (event-sourced
  engines included) — a shared per-provider limiter (`config.rate_limits`)
  plus an optional per-agent limiter (frontmatter `rate_limit`). Fixes the
  previously inert config and the `parse_rate("N/hour")` panic.

### Debts

- **Hardening** (#262): hermeticized the flaky `test_resolve_shell_model_aliases`,
  zip-slip validation for remote-starter archives, and TUI UX (unified
  quit-keys, detail-view scroll, Costs alignment).

### Project

- **master-only branch model**: dropped `develop`; `master` is the default
  trunk. `develop` was reconciled into the release line first (#248).

## v1.0.0-rc.4 (2026-07-21)

Fourth release candidate for 1.0.0. Completes the RC roadmap with remote
starter registries (B2 Lot B) and clears the post-rc.3 hygiene debts. Scope
remains frozen (event-sourcing and the declarative engine stay in 1.1/v2).

### New: B2 Lot B — Remote starter registries

- **Fetch starter packs from remote registries** (#211, #212), transport-agnostic
  behind a pluggable fetcher: **git** (clone/pull, always available) and
  **archive** (download + `tar`/`unzip` extract, gated `providers-api`). A
  `RegistrySource` declares its `kind` (git|archive), inferred from the URL or
  explicit.
- **Discovery norm (hybrid)**: any directory with a `pack.yaml` is a pack; an
  optional `armadai-starters.yaml` manifest at the registry root enriches /
  restricts what is exposed (with `..`/absolute paths rejected).
- **Integration**: synced packs join the existing local starter resolution
  (`find_pack_dir` / `load_all_packs`), with **local packs always winning** over
  the remote cache; remote packs also resolve by their `name:` (not just dir).
- **CLI**: `armadai registry sources add|remove|list starters <url>` and
  `armadai registry sync` (now also syncs starter sources, user ∪ project).
- **Auto-sync-on-miss**: `armadai init --pack <name>` syncs the configured
  starter registries when the pack is missing locally, then retries — network
  only on a miss (no starter sources ⇒ no network, behavior unchanged).

### Fixed / hardening (#210)

- **Hermetic model-tier resolution tests**: `resolve_model_for_tier` now
  always returns a concrete pinned model (never a floating `-latest` alias or
  the `latest:*` placeholder), and the affected tests are isolated from the
  ambient model catalog cache — eliminating intermittent failures.
- **Accurate CLI input-token count**: the CLI provider now sums
  `input_tokens + cache_read_input_tokens + cache_creation_input_tokens`, so
  History/Costs no longer show a misleading near-zero "IN" for cached prompts.
- **Trace list pagination**: `get_orchestration_trace` filters to root runs at
  the SQL level (before `LIMIT`), so nested children no longer consume list
  slots.

## v1.0.0-rc.3 (2026-07-21)

Third release candidate for 1.0.0. Completes the rc.3 scope (dynamic agent
routing + an event-based shell Workroom) and adds a substantial UX pass across
both terminal UIs plus genuinely useful run history/costs. Scope remains frozen
(event-sourcing and the declarative engine stay in 1.1/v2).

### New: C8 — Declarative agent routing

- **Deterministic routing** (#187, #188): select which roster agents run a task
  via **named routes** (`orchestration.routes:`) and/or **capability tags**
  (`--tags`), on top of `--route`. New `armadai run` flags `--route`, `--tags`,
  and `--dry-run` (preview the selection — agents + reason + pattern — with zero
  tokens). Targets blackboard/ring; hierarchical keeps its own topology.

### New: Event-based shell Workroom + drill-down

- **Marker-driven state machine** (#189, #190): the shell Workroom panel is now
  driven by the ArmadAI protocol markers in the stream (`ARMADAI_DELEGATE` /
  `META` / `END`) instead of fuzzy text matching — robust to markers echoed in
  recaps, resilient to chunk-split markers. `detect_mentions` removed.
- **Drill-down** (#194): `Ctrl+W` focuses the Workroom; `j`/`k` select an agent;
  `Enter` opens a detail popup (state, elapsed, last action, transition
  timeline); `Esc`/`Ctrl+W` exit. Works between AND during a streaming turn.

### New: Useful run history & costs

- **Absolute shared DB** (#208): the default storage path is now
  `~/.local/share/armadai/armadai.sqlite` (was a CWD-relative `data/…`), so runs
  and `armadai tui` share one database regardless of directory.
- **Per-run project** (#208): schema migration v2 tags every run (sequential and
  orchestrated) with its originating project; the dashboard History shows a
  PROJECT column.
- **Real CLI cost/tokens** (#208): the CLI provider now parses the underlying
  tool's stream-json output (`total_cost_usd` + usage) instead of reporting
  `$0.00`. Agents with explicit `args:` are respected verbatim.

### Changed: UX/UI pass across both TUIs

- **Shared semantic theme + light-terminal support** (#195): a `theme.rs` with
  named (terminal-adaptive) colors; the statusbar, detail views and markdown
  rendering are now legible on light terminals (were white-on-white / dark bar).
- **Safe Esc + shortcut bar** (#196): in the shell, Esc clears the input first,
  then requires a second Esc to quit (Ctrl+C still quits immediately); a
  persistent hint bar documents the shortcuts.
- **Dashboard polish** (#197, #191): scrollable detail views, the Costs tab
  brought to list conventions (selection/search/sort), `Ctrl+C` quits, and
  consistency fixes (legible Workroom colors, centralized cost/context
  formatting, deduped search bar & spinner).

### Fixed

- **Hierarchical orchestration was broken for kebab-keyed agents** (#198): the
  engine keyed agents by their H1 title instead of the config key, so the
  coordinator lookup failed (`No provider found for 'dev-lead'`). Now keyed by
  the roster key. Same class of fix as C8's routing (#192).
- **`--dry-run` now short-circuits without `--route`/`--tags`** (#192): a plain
  `--dry-run` previews the full roster instead of executing.
- **Workroom lifecycle** (#192, #193): CLI/provider pseudo-agents (e.g.
  `claude`) filtered out; final agent states persist between turns (reset moved
  to turn start).

## v1.0.0-rc.2 (2026-07-20)

Second release candidate for 1.0.0. Consolidates the post-rc.1 work: the
OH3/OH4 orchestration instrumentation, audit refinements, the web trace UI,
custom registries, and the full **C9 pattern mixing** feature. Scope remains
frozen (event-sourcing and the declarative-engine vision stay in 1.1/v2).

### New: C9 — Pattern mixing (hierarchical → nested blackboard/ring)

- **Engine** (#183): a hierarchical team can declare a nested sub-pattern
  (`teams[].pattern: blackboard|ring`) and run its agents as that sub-pattern
  instead of flat delegation. Budget/depth are shared with the parent run,
  metrics fold back, and the team lead gets an **arbitration turn** over the
  sub-run outcome (accept/refine/override). New `NestedStart`/`NestedEnd`
  JSONL events. A dedicated `NestedPattern` enum makes deeper nesting
  impossible by construction (single level).
- **Storage** (#184): a real schema migration mechanism (`PRAGMA
  user_version`) — the missing brick — relaxes the orchestration CHECK to
  allow `hierarchical`, adds `parent_run_id`, and a `delegation_events`
  table. Hierarchical runs and their nested sub-runs are now persisted and
  linked. Legacy databases migrate without data loss (foreign keys are
  disabled only around the table rebuild).
- **Exposition** (#185): the web trace UI renders hierarchical runs — a
  delegation-tree diagram plus expandable nested sub-runs (reusing the
  existing sequence/timeline views). The trace list shows root runs only.

### New: Custom registries (B2 Lot A)

- **Configurable registries** (#182): a `registries:` section (user
  `~/.config/armadai/registries.yaml` and/or project `armadai.yaml`) adds
  custom sources for agents, skills, and models on top of the built-in
  defaults (union, dedup). New CLI: `armadai registry sources
  list|add|remove <agents|skills|models> <url>`.

### New: Web orchestration traces (C6)

- **Traces tab** (#181): the web dashboard lists orchestration runs and shows
  a run's flow (Mermaid sequence diagram + timeline) via a detail endpoint.

### Changed

- **OH3/OH4 consolidation** (#179): JSONL run events (`Delegate`/`Vote`/
  `Board`) are now emitted across the orchestration engines, and
  `model: latest:auto` tier routing applies inside orchestration
  (blackboard/ring/hierarchical), not just single-agent runs.
- **Audit refinements** (#180): post-rc backlog cleanups for `armadai audit`.

## v1.0.0-rc.1 (2026-07-17)

First release candidate for 1.0.0. Scope frozen (event-sourcing and the
declarative-engine vision are deferred to 1.1/v2).

### Fixed

- **Beta.2/beta.3 technical debt resolved** (#176): exact metrics from
  `result_event` now used in Pipeline/Tandem modes (previously
  approximated), `deprecated_model` warning now emitted consistently in
  orchestration mode (previously single-agent-only), plus assorted
  cleanups (`content_out` clone avoidance, duplicate `exit_code_for` call,
  obsolete `#[allow(dead_code)]` removal, documented lint suppressions,
  redundant `#[serde(default)]` removal in `ProjectConfig`).

### New: v0 → v1 Migration Guide

- **[`docs/wiki/migration-v0-to-v1.md`](docs/wiki/migration-v0-to-v1.md)**:
  step-by-step guide covering breaking changes for v0.x users — removal of
  `fleet`, non-canonical `provider` syntax, deprecated models, the
  `.armadai/` project format, and diagnostic tooling.
- **[`scripts/migrate-v0-to-v1.sh`](scripts/migrate-v0-to-v1.sh)**: companion
  automation script for the mechanical, deterministic parts of the
  migration. Dry-run by default (nothing is written unless `--apply` is
  passed), backs up every file it touches, and never deletes anything.

## v1.0.0-beta.3 (2026-07-17)

Third beta of the 1.0.0 release. Adds two OpenHands-study features: a
CI-first headless mode for `armadai run` and a dynamic model-tier router.

### Feat

- **[OH3] Headless CI mode for `armadai run`** (#173): new `--headless`
  (non-interactive, CI exit codes, skips the model-updater prompt), `--json`
  (structured JSONL event stream on stdout), `--quiet` (result event only),
  and `--max-content N` (truncates intermediate event content) flags.
  Introduces `RunEvent`/`EventSink` (`NullSink`/`JsonlSink`) in
  `core/events.rs`, with short JSON keys for token economy. High-level
  events — `run_start`, `agent_start`, `agent_end`, `warning`, `result`,
  `error` — are instrumented on the single-agent path, `--pipe`, and
  orchestration (blackboard/ring/hierarchical) at the per-agent level. CI
  exit codes: `0` success, `1` execution error, `2` usage error, `3` budget
  exhaustion (`Err`-propagating paths only — orchestration budget halts
  remain a graceful partial result with exit `0`), `4` provider unavailable.
- **[OH4] Dynamic model-tier router (`model: latest:auto`)** (#174): an
  agent declaring `model: latest:auto` has its tier (`Fast`/`Pro`/`Max`)
  selected at run time by zero-token static heuristics — input length,
  keyword matching, agent tags (override), and budget (cap) — then resolved
  to a concrete model via `resolve_model_for_tier`. Signal precedence:
  tag override → `max(length, keywords)` → budget cap. Defaults are
  embedded and overridable per-field via `armadai.yaml > routing:`.
  `ModelTier` is now orderable (`Fast < Pro < Max`). Emits
  `RunEvent::Route { agent, tier, reason }` in `--json` mode (OH3 synergy).
  Scoped to the single-agent/`--pipe` path in this release; orchestration
  continues to use its own `agent_model` resolution.

## v1.0.0-beta.2 (2026-07-17)

Second beta of the 1.0.0 release. Resolves the four P0 blockers from the
v1.0.0 review and integrates the RUSTSEC security fixes carried over from the
dependency syncs.

### Fixed

- **[B1] Real streaming in Pipeline and Tandem modes** (#169): progressive
  output rendering with a final drain, concurrent stderr capture that is also
  shown on failure, and removal of the previous output duplication.
- **[B2] Cursor wrapping on multi-line input** (#170): correct cursor position
  on wrapped lines using `unicode-width`, with scroll support.
- **[B3] Poisoned mutex handling in the hierarchical orchestration engine**
  (#168): recovery and `Result`-based propagation instead of panicking.
- **[B4] I/O errors are logged instead of silently ignored** (#167): failures
  are surfaced via `tracing::warn!` / `tracing::debug!`.

### Security

- **RUSTSEC**: transitive advisories in `quick-xml` and `quinn-proto` resolved
  via dependency sync bumps.

## v0.12.0 (2026-04-09)

### New: `armadai shell` — Interactive Conversational TUI

- One-shot CLI runner supporting Gemini, Claude, Aider, Codex
- Rich markdown rendering with syntax-highlighted code blocks (tui-markdown)
- Mouse scroll, input history (↑↓), popup overlays for slash commands
- Spinner animation with elapsed time during loading
- Auto-detect provider from PATH, model from config
- UTF-8 cursor handling for accented characters
- Terminal restore on panic (panic hook)

### New: Wizard Setup

- Auto-detect project config and existing links
- Interactive init with starter pack selection
- Interactive link target selection
- Provider auth verification

### New: Slash Commands

- `/help`, `/clear`, `/cost`, `/agents`, `/model`, `/history` — session management
- `/providers`, `/switch <name>` — multi-provider support
- `/sessions`, `/resume <id>`, `/save` — persistent sessions
- `/quit` — exit shell
- All commands render as popup overlays with markdown formatting

### New: Multi-Provider Support

- Switch between Gemini, Claude, Aider, Codex mid-session
- Preserves conversation history across provider switches
- Provider detection with model name and pricing display

### New: Persistent Sessions

- Auto-save after each turn to `~/.config/armadai/sessions/`
- Resume conversations with `/resume`
- JSON-based storage (no SQLite dependency)
- Relative timestamps ("2 hours ago", "yesterday")

### New: Response Protocol

- `armadai-protocol` skill with standardized markers (END, DELEGATE, META)
- Injected automatically in all linker outputs (Gemini, Claude, Copilot, Codex, OpenCode)
- Shell parser module for marker extraction

### Web UI Improvements

- Light/dark mode toggle with localStorage persistence
- Markdown rendering for system prompts, skills, prompts (marked.js)
- Download `.md` buttons on agent, prompt, skill detail views
- Orchestration config display in starter detail views
- Graceful Ctrl+C shutdown

### Dependencies

- New: `tui-markdown` 0.3 (rich markdown rendering in TUI)

## v0.11.0 (2026-04-01)

### Feat

- TUI: inline search with `/`, column sort with `s`, new Orchestration tab (key `8`)
- Web UI: search/filter bars on all tabs, Mermaid.js orchestration topology diagram
- New API endpoint: `GET /api/orchestration/topology`
- Orchestration: parallel dispatch for hierarchical delegations via `tokio::spawn`
- Orchestration: cost budget enforcement with `token_budget` and `cost_limit` (graceful halt)
- New starter pack `armadai-dev`: 7 agents + `rust-conventions` prompt
- 4 Gemini API integration tests (gated behind `GOOGLE_API_KEY`)
- Gemini CLI E2E test script with 18 assertions (`tests/gemini_cli_e2e.sh`)
- `link.rs` validation improvements, 4 orchestration pattern examples, `demo-rust-team` config
- Orchestration user guide with decision matrix (`docs/wiki/orchestration-guide.md`)
- `pack.schema.json` for starter pack config validation

### Fix

- Remove unimplemented `--replay` flag from history command
- Serialise env-mutating tests with a shared mutex to prevent race conditions
- Fix `rustfmt` formatting in `web/mod.rs` route definition

### Refactor

- Harden error handling: 33 dangerous `unwrap()` replaced
- Document all unsafe blocks with `SAFETY` comments

## v0.10.6 (2026-03-31)

### Fix

- Revert coordination-only mode, always include coordinator prompt

## v0.10.5 (2026-03-28)

### Fix

- Skip coordinator system prompt when root context file exists
- Match coordinator name against slugified agent name

## v0.10.4 (2026-03-25)

### Feat

- add coordinator name and delegation instructions to generated CLAUDE.md/GEMINI.md

## v0.10.3 (2026-03-24)

### Feat

- add interactive shell setup (PATH + completions) on init and update

### Fix

- use ValueEnum for link/unlink --target autocompletion

## v0.10.0 (2026-03-23)

### Feat

- non-hierarchical orchestration: Blackboard (shared-state parallel agents) and Ring (sequential token-passing with voting)
- task-dependent classifier for automatic pattern selection (keyword heuristics + tag overlap)
- LLM agent wrappers with structured prompts (ACTION/TARGET/CONFIDENCE/CONTENT) and graceful fallback
- SQLite persistence for orchestration runs, board entries, ring contributions, and votes
- `--orchestrate blackboard|ring` CLI flag for manual pattern override
- new agent format sections: `## Triggers` (Blackboard) and `## Ring Config` (Ring)
- project-level orchestration config via `armadai.yaml` defaults (max_rounds, thresholds, budget, etc.)
- weighted voting in Ring pattern via `vote_weight` agent config
- position similarity grouping in vote resolution (Jaccard word-overlap)

### Refactor

- remove dead `coordinator.rs` and `pipeline.rs` execution code (hub & spoke pattern preserved for `link` command)
- remove global `serde/rc` feature, replaced by local `arc_vec_serde` module
- remove `PRAGMA foreign_keys = ON` from global schema (FK constraints kept for documentation)

### Fix

- prefix matching in classifier (tag "review" matches "reviewing", "infra" matches "infrastructure")
- parser fallback to Finding/Propose when LLM omits TARGET (no silent pointer to entry 0)

## v0.9.0 (2026-03-13)

### Feat

- add `armadai models check/update/list` commands for deprecated model management
- add project auto-registration on `run` and `link` commands
- add deprecated model alias resolution with embedded YAML registry
- auto-check deprecated models on `run`, `link`, and `init --project` with interactive prompt
- consolidate `example/` into `examples/` and migrate to `.armadai/` project format

## v0.8.0 (2026-02-24)

### Feat

- add Models catalog tab in TUI (key `7`) and Web UI (`/api/models`)
- add model resolution preview in agent detail views (TUI + Web)
- add `preview_model_resolution()` for link target model preview
- add sync cache-only helpers `load_models_cached` and `load_all_providers_cached`
- dynamic `{{model}}` placeholder in templates and starter-packs

## v0.7.0 (2026-02-19)

### Feat

- add .armadai/ project directory and ARMADAI_STARTERS_DIRS env var
- add `armadai config starters-dir` subcommand (list/add/remove)
- 3-level resource resolution: .armadai/ → project root → user library
- automatic migration hint for legacy armadai.yaml projects

## v0.6.1 (2026-02-18)

### Feat

- add starter-builder agent and armadai-starter-authoring skill

## v0.6.0 (2026-02-17)

### Feat

- embedded versioning, skill references content, init from UI (#72)

## v0.5.2 (2026-02-17)

### Feat

- detail views + starters tab + reorder tabs (TUI/Web) (#71)

## v0.5.1 (2026-02-17)

### Feat

- prompts & skills in TUI/web, fix template parser, add zsh-env skill

### Fix

- suppress tracing output in TUI for malformed agent files

## v0.5.0 (2026-02-17)

### Feat

- skills support in starter packs, add armadai-authoring pack
- agent mode (guided/autonomous) with project defaults, deprecate legacy fleet

## v0.4.0 (2026-02-13)

### Feat

- built-in skills meta, linker skills+prompts integration, unlink command
- add JSON Schema for armadai.yaml with IDE support

## v0.3.0 (2026-02-13)

### Feat

- model_fallback — automatic model retry chain (#66)

## v0.2.1 (2026-02-13)

### Fix

- correct awesome-copilot registry URL (#65)

## v0.2.0 (2026-02-13)

### Feat

- Google Gemini provider, code-analysis starters, scope & completions (#64)

## v0.1.3 (2026-02-12)

### Feat

- add models.dev registry for enriched model selection
- add OpenCode linker for link command

## v0.1.2 (2026-02-12)

### Feat

- add skills registry for GitHub-based discovery (#63)

### Fix

- embed starter packs in binary for installed usage

## v0.1.1 (2026-02-12)

### Feat

- migrate storage to SQLite and CI to cross-rs (#61)

## v0.1.0 (2026-02-12)

### Feat

- coordinator agent, pirate-crew demo & linker improvements (#60)
- add awesome-copilot registry integration (#58)
- add composable skills and prompts system (#56)
- add link command to generate native AI assistant configs (#55)
- add rich armadai.yaml project config format (#46)
- rebrand to ArmadAI + centralized config with XDG resolution (#53)
- rebrand to ArmadAI with install script and self-update (#52)
- add interactive agent creation and fleet management (#43)
- add web UI dashboard for fleet management (#40)
- implement SOPS + age secret management (#39)
- abstract provider configuration with unified tool names (#38)
- shell completion, TUI fleet management UX and demo agents (#37)
- implement cost tracking, history, and streaming TUI (#31)
- implement swarm run command and rate limiter (#30)
- add Anthropic API provider and enhance CLI provider (#29)
- implement swarm new, inspect and validate commands (#27)
- implement swarm list command (#25)
- initial project scaffolding

### Fix

- **ci**: add g++ cross-compiler for aarch64 RocksDB build
- switch reqwest from native-tls to rustls-tls for cross-compilation
- replace unsound serde_yml with serde_yaml_ng and update docs (#59)

### Perf

- feature flags to speed up CI builds (#26)
