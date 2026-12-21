---
type: deliverable
lot: normes-docs
state: final
date: 2026-12-18
kind: plan
---

# Plan : normes de documentation, lot 1 (`normes-docs`)

- Spec : `docs/superpowers/specs/2026-12-18-lot-normes-docs-design.md` (lot 1 seulement ; le §4.8 est hors périmètre).
- Branche : `feature/normes-docs` (tête de départ `19565cf`).
- Décisions : `armadai journal show --lot normes-docs` (20 entrées, dont celles du cadre, 2026-12-18 10:31).
- Règles : skill `armadai-rules`, reprises ici seulement quand elles changent une tâche.

## 0. Ce qui a été mesuré pour ce plan

Relevés au dépôt (`feature/normes-docs`, `19565cf`) le 2026-12-18, par des recherches en lecture seule. Chaque spécialiste revérifie la ligne qu'il touche avant d'écrire.

| Fait | Où | Conséquence pour le plan |
|---|---|---|
| `Manifest` (project.yaml) et `AgentFront`/`TemplateFront` sont `deny_unknown_fields` | `armadai-model/src/types.rs:93`, `:255`, `:314` | `docs` et `docs: write` doivent entrer dans les types, sinon refus |
| `journal_dir` : type `Option<String>`, règle `JOURNAL_DIR_RULE`/`is_valid_journal_dir`, code `invalid-journal-dir` | `types.rs:142`, `check.rs:689-757` | `docs.dir` suit exactement ce modèle |
| Base de `journal_dir` : `canonicalize(root/.armadai).parent()` | `armadai/src/journal.rs:127-128` | même base pour `docs.dir` ; à extraire en une fonction partagée |
| `journal_dir` est lu dans `project.yaml` brut, pas dans la vue effective | `journal.rs:100` | `docs` sera lu dans la vue effective (un pack peut le déclarer) |
| Fusion pack/projet : objets fusionnés clé par clé, listes en **union** ; seul `policy.grants.<niveau>` est remplacé en bloc (`replace_grants`) | `armadai-model/src/pack.rs:51-85` | sans règle, `docs.exclude` serait une union : il faut un `replace_docs` (décision « le projet remplace ») |
| `Effective.sources` est le projet ou une copie jetable ; `root` (privé) est le vrai projet | `pack/effective.rs:52-54` | le contrôle des docs lit le disque depuis la vraie racine, jamais `sources` |
| Le validateur du modèle ne lit rien hors de `.armadai/` | `load.rs:405` | la lecture du dossier des docs se fait dans le binaire |
| `split_frontmatter(text) -> Option<(&str, &str, usize)>`, pur | `load.rs:102` | réutilisé pour l'en-tête des docs |
| `is_valid_lot` et `MAX_LOT` (40) n'existent que dans le binaire | `armadai/src/flow_status/marker.rs:6,17` | déplacés dans `armadai-model` (le binaire les réexporte) |
| Aucune aide de date dans `armadai-model` ; `jiff` est dans le binaire seulement | `armadai-model/Cargo.toml:9-15` | contrôle `YYYY-MM-DD` écrit à la main, sans calendrier |
| Aucun paquet de globs au lock (`glob`, `globset`, `wildmatch`, `ignore`, `walkdir`, `regex` absents) ; `regex-automata`, `regex-syntax`, `aho-corasick` présents en transitif seulement | `Cargo.lock` | une dépendance nouvelle, décidée par Dimitri (« Nouvelle dépendance ») ; le crate est à confirmer (§2.1) |
| Détection d'un terminal : `std::io::IsTerminal`, forme `stdin && stderr` + `dialoguer::Confirm` + fonction testable `should_link(…, interactive, ask)` | `cli/init.rs:24-65` | repris tel quel pour les deux questions de `link` |
| `link` planifie toutes les cibles avant la première écriture (`prepare`), puis `write` par cible ; `write_files` lit et écrit lui-même l'entrée du manifeste nommée `target_name` | `cli/link.rs:954-1104`, `linker/manifest.rs:1012-1134` | l'étape docs est planifiée avec les cibles (question posée avant toute écriture) et écrite par `write_files` sous la clé `docs` |
| `Manifest.targets` n'est jamais parcouru en entier : `lookup_target`, `write_target`, `remove_target`, `append_entries` vont par nom ; `Manifest` n'est pas `deny_unknown_fields` | `manifest.rs:667-926` | une clé `docs` dans `targets` est ignorée par tout le code existant, rc.18 compris |
| Un `ProducedByKind` inconnu rend **tout** le manifeste illisible pour une version plus ancienne (`read()` fait `.ok()?`) | `manifest.rs:718-725` | **ne pas** ajouter de genre `produced_by` ; réutiliser un genre existant |
| `write_files` n'inscrit dans `created_dirs` que les dossiers strictement sous `target_root` ; refuse un lien à la destination, suit un lien parent | `manifest.rs:950-1058` | appel avec `target_root` = base du projet, pour que `docs` et `docs/team` soient inscrits |
| `check_destination(root, trust, rel)` suit les liens, refuse ce qui sort de `trust` ou entre dans `.git/`/`.armadai/` | `compile/mod.rs:277-313` | un dossier de docs atteint par un lien qui sort du projet est refusé sauf accord (§3, tâche 6) |
| `unlink` ne parcourt pas le manifeste : boucle sur `targets_of` | `cli/unlink.rs:35-66` | une étape docs explicite dans `unlink` |
| Instructions de journal compilées : `agent_journal_section` et `coordinator_journal_section` codent `--kind decision` en dur, **aucune liste de genres** | `compile/claude.rs:614-621` | `lesson` ne change aucune instruction de journal existante (golden `claude-journal` intact) |
| OpenCode ne compile pas le journal (seulement `not-compiled`), mais le corps d'un agent OpenCode est son prompt | `compile/opencode.rs:285`, `:457` | la consigne de docs peut y entrer (`compiled`) |
| Codex écrit `.codex/agents/<id>.toml` (`developer_instructions`), Copilot `.github/agents/<id>.agent.md` | `linker/codex.rs:43-55`, `linker/copilot.rs:30-46` | voir §2.3 |
| Rapport : `"{target}: {element}: {status} ({reason})"`, trié par (cible, élément) ; `--json` = tableau nu sans version | `compile/report.rs:14-127` | une cible de rapport `docs` pour la page équipe |
| `CHANGELOG.md` n'a pas de section `Unreleased` (commence à `## v1.0.0-rc.18`) | `CHANGELOG.md:1` | la tâche 8 la crée en tête |
| Table des codes : `docs/wiki/project-format.md:512-583`, colonnes `Code | Severity | Meaning | Fix` | | chaque code nouveau y entre, dans la tâche qui le crée |

### Documentation officielle des cibles (lue le 2026-12-18)

Règle : l'extrait est consigné ici une fois ; les spécialistes le vérifient contre leur tâche sans relire la page. Les extraits ont été lus à travers l'outil de lecture web ; un agent qui s'appuie sur une phrase pour un format nouveau la revérifie à la page.

- **OpenCode**, https://opencode.ai/docs/agents/ : « The Markdown body becomes the agent's `system` prompt: » ; chemins listés : `.opencode/agents/<name>.md`. https://opencode.ai/docs/rules/ : « Configured instructions load after `AGENTS.md` files, in the order they are listed. » Conclusion : la consigne complète dans le corps de `.opencode/agents/<id>.md` et la version courte dans `.opencode/armadai-team.md` (listé sous `instructions`) sont lues : **`compiled`**.
- **Codex**, https://developers.openai.com/codex/guides/agents-md (redirigée vers https://learn.chatgpt.com/docs/agent-configuration/agents-md) : « Codex reads `AGENTS.md` files before doing any work. » ; https://learn.chatgpt.com/docs/agent-configuration/subagents : « Every standalone custom agent file must define: » `name`, `description`, `developer_instructions`, ce dernier décrit comme « Core instructions that define the agent’s behavior. » Conclusion : le format pourrait porter la consigne, mais la sortie Codex actuelle s'écarte déjà de cette page (pas de `name`/`description` dans les TOML, `AGENTS.md` sous `.codex/` hors des emplacements lus) : voir §2.3.
- **Copilot**, https://docs.github.com/en/copilot/reference/custom-agents-configuration : « Define the agent's behavior, expertise, and instructions in the Markdown content below the YAML frontmatter. » ; https://docs.github.com/en/copilot/how-tos/configure-custom-instructions/add-repository-instructions : « Instructions are automatically added to requests that you submit to Copilot. » Conclusion : le format pourrait porter la consigne ; la sortie actuelle n'a pas de frontmatter YAML (`copilot.rs:35-38`) : voir §2.3.

## 1. Contraintes globales (toutes les tâches)

