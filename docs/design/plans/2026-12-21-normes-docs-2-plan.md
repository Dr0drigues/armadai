---
type: deliverable
lot: normes-docs-2
state: final
date: 2026-12-21
kind: plan
---

# Plan : normes de documentation, lot 2 (`normes-docs-2`, issue #636) : `armadai docs`

- Spec : `docs/superpowers/specs/2026-12-21-lot-normes-docs-2-design.md` (approuvée, neuf décisions de Dimitri intégrées ; les textes du §4.6 sont validés tels quels).
- Branche : `feature/normes-docs-2`, worktree `armadai-docs2`, tête de départ `0bcf12d` (master `f7e2c9d` + spec).
- Décisions : `armadai journal show --lot normes-docs-2` ; cadre du lot rendu par `framer` le 2026-12-21 (repris au §1).
- Modèle de forme et interfaces réutilisées : plan du lot 1, `docs/superpowers/plans/2026-12-18-lot-normes-docs.md`.

## 0. Ce qui a été mesuré pour ce plan

Relevés au dépôt (`feature/normes-docs-2`, `0bcf12d`) le 2026-12-21, en lecture seule (lecture directe et recherche `Explore`). Chaque spécialiste revérifie la ligne qu'il touche avant d'écrire.

| Fait | Où | Conséquence pour le plan |
|---|---|---|
| `runs(project, &[FlowEvent]) -> Vec<Run>` est pur ; `Run { flow, lot: Option<String>, steps, loops: Vec<(String, String, u32)>, transitions: Vec<(u64, String, String, Option<String>)>, finished, interrupted }` | `flow_status/runs.rs:69`, `:143` | appelé une fois par session, jamais sur des sessions concaténées |
| `StepView { step, agent, mark, state, note, reference }` ; `Mark::name()` rend `done`, `running`, `pending`, `unsure`, `unexpected`, `coordinator`, `not-run`, `skipped` ; `Mark::sign()` rend les glyphes | `runs.rs:28-66` | la colonne `Mark` de la fiche prend `name()` (l'exemple du §4.4 montre `done`, pas `✓`) |
| La lecture d'un journal de session est **privée** dans la CLI : `fn read_log(path: &Path) -> Vec<FlowEvent>` (ignore les lignes illisibles) | `cli/flow.rs:489` | à déplacer dans `flow_status/record.rs` (tâche 1) |
| `LOGS_DIR = ".armadai/state/claude"`, `log_path(root, id) -> Option<PathBuf>` (refuse un id hors `[A-Za-z0-9_-]`), `render::sessions(root) -> Vec<(String, u64)>` (id, mtime ; plus récent d'abord) | `record.rs:242`, `:249` ; `render.rs:154` | liste des sessions réutilisée ; l'ordre de la fiche se fait sur le premier `ts`, jamais sur la mtime (non déterministe d'une machine à l'autre) |
| Racine des enregistrements : `policy_gate::resolve_project(&cwd)` (un worktree lit ceux du checkout principal) | `cli/flow.rs:130-132` | `armadai docs` lit les sessions au même endroit que `flow status` |
| `fn utc(ts, fmt) -> String` privé (jiff, `?` en erreur) | `render.rs:143` | rendu `pub(crate)` (tâche 1) |
| Aucun identifiant court de session nulle part (`--json` donne l'id entier) | `flow_status/json.rs:17` | identifiant court défini ici : les 6 premiers caractères (forme de l'exemple du §4.4) |
| `flow stats --all` concatène les sessions (`shortcut:`) | `cli/flow.rs:187-191` | non repris (spec §3) |
| `check_destination(root, trust, rel) -> anyhow::Result<()>` ; messages : `"{rel} is a symbolic link; link does not write through it"`, `"{rel} would write into .git/ or .armadai/"`, `"{rel} resolves outside {the project / trust}; nothing was written"` | `compile/mod.rs:278-312` | le premier dit « link » : `armadai docs` refuse lui-même un lien à la destination **avant** d'appeler `check_destination` (texte propre, §5) ; les deux autres sont repris tels quels |
| `Consent { confirm, dry_run, interactive }`, `DocsConflict { Foreign, Edited, Symlink { at } }`, `question()`, `base_of(root)` ; la détection d'un lien sur le chemin est une boucle privée dans `conflicts()` | `cli/link_docs.rs:27-151`, `:121-141` | `Consent` et `DocsConflict` réutilisés ; la boucle est extraite en fonction publique (tâche 3), sans changer `link` |
| `interactive = stdin().is_terminal() && stderr().is_terminal()` ; `dialoguer::Confirm::new().with_prompt(q).default(false).interact()?` | `cli/link.rs:1006-1017` | repris mot pour mot |
| `pub(crate) fn write_atomic(path, text) -> anyhow::Result<()>` : `NamedTempFile::new_in(dir)`, droits gardés, `sync_all`, `persist` ; ne contrôle pas les liens | `compile/patch.rs:99-131` | écriture des fiches et de l'index (fichier temporaire du même dossier puis renommage), après les contrôles de lien |
| Aucun analyseur public d'en-tête de document : `Header` est privé dans le modèle ; `split_frontmatter(text) -> Option<(&str, &str, usize)>` et `pub mod yaml` sont publics | `armadai-model/src/docs.rs:19-29`, `load.rs:102`, `lib.rs:19` | un lecteur d'en-tête dans le binaire (`docs.rs`), le modèle reste inchangé |
| `documents(dir, &Excludes) -> Vec<Found>`, `Excludes::excludes(rel)`, `project_base(root)` | `crates/armadai/src/docs.rs:12-117` | l'index part de `documents()` |
| Codes de sortie : `main() -> anyhow::Result<()>` ; un `Err` imprime `Error: …` et sort **1**. `link` : projet invalide → diagnostics sur stderr puis `bail!("the project is invalid; nothing was written")` ; `validate` : `bail!("validation failed: {errors} error(s)")` ; aucun `process::exit` dans `link`, `validate`, `flow`, `journal` ; seul `pack test` fait `std::process::exit(1)` | `main.rs:18`, `:37` ; `cli/link.rs:92-109` ; `cli/validate.rs:62`, `:95` ; `cli/pack.rs:129` | §2.5 |
| Lot du journal : `check_lot` (lot valide **et** premier caractère alphanumérique), fichier `journal-<lot en minuscules>.jsonl` | `journal.rs:165-180` | même règle pour le nom de fiche |
| `Command` (clap) n'a pas de variante `Docs` ; dispatch `handle()` | `cli/mod.rs:58-474`, `:543-623` | sous-commande de premier niveau |
| Aide de tests de sessions : `Env::log`, `Env::raw_log`, `event_lines`, `T0` | `tests/flow_status_cli.rs:13-128` | modèle des fixtures de la tâche 4 (recopiées, les fichiers de `tests/` ne partagent pas de module) |

## 1. Contraintes globales (toutes les tâches)

1. **Sans `docs`, rien ne change à l'octet** : `link`, `unlink`, `validate`, `flow status`, `flow stats`. Les golden existants le prouvent sans être régénérés (`tests/link_golden.rs`, `tests/link_migrated_golden.rs`, `tests/init_pack_golden.rs`, `tests/golden/docs/`, `compile/legacy_targets.rs`). **Un golden existant qui change est un défaut.**
2. `armadai-model` inchangé (aucun fichier touché) ; aucune dépendance nouvelle au lock. `cargo build -p armadai-model` et `-p armadai-core` à chaque tâche.
3. `armadai docs` n'écrit que sous `docs.dir` (et `docs.dir/runs/`) : jamais dans `.armadai/` ni `.git/`, jamais de réseau, jamais de git, jamais le manifeste, jamais `team.md` ni un livrable. `unlink` ne retire jamais une fiche ni l'index.
4. Sécurité d'écriture du lot 1 : base par `link_docs::base_of` ; lien sur le chemin ou à la destination contrôlé avant toute écriture ; `check_destination` avant chaque fichier ; `.git/` et `.armadai/` refusés sans recours. Seul `--confirm-docs` vaut accord ; `--force` ne lève que la garde `events` (règle `armadai-rules`, 2026-12-21).
5. Question au terminal seulement si `stdin` et `stderr` sont des terminaux ; défaut non ; question interrompue = non ; sans terminal rien n'est écrit pour ce fichier et une ligne dit comment accepter ; `--check` ne pose aucune question et n'écrit rien (aucun dossier créé), quels que soient `--force` et `--confirm-docs` (règle `armadai-rules`, 2026-12-21).
6. Sortie déterministe : aucune date de génération, aucun nom de machine, aucune mtime ; deux exécutions sur les mêmes entrées donnent les mêmes octets. Tri explicite partout (jamais l'ordre de `read_dir` ni d'un `HashMap`).
7. Les événements de deux sessions ne sont jamais fondus : `runs()` est appelé session par session.
8. Textes visibles : les 13 lignes, le résumé et l'aide du §4.6 de la spec, **mot pour mot** ; les textes nouveaux sont ceux du §5 de ce plan, une fois validés par Dimitri. Un écart se signale, il ne s'invente pas.
9. Tests : une mutation nommée par test, jouée, rouge constaté, restauration par `touch` ; égalité exacte ou lignes entières ; fixtures à valeurs distinctes deux à deux (agents, étapes, lots, `REF`, horodatages). `crates/armadai` est binaire seul : `--bin armadai` ou `--test <nom>`, toujours `--no-fail-fast`. `env_lock` non réentrant.
10. Essais au binaire : `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` jetables ; copies jetables par `scratch.sh` ; reconstruire après une mutation avant un essai au binaire ; le guardian vérifie `git status --ignored`.
11. Rien de privé : aucun nom, chemin ou ticket de l'équipe d'origine dans le code, les fixtures, le wiki ou les commits (le guardian lance `rg -i` sur les noms que `lead` lui donne).
12. Code, messages, noms de fichiers en anglais ; Conventional Commits, un type par sujet, pas de `Co-Authored-By` ; `CHANGELOG.md`, `Unreleased`, avec `(#636)`. Barrière complète en fin de chaque tâche, code retour lu commande par commande.

## 2. Choix de conception

### 2.1 Où vit le code

```mermaid
flowchart LR
  CLI["cli/docs.rs<br/>execute(check, force, confirm_docs)"] -->|"read_log par session"| REC["flow_status/record.rs<br/>read_log (déplacé)"]
  CLI -->|"runs(project, events) par session"| RUNS["flow_status/runs.rs<br/>(inchangé)"]
  CLI -->|"SessionRuns"| RS["compile/run_sheet.rs<br/>regroupement, fiche, bloc libre"]
  CLI -->|"entrées lues"| IX["compile/docs_index.rs<br/>INDEX.md"]
  RS -->|"read_header, title"| DH["docs.rs<br/>DocHeader"]
  IX --> DH
  CLI -->|"documents(), Excludes"| DH
  CLI -->|"symlink_on_the_way, Consent, DocsConflict, base_of"| LD["cli/link_docs.rs"]
  CLI -->|"check_destination"| CM["compile/mod.rs"]
  CLI -->|"write_atomic"| PA["compile/patch.rs"]
  CLI -->|"lignes stdout, résumé stderr"| OUT["terminal"]
```

- Le rendu (fiche, index, bloc libre, en-tête) est **pur** : texte en entrée, texte en sortie, testable sans disque. Il vit sous `compile/` comme `team_page` au lot 1 (domaine `adapter-specialist`).
- La commande (chargement du projet, lecture des sessions et du dossier, conflits, questions, écritures, lignes, code de sortie) vit dans `cli/docs.rs` (domaine `cli-specialist`).
- Rejeté : un module `docs_gen/` à part, ou un passage par `link_docs::plan_docs` (câblé sur `team.md` et le manifeste, spec §3).

### 2.2 Reconstruire et regrouper

- Sessions : `render::sessions(root)` puis, pour chacune, `read_log(log_path(root, id))` et `runs(&project, &events)`. `project` est la vue effective (celle qui porte `docs`), comme `validate`.
- `SessionRuns { id, first, last, events, runs }` : `first`/`last` = `ts` du premier et du dernier événement de la session ; `events` = nombre d'événements lus (lignes que `read_log` a pu lire). Session sans événement : ignorée.
- Ordre : sessions par (`first`, `id`) ; dans une session, l'ordre de `runs()`.
- Par lot (le lot tel qu'écrit, sensible à la casse) : runs groupés par flow ; sections de flow ordonnées par (`first` de leur premier run, nom du flow). Runs sans lot : comptés pour la ligne Q8.
- `events` de la fiche = somme des `events` des sessions qui ont au moins un run de ce lot (spec §4.4, R2 : un compte, pas un contenu).
- `state: final` si le **dernier** run de chaque flow du lot est `finished` ; sinon `draft` (Q4). Un dernier run interrompu donne `draft`.
- Nom de fiche : `runs/<lot en minuscules>.md`, seulement si le lot commence par une lettre ou un chiffre (règle de `journal::check_lot`). Deux lots qui donnent le même nom (`Y2`, `y2`) : **aucun** des deux n'a de fiche, une ligne par lot (§4.6, ligne 7, et son symétrique).

### 2.3 La fiche

Format du §4.4 de la spec, précisé :

- En-tête dans l'ordre `type: run`, `lot: <lot tel qu'écrit>`, `state`, `generated: armadai`, `events: <N>` ; titre `# Runs of lot <lot>`.
- Bloc libre entre `<!-- armadai:free:start -->` et `<!-- armadai:free:end -->`, juste après le titre. Texte initial : `Notes of the team: kept as written when \`armadai docs\` regenerates this sheet.` (ligne de l'exemple du §4.4).
- Par flow : `## <flow>: <finished|interrupted|in progress>` (statut du dernier run, mots de `render::status_word`) ; puis un bloc par run : `### Session <6 premiers caractères de l'id> (<first> to <last> UTC)`, heures au format `%Y-%m-%d %H:%M:%S` ; si une session porte plusieurs runs de ce flow, le titre du 2e et des suivants finit par `, run <n>` (texte nouveau, §5).
- Tableau `| Step | Agent | Mark | State | REF |` : `Mark` = `Mark::name()`, `State` = `state` puis `(note)` s'il y en a une, `REF` = `reference` ; cellules échappées comme `render::cell` (`|` → `\|`).
- `Links taken more than once: a → b (n), ...` et le tableau des transitions : mêmes textes et même règle de date que `render_md` (date à la première ligne et à chaque changement de jour UTC). Rien quand la liste est vide.
- Une fois par section de flow, après ses runs : `Documents of this run: [<nom>](../<chemin>)`, liens triés par chemin, vers chaque document non exclu dont l'en-tête dit `run: <flow>#<lot>` (égalité exacte). Pas de ligne sans document.
- Rien d'autre : ni date de génération, ni nom de machine.

**Bloc libre et reprise d'une fiche à la main** (fonction pure `free_text`) :

| Fiche existante | Résultat |
|---|---|
| absente | `Free::New` (texte initial) |
| en-tête lisible avec `generated: armadai`, chaque marqueur présent une fois, début avant fin | `Free::Kept(texte entre les marqueurs, octet pour octet)` |
| en-tête `generated: armadai`, marqueurs absents, en double ou inversés | `Free::Damaged` → ligne `not-written (the free block markers are missing; …)`, fichier inchangé |
| sans `generated: armadai` (ou en-tête illisible) | `Free::Moved(t)` : `t` = l'ancien en-tête dans un bloc de code ```` ```yaml ```` (entre `---` exclus) s'il y en avait un, une ligne vide, puis le corps entier (Q6) ; ligne `written (hand-written text moved into the free block)` |
| texte à la main contenant déjà `<!-- armadai:free:` | `Free::Damaged` (sinon la génération suivante perdrait du texte) |

### 2.4 Décision par fichier

```mermaid
stateDiagram-v2
  [*] --> NoRecord: fiche existante, lot absent des enregistrements locaux
  NoRecord --> Kept: kept (no local record of this lot)
  [*] --> Free: lot présent localement
  Free --> NotWritten: Damaged
  Free --> Guard: New, Kept, Moved
  Guard --> Kept2: généré, N < events et pas --force
  Guard --> Same: contenu identique
  Guard --> Dest: sinon
  Same --> [*]: up-to-date
  Dest --> NotWritten: lien à la destination, .git/ .armadai/, hors projet
  Dest --> Conflict: lien sur le chemin, ou INDEX.md étranger
  Dest --> Write: aucun conflit
  Conflict --> Write: --confirm-docs, ou oui au terminal
  Conflict --> NotWritten: pas de terminal, --check, non, question interrompue
  Write --> [*]: written / would write
  Kept --> [*]
  Kept2 --> [*]: kept (local records hold N events, ...)
  NotWritten --> [*]
```

- Les questions sont posées **après** le calcul de tous les fichiers et **avant** la première écriture : d'abord le lien sur le chemin (une seule question pour toute l'exécution, comme `link`), puis l'`INDEX.md` étranger. Un non au lien rend `not-written` pour chaque fichier.
- Lien sur le chemin : chaque composant de `<docs.dir>/runs` (pour une fiche) ou de `<docs.dir>` (pour l'index) sous la base, par `symlink_metadata`. Accepté, la racine de confiance de `check_destination` devient le dossier résolu, comme au lot 1.
- Lien **à la destination** (la fiche ou `INDEX.md` est elle-même un lien) : jamais écrit, même avec `--confirm-docs` (comportement du lot 1 pour `team.md`), ligne `not-written` avec le texte du §5.
- `INDEX.md` étranger = existe, en-tête sans `generated: armadai`. Un `INDEX.md` généré mais modifié à la main est remplacé sans question (il est à la commande ; son corps n'a pas de bloc libre).
- Fichiers générés écrits que `docs.exclude` les nomme ou non (Q5) ; l'exclusion ne joue que sur ce que l'index liste. **Exception** (Dimitri, 2026-12-21, « Exclu = laissé (Recommandé) ») : un `INDEX.md` **étranger** que `docs.exclude` nomme est laissé tel quel, sans aucune ligne, sans question, et `--check` ne le compte pas ; un `INDEX.md` généré reste écrit même exclu. La ligne validée « …; --confirm-docs replaces it, or exclude it with docs.exclude » reste ainsi exacte.
- `runs/` est créé (s'il manque) seulement au moment d'écrire la première fiche, après `check_destination`.

### 2.5 Codes de sortie (décision de Dimitri : « Comme les voisines »)

Mesure : `link` et `validate` rendent une erreur à `main` (`main.rs:18`, `:37`) qui imprime `Error: …` et sort **1** ; `validate` sort aussi 1 quand il trouve des erreurs (`validate.rs:62`). Aligné :

| Cas | Comportement | Code |
|---|---|---|
| pas de projet, projet invalide | comme `link` (`link.rs:92-109`) : diagnostics sur stderr, puis `bail!("the project is invalid; nothing was written")` (texte existant) | 1 |
| `docs` absent de la vue effective | `bail!` avec le texte du §5 | 1 |
| `docs.exclude` refusé par `Excludes::new` | `bail!` (le modèle le refuse déjà : garde, jamais atteint en pratique) | 1 |
| fichier non écrit (`kept`, `not-written`), sans `--check` | lignes, comme les `not-compiled` de `link` | 0 |
| `--check` sans écart | lignes | 0 |
| `--check` avec écart | lignes, puis le résumé du §4.6 sur stderr, puis `std::process::exit(1)` (précédent : `pack test`, `pack.rs:129`) ; pas de `bail!`, qui ajouterait `Error:` devant un texte validé | 1 |

Le code 1 est donc partagé entre « erreur » et « écart » en `--check`, comme `validate` le partage entre « erreur de lecture » et « diagnostics » ; la sortie d'erreur les distingue (`Error:` d'un côté, résumé `docs: N file(s) …` de l'autre). Les lignes sont sur stdout (chaque `println!` finit par un saut de ligne, donc vidé avant `exit`).

### 2.6 `--check`

- Même calcul que l'écriture avec les mêmes `--force` et `--confirm-docs` ; aucune question (`Consent { dry_run: true, .. }`), aucune écriture, aucun dossier créé ; `written` devient `would write`.
- Compte comme **écart** : chaque ligne `would write` et chaque ligne `not-written` d'un fichier (le fichier n'est pas ce que la commande produirait). Ne compte pas : `up-to-date`, `kept` (par conception, R1), un `INDEX.md` étranger exclu (§2.4, aucune ligne), les lignes de lot sans fiche (`run sheet for lot …`), les lignes de compte (en-têtes illisibles, runs sans lot) et `no recording found`.
- Sans aucun enregistrement local : la ligne `no recording found under .armadai/state/claude: run sheets are not written or checked`, aucune ligne de fiche, seul l'index est jugé (Q2). Mais l'index se calcule alors sur les fiches **présentes sur le disque**.

### 2.7 L'index

- Entrées : `documents(dir, &Excludes)` sur le disque, où chaque fiche planifiée remplace (ou ajoute) son contenu par celui qu'elle aura ; `INDEX.md` à la racine du dossier n'est jamais listé. Un fichier exclu n'est pas listé, même généré.
- En-tête lisible = `read_header` rend un `type` de `DOC_TYPES` ; sinon le document est compté pour la ligne `N documents have no readable header…` et pas listé. Un autre document `type: index` n'est pas listé (un index ne liste pas les index).
- Sections dans l'ordre `## Deliverables` (sous-sections `### <kind>` triées, `### (no kind)` en dernier), `## Runs`, `## Team` ; une section vide n'est pas écrite ; dans chaque section, tri par chemin.
- Ligne : `- [<chemin>](<chemin>): <titre> (<parties>)`, `<parties>` = dans l'ordre celles qui existent parmi `<date>`, `lot <lot>`, `<state>`, séparées par `, ` (exemples du §4.5). Titre : première ligne `# ` du corps, sinon le nom du fichier. Un chemin qui contient une espace ou une parenthèse s'écrit `(<chemin>)` entre chevrons dans la cible du lien.
- En-tête `type: index`, `state: final`, `generated: armadai` ; titre `# Index`. `written (N documents)` compte les lignes listées.

## 3. Ce que la commande lit et écrit

```mermaid
flowchart LR
  P[".armadai/project.yaml<br/>(vue effective)"] -->|"docs, flows"| D["armadai docs"]
  S[".armadai/state/claude/*.jsonl<br/>(checkout principal)"] -->|"read_log, runs() par session"| D
  F["docs.dir/**/*.md<br/>(documents, Excludes)"] -->|"en-têtes, titres, run:"| D
  D -->|"write_atomic"| R["docs.dir/runs/&lt;lot&gt;.md"]
  D -->|"write_atomic"| I["docs.dir/INDEX.md"]
  D -.->|"jamais"| X[".armadai/, .git/, team.md,<br/>livrables, manifeste"]
```

## 4. Tâches

Ordre : 1 → 2 → 3 → 4 → 5. Les tâches 2 et 3 sont indépendantes entre elles (même domaine, à enchaîner) ; 4 dépend de 1, 2, 3.

```mermaid
flowchart LR
  T1["1 cli<br/>read_log, utc exposés"] --> T2["2 adapter<br/>fiche, bloc libre, en-tête"]
  T1 --> T4
  T2 --> T3["3 adapter<br/>index, lien sur le chemin"]
  T3 --> T4["4 cli<br/>commande armadai docs"]
  T4 --> T5["5 cli<br/>wiki, CHANGELOG"]
```

### Tâche 1 (cli-specialist) : exposer la lecture des sessions

Fichiers : `crates/armadai/src/flow_status/record.rs`, `flow_status/render.rs`, `cli/flow.rs`.

```rust
// flow_status/record.rs (moved from cli/flow.rs:489, body unchanged)
/// Every event of one session log; a line that does not parse is skipped.
pub fn read_log(path: &Path) -> Vec<FlowEvent>;
// flow_status/render.rs
pub(crate) fn utc(ts: u64, fmt: &str) -> String;     // was private
pub(crate) fn status_word(run: &Run) -> &'static str; // was private
pub(crate) fn cell(text: &str) -> String;             // was private
```

Étapes :
- [ ] Déplacer `read_log` sans changer son corps ; `cli/flow.rs` l'importe ; aucun autre changement.
- [ ] Ouvrir la visibilité des trois aides ; aucun changement de corps.

Tests :

| Test | Mutation |
|---|---|
| `read_log_skips_unreadable_lines` (nouveau, `record.rs`) : un fichier de 3 lignes dont la 2e illisible → 2 événements exacts (ts distincts) | ne plus ignorer une ligne illisible (`?` qui abandonne) : 0 événement |
| tests existants de `flow status`, `flow stats`, `--json` (`tests/flow_status_cli.rs`, `flow_status_json.rs`, `flow_record.rs`, `flow_replay.rs`) passent sans changement | (déplacement pur) |

Commit : `refactor(flow): expose the session log reader to other commands`

### Tâche 2 (adapter-specialist) : la fiche de run, le bloc libre, l'en-tête d'un document

Fichiers : `crates/armadai/src/docs.rs` (lecteur d'en-tête), `crates/armadai/src/compile/run_sheet.rs` (nouveau), `compile/mod.rs` (module).

```rust
// docs.rs
/// The keys armadai docs reads in a document header; unknown keys ignored.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct DocHeader {
    #[serde(rename = "type")] pub doc_type: Option<String>,
    pub kind: Option<String>, pub lot: Option<String>, pub state: Option<String>,
    pub date: Option<String>, pub run: Option<String>, pub generated: Option<String>,
    pub events: Option<u64>,
}
/// The header (split_frontmatter + armadai_model::yaml), or None when it is missing or
/// unreadable; with the body that follows it.
pub fn read_header(text: &str) -> Option<(DocHeader, &str)>;
/// The first `# ` line of the body, else the file name.
pub fn title(text: &str, file_name: &str) -> String;

// compile/run_sheet.rs
pub const FREE_START: &str = "<!-- armadai:free:start -->";
pub const FREE_END: &str = "<!-- armadai:free:end -->";
pub struct SessionRuns { pub id: String, pub first: u64, pub last: u64, pub events: usize, pub runs: Vec<Run> }
pub struct LotRuns { pub lot: String, pub flows: Vec<(String, Vec<(usize /* index in sessions */, Run)>)>, pub events: usize }
/// Runs of every session grouped by lot (as written), plus the number of runs without a lot.
pub fn group_by_lot(sessions: &[SessionRuns]) -> (Vec<LotRuns>, usize);
/// `<lot lowercased>.md`, or None when the lot does not start with a letter or a digit.
pub fn sheet_name(lot: &str) -> Option<String>;
/// `final` when the last run of every flow is finished, else `draft`.
pub fn sheet_state(lot: &LotRuns) -> &'static str;
pub enum Free { New, Kept(String), Moved(String), Damaged }
pub fn free_text(existing: Option<&str>) -> Free;
/// The whole sheet. `docs`: (path relative to docs.dir, run value) of the readable,
/// non-excluded documents; the sheet links those whose run is `<flow>#<lot>`.
pub fn render_sheet(lot: &LotRuns, sessions: &[SessionRuns], free: &str, docs: &[(String, String)]) -> String;
```

- `armadai_model::yaml` : le spécialiste vérifie le nom exact de la fonction de lecture (`from_str`, utilisé par `armadai-model/src/docs.rs:65`) et qu'elle est publique ; sinon il le rend à `lead` (le modèle ne change pas dans ce lot).
- Le lecteur d'en-tête n'impose rien : ce n'est pas `check_doc` ; un en-tête que `check_doc` refuse peut se lire ici (l'index le liste tel qu'il est, `validate` dit l'erreur).

Étapes :
- [ ] `DocHeader`, `read_header`, `title`.
- [ ] `group_by_lot`, `sheet_name`, `sheet_state` (§2.2).
- [ ] `free_text` (table du §2.3).
- [ ] `render_sheet` (§2.3), réutilisant `utc`, `status_word`, `cell` de la tâche 1.

Tests (fixtures de `FlowEvent` construites en mémoire et un `Project` à deux flows ; agents, étapes, lots, `REF`, `ts` distincts) :

| Test | Mutation |
|---|---|
| `a_sheet_golden` : un lot, deux flows, trois runs sur deux sessions, une boucle, un `REF`, une note, un livrable lié → golden `tests/golden/docs/run-sheet.md` (forme du §4.4) | retirer le tableau des transitions ; prendre `sign()` au lieu de `name()` ; oublier le lien `../` |
| `two_sessions_are_never_merged` : le même flow et le même lot dans deux sessions → deux blocs `### Session`, chacun ses étapes | concaténer les événements avant `runs()` (un seul bloc) |
| `an_interrupted_run_makes_the_sheet_draft` ; `the_last_finished_run_makes_it_final` : un run interrompu puis un run fini du même flow → `final` ; l'inverse → `draft` (Q4) | prendre le premier run au lieu du dernier |
| `a_resumed_run_stays_one_block` : reprise du même identifiant d'agent → un bloc | (garde du comportement de `runs()` dans la fiche) |
| `two_runs_of_one_flow_in_one_session` : deuxième titre `, run 2` | numéroter à partir de 1 pour le premier |
| `a_coordinator_step_shows_coordinator` : étape du coordinateur → `| <step> | <lead> | coordinator |  |  |` | filtrer les étapes `Relay` |
| `runs_without_a_lot_are_counted` : 2 runs sans lot → `(.., 2)` et aucun `LotRuns` pour eux | les compter dans un lot vide |
| `events_sum_the_contributing_sessions` : sessions de 7, 11 et 13 événements, le lot dans les deux premières → `events == 18` | sommer toutes les sessions |
| `sheet_name_cases` : `Menu` → `menu.md` ; `v1.2-a` → `v1.2-a.md` ; `-x`, `.x` → `None` | ne pas mettre en minuscules ; accepter un premier `.` |
| `free_text_cases` : une ligne par rangée de la table du §2.3, contenu exact (bloc libre gardé octet pour octet, `Moved` avec ```` ```yaml ```` et le corps entier) | prendre le dernier marqueur au lieu du premier ; perdre l'ancien en-tête ; accepter des marqueurs inversés |
| `a_moved_sheet_is_not_moved_twice` : `Moved(t)` rendu puis relu par `free_text` → `Kept(t)` (critère 4) | ne pas écrire `generated: armadai` |
| `the_sheet_header_passes_check_doc` : `check_doc("docs/team/runs/menu.md", "menu.md", render_sheet(..))` vide | écrire `type: runs` |
| `render_sheet_is_stable` : deux appels égaux ; aucun chiffre de l'année courante hors des `ts` des fixtures | lire l'horloge |
| `read_header_cases` : en-tête complet ; clé inconnue ignorée ; sans `---` → `None` ; YAML illisible → `None` ; `events: 142` → `Some(142)` | `deny_unknown_fields` ; rendre `Some(défaut)` sans en-tête |
| `title_cases` : `# T` après des lignes vides → `T` ; sans titre → nom du fichier ; `## X` n'est pas un titre | accepter `##` |

Tests unitaires dans `compile/run_sheet.rs` et `docs.rs` ; le golden sous `crates/armadai/tests/golden/docs/` (relu ligne à ligne contre le §4.4 par le guardian).

Commit : `feat(docs): render the run sheet of a lot from the recorded runs`

### Tâche 3 (adapter-specialist) : l'index ; le lien sur le chemin, partagé avec `link`

Fichiers : `crates/armadai/src/compile/docs_index.rs` (nouveau), `compile/mod.rs`, `crates/armadai/src/cli/link_docs.rs`.

```rust
// compile/docs_index.rs
pub struct IndexEntry { pub rel: String /* relative to docs.dir */, pub header: DocHeader, pub title: String }
/// The whole INDEX.md (§2.7); entries already filtered (excludes, readable header, not INDEX.md).
pub fn render_index(entries: &[IndexEntry]) -> String;
// cli/link_docs.rs (extracted from conflicts(), link unchanged)
/// The first component of `dir` under `base` that is a symbolic link, relative to `base`.
pub fn symlink_on_the_way(base: &Path, dir: &Path) -> Option<PathBuf>;
```

Étapes :
- [ ] `render_index` (§2.7).
- [ ] Extraire la boucle de `conflicts()` en `symlink_on_the_way` ; `conflicts()` l'appelle ; aucun texte de `link` ne change.

Tests :

| Test | Mutation |
|---|---|
| `an_index_golden` : 2 livrables de `kind` différents, 1 sans `kind`, 1 fiche, `team.md`, un chemin avec espace → golden `tests/golden/docs/index.md` (forme du §4.5) | mettre `(no kind)` en premier ; trier par titre ; oublier les chevrons |
| `an_empty_section_is_not_written` : aucun livrable → pas de `## Deliverables` | écrire les sections vides |
| `entry_parts_cases` : livrable complet `(2026-12-18, lot platform, final)` ; fiche `(lot menu, draft)` ; `team.md` `(final)` | inverser lot et date |
| `another_index_is_not_listed` : un `sub/INDEX.md` `type: index` n'est pas listé | lister tout type |
| `the_index_header_passes_check_doc` | écrire `state: done` |
| `render_index_is_stable` : deux appels égaux, entrées données dans le désordre → même sortie | ne pas trier |
| tests existants de `cli/link_docs.rs` et `tests/link_docs.rs` passent sans changement (critère 1) | (extraction pure) |
| `symlink_on_the_way_cases` (unix) : aucun lien → `None` ; `docs` lien → `Some("docs")` ; `docs/team/runs`, `runs` lien → `Some("docs/team/runs")` | s'arrêter au dernier lien au lieu du premier ; ne regarder que le dernier composant |

Commit : `feat(docs): render the index of the team documents`

### Tâche 4 (cli-specialist) : la commande `armadai docs`

Fichiers : `crates/armadai/src/cli/docs.rs` (nouveau), `cli/mod.rs` (variante, dispatch), `compile/patch.rs` (visibilité de `write_atomic` si le module est privé), `crates/armadai/tests/docs_cmd.rs` (nouveau).

```rust
// cli/mod.rs
/// Write the run sheets and the index of the team documents
Docs {
    /// Write nothing; exit 1 if a file would change
    #[arg(long)] check: bool,
    /// Replace a run sheet even when the local records hold fewer events than it rests on
    #[arg(long)] force: bool,
    /// Write even over an INDEX.md armadai docs did not write, or through a symbolic link
    #[arg(long)] confirm_docs: bool,
},
// cli/docs.rs
pub fn execute(check: bool, force: bool, confirm_docs: bool) -> anyhow::Result<()>;
pub(crate) enum Element { Sheet { lot: String }, Index }
pub(crate) enum Outcome { Write { moved: bool, counts: Option<(usize, usize, usize)> }, UpToDate, Kept(String), NotWritten(String) }
pub(crate) struct Planned { pub element: Element, pub rel: PathBuf /* relative to base */, pub shown: String /* relative to docs.dir */, pub content: Vec<u8>, pub outcome: Outcome }
pub(crate) struct DocsPlan { pub files: Vec<Planned>, pub lot_lines: Vec<String>, pub no_lot: usize, pub unreadable: usize, pub no_recording: bool }
/// Everything decided before any write; questions asked through `ask` (never under check).
pub(crate) fn plan(root: &Path, base: &Path, docs: &Docs, project: &Project, force: bool,
                   consent: link_docs::Consent, ask: &mut dyn FnMut(&str) -> anyhow::Result<bool>) -> anyhow::Result<DocsPlan>;
pub(crate) fn write(plan: &DocsPlan, base: &Path) -> anyhow::Result<()>;
/// The stdout lines (§4.6, §5 of the plan), and the number of differences for --check.
pub(crate) fn lines(plan: &DocsPlan, check: bool) -> (Vec<String>, usize);
```

- Chargement : comme `link` (`load_project`, vue effective, mêmes diagnostics et même texte d'erreur) ; racine des enregistrements par `resolve_project(&cwd)` ; base par `link_docs::base_of`.
- `Consent { confirm: confirm_docs, dry_run: check, interactive: stdin && stderr terminaux }` et `ask` = `dialoguer::Confirm … .default(false)`, mot pour mot de `link.rs:1006-1017`.
- Ordre des lignes : `no recording found…` ; fiches triées par `shown` ; lignes de lot sans fiche triées par lot ; index ; `N documents have no readable header…` ; `N runs have no lot…`. Une ligne de compte n'apparaît que si N > 0.
- Écriture : fiches puis index ; `create_dir_all` de `runs/` après `check_destination` ; `write_atomic`.

Étapes :
- [ ] Variante clap et dispatch ; aide du §4.6 mot pour mot.
- [ ] `plan` (§2.2 à §2.7), `write`, `lines`, `execute` ; codes de sortie du §2.5.
- [ ] Vérifier que `check_destination` accepte un `runs/` encore absent (sinon le rendre à `lead` avec la mesure).

Tests (intégration `tests/docs_cmd.rs`, au binaire, environnement isolé ; fixtures de session écrites comme `Env::log` de `tests/flow_status_cli.rs`) :

| Test | Mutation |
|---|---|
| `without_docs_it_refuses_and_writes_nothing` : sortie 1, stderr exact (§5), aucun fichier créé ; `link` et `validate` d'un projet sans `docs` inchangés (golden existants) (critère 1) | rendre `Ok` sans `docs` |
| `an_invalid_project_exits_1_like_link` : stderr `Error: the project is invalid; nothing was written` | autre texte |
| `it_writes_the_sheet_of_a_marked_lot` : `docs: {}`, une session `[deliver/…#menu]` → `docs/team/runs/menu.md` égal au contenu attendu, ligne `docs: run sheet runs/menu.md: written (2 flows, 3 runs, <N> events)` (critère 2) | compter les lignes du fichier au lieu des événements lus ; oublier un flow |
| `a_second_run_is_up_to_date_and_keeps_the_free_block` : texte ajouté au bloc libre, 2e exécution → `up-to-date` partout si rien d'autre, octets identiques ; bloc libre retrouvé après un nouvel événement (critère 3) | régénérer le bloc libre |
| `a_hand_written_sheet_is_moved_once` (critère 4) | réécrire l'ancien en-tête hors du bloc de code ; ne pas marquer `generated` |
| `the_events_guard` : fiche à `events: 142`, enregistrements de 90 → inchangée, ligne `kept (local records hold 90 events, the sheet rests on 142; --force to replace it)`, sortie 0 ; `--force` → remplacée, bloc libre conservé ; sans enregistrement de ce lot → `kept (no local record of this lot)` (critère 5) | comparer `<=` ; ignorer `--force` ; perdre le bloc libre sous `--force` |
| `force_is_no_consent` : `INDEX.md` étranger + `--force` sans terminal → `not-written` | accepter `force` comme accord |
| `damaged_markers_are_not_written` : retirer chaque marqueur, tour à tour → ligne exacte, fichier inchangé (R4) | écrire quand même |
| `lots_y2_and_Y2_get_no_sheet` : deux lignes `run sheet for lot …: not-written (…)`, aucun `runs/y2.md` (critère 9) | garder le premier lot |
| `runs_without_a_lot_are_reported` : ligne exacte du §4.6 avec le bon nombre | ne pas compter |
| `the_index_is_written_and_stable` : groupé par type puis `kind`, sans exclus ni lui-même, contient la fiche écrite dans la même exécution ; 2e exécution `up-to-date` (critère 6) | construire l'index avant les fiches ; lister `INDEX.md` |
| `excluded_generated_files_are_still_written` : `exclude: [INDEX.md, runs]` → fiche et index écrits, ni l'une ni l'autre listée (Q5) | sauter l'écriture d'un fichier exclu |
| `a_foreign_index_is_not_replaced_without_consent` : sans terminal → ligne `not-written (INDEX.md exists …)`, fichier inchangé ; `--confirm-docs` → remplacé (critère 7) | remplacer sans accord |
| `an_excluded_foreign_index_is_left_alone` : `INDEX.md` à la main + `exclude: [INDEX.md]` → fichier inchangé octet pour octet, aucune ligne `index` sur stdout (sortie comparée en entier), aucune question (`ask` qui panique), même avec `--confirm-docs` ; `--check` → 0 si les fiches sont à jour ; un `INDEX.md` **généré** et exclu est, lui, réécrit (`written`) (Dimitri, 2026-12-21, « Exclu = laissé ») | ignorer l'exclusion pour un index étranger (ligne `not-written`, `--check` sort 1) ; l'appliquer aussi à un index généré (il n'est plus réécrit) ; laisser `--confirm-docs` le remplacer |
| `questions_go_through_ask` (unitaire, `plan` avec un `ask` de test) : texte exact des deux questions du §5, une fois chacune, lien d'abord ; non → `not-written (you answered no)` ; question en erreur → non | demander par fichier ; défaut oui |
| `check_writes_nothing` : `--check` sur un projet sans dossier → aucun fichier ni dossier créé, lignes `would write`, résumé exact sur stderr, sortie 1 ; à jour → 0 (critère 8) | créer `runs/` en `--check` ; sortir 0 sur écart |
| `check_never_asks` : `--check --confirm-docs --force` avec un `ask` qui panique → aucune question, rien d'écrit | poser la question sous `check` |
| `check_without_recordings_judges_the_index_only` : ligne `no recording found…`, fiches présentes non jugées, index jugé (critère 8, Q2) | juger les fiches sans enregistrement |
| `a_symbolic_link_is_not_written_through_without_consent` (unix) : `docs` lien → `not-written` par fichier sans terminal ; `--confirm-docs` → écrit à travers ; une fiche qui est un lien → jamais écrite ; `docs` lien vers `.git/x` ou `.armadai/x` → refus même confirmé (critère 9) | ne pas tester les composants ; appeler `check_destination` avant le contrôle du lien à la destination (le texte « link » apparaîtrait) |
| `generated_files_validate` : `armadai validate` sur le projet après `armadai docs` → 0 erreur (critère 9) | en-tête invalide |
| `a_worktree_reads_the_records_of_its_main_checkout` | lire les sessions depuis le cwd |
| `help_texts` : `armadai docs --help` contient les quatre lignes d'aide exactes du §4.6 | changer un mot |

Commit : `feat(docs): add armadai docs, the run sheets and the index`

### Tâche 5 (cli-specialist) : wiki et CHANGELOG

Fichiers : `docs/wiki/team-docs.md`, `CHANGELOG.md`, et l'index du wiki s'il liste les commandes (le vérifier).

Étapes :
- [ ] `team-docs.md`, en anglais : section « Run sheets and index » : la commande et ses drapeaux, la fiche (en-tête, sections, `Mark`), le bloc libre et la reprise d'une fiche à la main, la garde `events` et `--force`, `INDEX.md` et `--confirm-docs`, `--check` en CI (index seulement sans enregistrement), les lignes du §4.6 ; « Known limits » : enregistrements locaux, Claude Code seulement, deux machines ne se fondent pas (R1, R2), contenu versionné (R6) ; « Adopting an existing folder » : retirer `INDEX.md` et `runs` de `exclude` pour les voir dans l'index (R7), et l'exception : un `INDEX.md` écrit à la main que `exclude` nomme est laissé tel quel, sans ligne, et `--check` ne le compte pas, alors qu'un `INDEX.md` généré s'écrit même exclu (Dimitri, 2026-12-21, « Exclu = laissé (Recommandé) ») ; la phrase d'introduction et « Excluding files » mises à jour (l'exclusion ne joue plus seulement pour `validate`).
- [ ] `CHANGELOG.md`, `Unreleased`, `Changed` (ou la section que la tâche trouve en usage) : `armadai docs` (#636).
- [ ] `rg -i` des noms de l'équipe d'origine (donnés par `lead`) sur le diff : rien.

Tests : aucun test de code ; le guardian relit chaque ligne citée du wiki contre une sortie réelle du binaire (critère 10).

Commit : `docs: describe armadai docs, the run sheets and the index`

## 5. Textes nouveaux (validés par Dimitri le 2026-12-21, « Validés tels quels (Recommandé) »)

Le §4.6 de la spec reste tel quel. Les textes ci-dessous n'y figurent pas ; ils sont validés mot pour mot.

**Questions au terminal** (forme de `link_docs::question`, défaut non ; chemins relatifs à la base, comme au lot 1) :

```
docs/team/INDEX.md exists and was not written by armadai docs. Replace it?
docs/team goes through a symbolic link at docs. Write the run sheets and the index there?
```

**Lignes par fichier** (forme `docs: <élément> <chemin>: <issue> (<raison>)` du §4.6) :

```
docs: index INDEX.md: not-written (you answered no)
docs: run sheet runs/menu.md: not-written (docs/team is reached through a symbolic link at docs; run armadai docs in a terminal to confirm, or use --confirm-docs)
docs: run sheet runs/menu.md: not-written (runs/menu.md is a symbolic link; armadai docs does not write through it)
docs: run sheet for lot -x: not-written (a lot must start with a letter or a digit to name a sheet)
```

Lien sur le dossier `runs/` seul (Dimitri, 2026-12-21, « Bon dossier nommé (Recommandé) ») : raison `(docs/team/runs is reached through a symbolic link at docs/team/runs; run armadai docs in a terminal to confirm, or use --confirm-docs)`, question `docs/team/runs goes through a symbolic link at docs/team/runs. Write the run sheets there?` ; la forme `docs/team … at docs` reste pour un lien sur le chemin de `docs.dir`.

Trois lots ou plus sur une même fiche (Dimitri, 2026-12-21, « Garder (Recommandé) ») : `(runs/y2.md is also the sheet of lot a, b)`.

Les deux refus de `check_destination` qui ne nomment pas `link` sont repris tels quels dans la raison : `(docs/team/runs/menu.md would write into .git/ or .armadai/)`, `(docs/team/INDEX.md resolves outside the project; nothing was written)`.

**Erreur sans `docs`** (stderr, sortie 1, `Error: ` ajouté par `main`) :

```
Error: armadai docs needs a docs block in .armadai/project.yaml (docs: {} turns it on)
```

**Dans la fiche** : `### Session 3f2a9c (…), run 2` pour le 2e run d'un même flow dans une même session.

**Singulier des lignes du §4.6** (forme mécanique) : `1 flow`, `1 run`, `1 event`, `1 document` ; `1 document has no readable header and is not indexed (armadai validate lists them)` ; `1 run has no lot and is left out of the run sheets (start delegations with [flow/step#lot])` ; résumé `docs: 2 files are different or missing (run armadai docs to write them)`.

## 6. Points de revue (guardian, reviewer)

- Aucun événement de deux sessions dans un même appel à `runs()` ; aucune mtime ni horloge dans un fichier écrit.
- Aucun chemin d'écriture hors de `docs.dir` ; `--check` ne crée rien (vérifier le disque, pas seulement le code) ; `--force` n'apparaît dans aucune décision de conflit.
- Contrôle du lien à la destination avant `check_destination` (sinon le texte « link » fuit).
- Bloc libre : aucune exécution ne perd un octet écrit par l'utilisateur (fiche à la main, bloc libre, `INDEX.md` étranger).
- Lignes de sortie : égalité exacte avec le §4.6 et le §5 ; golden relus ligne à ligne.
- `link` : tests et golden existants intacts après l'extraction de `symlink_on_the_way`.

## Questions pour Dimitri

Aucune. Les deux questions de la première version du plan ont été tranchées par Dimitri le 2026-12-21 :

1. `INDEX.md` écrit à la main que `docs.exclude` nomme : « Exclu = laissé (Recommandé) ». Il est laissé tel quel, sans ligne, et `--check` ne le compte pas ; un `INDEX.md` généré s'écrit même exclu. Repris aux §2.4 et §2.6, dans les tests de la tâche 4 et dans le wiki (tâche 5).
2. Textes du §5 : « Validés tels quels (Recommandé) ».
