---
type: deliverable
lot: docs-runs
run: lot#docs-runs
state: final
kind: plan
date: 2026-12-21
---

# Plan du lot `docs-runs` (#640) : index seul, filtre de lots, fermeture, casse des noms, archives, `events` par lot

Spec : [2026-12-21-docs-runs-design.md](../specs/2026-12-21-docs-runs-design.md) (13 critères). Cadre : rendu par `framer` le 2026-12-21 (hors dépôt). Worktree `armadai-docs4`, branche `feature/docs-runs`, tête de départ 3fca821.

## 0. Décisions prises

Dimitri, 2026-12-21 (journalisées), mot pour mot :

- motif `--lot` sans lot : « Code 1, rien écrit (Recommandé) » ; même règle pour `--close` sur un lot inconnu ;
- lots sans fiche sous `--check` : « Ligne à part (Recommandé) » (le compte des fichiers ne change pas, plus une ligne stderr `docs: N lots have no sheet`) ;
- `--close` sur une fiche que la garde `events` retient : « Refus sans --force (Recommandé) » ;
- clé d'en-tête : « counted: lot (Recommandé) ».

Recommandations du cadre adoptées (brief de `lead`) : refus sous `--index-only` et sous `docs.runs: false` par le même `bail!`, code 1, rien écrit ; aucun code de diagnostic nouveau sauf si la mesure montre que l'erreur du chargeur ne nomme pas la clé ; noms de fiche (suffixe `_2`) calculés sur tous les lots, pas sur la seule sélection `--lot`.

Choix du plan (pas de question, sauf §8) :