1. **Sans `docs`, rien ne change à l'octet** : fichiers, manifeste, rapport de `link`, sortie de `validate`. Les golden existants le prouvent sans être régénérés : `tests/link_golden.rs` (les 4 cibles, `claude-journal`, `claude-session-link`, `claude-journal-session-link`, `opencode-strict`, `commands-slots-*`), `tests/link_migrated_golden.rs`, `tests/init_pack_golden.rs`, et le test unitaire `compile/legacy_targets.rs:280` (`tests/golden/legacy_targets/`). **Un golden existant qui change est un défaut**, pas une mise à jour. Le manifeste n'est dans aucun golden : la tâche 6 ajoute le test qui le couvre. Chaque tâche qui touche `link` vérifie d'abord que les projets de ces golden ne déclarent pas `docs` (`rg -n 'docs' crates/armadai/tests/link_golden.rs crates/armadai/tests/fixtures`), et le dit.
2. `armadai-model` reste pur : types, règles de texte, analyse d'un en-tête donné en texte. Aucune lecture de disque, aucune dépendance nouvelle. `cargo build -p armadai-model` et `cargo build -p armadai-core` à chaque tâche.
3. Le manifeste reste en `version: 1`, **aucun genre `produced_by` nouveau** (mesure : un genre inconnu rend tout le manifeste illisible à une version plus ancienne). Un test lit un manifeste écrit par rc.18 (fixture existante `tests/fixtures/link-manifest/`).
4. Tout texte visible nouveau est celui du §5, mot pour mot, une fois validé par Dimitri ; un écart se signale, il ne s'invente pas.
5. Chaque test nommé ici a sa mutation ; le spécialiste la joue, voit le rouge, restaure avec `touch`, rapporte la sortie vue. Assertions en lignes entières ou égalité exacte, jamais un `contains` qu'autre chose satisferait.
6. Chemins d'écriture : `link` n'écrit la page équipe que par `linker::manifest::write_files` ; `unlink` ne supprime que ce que le manifeste désigne, sous garde de contenu (`check_digest`) ; un dossier seulement s'il est vide.
7. `frozen/armadai-audit` : la tâche qui change un type de `armadai-model` vérifie `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
8. Rien de privé : aucun nom, chemin ou ticket d'une équipe réelle dans le code, les fixtures, le wiki ou les messages de commit. Le guardian lance `rg -i` sur les noms que `lead` lui donne, sur le diff.
9. Code, messages, noms de fichiers en anglais ; Conventional Commits ; pas de `Co-Authored-By`.

## 2. Choix de conception

### 2.1 Le crate de globs (décidé : Dimitri, 2026-12-18, « Nouvelle dépendance » puis « glob (Recommandé) »)

| Option | Ce qu'il apporte | Coût au lock | Licence, entretien |
|---|---|---|---|
| **A. `glob` 0.3** (recommandé) | `glob::Pattern` + `MatchOptions { require_literal_separator: true, .. }` : `*` et `?` ne franchissent pas `/`, `**` vaut « tout sous-dossier » s'il forme un segment entier | **1 paquet**, aucune dépendance transitive | MIT OR Apache-2.0, tenu par l'organisation rust-lang |
| B. `globset` | ensembles de motifs compilés, plus rapide sur beaucoup de motifs | `globset` + `log` si absent ; `bstr` passe de dev à normal ; `regex-automata`, `regex-syntax`, `aho-corasick` déjà là | MIT OR Unlicense, tenu par l'auteur de ripgrep |
| C. aucun crate, motifs écrits à la main | rien au lock | ~60 lignes de correspondance à tester (cas `**`) | à notre charge |

Retenu : **A** (`glob`). Une liste de quelques motifs n'a pas besoin d'ensembles compilés ; `glob` n'ajoute qu'une ligne de paquet. La tâche 3 mesure le diff du lock avant d'écrire la moindre ligne de code et s'arrête si plus d'un paquet apparaît.

**Syntaxe vérifiée dans le modèle, sans le crate** : le modèle refuse un motif vide, sur plusieurs lignes, absolu (`/`, `\`, `X:`), avec un segment `..`, contenant `[`, `]`, `{` ou `}` (seuls `*`, `**` et `?` sont des jokers, spec §4.2), ou un `**` qui n'est pas un segment entier (`a**`, `***`). Ce sont exactement les cas où `glob::Pattern::new` échouerait, plus ceux que la spec interdit : un motif que le modèle accepte compile toujours dans le binaire. Le binaire garde tout de même la conversion d'erreur en `invalid-docs-exclude` (jamais de panique), et un test le relie (tâche 3).

**Correspondance** : un fichier est exclu si un motif correspond à son chemin relatif à `dir`, ou à l'un de ses dossiers parents (`journal` exclut tout `journal/`). Un motif qui finit par `/` est lu sans la barre, comme dans `.gitignore` (`old/` vaut `old`) (Dimitri, 2026-12-18, « Retirer la barre (Recommandé) »). `team.md` à la racine du dossier n'est jamais exclu.

### 2.2 Où vit `team.md` dans le manifeste

```mermaid
flowchart LR
  subgraph A["Option A (recommandée) : une clé docs dans targets"]
    MA["link-manifest.yaml<br/>version: 1"] --> TA["targets.claude"]
    MA --> TB["targets.opencode"]
    MA --> TD["targets.docs<br/>root: .<br/>created_dirs: docs, docs/team<br/>entries: docs/team/team.md"]
  end
  subgraph B["Option B : un champ docs à part"]
    MB["link-manifest.yaml<br/>version: 1"] --> TC["targets.claude"]
    MB --> DD["docs (champ optionnel)<br/>même forme que TargetManifest"]
  end
```

- **A** : `write_files(base, "docs", ".", base, …)` sans changer une ligne du manifeste ; mesure : aucun code ne parcourt `targets` en entier, rc.18 ignore donc la clé ; `docs` ne peut pas devenir un nom de cible (`LinkTarget` est fermé par clap). Coût : un lecteur humain voit une « cible » qui n'en est pas une.
- **B** : un champ `#[serde(default, skip_serializing_if)]` ; plus lisible, mais `write_files`, `lookup_target`, `remove_target` vont par nom de cible : il faut les dédoubler ou les généraliser (~40 lignes et leurs tests).

Retenu : **A** (décision interne de `lead` sous mandat, 2026-12-18, consignée au journal du lot).

Genre `produced_by` de l'entrée : **un genre existant** (le spécialiste choisit celui dont `trust_root` vaut `"."` hors `.armadai`, `native` d'après la mesure `unlink.rs:763`, et le justifie dans son rapport), jamais un genre nouveau.

### 2.3 La consigne pour Codex et Copilot

| Option | Ce que l'utilisateur obtient | Coût |
|---|---|---|
| **A. `not-compiled`** (recommandé) | une ligne de rapport par cible ; la norme reste contrôlée par `validate` | une ligne de code par cible, comme le journal |
| B. `approximated` : la consigne complète ajoutée au prompt passé aux anciens générateurs | la consigne dans `.codex/agents/<id>.toml` et `.github/agents/<id>.agent.md` | toucher les anciens générateurs, hors v1 ; leurs formats s'écartent déjà de la doc officielle (§0) |

Retenu : **A** (Dimitri, 2026-12-18, « Ouvrir un lot Codex/Copilot ») : `not-compiled` dans ce lot ; la mise en conformité des sorties Codex et Copilot avec leur documentation officielle, consigne de docs comprise, est l'issue #631. La mesure du §0 y sert d'entrée.

### 2.4 Quand demander, et comment accepter sans terminal

```mermaid
stateDiagram-v2
  [*] --> Plan: link (docs déclaré, sans --agents)
  Plan --> Ecrire: pas de conflit, ou --confirm-docs
  Plan --> Question: conflit (team.md étranger ou modifié, ou lien sur le chemin) et terminal
  Plan --> NonCompile: conflit et pas de terminal (CI, agent, script, --dry-run)
  Question --> Ecrire: oui
  Question --> NonCompile: non, ou question interrompue
  Ecrire --> [*]: docs team page compiled
  NonCompile --> [*]: not-compiled + raison + comment accepter ; le reste compilé
```

- Terminal : `stdin` et `stderr` sont des terminaux (forme de `cli/init.rs:24-27`), question par `dialoguer::Confirm`, défaut **non** ; une question interrompue vaut non (comme `should_link`).
- Les questions sont posées pendant la planification, avant toute écriture (toutes les cibles sont planifiées avant d'écrire).
- `--dry-run` ne pose aucune question et rapporte la ligne « sans terminal ».
- Accepter sans terminal : le drapeau dédié **`--confirm-docs`** de `link` (Dimitri, 2026-12-18, « Un drapeau dédié (Recommandé) » puis « --confirm-docs (Recommandé) »). Il couvre les deux conflits (page étrangère ou modifiée, lien sur le chemin) et rien d'autre. **`--force` ne vaut pas accord pour la page équipe** : sous `--force` seul, un conflit de docs suit le chemin ordinaire (question au terminal, sinon `not-compiled`) ; `--force` garde son sens pour les fichiers des cibles.
- Un lien sur le chemin : chaque composant de `docs.dir` sous la base est examiné par `symlink_metadata`. Accepté (oui ou `--confirm-docs`), la racine de confiance de `check_destination` devient le dossier de docs résolu ; `.git/` et `.armadai/` restent refusés sans recours (ligne `not-compiled`, pas d'erreur de `link`).

### 2.5 Codes : un manque dans la liste gardée

La liste gardée ne couvrait pas une `date` absente ou mal formée d'un livrable : code ajouté **`doc-bad-date`** (Dimitri, 2026-12-18, « Oui, doc-bad-date (Recommandé) »).

Répartition des cas (une clé absente relève du code de cette clé, pour qu'une clé française `etat:` donne `doc-bad-state`, critère 5) :

| Cas | Code |
|---|---|
| pas de bloc `---` en tête, ou en-tête qui n'est pas un mapping YAML lisible | `doc-missing-header` |
| `type` absent ou hors `run`, `team`, `index`, `deliverable` | `doc-unknown-type` |
| `state` absent ou hors `draft`, `final`, `obsolete` | `doc-bad-state` |
| `lot` absent d'un livrable ; un lot que `is_valid_lot` refuse (`lot` ou un de `lots`) ; `lot` absent de `lots` | `doc-bad-lot` |
| `run` qui n'est pas `<flow>#<lot>` (flow : un id que le modèle accepte) ; lot de `run` ni `lot` ni dans `lots` | `doc-bad-run` |
| `date` absente d'un livrable, ou pas `YYYY-MM-DD` (mois 01-12, jour 01-31) | `doc-bad-date` |
| nom d'un livrable différent de `<date>-<lot>-<slug>.md`, `slug` en `[a-z0-9-]+` | `doc-bad-name` |

Seuls `type` et `state` sont contrôlés pour `run`, `index` et `team` (spec §4.2 : « accepté tel quel »). Les clés inconnues de l'en-tête sont ignorées ; le conseil (`hint`) de `doc-unknown-type` et `doc-bad-state` rappelle que les clés sont anglaises.

### 2.6 Ce que lisent `validate` et `link` quand un pack déclare `docs`

- La fusion remplace `docs` en bloc : si le projet a une clé `docs`, elle remplace celle du pack (`replace_docs`, à côté de `replace_grants`) ; sinon celle du pack vaut.
- `validate` et `link` lisent tous deux la vue effective (`pack::effective`) : le `docs` fusionné. Le dossier se résout toujours depuis le **vrai** projet (parent du `.armadai` résolu), jamais depuis la copie jetable `sources` ni depuis le pack.
- Le contrôle des documents ne tourne que si la validation du modèle n'a rendu aucune erreur (un `docs` invalide ne se lit pas) ; limite dite au wiki.

## 3. Ce que `link` écrit et ce que `unlink` retire

```mermaid
flowchart LR
  Y[".armadai/project.yaml<br/>docs: dir, exclude"] -->|"vue effective (pack remplacé)"| L["armadai link"]
  A[".armadai/agents/*.md<br/>docs: write"] --> L
  L -->|"write_files(base, 'docs')"| T["docs/team/team.md"]
  L -->|"created_dirs"| D["docs/, docs/team/"]
  L -->|"clé targets.docs"| M[".armadai/link-manifest.yaml"]
  L -->|"section ## Docs"| CA[".claude/agents/id.md<br/>.opencode/agents/id.md"]
  L -->|"section ### Docs"| CB["bloc CLAUDE.md<br/>.opencode/armadai-team.md"]
  L -->|"lignes de rapport"| R["docs: team page<br/>cible: docs instruction"]
  U["armadai unlink<br/>(dernière cible)"] -->|"si sha256 = manifeste"| T
  U -->|"si vide"| D
  U -->|"retire targets.docs"| M
  W["livrables des agents"] -.->|"jamais touchés"| U
```

- `team.md` est écrit une fois par projet, hors des cibles, sous la clé de manifeste `docs` (option A du §2.2).
- `unlink` retire la page **avec la dernière cible** : après sa boucle, si le manifeste n'a plus d'autre clé de cible que `docs`, il traite `docs` (garde de contenu, dossiers créés seulement s'ils sont vides) puis retire la clé. `unlink --target claude` alors qu'OpenCode reste lié laisse la page. `--agents` ne touche jamais à la page.
- `docs` retiré de `project.yaml` : le `link` suivant retire `team.md` s'il est intact (ligne `stale`), puis les dossiers créés s'ils sont vides, puis la clé ; `--dry-run` l'annonce.
- Les consignes suivent les cibles : elles disparaissent avec les fichiers d'agents et le bloc, par les chemins existants.

## 4. Tâches

Ordre : 1 → 2 → 3 → 4 (indépendante, peut suivre 1) → 5 → 6 → 7 → 8. Chaque tâche finit par la barrière complète, lue code retour par code retour.

```mermaid
flowchart LR
  T1["1 schema<br/>types, règles, pack"] --> T2["2 schema<br/>en-tête pur"]
  T2 --> T3["3 cli<br/>validate + glob"]
  T1 --> T4["4 cli<br/>journal lesson"]
  T1 --> T5["5 adapter<br/>team.md + consignes"]
  T5 --> T6["6 adapter<br/>étape docs de link"]
  T6 --> T7["7 cli<br/>questions + unlink"]
  T3 --> T8["8 cli<br/>wiki, CHANGELOG"]
  T7 --> T8
```

### Tâche 1 (schema-specialist) : la clé `docs`, `docs: write`, leurs règles, la fusion

Fichiers : `crates/armadai-model/src/types.rs`, `check.rs`, `pack.rs`, `lib.rs`, le rendu des modèles d'agents (`agent_templates.rs`) et l'écrivain canonique (suivre chaque endroit où `journal` de l'agent passe : `rg -n 'journal' crates/armadai-model/src`), `crates/armadai/src/flow_status/marker.rs`, `schemas/v1/project.schema.json`, `schemas/v1/agent.schema.json`, `schemas/v1/template.schema.json`, `docs/wiki/project-format.md` (3 lignes de table).

Types :

```rust
// types.rs, in Manifest
#[serde(default, skip_serializing_if = "Option::is_none")]
pub docs: Option<Docs>,

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Docs {
    /// Relative to the real folder holding `.armadai`; default `docs/team`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    /// Globs relative to `dir`, skipped by validate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,
}
impl Docs { pub fn dir(&self) -> &str /* dir or DEFAULT_DOCS_DIR */ }
pub const DEFAULT_DOCS_DIR: &str = "docs/team";

// in AgentFront and TemplateFront, next to `journal`
#[serde(default, skip_serializing_if = "Option::is_none")]
pub docs: Option<DocsAccess>,
#[derive(..., Serialize, Deserialize, JsonSchema)] #[serde(rename_all = "lowercase")]
pub enum DocsAccess { Write }

// check.rs, public like JOURNAL_DIR_RULE
pub const DOCS_DIR_RULE: &str;           // text in §5
pub fn is_valid_docs_dir(d: &str) -> bool;
pub fn docs_exclude_problem(p: &str) -> Option<&'static str>; // None = valid; Some(why), texts in §5
// moved from the binary
pub const MAX_LOT: usize = 40;
pub fn is_valid_lot(l: &str) -> bool;
// pack.rs
fn replace_docs(merged: &mut Value, project: &Value); // private, called by merge_manifest_values (pack.rs:54)
```

`docs: {}` doit se lire (bloc vide = défauts) et l'écrivain canonique le réécrire `docs: {}` (pas le faire disparaître) : le spécialiste vérifie le comportement de `skip_serializing_if` sur le `Manifest` et le dit.

Étapes :
- [ ] Déplacer `MAX_LOT`/`is_valid_lot` dans `armadai-model` ; `marker.rs` réexporte la fonction (`pub use armadai_model::is_valid_lot;`, `marker.rs:5`), aucun autre appelant ne change.
- [ ] Types, écrivain, rendu des modèles (`docs` d'un modèle passe à l'instance comme `journal`).
- [ ] Dans `check` : `invalid-docs-dir` (clé `dir`, `locate_key`), `invalid-docs-exclude` (un diagnostic par motif fautif, localisé sur le motif), `docs-without-writer` (avertissement, clé `docs`, si aucun agent rendu n'a `docs: write`).
- [ ] `is_valid_docs_dir` : refuse vide, espaces de bord, plusieurs lignes, absolu (`/`, `\`, `X:`), un segment `..`, aucun vrai segment (`.`, `./`, `.\`, `././` : les segments `.` et vides ne comptent pas), un premier vrai segment `.armadai` ou `.git` sans tenir compte de la casse (`./.armadai/d` refusé ; `docs/./team` accepté).
- [ ] `replace_docs` dans `merge_manifest_values`.
- [ ] `cargo run -p armadai-model --example gen_schemas`, schémas commités ; `schema_version` reste 1.
- [ ] Table de `project-format.md` : 3 lignes (§5).
- [ ] `frozen/armadai-audit` compile et ses tests passent.

Tests (tous dans `armadai-model` sauf mention) et mutation qui doit les faire rougir :

| Test | Mutation |
|---|---|
| `docs_block_reads_with_defaults` : `docs: {}` donne `dir() == "docs/team"`, `exclude` vide ; `docs: {dir: notes, exclude: [a/**]}` lu à l'égal | `Docs::dir` rend `""` ; retirer `#[serde(default)]` de `exclude` |
| `an_unknown_docs_key_is_refused` : `docs: {dirr: x}` refusé | retirer `deny_unknown_fields` de `Docs` |
| `invalid_docs_dir_cases` : une ligne par cas (`""`, `" x"`, `"a\nb"`, `"/abs"`, `"C:x"`, `"../x"`, `"a/../b"`, `".armadai/d"`, `".GIT/d"`, `"./.armadai/d"`, `"./.git/d"`, `".\\.armadai\\d"`, `"."`, `"./"`, `".\\"`, `"././"`) donne exactement un `invalid-docs-dir` ; `"docs/team"`, `"docs/./team"`, `"notes"`, `"a.b/c"`, `".armadai-docs"`, `".github/docs"` n'en donnent aucun | supprimer chaque branche du refus, une à une (le cas correspondant rougit) ; refuser le **préfixe** `.armadai` au lieu du segment (`starts_with(".armadai")`) : `.armadai-docs` doit rougir |
| `invalid_docs_exclude_cases` : `""`, `"/a"`, `"../a"`, `"a/../b"`, `"[ab].md"`, `"{a,b}"`, `"a**"`, `"***"` refusés, avec la raison exacte du §5 ; `"*"`, `"**"`, `"journal/**"`, `"old/*.md"`, `"a?.md"`, `"old/"` acceptés | retirer le contrôle des crochets ; accepter `a**` |
| `docs_without_writer_warns_only_without_a_writer` : `docs` + aucun `docs: write` → un avertissement exact ; + un agent `docs: write` → aucun ; sans `docs` → aucun | inverser la condition ; ne compter que les agents non rendus depuis un modèle |
| `docs_write_reads_and_rewrites` : un agent `docs: write` relu et réécrit à l'identique ; `docs: read` refusé | retirer `docs` de l'écrivain |
| `a_template_passes_docs_to_its_instance` | ne pas recopier `docs` au rendu |
| `the_project_replaces_the_pack_docs` (pack.rs) : pack `exclude: [a]`, projet `exclude: [b]` → `[b]` ; pack `dir: p`, projet sans `docs` → `dir: p` ; projet `docs: {}` sur pack `dir: p` → `{}` | retirer l'appel à `replace_docs` (le premier rend `[a, b]`) |
| `lot_names_moved_to_the_model` (`armadai-model/tests/check.rs`) ; les tests existants de `marker.rs` passent sans changement | (déplacement pur ; le compilateur fait foi) |
| `docs_empty_block_is_rewritten_as_is` (`armadai-model/tests/check.rs`) : `docs: {}` réécrit `docs: {}` | sauter `docs` vide à l'écriture |
| `docs_hints_and_multiline_reason` (`armadai-model/tests/check.rs`) : conseils exacts du §5 et raison `it spans several lines` | changer un conseil ; accepter un motif sur plusieurs lignes |
| `committed_schemas_are_up_to_date` (existant) | ne pas régénérer les schémas |
| Un `project.yaml` sans `docs` réécrit à l'octet : couvert par les golden existants (`link_golden.rs` et les autres fichiers du §1, contrainte 1), aucun test nommé ajouté | sérialiser `docs: null` |

Ces tests sont dans `crates/armadai-model/tests/check.rs`, sauf `the_project_replaces_the_pack_docs` (`pack.rs:564`).

Commit : `feat(model): add the docs key and the docs: write agent key`

### Tâche 2 (schema-specialist) : l'en-tête d'un document, pur

Fichiers : `crates/armadai-model/src/docs.rs` (nouveau), `lib.rs`, `docs/wiki/project-format.md` (lignes `doc-*`).

```rust
pub const DOC_TYPES: [&str; 4] = ["run", "team", "index", "deliverable"];
pub const DOC_STATES: [&str; 3] = ["draft", "final", "obsolete"];

/// Diagnostics of one document. `file` is the path shown (relative to the project);
/// `name` is the file name. Pure: the caller read the text.
pub fn check_doc(file: &Path, name: &str, text: &str) -> Vec<Diagnostic>;
```

- En-tête par `split_frontmatter`, lu par serde-saphyr dans une structure à champs optionnels (`type`, `lot`, `lots`, `run`, `state`, `date`, `kind`, `sources`, `generated`), sans `deny_unknown_fields`.
- Ligne de chaque diagnostic : la ligne de la clé dans le fichier (`key:` en début de ligne dans l'en-tête), sinon la ligne 1. Pas de colonne.
- Règles et codes : table du §2.5, textes du §5.

Étapes :
- [ ] `check_doc` et ses règles ; aucune lecture de disque.
- [ ] Table de `project-format.md` : 7 lignes `doc-*`.

Tests (fixtures à valeurs distinctes, égalité exacte sur `(code, line, message)`) :

| Test | Mutation |
|---|---|
| `a_complete_deliverable_has_no_diagnostic` : `2026-12-18-platform-plan.md` avec `type: deliverable`, `lot: platform`, `run: plan#platform`, `state: draft`, `date: 2026-12-18` | (témoin des suivants) |
| `a_cross_lot_deliverable_is_valid` : `lots: [platform, menu]`, `run: review#menu` → 0 (critère 5) | refuser un `run` dont le lot n'est que dans `lots` |
| `no_header` → `doc-missing-header` ligne 1 ; en-tête YAML illisible → même code | rendre `None` → aucun diagnostic |
| `unknown_type` (`type: memo`) → `doc-unknown-type`, message avec la liste ; `type` absent → même code | ne pas contrôler l'absence |
| `french_state_key_and_value` : `etat: en-cours` → `doc-bad-state` (absent) ; `state: en-cours` → `doc-bad-state` avec la liste (critère 5) | accepter toute valeur non vide |
| `bad_run` : `run: plan` → `doc-bad-run` ; `run: plan#other` avec `lot: platform` → `doc-bad-run` | n'exiger que `#` |
| `bad_lot` : `lot: "a b"`, `lot` absent d'un livrable, `lot: x` + `lots: [y]` → `doc-bad-lot` chacun | sauter le contrôle `lot ∈ lots` |
| `bad_date` : date absente, `2026-13-01`, `18/12/2026` → `doc-bad-date` | n'exiger que 10 caractères |
| `name_disagrees` : `2026-12-17-platform-plan.md` avec date `2026-12-18` → `doc-bad-name` ; `2026-12-18-menu-plan.md` avec `lot: platform` → `doc-bad-name` ; slug `Plan` → `doc-bad-name` (critère 5) | comparer le préfixe sans le lot |
| `a_dotted_lot_name` : lot `v1.2-a`, nom `2026-12-18-v1.2-a-x.md` → 0 | découper le nom sur `-` |
| `team_run_index_check_type_and_state_only` : `type: run` sans lot ni date → 0 ; `type: team` sans `state` → `doc-bad-state` | appliquer les règles de livrable à tout type |
| `diagnostics_point_to_the_key_line` : `state` en ligne 6 → `line == Some(6)` | rendre toujours 2 |
| `every_code_is_an_error_with_its_validated_hint` : chaque code `doc-*` est une erreur et porte le conseil exact du §5 | rendre un code en avertissement ; changer un conseil |

Ces tests sont dans `crates/armadai-model/tests/docs.rs`.

Commit : `feat(model): check the header, name and state of a team document`

### Tâche 3 (cli-specialist) : `validate` lit le dossier des docs ; dépendance de globs

Fichiers : `crates/armadai/Cargo.toml`, `Cargo.lock`, `crates/armadai/src/docs.rs` (nouveau), `crates/armadai/src/journal.rs` (extraction de la base), `crates/armadai/src/pack/effective.rs` (accesseur de la vraie racine), `crates/armadai/src/cli/validate.rs`, `crates/armadai/src/main.rs` (module).

```rust
// docs.rs (binary)
/// The parent of the resolved `.armadai`: the base of journal_dir and docs.dir.
pub fn project_base(root: &Path) -> anyhow::Result<PathBuf>;   // extracted from journal.rs, which calls it (journal.rs:129)
pub struct Excludes(Vec<glob::Pattern>);
impl Excludes {
    pub fn new(patterns: &[String]) -> Result<Self, (String, String)>; // every `.` segment and empty segment dropped (`././old`, `old/./`, `./old/` = `old`); (pattern, glob error) -> invalid-docs-exclude
    pub fn excludes(&self, rel: &Path) -> bool; // the path or one of its parents; never `team.md` at the root
}
/// What `documents` finds: a document to check, or a path it could not read.
pub type Found = Result<PathBuf, (PathBuf, std::io::Error)>;
/// Every `*.md` under `dir`, sorted by path, minus the excluded ones. A symbolic link to a
/// `.md` file is a document (read through the link); a symbolic link to a folder is never
/// entered. A file or folder that cannot be read is an `Err` naming exactly it; the rest is
/// still listed. A missing `dir` has none.
pub fn documents(dir: &Path, ex: &Excludes) -> Vec<Found>;
pub fn check_docs(base: &Path, docs: &armadai_model::Docs) -> Vec<armadai_model::Diagnostic>;
// effective.rs
pub fn root(&self) -> &Path;
```

Étapes :
- [ ] **Mesure du lock d'abord** : ajouter `glob = "0.3"` à `crates/armadai/Cargo.toml`, `cargo build`, puis `git diff Cargo.lock` : rapporter les blocs `[[package]]` ajoutés (attendu : `glob` seul). Plus d'un paquet : s'arrêter et le rendre à `lead`.
- [ ] `project_base` extrait ; `journal.rs` l'appelle (le comportement du journal ne change pas : ses tests existants le prouvent).
- [ ] `Excludes` avec `MatchOptions { case_sensitive: true, require_literal_separator: true, require_literal_leading_dot: false }`.
- [ ] `check_docs` : dossier absent = aucun diagnostic ; chaque document lu, passé à `armadai_model::check_doc` avec un chemin relatif à la base.
- [ ] `cli/validate.rs` : après `view.validate()`, si aucune erreur et si la vue effective a `docs`, ajouter `check_docs(project_base(view.root()), docs)`. Sans `docs`, aucun appel.

Tests :

| Test | Mutation |
|---|---|
| `the_lock_gains_one_package` : rapport de mesure (sortie de `git diff --stat Cargo.lock` et blocs ajoutés), pas un test | (mesure) |
| `exclude_patterns` (unitaire) : `journal/**` exclut `journal/a.md` et `journal/x/b.md` ; `old/*.md` exclut `old/a.md`, pas `old/x/a.md` ; `a?.md` exclut `ab.md`, pas `abc.md` ; `journal` exclut `journal/a.md` ; `**` n'exclut pas `team.md` ; `old/` exclut `old`, `old/a.md` et `old/x/b.md`, pas `older/a.md` | `require_literal_separator: false` (`old/x/a.md` exclu) ; ne pas tester les parents ; retirer l'exception `team.md` ; ne pas retirer la barre finale (`old/` n'exclut plus rien) |
| `every_model_valid_pattern_compiles` : les motifs acceptés par `docs_exclude_problem` dans les tests de la tâche 1 passent `Excludes::new` | (relie modèle et crate ; mutation : accepter `[` dans le modèle, le test rougit) |
| `validate_without_docs_reads_no_document` (intégration, `tests/`) : projet sans `docs` avec un `docs/team/x.md` sans en-tête → sortie de `validate` identique à celle d'avant (comparée à une chaîne exacte) (critère 1) | appeler `check_docs` sans `docs` (défaut) |
| `validate_reports_doc_errors` : `docs: {}` + `docs/team/bad.md` (`etat: en-cours`) → ligne exacte `docs/team/bad.md:…: error[doc-bad-state]: …`, sortie 1 (critères 5) | ne pas ajouter les diagnostics des docs |
| `an_excluded_file_is_not_reported` : même fichier, `exclude: [old/**]` placé sous `old/` → 0 ; sans motif → 1 (critère 6) | ignorer `exclude` |
| `subfolders_are_checked` : `docs/team/a/b/c.md` cassé → signalé | lire le dossier sans récursion |
| `an_unreadable_subfolder_names_itself_and_the_rest_is_checked` (unix, droits retirés) : `docs/team/sub/` illisible → un `doc-missing-header` exact `docs/team/sub cannot be read: …`, et un livrable cassé voisin est signalé | nommer la racine au lieu du dossier fautif ; abandonner au premier chemin illisible |
| `a_leading_dot_slash_in_an_exclude_pattern_is_dropped` : `exclude: ["./old"]` exclut `old/` | ne plus retirer le `./` initial |
| `every_dot_segment_of_an_exclude_pattern_is_dropped` : `././old`, `old/./`, `./old/`, `old//`, `.//old`, `./**/old` excluent comme `old` (ou `**/old`) | garder les segments `.` (deux tests rougissent) |
| `a_bare_dot_exclude_pattern_excludes_nothing` : `.` et `./` valident et n'excluent rien | un motif vide devient `**` |
| `an_unreadable_file_names_itself_and_the_rest_is_checked` (unix) : `docs/team/b.md` illisible → `docs/team/b.md cannot be read: …`, le voisin cassé signalé | abandonner au premier chemin illisible ; nommer le dossier au lieu du fichier |
| `a_linked_file_is_checked_and_a_linked_folder_is_not_entered` (unix) : `linked.md` lien vers un `.md` cassé hors du dossier → signalé ; `dir` lien vers un dossier contenant un `.md` cassé → rien | ignorer les fichiers liés ; suivre les dossiers liés |
| `a_pack_docs_is_read_from_the_real_project` : pack déclare `docs: {dir: notes}`, projet sans `docs` → `notes/x.md` du vrai projet contrôlé | lire depuis `sources` |
| `docs_dir_is_relative_to_the_resolved_armadai` (unix) : `.armadai` lien vers un autre dossier → le dossier de docs est sous le parent de la cible | utiliser `root` au lieu de `project_base` |
| `json_output_carries_doc_diagnostics` : `validate --json` contient l'objet exact du diagnostic | (ne rien filtrer en `--json`) |
| tests existants du journal (`journal.rs`, `mod tests` ; `tests/journal.rs`) passent | (extraction sans effet) |
| `an_invalid_docs_is_not_read` : `docs` invalide → seul `invalid-docs-*`, aucun document lu | lire le dossier malgré l'erreur |
| `a_custom_dir_is_read` : `docs: {dir: notes}` → `notes/` contrôlé | ignorer `dir` |
| `an_existing_team_folder_with_its_exclusions` : dossier d'adoption (`exclude: [INDEX.md, decisions, data, scripts, runs]`) → 0 erreur | ignorer un motif de nom de dossier |
| `many_documents_validate_fast` : 300 livrables sous une borne liée au seuil du défaut, pas au temps nominal (R3) | lecture quadratique |

`exclude_patterns` et `every_model_valid_pattern_compiles` sont dans `crates/armadai/src/docs.rs` ; les autres dans `crates/armadai/tests/validate_docs.rs`.

Commit : `feat(validate): check the team documents named by docs`

### Tâche 4 (cli-specialist) : le genre `lesson`

Fichiers : `crates/armadai/src/journal.rs` (`Kind`), tests du journal.

Étapes :
- [ ] `Kind::Lesson` (`as_str` = `"lesson"`), ordre : `decision`, `state`, `note`, `lesson`. Aucun autre changement de format.
- [ ] Vérifié au plan : les instructions compilées ne listent aucun genre (`agent_journal_section` et `coordinator_journal_section` dans `claude.rs`) ; elles ne changent pas.

Tests :

| Test | Mutation |
|---|---|
| `add_and_show_a_lesson` : `journal add --kind lesson "x"` puis `show --kind lesson` → la ligne exacte ; `show --kind decision` ne la rend pas (critère 9) | `as_str` de `Lesson` rend `"note"` |
| `help_lists_lesson` : la ligne `--kind` de `journal add --help` contient la liste exacte `[possible values: decision, state, note, lesson]` | retirer `Lesson` |
| `a_line_written_by_the_first_version_is_read_back_unchanged` (intégration, existant) et `unreadable_lines_are_skipped_and_unknown_kinds_shown` (unitaire, existant) : un journal d'avant le lot, genres inconnus compris, se relit | fermer le genre en lecture |

Commit : `feat(journal): add the lesson kind`

### Tâche 5 (adapter-specialist) : la page équipe et les consignes

Fichiers : `crates/armadai/src/compile/docs.rs` (nouveau), `compile/mod.rs`, `compile/claude.rs`, `compile/opencode.rs`, `compile/legacy_targets.rs`, `compile/report.rs`.

```rust
// compile/docs.rs
/// The whole team.md: header, agents, delegation graph, one Mermaid block per flow, commands.
/// Pure function of the project: no date, stable.
pub fn team_page(project: &Project) -> String;
/// Full instruction for an agent marked docs: write (text in §5, `{dir}` replaced).
pub fn agent_docs_section(dir: &str) -> String;
/// Short instruction for the coordinator's block.
pub fn coordinator_docs_section(dir: &str) -> String;
/// The `docs.dir` of the project, when the feature is on.
pub fn docs_dir(project: &Project) -> Option<&str>;
/// Whether the agent carries the full instruction: `docs: write`, and `docs` declared.
pub fn writes_docs(project: &Project, id: &str) -> bool;
/// The `docs instruction` line of a target that compiles it. `has_writers`: some agent file
/// of this target carries the full text; `where_short`: the file holding the short text, if
/// the target writes one. No line without `docs`.
pub fn docs_instruction_line(report: &mut Report, t: &str, project: &Project, has_writers: bool, where_short: Option<&str>);
/// The `docs instruction` line of a target that does not compile it (Codex, Copilot; #631).
pub fn docs_instruction_not_compiled(report: &mut Report, t: &str, project: &Project);
// report.rs
pub const DOCS_CLAUDE_OPENCODE_ONLY: &str = "Claude Code and OpenCode only";
```

- `team_page` réutilise `flow_to_mermaid` et `team_to_mermaid` (le `TeamGraph` se construit comme pour `armadai graph` ; le spécialiste réutilise ce constructeur, il n'en écrit pas un second). Cellules de table : `|` échappé.
- Claude : `agent_file` ajoute `agent_docs_section` après `## Journal` et avant le verdict, seulement pour `docs: write` et seulement si `docs` est déclaré ; `claude_md` ajoute `coordinator_docs_section` après `### Journal`. Un coordinateur marqué `docs: write` reçoit en plus la consigne complète dans le bloc `CLAUDE.md`, en variante coordinateur (section 5), placée après `### Marking delegations` (Dimitri, 2026-12-18, « Consigne complète (Recommandé) » ; variante et place : 2026-12-21, « 4 phrases adaptées (Recommandé) »). OpenCode : le fichier d'agent du coordinateur reçoit la même variante.
- OpenCode : `agent_file` ajoute la section après `## Skills` et avant le verdict ; `team_file` ajoute la version courte `### Docs` en fin de fichier (quand ce fichier existe, coordinateur ou flows) (Dimitri, 2026-12-18, « Garder tel quel (Recommandé) »).
- Codex, Copilot : une ligne `not-compiled` (option A du §2.3).
- Sans `docs` : aucune section, aucune ligne.

Tests :

| Test | Mutation |
|---|---|
| `team_page_golden` : nouveau golden `tests/golden/docs/team.md` sur un projet de 3 agents (paliers distincts, un `|` dans une description), 2 flows, 1 commande (critère 2) | retirer le bloc d'un flow ; ne pas échapper `|` |
| `team_page_is_stable` : deux appels égaux, aucun chiffre de date (`team_page` ne lit pas l'horloge) | insérer la date du jour |
| `team_page_header_passes_check_doc` : `check_doc("docs/team/team.md", "team.md", team_page(p))` est vide | écrire `state: done` |
| `the_instruction_texts_are_the_validated_ones` et `the_instruction_texts_carry_the_directory` (`compile/docs.rs`) : texte complet et texte court égaux à ceux du §5, retapés dans le test ; `{dir}` remplacé | changer un mot de la source ; ne pas remplacer `{dir}` |
| `claude_writer_gets_the_full_section` : fichier d'agent `docs: write` = texte attendu exact du §5 à sa place (entre `## Journal` et le verdict) ; un agent sans `docs: write` n'a pas `## Docs` ; bloc `CLAUDE.md` avec `### Docs` exact (critère 3) | ajouter la section à tous les agents ; l'oublier dans le bloc |
| `a_coordinator_marked_docs_write_gets_the_full_text_in_the_block` : coordinateur `docs: write` → bloc `CLAUDE.md` avec la consigne complète et la version courte | ne pas ajouter la consigne complète au bloc |
| `claude_docs_without_a_writer_or_a_coordinator_says_so` : sans rédacteur, puis sans coordinateur ni rédacteur → ligne de rapport exacte de chaque variante | inverser `has_writers` |
| `claude_docs_key_off_adds_no_section_and_no_line` : sans `docs`, un agent `docs: write` → ni section ni ligne | ajouter la section dès `docs: write` |
| `opencode_writer_gets_the_full_section` : idem pour `.opencode/agents/<id>.md` et `### Docs` en fin de `armadai-team.md` (critère 3) | ne rien ajouter côté OpenCode |
| `opencode_docs_without_a_team_file_or_a_writer_is_not_compiled` : ni `armadai-team.md` ni rédacteur → `not-compiled` exact | passer `where_short` même sans fichier d'équipe |
| `opencode_without_docs_has_no_section_and_no_line` | ajouter la section sans `docs` |
| `the_docs_instruction_is_not_compiled_for_codex_and_copilot_and_only_with_docs` (`legacy_targets.rs`) : avec `docs` une ligne `not-compiled` exacte par cible, sans `docs` aucune | pousser la ligne sans `docs` |
| `docs_instruction_report_lines` : rapport texte exact, 4 cibles, toutes les variantes (§5) | inverser `compiled`/`not-compiled` pour Codex |
| `no_docs_no_section_no_line` (`compile/docs.rs`) : `writes_docs` faux sans `docs` ; aucune ligne | rendre `writes_docs` vrai dès `docs: write` |
| `a_project_without_flows_or_commands_has_neither_section` (`compile/docs.rs`) : ni `## Flows` ni `## Commands`, palier `-` | écrire les sections vides |
| golden existants inchangés, sans `UPDATE_GOLDEN` : fichiers `tests/link_golden.rs`, `tests/link_migrated_golden.rs`, `tests/init_pack_golden.rs` et le module `src/compile/legacy_targets.rs` (test `the_legacy_targets_match_the_old_link_output_and_ignore_the_models_cache`) | (tout changement visible sans `docs` les rougit) |

Golden de la tâche : `tests/golden/docs/team.md` ; le golden `tests/golden/docs/link-team.md` existe aussi au dépôt (livré par la tâche 6, commit 679286f).

Commit : `feat(link): compile the team page and the doc-writing instruction`

### Tâche 6 (adapter-specialist) : l'étape docs de `link`

Fichiers (tels que livrés) : `crates/armadai/src/cli/link_docs.rs` (nouveau), `crates/armadai/src/cli/link.rs`, `crates/armadai/tests/link_docs.rs`.

Interface livrée (relevée dans `cli/link_docs.rs`, tête `725fb80`) :

```rust
// cli/link_docs.rs
pub const KEY: &str = "docs";           // manifest key (pub since task 7)
const ELEMENT: &str = "team page";      // report element
pub enum DocsConflict { Foreign, Edited, Symlink { at: PathBuf } }
pub enum DocsDecision { Write { trust: PathBuf, overwrite: bool }, Skip(String /* report reason, §5 */) }
pub struct DocsStep { pub base: PathBuf, pub rel: PathBuf, pub content: Vec<u8>, pub decision: DocsDecision }
/// `confirm` is `--confirm-docs`; `interactive`: stdin and stderr are terminals (set by the caller).
#[derive(Debug, Clone, Copy, Default)]
pub struct Consent { pub confirm: bool, pub dry_run: bool, pub interactive: bool }

/// `root` itself when it is the parent of the resolved `.armadai`, else that parent.
pub fn base_of(root: &Path) -> anyhow::Result<PathBuf>;
/// The question text of a conflict (§5), default answer no.
pub fn question(c: &DocsConflict, rel: &Path, dir: &str) -> String;
/// Planned before any write; `--force` is deliberately not a parameter: it is no consent here.
/// Dry run or no terminal: `Skip(reason)`; a failed `ask` counts as no.
pub fn plan_docs(root: &Path, base: &Path, docs: &Docs, project: &Project, consent: Consent,
                 ask: &mut dyn FnMut(&str) -> anyhow::Result<bool>) -> DocsStep;
pub fn write_docs(root: &Path, step: &DocsStep, lines: &mut Vec<String>, report: &mut Report) -> anyhow::Result<()>;
pub fn dry_run_lines(step: &DocsStep, lines: &mut Vec<String>, report: &mut Report);
/// What the manifest holds for the page the project no longer produces: `docs` gone from
/// `project.yaml`, or `docs.dir` changed (`keep` is the page now planned, relative to the base).
/// Everything is resolved against the base, because the record is shared by every checkout.
pub fn remove_stale_docs(root: &Path, keep: Option<&Path>, dry_run: bool, report: &mut Report) -> anyhow::Result<()>;
const UNTRUSTED_RECORD: &str = "previous record not trusted: its root is not this project; remove the file by hand if it is stale";
// cli/link.rs
pub fn execute(targets, dry_run, force, output, agents, json, adopt_hooks, confirm_docs: bool) -> anyhow::Result<()>;
```

- Planification dans `execute` après `prepare` des cibles (avant toute écriture), sauf `--agents` : `Consent { confirm: confirm_docs, dry_run, interactive: false }` et `ask = |_| Ok(false)` ; la tâche 7 branche le terminal et la vraie question. Les appels existants de `link::execute` passent `confirm_docs = false`.
- Conflits (`conflicts`) : le lien sur le chemin d'abord, puis `Foreign`/`Edited` par le condensat précédent de l'entrée `docs` ; deux conflits se demandent l'un après l'autre.
- Écriture : `check_destination` (refus → ligne `not-compiled`, pas d'erreur de `link`), puis `write_files(root, "docs", Path::new("."), &step.base, vec![(step.base.join(&step.rel), content, ProducedBy::native(&shown))], overwrite, &[])`. `overwrite` est vrai après un conflit `Foreign`/`Edited` accepté (oui ou `--confirm-docs`, jamais le seul `--force`), ou quand il n'y a aucun conflit et que le contenu sur disque diffère (page encore à link mais périmée). Genre `produced_by` : **`native`** (genre existant). Le manifeste enregistre toujours `root: '.'` pour la clé `docs`.
- `created_dirs` inscrits du plus profond au moins profond : `[docs/team, docs]` ; `unlink` et le retrait de page périmée les retrient par `deepest_first`.
- Page périmée (`remove_stale_docs(root, keep, dry_run, report)`, appelée avant `write_docs`, ou seule si `docs` a disparu) : les entrées sont résolues contre la base (`resolve_real(base, …)`, base = `base_of`), car l'enregistrement est partagé par tous les checkouts d'un même `.armadai`. La racine de confiance est **calculée** (`"."` sous la base), jamais lue dans le manifeste, et confirmée par `root_confirmed(&base, ".", &prev.root)`. Enregistrement confirmé : la page (sauf `keep`, la page encore produite quand `docs.dir` change) est retirée si elle est intacte, sinon ligne `approximated` existante ; puis les dossiers créés vides ; puis `remove_target(root, "docs")`. Enregistrement refusé : rien n'est touché, et chaque entrée a la ligne « not trusted » du §5.
- `docs` est la dernière chose écrite par `link` (`cli/link.rs:1128-1131`) : un `link` qui échoue avant n'a pas touché la page.
- Le drapeau clap `--confirm-docs` n'est **pas** dans cette tâche : il passe à la tâche 7.
- `touched_paths()` (`cli/link.rs:115`, lu par `cli/pack.rs:231`) ne cite pas la page, et c'est voulu (l'ajout a été retiré à la relecture). Raison donnée par `lead` : `docs` est écrit en dernier par `link`, après tout ce que `touched_paths` liste.
- Limites connues, décidées :
  - un `link` qui échoue au milieu de l'étape docs peut perdre la page ; le `link` suivant la réécrit (MANDATE de `lead`) ;
  - `created_dirs` mêlés, relatifs et absolus (deux checkouts d'un `.armadai` partagé) : des dossiers vides peuvent rester ;
  - `.armadai` déplacé à la main vers un partage : l'ancienne page reste, sans ligne de rapport.
- Rapport : cible `docs`, élément `team page` ; lignes d'action `  wrote …` / `  up-to-date …` comme les cibles.
- `--dry-run` : aucune question, rien d'écrit ; la page apparaît dans la liste « files that would be generated » sous un titre `for 'docs'` ; le conflit donne sa ligne « sans terminal ».

Tests (intégration dans `tests/`, sous `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` jetables ; décisions en unitaire avec `ask` injecté) :

| Test | Mutation |
|---|---|
| `without_docs_the_manifest_is_unchanged` : projet des golden, `link` deux fois : clés de `targets` exactement `{claude}`, octets du manifeste égaux à ceux d'un `link` d'avant le lot (fixture enregistrée par le spécialiste depuis `19565cf`, champ `linked_at` neutralisé comme le font les tests existants) (critère 1) | écrire la clé `docs` même sans `docs` |
| `docs_empty_block_writes_the_team_page` : `docs: {}` → `docs/team/team.md` = `team_page`, ligne `docs: team page: compiled (docs/team/team.md)`, manifeste `targets.docs.entries` = `[docs/team/team.md]`, `created_dirs` = `[docs/team, docs]` (critère 2) | `target_root` = le dossier de docs (`created_dirs` vide) |
| `relink_is_up_to_date` : second `link` → `  up-to-date docs/team/team.md`, même rapport | réécrire à chaque fois |
| `foreign_team_md_without_terminal` : `team.md` écrit à la main, sans terminal → fichier inchangé, ligne `not-compiled` exacte (raison `Foreign`), le reste du rapport compilé, sortie 0 | écraser sans demander |
| `foreign_team_md_answers` (unitaire) : `ask` rend oui → écrit ; non → ligne « you answered no » ; `ask` en erreur → comme non ; `ask` reçoit le texte exact du §5 | ignorer la réponse ; défaut à oui sur erreur |
| `without_a_terminal_or_in_a_dry_run_nothing_is_asked` (unitaire) | poser la question sans terminal ou en `--dry-run` |
| `edited_team_md_is_a_conflict` (intégration) et `edited_page_asks_the_edited_question` (unitaire) : raison et question `Edited` | ne comparer qu'à l'absence d'entrée |
| `an_untouched_page_is_no_conflict` (unitaire) | voir un conflit dans une page intacte |
| `confirm_docs_writes_without_asking` (unitaire) : `confirm`, `team.md` étranger → écrit, `ask` jamais appelé ; idem pour un `team.md` modifié | ignorer `confirm` ; demander même sous `confirm` |
| `force_is_no_consent_for_docs` : `--force` seul, `team.md` étranger, sans terminal → fichier inchangé, ligne `not-compiled` exacte qui cite `--confirm-docs` | dériver `overwrite` de `--force` |
| `symlinked_docs_dir_without_terminal` (intégration, unix) et `a_symbolic_link_on_the_way_is_a_conflict` (unitaire) : `docs` lien → raison `Symlink` sans terminal | ne regarder que le dernier composant |
| `a_link_and_a_foreign_page_are_asked_one_after_the_other` (unitaire) | ne poser qu'une question |
| `a_link_into_git_or_armadai_is_refused_even_when_confirmed` (unitaire) | ignorer `check_destination` |
| `a_confirmed_link_out_of_the_project_is_written_through` (unitaire) | garder `"."` comme racine de confiance après accord |
| `a_symbolic_link_at_team_md_is_never_written_through` (unitaire) | écrire à travers un lien à la destination |
| `dry_run_asks_nothing_and_writes_nothing` | poser la question en `--dry-run` |
| `docs_removed_makes_team_md_stale` : `docs` retiré → `docs: stale docs/team/team.md: compiled (removed: no longer produced)`, dossiers vides retirés, clé `docs` retirée | retirer sans garde de contenu |
| `docs_removed_keeps_an_edited_page_and_a_deliverable` : page modifiée → laissée, ligne `approximated` existante ; livrable et dossier laissés | `remove_dir_all` ; retirer sans garde de contenu |
| `agents_flag_leaves_the_team_page` : `link --agents x` ne touche ni la page ni la clé | planifier les docs sous `--agents` |
| `a_manifest_with_the_docs_key_is_read_back_by_the_targets` et `a_manifest_written_by_rc15_still_reads` (existant, `manifest.rs:1694`) | ajouter un genre `produced_by` |
| `changing_docs_dir_retires_the_old_page` : `docs.dir` change → l'ancienne page intacte retirée (ligne `stale`), la nouvelle écrite | ignorer `keep` (la nouvelle page retirée) ; ne pas retirer l'ancienne |
| `changing_docs_dir_keeps_an_edited_old_page_and_says_so` : ancienne page modifiée → laissée, ligne `approximated` existante | retirer sans garde de contenu |
| `a_shared_armadai_keeps_a_record_that_cleaning_can_use` : `.armadai` partagé, base ≠ racine → l'enregistrement se relit et se nettoie depuis la base | résoudre contre `root` au lieu de la base |
| `a_forged_docs_entry_outside_the_project_is_never_removed` : entrée ajoutée à la main hors de la base → fichier intact | accepter tout chemin absolu |
| `a_forged_docs_root_is_not_trusted` : `root: '/'` écrit à la main → rien supprimé, ligne « not trusted » exacte | lire la racine de confiance dans le manifeste |
| `a_record_whose_root_is_not_ours_is_left_alone` : racine d'un autre projet → enregistrement laissé, ligne « not trusted » | supprimer l'appel à `root_confirmed` |
| `main_and_a_worktree_take_turns_on_one_page` : le checkout principal et un worktree liés au même `.armadai` lancent `link` tour à tour → une seule page, pas de conflit ni de ligne `stale` parasite | comparer les entrées comme texte au lieu de les résoudre contre la base |
| golden existants inchangés | |

Commit : `feat(link): write the team page under docs and record it in the manifest`

### Tâche 7 (cli-specialist) : les questions au terminal, et `unlink`

Fichiers : `crates/armadai/src/cli/mod.rs` (drapeau), `crates/armadai/src/cli/link.rs` (branchement), `crates/armadai/src/cli/unlink.rs`.

Exigences (transmises par le constructeur de la tâche 6, reprises par `lead`) :
- [ ] Drapeau clap `--confirm-docs` sur `link` (`cli/mod.rs`, à côté de `--force`), avec l'aide validée du §5, transmis à `link::execute(.., confirm_docs)` au lieu du `false` actuel (`cli/mod.rs:576-585`).
- [ ] Dans `execute` : `Consent { confirm: confirm_docs, dry_run, interactive }` avec `interactive` = stdin **et** stderr sont des terminaux (forme de `init.rs:24-27`), et `ask = |q| dialoguer::Confirm::new().with_prompt(q).default(false).interact()` à la place de `|_| Ok(false)`. Les textes viennent de `link_docs::question`, jamais retapés.
- [ ] `unlink` traite la clé `docs` seulement avec la dernière cible (après sa boucle, s'il ne reste aucune autre clé de cible), jamais sous `--agents`, en suivant `remove_stale_docs` :
  - entrées résolues contre la base (`resolve_real(base, …)`, base = `link_docs::base_of`) ;
  - racine de confiance calculée (`"."` sous la base), **jamais lue dans le manifeste**, et `root_confirmed(&base, ".", &prev.root)` obligatoire (sans lui, un `root: '/'` écrit à la main rendrait tout chemin « de confiance ») ;
  - page retirée si son condensat est celui inscrit ; dossiers créés retirés seulement s'ils sont vides (`deepest_first`) ; puis `manifest::remove_target(root, "docs")` ;
  - racine refusée : rien n'est touché, même ligne « not trusted » que `link` (§5), sur la sortie d'`unlink`.
- [ ] (aligné sur le livré, `074f5f5` et `23abc11`) « La dernière cible » : `unlink` traite `docs` quand toute clé de cible restant au manifeste est une cible qu'il vient de traiter dans cet appel (il tolère ces clés, sans quoi la clé d'un `--dry-run` ou de la boucle en cours bloquerait l'étape) ; `docs` elle-même n'est pas une clé de cible.
- [ ] Interface ajoutée : `linker::manifest::target_names(root: &Path) -> Vec<String>` (noms des cibles enregistrées, vide si pas de manifeste ou manifeste suivi par git), `link_docs::KEY` en `pub`, `pub fn unlink_text(base: &Path, report: &Report) -> String` dans `link_docs.rs:370` (libellé d'`unlink`, §5).
- [ ] Limite à garder telle quelle (pas de correctif dans ce lot) : `created_dirs` mêlés relatifs et absolus, des dossiers vides peuvent rester.

Tests :

| Test | Mutation |
|---|---|
| `link_without_terminal_never_prompts` (intégration : `assert_cmd` n'a pas de terminal) : `team.md` étranger → sortie 0, ligne `not-compiled` exacte (qui cite `--confirm-docs`), rien lu sur stdin | `interactive = true` |
| `confirm_docs_flag_at_the_binary` : `armadai link --confirm-docs` sur un `team.md` étranger → page écrite, ligne `compiled` ; `armadai link --help` liste `--confirm-docs` avec l'aide exacte | ne pas transmettre le drapeau de clap à `plan_docs` |
| `force_flag_at_the_binary_is_no_consent` : `armadai link --force` sur un `team.md` étranger → fichier inchangé, ligne `not-compiled` ; un fichier de cible modifié à la main est bien réécrit (le sens de `--force` ne change pas) | brancher `--force` sur `confirm` |
| `unlink_removes_the_team_page` : `link` puis `unlink` → `team.md`, `docs/team`, `docs` retirés, clé `docs` retirée, manifeste supprimé s'il est vide (critère 4) | ne pas traiter la clé `docs` |
| `unlink_keeps_an_edited_team_page` : `team.md` modifié → laissé, dossier laissé (critère 4) | retirer sans `check_digest` |
| `unlink_keeps_a_folder_with_a_deliverable` : un livrable dans `docs/team` → `team.md` retiré, dossier et livrable laissés (critère 4, anti-objectif) | `remove_dir_all` |
| `unlink_one_target_of_two_keeps_the_page` : cibles claude et opencode, `unlink --target claude` → page laissée ; `unlink --target opencode` ensuite → page retirée | traiter `docs` à chaque `unlink` |
| `unlink_agents_keeps_the_page` | traiter `docs` sous `--agents` |
| `a_linked_armadai_outside_root_unlinks_its_page` (unix) : `.armadai` lien vers `<tmp>/shared/.armadai` (base ≠ racine) ; `link` puis `unlink` → la page et ses dossiers vides retirés ; un fichier hors de la base inscrit à la main dans le manifeste n'est pas supprimé | résoudre contre `root` au lieu de la base ; accepter tout chemin absolu |
| `unlink_does_not_trust_a_forged_docs_root` : `root: '/'` écrit à la main dans la clé `docs` → rien supprimé, ligne « not trusted » exacte | lire la racine de confiance dans le manifeste ; retirer `root_confirmed` |
| `confirm_docs_covers_an_edited_page` : `armadai link --confirm-docs` sur une page modifiée → réécrite | limiter `confirm` au cas `Foreign` |
| `unlink_dry_run_names_the_page_and_removes_nothing` : `unlink --dry-run` → ligne `docs: would remove docs/team/team.md`, rien supprimé | supprimer en `--dry-run` |

Tous ces tests sont dans `crates/armadai/tests/unlink_docs.rs`.

Le chemin interactif (oui au terminal) se vérifie à l'essai réel (étape 4 du §7) : aucun test automatique ne dispose d'un terminal.

Commit : `feat(link): ask before replacing team.md, and unlink it with the last target`

### Tâche 8 (cli-specialist) : wiki, CHANGELOG

Fichiers : `docs/wiki/team-docs.md` (nouveau), `docs/wiki/SUMMARY.md`, `docs/wiki/link.md` (section), `docs/wiki/project-format.md` (prose de la clé `docs` et de `docs: write`, à côté de `journal_dir`), `CHANGELOG.md`. `docs/wiki/agent-format.md` n'est **pas** touchée : elle est sous « Legacy (migrate) », lue seulement par `migrate` ; la clé `docs: write` est documentée dans `project-format.md`.

Étapes :
- [ ] Page `team-docs.md` avec les titres du §5, la phrase de « Lessons in the journal » et la table de passage des états de « Adopting an existing folder » (§5, mot pour mot), la note sur les dossiers non versionnés, l'adoption sur un dossier existant (`exclude`, migration des clés françaises), le journal local (R7), le conseil « rédacteur sans shell », la limite « docs contrôlés seulement si le projet est valide ».
- [ ] Section « Excluding files » : pour exclure un dossier entier, écrire `data` plutôt que `data/**`, car `x/**` ne couvre pas le dossier `x` lui-même, qui reste ouvert et est signalé s'il est illisible ; `old/` vaut `old`. L'exemple d'adoption exclut `decisions`, `data`, `scripts`, `runs`.
- [ ] Section « The folder » : `docs.dir` peut être lui-même un lien symbolique ; `validate` le lit à travers lui, seul `link` demande une confirmation (`--confirm-docs` sans terminal). Un lien vers un fichier `.md` dans le dossier est contrôlé ; un lien vers un dossier n'est pas parcouru.
- [ ] Limites à dire (section « The folder » ou « Turning it on ») : deux checkouts qui partagent un `.armadai` peuvent laisser des dossiers vides de la page ; un `.armadai` déplacé à la main vers un dossier partagé laisse l'ancienne page en place, sans ligne de rapport (à retirer à la main).
- [ ] `CHANGELOG.md` : section `## Unreleased` en tête, entrée du §5 (issue #632).
- [ ] `link.md` : `--confirm-docs` dans la liste des options de `link`, avec la phrase « `--force` does not confirm the team page ».
- [ ] Recherche des noms de l'équipe d'origine dans le diff complet de la branche (liste donnée par `lead`) : 0 résultat, sortie rapportée (critère 10).

Tests : aucun test de code. Vérification : liens relatifs du wiki valides (chaque cible existe, relevé rapporté) ; le texte des codes de la page égal à la table de `project-format.md`.

Commit : `docs: team documents norm, wiki and changelog`

## 5. Textes à valider par Dimitri

Validés (Dimitri, 2026-12-18, « Validés tels quels (Recommandé) »), avec trois changements reportés ici : `--confirm-docs` au lieu de `--force` dans les raisons, issue #632 au CHANGELOG, `not-compiled` de Codex et Copilot suivi par #631.

Tous en anglais (messages du binaire et wiki). `<dir>` = `docs.dir` effectif, ex. `docs/team`.

### Rapport de `link`

```
docs: team page: compiled (docs/team/team.md)
docs: team page: not-compiled (docs/team/team.md exists and was not written by link; run armadai link in a terminal to confirm, or use --confirm-docs)
docs: team page: not-compiled (docs/team/team.md was edited since the last link; run armadai link in a terminal to confirm, or use --confirm-docs)
docs: team page: not-compiled (docs/team is reached through a symbolic link at docs; run armadai link in a terminal to confirm, or use --confirm-docs)
docs: team page: not-compiled (docs/team/team.md left in place: you answered no)
docs: team page: not-compiled (docs/team/team.md would write into .git/ or .armadai/)
docs: stale docs/team/team.md: compiled (removed: no longer produced)
docs: stale <path>: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)
claude: docs instruction: compiled (full text in the agents marked docs: write, short text in CLAUDE.md)
claude: docs instruction: compiled (full text in the agents marked docs: write; no coordinator: no short text)
claude: docs instruction: compiled (short text in CLAUDE.md; no agent is marked docs: write)
claude: docs instruction: not-compiled (no coordinator and no agent marked docs: write: nothing carries the instruction)
opencode: docs instruction: compiled (full text in the agents marked docs: write, short text in .opencode/armadai-team.md)
codex: docs instruction: not-compiled (Claude Code and OpenCode only)
copilot: docs instruction: not-compiled (Claude Code and OpenCode only)
```

(Les variantes OpenCode sans coordinateur ou sans rédacteur suivent celles de Claude, `.opencode/armadai-team.md` à la place de `CLAUDE.md`. La première ligne `stale` réutilise le texte existant ; la ligne « not trusted » est validée par Dimitri, 2026-12-18, « Ligne de rapport (Recommandé) », et `unlink` la reprend pour une racine refusée.)

### Lignes d'`unlink` (Dimitri, 2026-12-18, « Libellé propre à unlink » puis « Tes lignes telles quelles »)

Chemin relatif à la base ; sans l'indentation ni les chemins absolus des autres lignes d'`unlink`. La ligne « not trusted » est celle de `link`, inchangée.

```
docs: removed docs/team/team.md
docs: would remove docs/team/team.md
docs: kept docs/team/team.md (edited since link wrote it)
docs: stale docs/team/team.md: approximated (previous record not trusted: its root is not this project; remove the file by hand if it is stale)
```

(`would remove` en `--dry-run`.)

### Aide du drapeau (`armadai link --help`)

```
--confirm-docs  Write the team page even over a team.md that armadai link did not write, or through a symbolic link
```

### Questions au terminal (défaut : non)

```
docs/team/team.md exists and was not written by armadai link. Replace it?
docs/team/team.md was edited since the last link. Replace it?
docs/team goes through a symbolic link at docs. Write the team page there?
```

### Diagnostics de `validate`

| Code | Gravité | Message | Conseil (`hint`) |
|---|---|---|---|
| `invalid-docs-dir` | error | `docs.dir must be a relative path on one line, without .., outside .armadai/ and .git/` | `a folder relative to the folder that holds .armadai, such as docs/team` |
| `invalid-docs-exclude` | error | ``docs.exclude pattern `<p>` is invalid: <why>`` ; `<why>` : `it is empty`, `it spans several lines`, `it is absolute`, `it contains ..`, `only *, ** and ? are wildcards`, `** must be a whole path segment` | `a pattern relative to docs.dir, such as journal/** or old/*.md` |
| `docs-without-writer` | warning | `docs is declared but no agent is marked docs: write, so no agent receives the doc-writing instruction` | `add docs: write to the agents that write deliverables` |
| `doc-missing-header` | error | `<file> has no YAML header` / `<file>: the header is not valid YAML: <err>` / `<path> cannot be read: <err>` (a file or a folder that `validate` cannot read; `<path>` names exactly it, relative to the project; the other documents are still checked; `<err>` is the system text, e.g. `Permission denied (os error 13)`) | `start the file with a --- header (type, state, ...), or exclude it with docs.exclude` |
| `doc-unknown-type` | error | ``type `<v>` is not a document type; expected one of: run, team, index, deliverable`` / `the header has no type; expected one of: run, team, index, deliverable` | `header keys are English: type, lot, lots, run, state, date, kind, sources, generated` |
| `doc-bad-state` | error | ``state `<v>` is not a document state; expected one of: draft, final, obsolete`` / `the header has no state; expected one of: draft, final, obsolete` | (même conseil) |
| `doc-bad-run` | error | ``run `<v>` is not <flow>#<lot>`` / ``run `<v>` names lot `<l>`, which is neither lot nor one of lots`` | `such as plan#<lot>` |
| `doc-bad-lot` | error | ``lot `<v>` is not a valid lot (1 to 40 letters, digits, . or -)`` / `a deliverable needs a lot` / ``lot `<v>` is not in lots`` | `lots lists every lot of the document, lot first` (troisième cas seulement) |
| `doc-bad-date` | error | ``date `<v>` is not YYYY-MM-DD`` / `a deliverable needs a date (YYYY-MM-DD)` | |
| `doc-bad-name` | error | ``the name `<name>` does not match the header: expected <date>-<lot>-<slug>.md, slug in a-z, 0-9 and -`` | `rename the file, or fix date and lot in the header` |

Ligne de table `project-format.md` (Meaning / Fix) : reprend message et conseil ci-dessus, raccourcis.

### Consigne complète (agents `docs: write`)

```
## Docs

Write each document you produce under `docs/team/` (if your coordinator gives a path, use that path as is), named `<YYYY-MM-DD>-<lot>-<slug>.md` (slug in a-z, 0-9 and -), and start it with this header:

---
type: deliverable
lot: <lot>
run: <flow>#<lot>
state: draft
date: <YYYY-MM-DD>
---

`run` is `<flow>#<lot>`, taken from your delegation marker `[<flow>/<step>#<lot>]` without the step, so the deliverable says which run produced it. Without a lot, use the cross-lot id your coordinator gives. `state` is draft, final or obsolete: write `draft`; the coordinator, or the step that approves the document, sets `final`. `date` is the creation date: keep it when you edit the document. Add `lots: [<lot>, <other>]` when the document serves several lots, `lot` first, and `kind: <label>` if useful. Link other documents with relative Markdown links, never `[[...]]`. Do not edit `team.md`: `armadai link` writes it. `armadai validate` checks every header.
```

### Consigne complète, variante du coordinateur (marqué `docs: write`)

Décidé par Dimitri à l'essai réel du 2026-12-21 : le texte pour les agents, dans le bloc `CLAUDE.md` du coordinateur, ne lui convenait pas (« Changer le texte », puis « 4 phrases adaptées (Recommandé) »). Quatre phrases changent, le reste est identique ; le texte des agents ne change pas, octet pour octet. Le bloc place cette section APRÈS `### Marking delegations` (la section `### Docs` courte reste où elle est). Sous OpenCode, le coordinateur est un fichier d'agent : marqué `docs: write`, il reçoit cette variante à la place du texte des agents (`agent_file`).

```
## Docs

Write each document you produce under `docs/team/`, named `<YYYY-MM-DD>-<lot>-<slug>.md` (slug in a-z, 0-9 and -), and start it with this header:

---
type: deliverable
lot: <lot>
run: <flow>#<lot>
state: draft
date: <YYYY-MM-DD>
---

`run` is `<flow>#<lot>`, the run you coordinate, so the deliverable says which run produced it. Without a lot, choose a cross-lot id and give it to the agents. `state` is draft, final or obsolete: write `draft`; you, or the step that approves the document, set `final`. `date` is the creation date: keep it when you edit the document. Add `lots: [<lot>, <other>]` when the document serves several lots, `lot` first, and `kind: <label>` if useful. Link other documents with relative Markdown links, never `[[...]]`. Do not edit `team.md`: `armadai link` writes it. `armadai validate` checks every header.
```

### Version courte (bloc du coordinateur, `### Docs`)

```
### Docs

Team documents live in `docs/team/`; `team.md` is written by `armadai link`. The agents marked `docs: write` write the step deliverables, named `<YYYY-MM-DD>-<lot>-<slug>.md`, with a header (`type`, `lot`, `run`, `state` draft|final|obsolete, `date`); `armadai validate` checks them. A lesson learned goes to the journal: `armadai journal add --lot <lot> --kind lesson "<one line>"` (or have an agent run it).
```

### `team.md` (forme)

```
---
type: team
state: final
generated: armadai
---

# Team

Generated by `armadai link` from `.armadai/`; do not edit.

## Agents

| Agent | Description | Tier |

## Delegation

(mermaid: team_to_mermaid)

## Flows

### <flow id>

(mermaid: flow_to_mermaid)

## Commands

| Command | Description |
```

(Section `## Commands` omise sans commande, `## Flows` sans flow ; palier `-` si absent.)

### CHANGELOG

```
## Unreleased

### Changed

- `docs` in `project.yaml` (opt-in, default folder `docs/team`): `armadai link` writes `team.md` there and compiles the doc-writing instruction into the agents marked `docs: write` (Claude Code, OpenCode); `armadai validate` checks the header, name and state of every document of the folder except those `docs.exclude` names. A `team.md` that link did not write, or a docs folder reached through a symbolic link, is replaced only after a yes in a terminal or with `armadai link --confirm-docs`. Without `docs`, nothing changes. (#632)
- `armadai journal add --kind lesson`. (#632)
```

### Wiki : titres de `docs/wiki/team-docs.md`

```
# Team documents
## Turning it on
## The folder
### Turning it off
### Known limits
## Not versioned? Pick a folder outside the application
## The header
## Names
## Who writes what
## What validate checks
## Excluding files
## Adopting an existing folder
## Lessons in the journal
```

Note de la section « Not versioned? » : `Choose a folder outside the application if the documents must not be versioned in it: ArmadAI never ignores or commits the docs folder.` (Dimitri, 2026-12-18, « Corriger (Recommandé) » : l'ancienne formule « never touches git » était fausse, `link` édite `.armadai/.gitignore`.)

Phrase de la section « Lessons in the journal » (Dimitri, 2026-12-18, « Oui, les deux (Recommandé) ») : `A pack that already keeps its own decision journal says where lessons go, so agents write them in one place.`

Phrase ajoutée à la fin de la même section (Dimitri, 2026-12-18, « Oui, cette phrase (Recommandé) ») : `The journal is local and not versioned: a lesson stays in the journal and does not appear in the docs folder.`

Note sur `docs.exclude` (revue de branche) : chaque segment `.` et chaque segment vide d'un motif sont retirés (`./old`, `././old`, `old/./`, `old//` = `old`), comme `docs.dir` ignore les segments `.` ; `.` et `./` seuls n'excluent rien. Sans nouveau texte visible ; la phrase de la section « Excluding files » du wiki (`./old/` = `old`) reste vraie (Dimitri, 2026-12-21, « Les garder (Recommandé) »).

Table de la section « Adopting an existing folder » (Dimitri, 2026-12-18, « Oui, une table (Recommandé) », puis `held` vers `draft` et `closed` ambigu ; lignes planned, todo, in review, blocked, merged, cancelled ajoutées sur note de `lead`). Recopiée telle que livrée dans `docs/wiki/team-docs.md` :

```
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
```

## 6. Critères d'acceptation et tâches

| Critère (spec §5) | Tâches | Tests |
|---|---|---|
| 1. sans `docs`, `link` identique, `validate` ne lit rien | 3, 5, 6 | golden existants ; `without_docs_the_manifest_is_unchanged` ; `validate_without_docs_reads_no_document` |
| 2. `docs: {}` : `docs/team/team.md`, ids et Mermaid, ligne de rapport, manifeste | 5, 6 | `team_page_golden` ; `docs_empty_block_writes_the_team_page` |
| 3. consigne complète et courte ; lignes par cible ; fichier OpenCode | 5 | `claude_writer_gets_the_full_section`, `a_coordinator_marked_docs_write_gets_the_full_text_in_the_block`, `opencode_writer_gets_the_full_section`, `the_docs_instruction_is_not_compiled_for_codex_and_copilot_and_only_with_docs`, `docs_instruction_report_lines` |
| 4. `unlink` : page intacte retirée, modifiée laissée, dossier non vide laissé | 7 | `unlink_removes_the_team_page`, `unlink_keeps_an_edited_team_page`, `unlink_keeps_a_folder_with_a_deliverable` |
| 5. erreurs par cas ; 0 pour `platform` et `lots` | 2, 3 | tests de la tâche 2 ; `validate_reports_doc_errors` |
| 6. exclusion et motifs invalides | 1, 3 | `invalid_docs_exclude_cases`, `exclude_patterns`, `an_excluded_file_is_not_reported` |
| 7. `docs.dir` invalide | 1 | `invalid_docs_dir_cases` |
| 8. `docs-without-writer`, aucun avertissement de shell | 1 | `docs_without_writer_warns_only_without_a_writer` (et aucun code `*shell*` nouveau) |
| 9. `lesson` | 4 | `add_and_show_a_lesson`, `a_line_written_by_the_first_version_is_read_back_unchanged`, `unreadable_lines_are_skipped_and_unknown_kinds_shown` (unitaire) |
| 10. wiki, table, schémas, CHANGELOG, rien de privé | 1, 2, 8 | `committed_schemas_are_up_to_date` ; relevés de la tâche 8 |
| Décision du cadre (hors critères comptés de la spec) : conflit de page demandé au terminal, sinon `not-compiled` ; accord par `--confirm-docs`, jamais par `--force` | 6, 7 | `foreign_team_md_without_terminal`, `confirm_docs_writes_without_asking`, `force_is_no_consent_for_docs`, `symlinked_docs_dir_without_terminal`, `a_link_into_git_or_armadai_is_refused_even_when_confirmed`, `confirm_docs_flag_at_the_binary`, `force_flag_at_the_binary_is_no_consent` |

## 7. Essai réel (`trial.sh` + `TRIAL.md`, par le validator)

Moins de 10 minutes, isolé (`HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` jetables), une capture par étape, `OK`/`DIFFERENT` par bloc, résumé final à coller.

1. **Link** : projet jetable (`init`), `docs: {}`, un agent `docs: write` ; `armadai link --target claude` puis `--target opencode`. Attendu : lignes `docs: team page: compiled …` et `docs instruction` ; tête de `team.md` affichée. Capture : rapport + 15 premières lignes de `team.md`.
2. **En-tête cassé** : `docs/team/2026-12-18-demo-x.md` avec `etat: en-cours` ; `armadai validate`. Attendu : `error[doc-bad-state]`, sortie 1. Capture : la sortie.
3. **Exclusion** : déplacer le fichier sous `old/`, `exclude: ["old"]` ; `validate`. Attendu : 0 erreur. Capture : la sortie.
4. **Conflit** : `team.md` réécrit à la main ; `armadai link < /dev/null` (sans terminal) → ligne `not-compiled` qui cite `--confirm-docs` ; `armadai link --force < /dev/null` → même ligne, fichier inchangé ; puis, à la main dans le terminal de Dimitri, `armadai link` → la question, répondre non. Capture : les trois sorties. (Seule étape interactive.)
5. **Unlink** : remettre `team.md` par `armadai link --confirm-docs` (attendu : `compiled`), ajouter un livrable valide, `armadai unlink` (toutes cibles). Attendu : `team.md` retiré, livrable et dossier laissés. Capture : `unlink` + liste du dossier.
6. **Volume** (R3) : 300 livrables valides générés, `time armadai validate`. `OBSERVED:` la durée. Capture : la ligne de temps.

## 8. Risques propres au plan

- La sortie `--json` de `link` gagne une cible `docs` dans un tableau sans champ de version (forme existante, hors lot) : un consommateur qui filtre sur les 4 cibles connues la verra. À dire dans le CHANGELOG si Dimitri le juge utile.
- Option A du §2.2 : une version future qui parcourrait `targets` en entier devra savoir que `docs` n'est pas une cible ; un commentaire au champ `targets` le dit.
- Lien qui sort du projet, accepté : `unlink` refuse alors de supprimer hors de la racine de confiance (`trust_root` vaut `"."`) et le dit ; la page reste. Limite à écrire au wiki.

## Décisions prises sur ce plan (2026-12-18)

1. Crate de motifs : `glob` (Dimitri, « glob (Recommandé) »).
2. Date : code `doc-bad-date` (Dimitri, « Oui, doc-bad-date (Recommandé) »).
3. Codex et Copilot : `not-compiled` dans ce lot ; mise en conformité de ces deux sorties : issue #631 (Dimitri, « Ouvrir un lot Codex/Copilot »).
4. Accord sans terminal : drapeau `--confirm-docs`, qui couvre page étrangère et lien ; `--force` ne vaut pas accord pour la page (Dimitri, « Un drapeau dédié (Recommandé) », « --confirm-docs (Recommandé) »).
5. `team.md` dans le manifeste : entrée `docs` à côté des cibles (`lead`, sous mandat).
6. Textes du §5 : validés tels quels avec ces changements ; issue du lot #632 (Dimitri, « Validés tels quels (Recommandé) »).

7. Relecture du pilote de l'équipe d'origine : ajouts à la consigne complète (« Oui, ces ajouts (Recommandé) »), « (or have an agent run it) » à la version courte et phrase des leçons au wiki (« Oui, les deux (Recommandé) »), table de passage des états au wiki (« Oui, une table (Recommandé) ») ; tous reportés au §5.

8. Motif `docs.exclude` finissant par `/` : lu sans la barre (« Retirer la barre (Recommandé) ») ; chemin illisible sous `doc-missing-header` (« Garder ce code (Recommandé) ») ; lien vers un fichier lu (« Lire le fichier lié (Recommandé) »).
9. Coordinateur Claude marqué `docs: write` : consigne complète en plus de la courte dans le bloc `CLAUDE.md` (« Consigne complète (Recommandé) ») ; `### Docs` reste en fin de `armadai-team.md` (« Garder tel quel (Recommandé) »).
10. Drapeau `--confirm-docs` livré par la tâche 7 (découpage gardé par `lead`).
11. Enregistrement `docs` dont la racine n'est pas ce projet : ligne `approximated` « previous record not trusted … » (Dimitri, « Ligne de rapport (Recommandé) ») ; page perdue sur un `link` interrompu dans l'étape docs, réécrite au suivant (MANDATE de `lead`).

Aucune question ouverte.