| Choix | Options | Coût | Retenu |
|---|---|---|---|
| Où vit le calcul des noms | (a) dans `plan` de `cli/docs.rs` ; (b) fonction pure `assign_names` dans `compile/run_sheet.rs` | (b) : une fonction de plus, mais testable sans disque, donc le cas « disque insensible à la casse » se teste partout | (b) |
| Compte `events` | (a) toutes les lignes `mark` du lot, brutes ; (b) seulement les `mark` que `runs()` accepte (flux et étape connus) | (b) exige d'exposer l'état interne de `runs.rs`, que la spec interdit de toucher | (a) |
| `--close` et `--lot` ensemble | (a) union : `--lot a --close b` traite `a` et `b` ; (b) `--close` hors sélection refusé | (b) ajoute un refus et un texte | (a) |
| Motifs pour `--close` | (a) identifiants exacts ; (b) motifs comme `--lot` | (b) : fermer par motif, c'est fermer trop par mégarde | (a) |
| Correspondance des motifs `--lot` | (a) `glob::Pattern` (déjà une dépendance, options d'`Excludes`) ; (b) une fonction maison | (b) : du code de plus pour le même résultat | (a), sensible à la casse |
| `--lot`/`--close` sans aucun enregistrement local | (a) même règle : code 1 (`no lot matches`) ; (b) exception | (b) : une règle de plus ; `--lot` en CI sans enregistrement n'a pas de sens | (a) |
| Lots de `--close` sur une fiche archivée | (a) sans effet, ligne `kept (archived)` ; (b) refus | (b) : un texte d'erreur de plus pour un lot déjà fermé | (a) |

## 1. Vérification de l'hypothèse de la spec (§4.7) : tout run à lot vient d'une ligne `mark` portant ce lot

Lu dans `crates/armadai/src/flow_status/runs.rs` (tête 3fca821) :

- `Run.lot` vaut `None` à la création (`Building::new`, l. 342-350) et n'est posé qu'à un seul endroit : `marked_run_or_open` (l. 770-781, `run.run.lot = lot.clone()`).
- `marked_run_or_open` n'est appelé que par `start_marked` (l. 784-792, marqueur consommé) et `show_unsure` (l. 755-766, marqueurs ambigus). Dans les deux cas le `lot` vient d'un `Mark3`, que seul `note_mark` (l. 682-697) remplit, à partir du champ `lot` d'une ligne `event: mark`.
- `merge_candidates` garde le `lot` du premier membre, mais un run ouvert par un marqueur n'est jamais groupé (son `group` vaut `self.open.len()`, unique) ; un run inféré n'a jamais de lot.

**Conclusion : l'hypothèse tient.** Tout lot qui a au moins un run a au moins une ligne `mark` portant exactement cet identifiant, dans une session lue. Le compte `events` d'un lot présent dans les fiches vaut donc au moins 1. Deux nuances à connaître, sans effet sur la garde :

1. Un run à lot peut avancer sans nouvelle ligne `mark` : une reprise (même `agent_id`) hérite de son marqueur (règle (2) de `runs`), et les `stop` n'ont pas de lot. La fiche change alors sans que `events` monte ; la garde compare par `<`, donc une égalité réécrit, comme aujourd'hui.
2. Une ligne `mark` que `note_mark` ignore (flux ou étape absents du projet) compte quand même. Le compte ne baisse jamais pour autant, ce qui est la seule propriété dont la garde a besoin.

Le risque R4 de la spec (« lot à runs inférés sans `mark` ») n'existe donc pas : un run inféré n'a pas de lot. Le test de la tâche 2 fixe le cas de la reprise (nuance 1) à la place.

Autres mesures faites pour ce plan (lecture du code) :

- R1b : `Docs` porte `#[serde(deny_unknown_fields)]` (`crates/armadai-model/src/types.rs:157-158`). **Un `armadai` rc.19 refuse un `project.yaml` qui contient `docs.runs`.** Le CHANGELOG le dit.
- `DocHeader` (`crates/armadai/src/docs.rs:25-37`) et `check_doc` (`crates/armadai-model/src/docs.rs:18-29`) ignorent les clés inconnues ; pour `type: run`, `check_doc` ne lit que `type` et `state`. `counted` et `closed` ne demandent aucun changement d'`armadai-model`.
- `documents()` parcourt les sous-dossiers : une fiche de `runs/archive/` est déjà lue et indexée ; le balayage des fiches orphelines (`cli/docs.rs:261-291`) ne lit que `runs/` lui-même.
- `frozen/armadai-audit` dépend d'`armadai-core`, qui dépend d'`armadai-model` : la tâche 1 le recompile.
- D3 (code de diagnostic) : non mesurable sans exécution ; la tâche 1 commence par cette mesure.

## 2. Contraintes globales (toutes les tâches)

- Skill `armadai-rules` : barrière complète avant tout commit poussé (fmt, clippy `-D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`), code retour lu, jamais de tube ; `CARGO_TARGET_DIR=<worktree>/target` ; jamais `git stash` ; aucun processus en arrière-plan ; `/usr/bin/grep`, `/bin/ls`.
- Chaque test ajouté ou changé : la mutation nommée dans la tâche est jouée, le rouge vu, le fichier restauré avec `touch`, la sortie rapportée. Assertions à égalité de lignes entières, fixtures à valeurs distinctes deux à deux.
- `crates/armadai` est binaire seul : `--bin armadai` ou `--test docs_cmd`.
- Code, commentaires, messages et commits en anglais ; Conventional Commits, un type par sujet, aucun `Co-Authored-By`. Un seul committer dans le worktree.
- Les textes de sortie sont ceux du §6, mot pour mot, après validation de Dimitri. Les golden se mettent à jour avec `UPDATE_GOLDEN=1`, relus ligne à ligne contre le §6.
- Tout se décide avant la première écriture (`plan`) ; chaque refus est un `bail!` dans `execute` ou un `Err` de `plan`, avant `write` : code 1, rien écrit. Seule exception, qui n'est pas un refus : un lot de `--close` dont la fiche finit `not-written` fait sortir en code 1 après l'écriture des autres fichiers (tâche 8, Q20).
- Aucun nom d'équipe réelle, aucun chemin de machine dans les fixtures ou le wiki.
- Le domaine `cli-specialist` couvre `compile/run_sheet.rs` et `compile/docs_index.rs` : mesuré, leur seul utilisateur est `cli/docs.rs` (aucun adaptateur ne les appelle).

## 3. Diagrammes

### 3.1 La décision pour un lot

```mermaid
flowchart TD
    L[lot des enregistrements] --> S{sélectionné ?<br/>pas de --lot, ou motif qui correspond, ou --close}
    S -- non --> X[aucune ligne]
    S -- oui --> A{fiche dans runs/archive/<br/>dont l'en-tête lot: = ce lot ?}
    A -- oui --> KA[kept archived]
    A -- non --> N{assign_names donne un nom ?}
    N -- non: lot invalide --> NW[not-written + ligne de synthèse<br/>code 1 si ce lot est dans --close]
    N -- oui --> C{fiche fermée avant rendu ?<br/>type: run, et closed: true,<br/>ou final sans generated: armadai}
    C -- oui, sans --force --> KC[kept closed]
    C -- non, ou --force --> P{final à la main prouvé après rendu ?<br/>texte = fiche reconstruite à l'état près,<br/>+ lignes events et counted si rc.19,<br/>et armadai déduirait draft}
    P -- oui, sans --force --> KC
    P -- non, ou --force --> G{garde}
    G -- counted: lot et local < fiche, sans --force --> KG[kept local records hold …]
    G -- rc.19 sans counted, session citée absente, sans --force --> KR[kept rc.19 …]
    G -- rc.19, toutes sessions locales --> WR[written events now count …]
    G -- sinon --> W[written / up-to-date]
```

L'ordre compte : archive, puis nom, puis fermeture lue dans l'en-tête (C), puis preuve du `final` posé à la main (P), puis garde. Une fiche générée n'est « final posé à la main » que si son texte égale la fiche reconstruite à l'état près ; ce test se fait après le rendu, **avant la garde et avant la transition rc.19** (WR) : sans cet ordre, une fiche rc.19 passée `final` à la main tomberait dans WR et serait réécrite en `draft` (rejet de la revue de branche à 85dd480). Pour une fiche rc.19 (sans `counted: lot`), la preuve ignore aussi la ligne `events` de l'en-tête et la ligne `counted: lot` de la fiche reconstruite, seules lignes que rc.19 écrivait autrement (décision de Dimitri du 2026-12-22, « Preuve adaptée ») ; pour une fiche `counted: lot`, la ligne `events` reste comparée (un `mark` de plus est une activité du lot). Sous `--close`, la fiche reconstruite porte `closed: true` et n'égale donc jamais la fiche : P ne garde rien. `--force` lève la fermeture et la garde, jamais l'archive. Sous `--close <lot>`, une issue `kept` de la garde (KG ou KR) devient un refus de toute la commande (code 1, rien écrit) ; une issue `not-written` (NW, lien symbolique sans accord, marqueurs du bloc libre abîmés, destination refusée) n'est pas un refus : les autres fichiers s'écrivent, la ligne `not-written` reste, et la commande sort en code 1 (décision de Dimitri du 2026-12-22, « Code 1 ») ; sinon la fiche s'écrit `closed`.

### 3.2 Les noms de fiche (fonction pure `assign_names`)

```mermaid
flowchart LR
    E[fichiers de runs/<br/>nom + lot de l'en-tête] --> O[1. propriétaires :<br/>fichier type: run, en-tête lot: exact → ce fichier]
    O --> T[pris = noms en minuscules<br/>de tout fichier type: run qui a un lot:]
    T --> R[2. autres lots, ordre des octets :<br/>lot.md, sinon lot_2.md, _3…<br/>comparés en minuscules]
    R --> M[map lot → nom, ou invalide]
```

Seul un fichier `type: run` possède un lot ou réserve un nom (mesuré après la tâche 4 : un document à la main portant `lot:` était pris pour la fiche). La comparaison se fait toujours sur le nom en minuscules : sur un disque insensible à la casse comme sensible, deux lots n'ont jamais deux noms qui désignent un même fichier. Le calcul porte sur tous les lots des enregistrements, avant le filtre `--lot`.

## 4. Interfaces nouvelles

`crates/armadai-model/src/types.rs` :

```rust
pub struct Docs {
    // dir, exclude: unchanged
    /// Run sheets on or off; absent means on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runs: Option<bool>,
}
impl Docs { pub fn runs(&self) -> bool { self.runs.unwrap_or(true) } }
```

`crates/armadai/src/docs.rs`, `DocHeader` gagne :

```rust
pub counted: Option<String>, // "lot" on sheets of this version
pub closed: Option<bool>,
```

`crates/armadai/src/compile/run_sheet.rs` :

```rust
pub struct SessionRuns {
    pub id: String, pub first: u64, pub last: u64,
    /// `mark` lines per lot (exact id), the only lines tied to a lot.
    pub lot_marks: BTreeMap<String, usize>,   // replaces `events: usize`
    pub runs: Vec<Run>,
}
// LotRuns.events: sum of lot_marks[lot] over every session (contributing or not)

/// The sheet name of each lot (Err: the lot cannot name a sheet).
/// `existing`: (file name in runs/, `lot:` of its header when readable).
pub fn assign_names(lots: &[&str], existing: &[(String, Option<String>)])
    -> BTreeMap<String, Result<String, ()>>;

/// The 6-character session ids a sheet cites, outside its free block.
pub fn cited_sessions(text: &str) -> Vec<String>;

pub fn render_sheet(lot: &LotRuns, sessions: &[SessionRuns], free: &str,
                    docs: &[(String, String)], closed: bool) -> String;
```

En-tête rendu, dans cet ordre : `type`, `lot`, `state` (`final` si `closed`), `generated`, `events`, `counted: lot`, puis `closed: true` seulement si fermée. `sheet_name` disparaît (remplacée par `assign_names`).

`crates/armadai/src/cli/docs.rs` :

```rust
// As built (tasks 5 and 6; clippy refused `plan` at 8 arguments, so `force` moved into `Select`):
pub(crate) struct Select {
    pub index_only: bool,          // --index-only or docs.runs: false
    pub lots: Vec<String>,         // --lot patterns
    pub force: bool,               // --force
    pub close: Vec<String>,        // --close ids
}
pub(crate) fn plan(root, base, docs, project, select: &Select, consent, ask)
    -> anyhow::Result<DocsPlan>;   // Err = refusal (no match, close refused)
pub fn execute(check: bool, force: bool, confirm_docs: bool, index_only: bool,
               lot: Vec<String>, close: Vec<String>) -> anyhow::Result<()>;
```

`DocsPlan` gagne `archived` (rien : les fiches archivées sont des `Planned` à `Kept`) et `sheetless: usize` (lots sans fiche, pour la ligne de synthèse et `--check`).

`crates/armadai/src/compile/docs_index.rs` : `render_index` range les entrées `type: run` dont le chemin commence par `runs/archive/` sous `## Archived runs`, entre `## Runs` et `## Team`.

## 5. Tâches

### Tâche 1 (`schema-specialist`) : `docs.runs` dans le modèle

Fichiers : `crates/armadai-model/src/types.rs`, `crates/armadai-model/tests/check.rs` (ou le test de chargement le plus proche), `crates/armadai-model/src/pack.rs` (test seulement), `schemas/v1/project.schema.json` (régénéré), `docs/wiki/project-format.md`.

- [ ] Mesurer d'abord (D3) : un projet `docs: {runs: "no"}` sur la branche, `armadai validate` ; rapporter la sortie exacte. Si le message nomme `runs` (ou `docs.runs`), aucun code nouveau. S'il ne la nomme pas : s'arrêter et rendre la sortie à `lead` (question pour Dimitri : `invalid-docs-runs`), sans l'inventer. Mesuré : `error[invalid-yaml]: invalid boolean` avec ligne et colonne ; Dimitri garde ce message, aucun code nouveau (2026-12-21).
- [ ] Ajouter `runs: Option<bool>` et `Docs::runs()` (§4).
- [ ] Régénérer `schemas/v1/` (`cargo run -p armadai-model --example gen_schemas`), relancer `committed_schemas_are_up_to_date`.
- [ ] `project-format.md` : clé `runs` dans l'exemple (l. 61-63) et le paragraphe (l. 111-118) : « `runs: false` writes the index only; absent or `true`, run sheets too. armadai 1.0.0-rc.19 and older refuse the key. »
- [ ] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.

Tests et mutations :

| Test | Vérifie | Mutation qui doit le faire rougir |
|---|---|---|
| `docs_runs_reads_back` (modèle) | `runs: false` → `Some(false)`, absent → `None` et `runs()` vrai, écriture canonique sans la clé quand absente | `unwrap_or(true)` → `unwrap_or(false)` ; retirer `skip_serializing_if` |
| `docs_runs_must_be_a_boolean` | `runs: "no"` refusé, ligne du message complète égale à la sortie mesurée | changer le type en `Option<String>` |
| `the_project_replaces_the_pack_docs` (étendu) | `docs.runs` du projet remplace celui du pack, avec le reste du bloc | dans `replace_docs`, garder le `runs` du pack |

Commit : `feat(model): add docs.runs to write the index without run sheets (#640)`.

### Tâche 2 (`cli-specialist`) : `events` compte les `mark` du lot, `counted: lot`, transition des fiches rc.19

Fichiers : `crates/armadai/src/compile/run_sheet.rs`, `crates/armadai/src/docs.rs` (`DocHeader.counted`, test `read_header_cases` l. 295-316 dont le littéral l. 302), `crates/armadai/src/cli/docs.rs` (construction de `SessionRuns`, garde), `crates/armadai/tests/docs_cmd.rs`, `crates/armadai/tests/golden/docs/run-sheet.md`.

- [ ] `SessionRuns.lot_marks` remplace `events` ; `plan` compte les lignes `EventKind::Mark` par `lot` (exact) dans chaque journal ; `group_by_lot` somme `lot_marks[lot]` sur **toutes** les sessions.
- [ ] `render_sheet` écrit `counted: lot` après `events`.
- [ ] Garde, fiche `generated: armadai` existante :
  - avec `counted: lot` : inchangée (`events` local < `events` de la fiche ⇒ `kept`, sauf `--force`) ;
  - sans `counted` (rc.19) : `cited_sessions` de la fiche ⊆ préfixes de 6 caractères des sessions locales ⇒ `Write("events now count the lot's own events")` ; sinon `Kept` (texte §6, ligne 5), sauf `--force`.
- [ ] `cited_sessions` ne lit que le texte hors du bloc libre (lignes `### Session xxxxxx` après `FREE_END`).
- [ ] Mettre à jour les nombres d'`events` des tests de `docs_cmd.rs` (fixture `menu()`, l. 143-184 ; tests l. 262, 279, 340, 368) : la nouvelle valeur est le nombre de lignes `mark` du lot dans la fixture, compté à la main et écrit en commentaire.

Tests et mutations :

| Test | Vérifie | Mutation |
|---|---|---|
| `events_count_the_marks_of_the_lot` (remplace `events_sum_the_contributing_sessions`) | une session de 100 lignes dont 3 `mark` de `a` et 2 de `b` : `events` 3 et 2 (critère 12) | sommer les lignes de session ; compter tous les `mark` sans filtrer le lot |
| `marks_of_a_lot_count_in_every_session` | un `mark` de `a` dans une session sans run de `a` compte | ne sommer que les sessions qui contribuent |
| `an_equal_events_count_still_rewrites_the_sheet` | un run à lot avance sans nouveau `mark` (un `start` sur un id connu crée un 4e run qui hérite du lot, pas une reprise : mesuré à la tâche 2), `events` égal, la fiche est réécrite (pas `kept`) | garde en `<=` |
| `cited_sessions_skip_the_free_block` | un `### Session zzzzzz` écrit dans le bloc libre n'est pas cité | lire tout le texte |
| `an_rc19_sheet_is_replaced_once` (`docs_cmd`) | fiche sans `counted`, `events: 12568`, sessions toutes locales : ligne `written (events now count the lot's own events)`, bloc libre gardé, en-tête avec `counted: lot` ; seconde exécution `up-to-date` (critère 13) | appliquer la garde aux fiches sans `counted` |
| `an_rc19_sheet_from_another_machine_is_kept` (`docs_cmd`) | une session citée absente : ligne `kept (sheet written by rc.19 …)`, octets inchangés ; `--force` la remplace | ignorer la condition des sessions citées |
| `a_sheet_golden` (golden mis à jour) | en-tête : `events` des `mark`, ligne `counted: lot` | retirer `counted` du rendu |

Commit : `fix(docs): count the mark lines of the lot in a run sheet's events (#640)`.

### Tâche 3 (`cli-specialist`) : noms de fiche qui gardent la casse, synthèse des lots sans fiche

Fichiers : `crates/armadai/src/compile/run_sheet.rs` (`assign_names`, retrait de `sheet_name` et de son test), `crates/armadai/src/cli/docs.rs` (lecture de `runs/` : nom + `lot:` de l'en-tête, comme le balayage orphelin l. 261-291 ; retrait de la ligne `is also the sheet of` ; `known` du balayage orphelin = noms assignés, comparés en minuscules ; `sheetless` ; ligne de synthèse ; ligne stderr de `--check`), `crates/armadai/tests/docs_cmd.rs`.

- [ ] `assign_names` selon §3.2 ; un second fichier qui revendique le même lot est laissé tel quel, ligne `kept (lot … already has its sheet …)` (§6, ligne 6).
- [ ] Ligne de synthèse après l'index et avant les comptes ; `--check` : code 1 dès que `sheetless > 0`, ligne stderr à part, le compte « N files » inchangé.

Tests et mutations :

| Test | Vérifie | Mutation |
|---|---|---|
| `names_keep_the_case_and_suffix_collisions` (pur) | `Y2`,`y2` → `Y2.md`, `y2_2.md` ; `Y2`,`y2`,`y2_2`… impossible (`_` hors alphabet) ; ordre des octets | comparer sans minuscules ; trier autrement |
| `an_existing_sheet_keeps_its_name` (pur, critère 6) | `runs/y2.md` avec `lot: Y2` reste le nom de `Y2` | retirer l'étape 1 (propriétaires) |
| `a_name_taken_by_another_lot_in_another_case` (pur, R3) | fichier `y2.md` à `lot: y2`, lots `Y2` seul : `Y2` reçoit `Y2_2.md` | ne prendre que les noms exacts comme pris |
| `two_lots_in_two_cases_get_two_sheets` (`docs_cmd`, critère 5) | deux fichiers écrits, aucune ligne `not-written` | — (bout à bout ; la mutation de casse du test pur doit aussi le rougir sur macOS) |
| `lots_that_cannot_name_a_sheet_get_none` (changé, critère 8) | ligne par lot inchangée, ligne de synthèse, `--check` code 1 avec stderr exact | ne pas compter `sheetless` dans le code de sortie |
| `names_do_not_depend_on_the_selection` | déplacé à la tâche 5 (`--lot` n'existe pas avant elle) | — |
| `one_lot_without_a_sheet_is_counted_in_the_singular` (ajouté à la revue) | un seul lot sans fiche : lignes stdout et stderr entières au singulier | pluriel pour 1 |
| `a_file_that_is_not_a_run_sheet_does_not_own_a_lot` (ajouté à la revue) | un document `type: deliverable` portant `lot: a` ne devient pas la fiche de `a`, octets inchangés | retirer le filtre `type: run` |

Note : le comportement « disque insensible à la casse » est garanti par la fonction pure (aucune décision ne lit le système de fichiers pour comparer des noms) ; un test bout à bout ne peut pas simuler l'autre système de fichiers sur la CI Linux.

Commit : `feat(docs): keep the case of the lot in run sheet names (#640)`.

### Tâche 4 (`cli-specialist`) : `runs/archive/`

Fichiers : `crates/armadai/src/cli/docs.rs`, `crates/armadai/src/compile/docs_index.rs`, `crates/armadai/tests/golden/docs/index.md` (seulement si la fixture du golden gagne une archive ; sinon inchangé), `crates/armadai/tests/docs_cmd.rs`.

- [ ] Fiches archivées : fichiers de `runs/archive/` (un niveau, lus directement, `type: run`, `lot:` lisible), retrouvés par l'en-tête `lot:` comparé exactement à l'identifiant du lot (le nom du fichier ne compte pas). Une fiche de `runs/` dont le lot est archivé reçoit la ligne 6 du §6 nommant l'archive (`kept (lot menu already has its sheet runs/archive/MENU.md)`). Un lot qui en a une : `Planned` à `Kept("archived")`, `shown` = `runs/archive/<nom>` ; aucun nom dans `runs/` ; ni `--force` ni `--close` n'y touchent.
- [ ] `render_index` : section `## Archived runs` (§4).

Tests et mutations :

| Test | Vérifie | Mutation |
|---|---|---|
| `an_archived_sheet_is_kept_and_listed` (`docs_cmd`, critère 7) | pas de `runs/x1.md`, ligne `kept (archived)`, index : une ligne sous `## Archived runs`, aucune sous `## Runs` pour `x1` | ignorer `archive/` dans la recherche ; ranger l'archive sous `## Runs` |
| `force_leaves_an_archived_sheet_alone` | `--force` : octets inchangés | laisser `--force` lever l'archive |
| `an_index_with_archived_runs` (`docs_index`, golden ou lignes exactes) | ordre `Runs`, `Archived runs`, `Team` | inverser l'ordre |
| `only_the_lot_written_in_the_header_is_archived` (ajouté à la revue) | `Y2` et `y2` enregistrés, seul `Y2` archivé : `kept (archived)` une fois, `runs/y2.md` écrit avec `lot: y2` | `to_lowercase` dans la recherche dans l'archive |
| `a_sheet_of_an_archived_lot_in_runs_names_the_archive` (ajouté à la revue) | fiche de `runs/` d'un lot archivé : ligne entière nommant l'archive | ligne de l'orphelin sans l'archive |

Commit : `feat(docs): keep and list the run sheets under runs/archive (#640)`.

### Tâche 5 (`cli-specialist`) : `--index-only`, `docs.runs: false`, `--lot` (dépend de la tâche 1)

Fichiers : `crates/armadai/src/cli/mod.rs` (l. 321-332 et 604-608), `crates/armadai/src/cli/docs.rs`, `crates/armadai/tests/docs_cmd.rs` (dont `help_texts`, l. 930).

- [ ] Options clap §6 (aide) ; arguments passés un à un à `execute` (pas de `DocsArgs`, forme construite) ; `index_only = flag || !docs.runs()`.
- [ ] Sous `index_only` : `--lot`, `--close`, `--force` passés ⇒ `bail!` (§6, lignes 9-10) avant toute lecture. Sinon `plan` ne lit aucun enregistrement : ni ligne `no recording`, ni comptes de runs, ni balayage orphelin ; l'index liste le disque.
- [ ] `--lot` : motifs compilés avec les options d'`Excludes` ; un motif qui ne correspond à aucun lot ⇒ `Err` (§6, ligne 11) ; lots hors sélection : aucune ligne, aucun fichier touché, pas dans le balayage orphelin ; `sheetless` ne compte que la sélection.

Tests et mutations :

| Test | Vérifie | Mutation |
|---|---|---|
| `index_only_writes_the_index_alone` (critère 1) | aucune fiche, aucune ligne `run sheet`/`no recording`, index écrit ; `--check` 0 puis 1 | ne pas sauter les fiches |
| `index_only_and_docs_runs_false_agree` (R1, critère 11) | mêmes lignes, mêmes fichiers, ligne par ligne ; `runs: true` = sans clé | lire `docs.runs` sans l'appliquer |
| `index_only_refuses_lot_and_force` (étendu à `--close` par la tâche 6) | stderr exact (deux causes), code 1, arbre de fichiers identique avant/après | retirer le `bail!` |
| `lot_selects_and_leaves_the_rest` (critère 2) | `--lot a --lot b` : fiches `a`, `b`, index ; fiche `c` octets inchangés, aucune ligne | ignorer la sélection |
| `lot_patterns_are_whole` (critère 3, §4.6) | `--lot v1f` ne prend pas `v1f-t6`, `--lot 'v1f*'` les prend | matcher un préfixe |
| `a_pattern_without_a_lot_writes_nothing` | stderr exact, code 1, rien écrit, même avec un autre motif qui correspond | ne refuser que si aucun motif ne correspond |
| `help_texts` (étendu) | textes d'aide §6 | — (golden de l'aide) |
| `names_do_not_depend_on_the_selection` (venu de la tâche 3) | `--lot y2` écrit `y2_2.md`, comme l'exécution complète | calculer les noms sur la seule sélection |
| `index_only_leaves_the_written_sheets_alone` (ajouté à la revue) | fiches commitées, enregistrements présents mais non lus : `--index-only` n'affiche que `docs: index INDEX.md: up-to-date` | balayage orphelin lancé sous index seul |
| `a_selection_leaves_out_the_orphans_of_other_lots` (ajouté à la revue) | `--lot a` : ni l'orphelin `z`, ni une fiche sans `lot:` dans la sortie | retirer le filtre de sélection du balayage ; `is_none_or` → `is_some_and` |
| `a_malformed_lot_pattern_is_refused` (ajouté à la revue, §6 ligne 11b) | stderr entier, code 1, rien écrit | changer le texte |

Commit : `feat(docs): add --index-only, --lot and docs.runs (#640)`.

### Tâche 6 (`cli-specialist`) : `--close` et les fiches fermées

Fichiers : `crates/armadai/src/cli/mod.rs`, `crates/armadai/src/cli/docs.rs`, `crates/armadai/src/compile/run_sheet.rs` (`render_sheet(.., closed)`), `crates/armadai/src/docs.rs` (`DocHeader.closed`), `crates/armadai/tests/docs_cmd.rs`.

- [ ] `--close <lot>` (exact, répétable) ; lot absent des enregistrements ⇒ `Err` (§6, ligne 12).
- [ ] Fiche existante `closed: true` (écrite par `--close` ou à la main), ou `state: final` posé à la main (décisions de Dimitri du 2026-12-21 et 2026-12-22). « À la main » : la fiche n'a pas `generated: armadai`, ou elle l'a et son texte est exactement la fiche qu'armadai reconstruit des enregistrements locaux, à l'état près (armadai écrirait `draft`, elle dit `final`) ; seul un fichier `type: run` est gardé comme fermé ; sous `--close` ou `--force` la fiche est réécrite (« Garder si la main est prouvée », preuve par texte identique adoptée sous mandat ; un livrable ajouté qui cite un run du lot compte comme une activité, décision de Dimitri du 2026-12-22). Une telle fiche est gardée : `Kept("closed")`. Un `final` qu'armadai a déduit, ou une fiche dont le lot a repris (plus d'`events`), reste mis à jour normalement ; `--force` la reconstruit, ouverte sans `--close`, fermée avec (§8, Q13). Le cas d'une fiche rc.19 passée `final` à la main est à la tâche 8.
- [ ] `--close` : la fiche s'écrit avec `state: final`, `closed: true`, ligne `written (closed)` ; si la garde la retiendrait (tâche 2 : `counted` et local < fiche, ou rc.19 à session absente) et sans `--force` ⇒ `Err` (§6, lignes 13-14), rien écrit. Lot archivé : `kept (archived)`, sans erreur.
- [ ] `validate` : 0 erreur sur une fiche fermée (critère 10).

Tests et mutations :

| Test | Vérifie | Mutation |
|---|---|---|
| `close_writes_a_final_closed_sheet` (critère 4) | en-tête exact (`state: final`, `counted: lot`, `closed: true`), ligne `written (closed)` | ne pas forcer `final` |
| `a_closed_sheet_is_kept` | exécution suivante avec un run en cours : `kept (closed)`, octets inchangés ; fiche fermée à la main idem ; fiche `state: final` sans `closed` idem | retirer `closed` de la décision |
| `force_rebuilds_a_closed_sheet` | `--force` réécrit ; sans `--close`, plus de `closed` | `--force` sans effet sur `closed` |
| `close_refuses_a_guarded_sheet` | fiche `counted: lot` à `events` plus grand : stderr exact, code 1, rien écrit ; `--force --close` écrit | laisser `--close` passer la garde |
| `close_an_unknown_lot_writes_nothing` | stderr exact, code 1, arbre inchangé | ignorer les lots inconnus |
| `generated_files_validate` (étendu) | fiches fermée et `counted` : `armadai validate` rend 0 | — |
| `a_final_set_by_hand_on_a_generated_sheet_is_kept` (ajouté à la revue) | fiche générée passée `final` à la main, enregistrements inchangés : `kept (closed)`, octets intacts ; `--check` 0 ; `--force` rouvre ; `--close` écrit | règle désactivée ; sans `!select.force` |
| `a_hand_set_final_is_updated_when_the_lot_resumes` (ajouté à la revue) | le lot reprend : réécrite en `draft` | comparaison remplacée par « toujours vrai » |
| `an_inferred_final_is_updated_when_only_a_stop_goes_missing` (ajouté à la revue) | un `stop` disparu, mêmes `events` : réécrite | règle « events égaux » |
| `a_file_that_is_not_a_run_sheet_is_not_kept_as_closed` (ajouté à la revue) | un fichier non `type: run` n'est pas gardé comme fermé | retirer la condition `type: run` |
| `a_hand_set_final_is_updated_when_a_deliverable_of_the_lot_is_added` (ajouté à la revue, Q18) | plan citant `run: deliver#menu` ajouté, `events` inchangés : réécrite en `draft`, le plan listé | règle « events égaux » |
| `an_armadai_made_final_sheet_is_updated` (étendu à la revue) | rien n'a bougé : `up-to-date` | retirer `sheet_state(lot) == "draft"` et le test `state: draft` de `final_set_by_hand` (depuis T8, l’un seul est un mutant équivalent, mesuré) |

Commit : `feat(docs): close a lot with --close (#640)`.

### Tâche 7 (`cli-specialist`) : wiki et CHANGELOG

Fichiers : `docs/wiki/team-docs.md` (commandes l. 64-69, nom l. 85, `events` l. 121-124, garde l. 153-171, index l. 173, `--check` l. 221, limites l. 243-253), `CHANGELOG.md`.

- [ ] Wiki (anglais) : options `--index-only`, `--lot`, `--close`, clé `docs.runs`, noms à casse gardée et suffixe `_2`, `runs/archive/` et `Archived runs`, `closed: true`, `events` = lignes `mark` du lot et `counted: lot`, remplacement unique des fiches rc.19, ligne de synthèse et `--check`. Retirer « The name is the lot in lower case » et la limite « The guard compares counts … sessions » si elle ne tient plus (elle tient encore : compter n'est pas comparer le contenu ; la reformuler).
- [ ] `CHANGELOG.md`, `## Unreleased` / `### Changed`, une entrée (#640) : les options, la clé (refusée par rc.19 et antérieurs), `events` par lot, fiches rc.19 remplacées une fois, casse gardée, archives, synthèse et `--check` qui sort 1 pour un lot sans fiche.

Pas de test ; le `guardian` relit contre le §6. Commit : `docs: describe armadai docs selection, closing and archives (#640)`.

### Tâche 8 (`cli-specialist`) : `final` à la main sur une fiche rc.19 (Q19), `--close` qui n'écrit pas sort en 1 (Q20), commentaires et wiki (revue de branche du 2026-12-22, tête 85dd480)

Origine : rejet de la revue de branche, ligne 1 (« Une fiche écrite par rc.19 puis passée `state: final` à la main est réécrite en `draft`, avec pour seule ligne `written (events now count the lot's own events)` … la preuve par texte identique ne peut jamais réussir sur une fiche rc.19 ») et points non bloquants (commentaires périmés, phrase des limites du wiki) ; décisions de Dimitri du 2026-12-22, Q19 « Preuve adaptée » et Q20 « Code 1 ». Les tâches 1 à 7 restent approuvées ; seule la tâche 8 est à faire.

Fichiers : `crates/armadai/src/compile/run_sheet.rs` (fonction pure nouvelle), `crates/armadai/src/cli/docs.rs` (bras de la preuve, l. 391-401 à 85dd480 ; compte des fermetures non écrites ; `execute` ; commentaires l. 5-8, l. 123 et l. 334-336), `crates/armadai/src/docs.rs` (commentaire de `DocHeader.closed`), `crates/armadai/tests/docs_cmd.rs`, `docs/wiki/team-docs.md` (section « Closing a lot », l. 140-163 ; limites, l. 402-407), `CHANGELOG.md` (entrée #640).

Interface nouvelle, `compile/run_sheet.rs` :

```rust
/// Whether `sheet` is `rebuilt` but for `state: final` where `rebuilt` says `state: draft`.
/// `rc19`: the sheet has no `counted: lot`; the `events:` line of both headers and the
/// `counted: lot` line of `rebuilt` are then left out of the comparison. Header lines only:
/// a line of the body or of the free block is always compared.
pub fn final_set_by_hand(sheet: &str, rebuilt: &str, rc19: bool) -> bool;
```

Choix : où mettre la comparaison.

| Option | Coût | Retenu |
|---|---|---|
| (a) fonction pure dans `run_sheet.rs`, appelée par le bras de `plan` | une fonction ; testable sans disque, dont le cas « ligne `events:` dans le corps » | (a) |
| (b) deux `replacen` de plus en ligne dans `plan` | rien de nouveau, mais un `replacen` sur `events:` peut toucher une ligne du corps ou du bloc libre ; non testable seul | non |

Étapes :

- [ ] Mesurer d'abord : `git show v1.0.0-rc.19:crates/armadai/tests/golden/docs/run-sheet.md` contre le golden de la branche ; rapporter le diff. Attendu (mesure de la revue, à confirmer) : seules la valeur d'`events` et la ligne `counted: lot` diffèrent. Si une autre ligne diffère, s'arrêter et rendre le diff à `lead` (la preuve de Q19 ne suffirait pas).
- [ ] `final_set_by_hand` : découper l'en-tête (entre le premier `---` et le suivant) ; dans l'en-tête de `rebuilt`, `state: draft` devient `state: final` ; si `rc19`, retirer des deux en-têtes la ligne qui commence par `events: ` et, de `rebuilt`, la ligne `counted: lot` ; comparer en-têtes puis corps, octet pour octet.
- [ ] Dans `plan`, le bras de la preuve (avant tous les autres bras du `match`, donc avant le bras `rc19`) devient `!select.force && final_set_by_hand(t, &planned.content, rc19) && sheet_state(lot) == "draft"` → `Kept("closed")`. Rien d'autre ne change dans l'ordre des bras. Sous `--close`, `planned.content` porte `closed: true` : la preuve échoue, comme aujourd'hui.
- [ ] Q20 : un lot de `--close` dont l'issue est `NotWritten` (lot sans nom de fiche, compté dans `sheetless`, ou `NotWritten` d'une fiche : lien symbolique, marqueurs abîmés, destination refusée) est compté dans `DocsPlan.unclosed: usize` une fois toutes les issues fixées. Dans `execute`, après `write` et l'impression des lignes : `unclosed > 0` ⇒ `flush` puis `std::process::exit(1)`, comme `--check` (aucune ligne `Error:`). Sous `--check` le code reste 1 par les règles existantes.
- [ ] Aucune ligne de sortie nouvelle (§6) : la ligne `not-written (…)` et la ligne de synthèse disent déjà pourquoi la fiche manque.
- [ ] Commentaires (anglais) : `cli/docs.rs` l. 5-8, « `--force` lifts the `events` guard of a run sheet and the keep of a closed one, and appears in no conflict decision » ; `Select.force`, « `--force`: lifts the `events` guard and the keep of a closed run sheet » ; `DocHeader.closed`, « `true` on a sheet `armadai docs --close` wrote, or set by hand: the sheet is kept as it is » ; le commentaire l. 334-336 et celui du bras de la preuve nomment le cas rc.19.
- [ ] Wiki, section « Closing a lot », après « … or a deliverable that names a run of the lot was added): such a sheet is updated normally. » : « A sheet written by armadai 1.0.0-rc.19 (it has no `counted: lot` line) whose `state` you set to `final` is recognised the same way, its `events` line aside; it is replaced as described in the rc.19 transition below once the lot moves on. » Et, après le paragraphe sur la garde : « When a lot named by `--close` gets no sheet (`not-written`: the lot cannot name a sheet, a symbolic link without `--confirm-docs`, damaged free-block markers), the other files are written and the command exits 1. »
- [ ] Wiki, limites l. 405-407 : remplacer « The guard compares counts, not content: a machine whose recordings hold more marks of the lot, but for other runs, replaces a sheet that held fewer. » par « The guard compares counts, not content: a machine whose recordings hold at least as many marks of the lot, but for other runs, replaces the sheet, and the runs that only the replaced sheet described are no longer in it. »
- [ ] `CHANGELOG.md` : l'entrée #640 de `Unreleased` / `Changed` dit en une demi-phrase que `--close` sort en 1 quand la fiche ne peut pas s'écrire ; rien d'autre (la garde des `final` à la main y est déjà, à vérifier).

Tests et mutations :

| Test | Vérifie | Mutation qui doit le faire rougir |
|---|---|---|
| `final_set_by_hand_cases` (pur, `run_sheet.rs`) | valeurs distinctes deux à deux : fiche `counted`, état seul différent → vrai ; fiche `counted`, `events: 4` contre `events: 5` → faux ; `rc19`, `events: 12568` sans `counted` contre `events: 4` + `counted: lot` → vrai ; `rc19`, une ligne du corps différente → faux ; `rc19`, une ligne `events: 9` dans le bloc libre de la fiche et `events: 7` dans celui de la reconstruite → faux ; `state: final` des deux côtés (armadai déduirait `final`) → faux | ignorer `events` aussi hors `rc19` ; retirer les lignes `events:` dans tout le texte et pas seulement l'en-tête ; ne pas retirer `counted: lot` ; comparer l'en-tête seul |
| `a_hand_set_final_on_an_rc19_sheet_is_kept` (`docs_cmd`, bout à bout, Q19, critères 4 et 13) | fiche existante au format rc.19 : de préférence le golden de rc.19 tel quel (mesure ci-dessus) si sa fixture d'enregistrements est encore celle de la branche, sinon la fiche écrite par la branche dont on retire `counted: lot`, avec `events: 12568` ; `state: final` posé ; ligne exacte `docs: run sheet runs/menu.md: kept (closed)`, octets inchangés ; `--check` rend 0 ; `--force` réécrit avec `written (events now count the lot's own events)` et `state: draft` | appeler la preuve avec `rc19 = false` (la ligne devient `written (events now count …)`) ; placer le bras `rc19` avant celui de la preuve |
| `a_hand_set_final_on_an_rc19_sheet_is_updated_when_the_lot_resumes` (`docs_cmd`) | même fiche, puis un run de plus du lot dans les enregistrements : `written (events now count the lot's own events)`, `state: draft`, `counted: lot` | preuve toujours vraie pour `rc19` |
| `a_counted_sheet_with_one_more_mark_is_updated` (`docs_cmd`) | fiche `counted: lot` passée `final` à la main, puis une ligne `mark` du lot que `note_mark` ignore (flux absent du projet : `events` +1, runs inchangés, à vérifier par la sortie) : réécrite en `draft` | la ligne `events:` de l’en-tête ignorée pour toute fiche (filtre `events` appliqué hors `rc19`) ; forcer `rc19` à vrai ne suffit pas, la ligne `counted: lot` fait déjà échouer la preuve (mesuré) |
| `close_on_a_lot_that_cannot_name_a_sheet_exits_1` (`docs_cmd`, Q20) | lots `menu` et un lot qui ne peut pas nommer de fiche (même forme que `lots_that_cannot_name_a_sheet_get_none`), `--close` sur ce dernier, sans `--check` : stdout entier (ligne `not-written`, fiche de `menu` écrite, index, synthèse), code 1, fiche de `menu` sur disque ; la même commande sans `--close` rend 0 | retirer le test `unclosed > 0` dans `execute` ; compter tout lot sans fiche (pas seulement ceux de `--close`) |
| `close_through_a_symbolic_link_exits_1` (`docs_cmd`, Q20) | `runs/menu.md` lien symbolique, `--close menu` sans `--confirm-docs`, sans terminal : ligne `not-written` existante inchangée, code 1 | ne compter que `sheetless` dans `unclosed` |

Commits : `fix(docs): keep a hand-set final on an rc.19 run sheet and fail a --close that writes nothing (#640)` (code et tests, commentaires compris) puis `docs: describe hand-set finals on rc.19 sheets and the --close exit code (#640)` (wiki, CHANGELOG).

### Ordre et dépendances

```mermaid
flowchart LR
    T1[1 schema: docs.runs] --> T5[5 cli: index-only, lot]
    T2[2 cli: events par lot] --> T3[3 cli: noms] --> T4[4 cli: archive] --> T5 --> T6[6 cli: close] --> T7[7 docs] --> T8[8 cli: final rc.19, close en 1]
```

Après le rejet de la revue de branche (2026-12-22, tête 85dd480) : seule la tâche 8 est à faire, puis revue de branche et validation.

T1 et T2 sont indépendantes (deux domaines, fichiers disjoints) ; un seul committer par worktree, donc en série dans le même worktree.

## 6. Lignes de sortie nouvelles ou changées (à valider par Dimitri)

Sorties standard (`docs: <quoi> <chemin>: <comment>`) :

| # | Cas | Ligne |
|---|---|---|
| 1 | fiche archivée | `docs: run sheet runs/archive/x1.md: kept (archived)` |
| 2 | fiche fermée | `docs: run sheet runs/menu.md: kept (closed)` |
| 3 | fermeture | `docs: run sheet runs/menu.md: written (closed)` ; sous `--check` : `would write (closed)` |
| 4 | fiche rc.19 remplacée | `docs: run sheet runs/x.md: written (events now count the lot's own events)` ; sous `--check` : `would write (…)` |
| 5 | fiche rc.19, session absente | `docs: run sheet runs/x.md: kept (sheet written by rc.19 from sessions this machine does not have; --force to replace it)` |
| 6 | second fichier qui revendique un lot | `docs: run sheet runs/y2-old.md: kept (lot Y2 already has its sheet runs/y2.md)` |
| 7 | synthèse, après l'index | `docs: 1 lot has no sheet (a lot must start with a letter or a digit to name a sheet)` / `docs: 3 lots have no sheet (a lot must start with a letter or a digit to name a sheet)` |
| 8 | écriture (inchangée, nombre nouveau) | `docs: run sheet runs/menu.md: written (2 flows, 3 runs, 4 events)` |
| — | retirée | `docs: run sheet for lot l5: not-written (runs/l5.md is also the sheet of lot L5)` |

Sortie d'erreur sous `--check`, en plus du compte des fichiers inchangé : `docs: 1 lot has no sheet` / `docs: 3 lots have no sheet`.

Refus (`bail!`, préfixe `Error: ` d'anyhow comme `NO_DOCS`, code 1, rien écrit) ; les options citées sont celles réellement passées, dans l'ordre `--lot`, `--close`, `--force`, jointes par `, ` et ` and ` :

| # | Cas | Message |
|---|---|---|
| 9 | sous `--index-only` | `Error: --lot and --force cannot be used with --index-only` |
| 10 | sous `docs.runs: false` | `Error: --close cannot be used while docs.runs is false in .armadai/project.yaml` |
| 11 | motif sans lot | `Error: no lot matches v1x*` (plusieurs : `no lot matches v1x*, zz`) |
| 11b | motif `--lot` mal formé (décision de Dimitri du 2026-12-21) | `Error: --lot pattern [ is refused: invalid range pattern` (raison : le message de la bibliothèque glob), sur le modèle de `docs.exclude pattern … is refused: …` |
| 12 | `--close` d'un lot inconnu | `Error: --close menu: no lot of that name in the local records` ; plusieurs (décision de Dimitri du 2026-12-21) : `Error: --close a, b: no lot of that name in the local records` |
| 13 | `--close`, garde | `Error: --close menu: local records hold 3 events, the sheet rests on 5; --force to close it anyway` |
| 14 | `--close`, fiche rc.19 d'une autre machine | `Error: --close menu: sheet written by rc.19 from sessions this machine does not have; --force to close it anyway` |

Aide (`armadai docs --help`) :

| Option | Texte |
|---|---|
| `--index-only` | `Write the index only, no run sheet` |
| `--lot <PATTERN>` | `Only the lots matching this pattern (* and ?); repeatable` |
| `--close <LOT>` | `Write the sheet of this lot as closed (state: final, closed: true); repeatable` |
| `--force` (changé) | `Replace a run sheet even when the local records hold fewer events than it rests on, or when it is closed` |

Validation de `docs.runs: "no"` : le message du chargeur, mesuré à la tâche 1 et recopié ici par la tâche.

Code de sortie (tâche 8, Q20, aucune ligne nouvelle) : un lot de `--close` dont la fiche finit `not-written` garde sa ligne (`docs: run sheet for lot <lot>: not-written (a lot must start with a letter or a digit to name a sheet)`, ou la ligne `not-written` de la cause), la ligne de synthèse le cas échéant, et la commande sort en code 1, sans ligne `Error:`.

## 7. Critères de la spec et tâches

| Critère | Tâche | Critère | Tâche |
|---|---|---|---|
| 1 | 5 | 8 | 3 |
| 2 | 5 | 9 | toutes (golden), voir §8 Q12 |
| 3 | 5 | 10 | 6, 7 |
| 4 | 6, 8 | 11 | 1, 5 |
| 5 | 3 | 12 | 2 |
| 6 | 3 | 13 | 2, 8 |
| 7 | 4 | | |

Essai réel : préparé par `validator` (spec §5), hors de ce plan.

## 8. Questions tranchées

Aucune question ouverte. Les trois questions de la première version de ce plan, et celles venues pendant les tâches, ont reçu leur réponse (journal du lot) :

| Question | Réponse de Dimitri | Date | Où dans le plan |
|---|---|---|---|
| Q11, lignes du §6 | « Les adopter (Recommandé) » | 2026-12-21 | §6 |
| Q12, critère 9 contre critère 12 : golden inchangés hors `events` et `counted: lot` | « Sauf events et counted (Recommandé) » | 2026-12-21 | tâche 2, spec critère 9 |
| Q13, `--force` sur une fiche fermée, sans `--close` : reconstruite ouverte | « La rouvre (Recommandé) » | 2026-12-21 | §3.1, tâche 6 |
| D3, code de diagnostic de `docs.runs` | « Garder le message (Recommandé) » | 2026-12-21 | tâche 1 |
| Q14, `final` gardé seulement s'il est posé à la main | « Seulement le final à la main (Recommandé) » | 2026-12-21 | tâche 6 |
| Q15, tous les `--close` inconnus sur une ligne | « Tous, une ligne (Recommandé) » | 2026-12-21 | §6 ligne 12 |
| Q16, motif `--lot` mal formé | « Calquée sur exclude (Recommandé) » | 2026-12-21 | §6 ligne 11b |
| Q17, `final` à la main sur une fiche générée | « Garder si la main est prouvée (Recommandé) » | 2026-12-22 | tâche 6 |
| Q18, livrable ajouté après un `final` à la main | « Texte identique + doc (Recommandé) » | 2026-12-22 | tâche 6 |
| Q19, fiche rc.19 passée `final` à la main | « Preuve adaptée (Recommandé) » | 2026-12-22 | §3.1, tâche 8 |
| Q20, `--close` d'un lot qui ne peut pas nommer de fiche | « Code 1 (Recommandé) » | 2026-12-22 | §6, tâche 8 |

Les décisions du §0 (Q7 à Q10) restent valables.


### Tâche 9 : `--close` sur un lot archivé (Q21, après l'essai réel)

Domaine : `cli-specialist`. Fichiers : `crates/armadai/src/cli/docs.rs` (bras archive de `plan`, comptage `unclosed`), `crates/armadai/tests/docs_cmd.rs`, `docs/wiki/team-docs.md` (paragraphe `--close` et section archive), `CHANGELOG.md` si la phrase de #640 doit changer.

- [ ] Sous `--close <lot>`, quand la fiche du lot est dans `runs/archive/` : l'archive n'est jamais réécrite. Fermée = `closed: true`, ou `state: final`, ou `state: obsolete` dans son en-tête. Fermée : `docs: run sheet runs/archive/x1.md: kept (archived, already closed)`, code 0. Non fermée : `docs: run sheet runs/archive/x1.md: not-written (archived sheet is not closed: set its state by hand)`, comptée dans `unclosed`, code 1 (sous `--check` aussi).
- [ ] Sans `--close` pour ce lot, la ligne reste `kept (archived)` (inchangée).

| Test | Vérifie | Mutation |
|---|---|---|
| `close_on_an_archived_closed_sheet_exits_0` | `closed: true`, `final` et `obsolete` : ligne `kept (archived, already closed)`, code 0, octets intacts | ne lire que `closed: true` |
| `close_on_an_archived_draft_sheet_exits_1` | `draft` : ligne `not-written (…)`, code 1, octets intacts ; même chose sous `--check` | ne pas compter dans `unclosed` |
| `an_archived_sheet_without_close_is_kept_as_before` | sans `--close` : `kept (archived)` | toujours afficher la ligne `--close` |
