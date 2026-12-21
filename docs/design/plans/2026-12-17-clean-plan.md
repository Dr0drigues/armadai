---
type: deliverable
lot: clean
state: final
date: 2026-12-17
kind: plan
---

# Plan du lot clean : retrait de `ui.*` et de l'intégration Herdr

Spec : `docs/superpowers/specs/2026-12-17-lot-clean-ui-herdr-design.md`. Décisions : `armadai journal show --lot clean`. Branche `feature/clean-ui-herdr`, base `master` 5a4ecd3. Issue : `#626` (ouverte par `lead`, à reporter dans le CHANGELOG).

Carte du code : relevée le 2026-12-17 par deux passes `Explore` (lecture seule) sur la tête 8f3e3e5 ; les numéros de ligne ci-dessous en viennent et se revérifient au moment de la tâche.

## Contraintes globales (toutes les tâches)

- Barrière complète avant chaque commit, code retour lu, sans tube : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`. Un target cargo par worktree (`CARGO_TARGET_DIR=<worktree>/target`), jamais `git stash`, aucune tâche en arrière-plan.
- Chaque tâche laisse la barrière verte : l'ordre des tâches est choisi pour ça (les lecteurs du binaire partent avant les types du modèle).
- `armadai-model` reste pur. `frozen/armadai-audit` : seulement le garder compilable (aucune passe n'y a trouvé de lecteur de `ui`/`herdr` ; la tâche 4 le vérifie quand même : `cd frozen/armadai-audit && cargo check --all-targets && cargo test`).
- Tout test ajouté ou changé est muté (mutation nommée ci-dessous, rouge vu, restauration avec `touch`, `cargo build` avant tout essai au binaire). Égalités exactes, pas de `contains` sur un fragment qu'une autre ligne satisferait.
- Champ rendu inerte : tous ses lecteurs sont listés ci-dessous (règle du 2026-12-04) ; à la tâche 4, c'est le compilateur qui le prouve : plus aucun lecteur ne doit compiler.
- Ce qui reste, en lecture seule, pour nettoyer le travail des versions précédentes : `ProducedByKind::Plugin`, `Owned.plugin`, `PatchKind::SettingsHooks`, `merge_settings` (avec `plugin_keys`, `is_plugin_key`, `merge_into` sur `previous.plugin`), `remove_entries`, `remove_patch`, `PLUGIN_DIR`, la branche `Plugin` de `remove_stale` et de `trust_root`, `remove_empty_ancestors`. Chacun reçoit un commentaire d'une ligne : « kept to clean up what versions before <issue> wrote ».
- Le manifeste reste `version: 1`, aucun champ retiré.
- Aucune sortie machine ne change : `flow status --json` reste identique octet pour octet (golden déplacé, tâche 3).
- Codes de diagnostic : `ignored-ui-key`, `ignored-herdr-key` ajoutés ; `bad-document-folder`, `invalid-herdr-session-name`, `duplicate-herdr-session`, `unknown-herdr-kind`, `herdr-session-link-address` ne sont plus émis et quittent la table (retirés, jamais renommés ni réutilisés).
- Texte de l'avertissement (décidé par Dimitri le 2026-12-17) : `ui: this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml`, même phrase avec `herdr:` ; pas de `hint`. Même avertissement pour une clé venue d'un pack.
- Schéma JSON : `ui` et `herdr` restent, valeur libre, `"deprecated": true` (exception datée, décidée).
- Rien de privé dans le dépôt (aucun nom de pack privé, aucun chemin de machine dans les fixtures). Conventional Commits, un type par sujet, en anglais, sans `Co-Authored-By`. `lead` commite ; le spécialiste propose le message.
- Un golden qui change en dehors de ceux que la tâche supprime : arrêt et rapport (critère 6).

## Décisions d'architecture (prises par ce plan)

### D1. Forme du champ opaque `ui`/`herdr` dans `Manifest`

| Option | Coût | Défaut |
|---|---|---|
| A. `Option<Ignored>`, `Ignored` struct unité du modèle, lue par `serde::de::IgnoredAny` via `deserialize_with` (toute valeur présente, `~` compris, donne `Some`), `#[serde(skip_serializing)]` | ~20 lignes, aucune dépendance | aucun connu ; à mesurer : une valeur à étiquette YAML (`!foo`) |
| B. `Option<NativeValue>` | 2 lignes | `ui: ~` donne `None` (pas d'avertissement) ; les étiquettes YAML sont refusées (commentaire de `NativeValue`) ; garde une donnée que rien ne lit |
| C. retirer les champs et filtrer les clés avant désérialisation | change le chargeur et la vue fusionnée des packs | plus de code, deux chemins (projet, pack) |

**Recommandation : A.** **Livré (tâche 4, mandat lead 2026-12-17) : forme simplifiée, `pub ui: bool` et `pub herdr: bool` (« clé présente »), lus par `deserialize_with = "present"` (toute valeur sans étiquette, `~` compris, donne `true`), `skip_serializing` ; mesuré équivalent à A. Le bloc ci-dessous est la forme d'origine.** Les noms de champ `ui` et `herdr` restent, donc le message serde des clés connues (`validate_new_format.rs:215`) ne change pas.

```rust
/// A key ArmadAI no longer reads: any value is accepted and dropped (`ignored-*-key` warns).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ignored;

fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Ignored>, D::Error> {
    serde::de::IgnoredAny::deserialize(d)?;
    Ok(Some(Ignored))
}

// in Manifest
#[serde(default, deserialize_with = "present", skip_serializing)]
#[schemars(with = "serde_json::Value", extend("deprecated" = true))]
pub ui: Option<Ignored>,
// same for `herdr`
```

`#[deprecated]` de Rust n'est pas utilisé : il ferait échouer clippy à chaque lecture ; `extend` de schemars 1.x (version du workspace : 1.2.2) écrit la clé dans le schéma seul.

### D2. Où naît l'avertissement

Dans `check` (`crates/armadai-model/src/check.rs`), comme `grant-unsupported-rule` (629-641) : `o.emit(man, Severity::Warning, "ignored-ui-key", Some(("ui", true)), …, None)`. `check` tourne sur la vue fusionnée (pack compris) : une clé venue d'un pack avertit pareil, sans code de plus. `load_checked` jette les avertissements ; `link` les relit par `view.validate()` (déjà le cas pour `grant-*`).

### D3. Affichage par `link` et `unlink`

`link::load_project` (`cli/link.rs:77-81`) n'imprime que `grant-*`. On ajoute les deux codes par **égalité exacte**, pas par préfixe `ignored-` : `ignored-pack-file` existe et n'est pas affiché par `link` aujourd'hui. Une fonction `pub(crate) fn print_ignored_key_warnings(diags: &[Diagnostic])` dans `cli/link.rs`, appelée par `link` et `unlink`.

### D4. Repli de `unlink` sans manifeste

Constat (`unlink.rs:757-852`) : le repli filtre `ArtifactKind::Plugin`, ne touche jamais `settings.json`, et dit déjà `.armadai/plugins/armadai-ui/ not removed: no manifest records what link wrote there`. **Recommandation : ne rien changer.** Reconnaître le plugin par contenu exact demanderait d'embarquer les octets de chaque version passée du mod ; le message existant dit déjà quoi faire. Seule la constante `PLUGIN_DIR` doit survivre pour ce message.

### D5. Fonctions de `cli/flow.rs` partagées avec `flow status`

| Fonction | Utilisée aussi par | Sort |
|---|---|---|
| `statusline_main` (618-659), `subagent_statusline_main` (663-679) | rien | deviennent des stubs muets |
| `CHAIN_LIMIT` (607), `BAR_FAILED` (610) | rien | supprimés |
| `claude_adapter/statusline_chain.rs`, `claude_adapter/subagent_status.rs` | rien | supprimés |
| `session_runs` (716), paramètre `strict` | `line_runs` (`--line`), toujours `false` | reste ; branche `strict` (737-739) et paramètre supprimés |
| `stdin_raw` (582), `parse_object` (575), `stdin_json` (571) | `line_runs` (`--line`) | restent |
| `painted` (683) | `line_text` (`--line`), `paint_boxes` (`--watch`) | reste |
| `flow_status::line::line` | `line_text` (`--line`) | reste |

### D6. Le test du contrat Herdr devient un golden de `flow status --json`

`herdr_contract.rs` est la seule comparaison exacte de `flow status --json` sur un journal. On ne la perd pas : le fichier `contracts/herdr-armadai/flow-status.example.json` part dans `crates/armadai/tests/golden/flow-status/json.example.json` **sans changer un octet** (rename à 100 % dans `git diff -M`), la fixture `tests/fixtures/herdr-contract/` devient `tests/fixtures/flow-status-json/`, et un nouveau `tests/flow_status_json.rs` garde `the_example_is_the_document_of_the_fixture` et `outside_a_project_flow_status_json_exits_with_the_contract_code` (code de sortie écrit en dur, argv écrit en dur : ceux que lit aujourd'hui `contract.json`). Les tests propres au contrat (versions, licence, liste de fichiers) partent avec lui.

## Diagrammes

### Ce qui reste pour nettoyer, et par où ça passe

```mermaid
flowchart LR
    M["link-manifest.yaml (v1)\nProducedByKind::Plugin\nOwned.plugin, Owned.keys"]
    L["armadai link (nouveau)\nplan sans plugin ni statusLine"]
    U["armadai unlink"]
    RS["remove_stale\n(cli/link.rs)"]
    MS["merge_settings\nmerge_into(previous.plugin)\ngone_keys(statusLine)"]
    RP["remove_patch -> remove_entries\n(compile/patch.rs)"]
    F["unlink_via_fallback\n(sans manifeste)"]
    P[".armadai/plugins/armadai-ui/"]
    S[".claude/settings.json"]
    M -->|entrées Created précédentes| RS
    M -->|Owned précédent| MS
    L --> RS
    L --> MS
    RS -->|supprime si empreinte intacte| P
    MS -->|retire statusLine et 2 clés plugin si valeur intacte| S
    U -->|manifeste lu| RP
    RP --> S
    U -->|manifeste lu, entrée Plugin| P
    U -.->|manifeste absent| F
    F -.->|ne touche pas, le dit| P
```

Aucun de ces nœuds n'est écrit par ce lot : ils existent et restent. Le lot retire seulement ce qui **produisait** plugin, `statusLine` et texte Herdr. Le point à regarder : sans manifeste, rien n'est retiré, et c'est voulu (D4).

### Ordre des tâches

```mermaid
flowchart LR
    T1["T1 cli\nbarres d'état muettes"] --> T2["T2 adapter\ncompilation sans ui/herdr\n+ fixture rc.17"]
    T2 --> T3["T3 cli\ncommande herdr, enregistreur,\ncontrat -> golden json"]
    T3 --> T4["T4 schema\nchamps opaques, avertissements,\nschéma, codes, migrate"]
    T4 --> T5["T5 cli\nlink/unlink affichent\nles avertissements"]
    T5 --> T6["T6 cli\ndocs, CLAUDE.md, CHANGELOG"]
```

T2 avant T3 : `compile/claude.rs:606` lit `crate::herdr::LABEL_JOB`. T1 avant T2 : `statusline_chain.rs` lit `claude_settings::STATUS_LINE_COMMAND`. T3 avant T4 : `cli/herdr.rs` et `record.rs` lisent `herdr_enabled()`.

---

## Tâche 1 (`cli-specialist`) : commandes cachées de barre d'état muettes

**Fichiers** : `crates/armadai/src/cli/flow.rs`, `crates/armadai/src/cli/mod.rs` (doc des variantes 469-479), `crates/armadai/src/claude_adapter/mod.rs` (déclarations de modules), supprimés : `claude_adapter/statusline_chain.rs`, `claude_adapter/subagent_status.rs` ; tests : `crates/armadai/tests/flow_status_cli.rs`.

**Signatures**
```rust
// cli/flow.rs
// shortcut: silent for one version so settings.json files not relinked yet keep working; remove in the next version (#626).
pub fn statusline_main() -> anyhow::Result<()> { Ok(()) }
pub fn subagent_statusline_main() -> anyhow::Result<()> { Ok(()) }
fn session_runs(/* same, without `strict` */)
```

**Étapes**
- [ ] Remplacer les corps des deux fonctions par `Ok(())` : ni lecture de stdin, ni de l'état de flow, ni sortie.
- [ ] Supprimer `CHAIN_LIMIT`, `BAR_FAILED`, les deux modules `claude_adapter`, la branche `strict` de `session_runs` et le paramètre dans `line_runs`/`session_runs`.
- [ ] Réécrire la doc des deux variantes cachées de `cli/mod.rs` (« silent, kept one version for settings.json written by older versions »). `there_are_hidden_subcommands_to_strip` (659-671) reste tel quel.
- [ ] `flow_status_cli.rs` : retirer les tests de `__claude-statusline`/`__claude-subagent-statusline` (helpers 742-770 et suivants) ; garder intacts ceux de `--line`, `--watch`, `--json`.

**Tests attendus**
- `hidden_statusline_commands_are_silent` : projet avec un journal de flow ouvert (réutiliser le helper existant), stdin JSON de Claude Code, pour chacune des deux commandes : code 0, stdout vide, stderr vide (égalités exactes). Mutation : un `print!("x")` dans un stub, puis un `anyhow::bail!` : rouge chacun.
- Les tests `--line` existants passent sans modification. Mutation : remettre `strict=true` dans `line_runs` : un test `--line` doit rougir ; sinon le signaler (trou de couverture).

**Commit** : `refactor(cli): make the hidden status line commands silent stubs (#626)`

## Tâche 2 (`adapter-specialist`) : compilation sans `ui` ni Herdr, nettoyage prouvé

**Étape 0, avant toute modification du code** : capturer ce qu'écrit la version précédente.
- [ ] Sur la tête de la branche (code identique à 5a4ecd3 pour la compilation), `cargo build`, puis `armadai link --target claude` (HOME, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` jetables) dans un projet minimal avec `ui: { panel: true, flow_band: true, status_line: true, subagent_status_line: true }`, un `policy.delegation: strict`, un niveau `policy.grants` et un flow, et un `settings.json` initial qui porte une clé de l'utilisateur (`"model": "user-value"`) et un hook à lui.
- [ ] Copier le résultat (`.armadai/` avec `link-manifest.yaml` et `plugins/armadai-ui/`, `.claude/settings.json`, `CLAUDE.md`) dans `crates/armadai/tests/fixtures/linked-before-clean/`. Vérifier par `git check-ignore -v` qu'aucun fichier n'est ignoré (si `.armadai/` l'est, stocker sous `armadai/` et renommer à la copie). Vérifier qu'aucun chemin absolu ni nom de machine n'y figure (`/usr/bin/grep -rn '/Users/\|/home/'`).
- [ ] Garder aussi, pour le critère 6, le `settings.json` produit **sans** `ui` sur le même projet : il sert de référence octet pour octet.

**Fichiers**
- `compile/claude.rs` : retirer le bloc plugin (124-134), les lignes de rapport `herdr long commands` (247-254, 301-308), `herdr_link` (596), `long_commands_section` (602) et son appel (582), la branche `hc send` de `sessions_section` (634-647 : seule la forme `SendMessage` reste), le texte `flow {fid} session link` qui dépendait de `herdr_link` (261-265, forme non-Herdr seule), le test 1910.
- `compile/claude_settings.rs` : supprimer `status_line_value`, `STATUS_LINE_COMMAND`, `PLUGIN_NAME`, `PLUGIN_ENABLED_KEY`, `PLUGIN_MARKETPLACE_KEY`, `plugin_files`, `is_mod_file`, `PANEL_MOD`, `SUBAGENT_STATUS_LINE_COMMAND`, `plugin_settings_keys`, `keep_users_plugin`, `FoundPlugin`/`found_plugin`, `keep_users_status_line`, la partie `ui` de `native_settings` (367-388) et leurs tests (861, 873, 885, 1664, 1687, 1696-1844). **Garder** `Owned.plugin`, `is_plugin_key`, `plugin_keys`, `merge_settings`, `remove_entries` (commentaire de rétention). Ne pas toucher à `gate_entry`, `grant_entries`, `GRANT_GUARD_RULES`, `flow_status_entries`.
- `compile/mod.rs` : supprimer `herdr_long_commands_not_compiled` (160-170), `check_plugin_destination` (331) et ses tests (542, 584), `ArtifactKind::Plugin` si plus rien ne le construit (sinon clippy refuse la variante morte) ; garder `PLUGIN_DIR` (repli d'`unlink`, `remove_stale`, `trust_root`).
- `compile/opencode.rs` (287-319) et `compile/legacy_targets.rs` (213-245) : supprimer l'appel Herdr et les quatre blocs `ui.*`. Lecteurs confirmés par lecture : uniquement des lignes `not-compiled` ; rien d'autre n'y lit `ui`/`herdr`.
- `compile/report.rs:8` : reformuler la doc de `UI_CLAUDE_ONLY` (la constante reste, elle sert à `journal`, `session link`, `policy grants`, `delegation marker`).
- `cli/link.rs` : supprimer `marketplace_warning` (95-103) et l'import, `drop_plugin` (141-148), `Prepared.mod_elements` (43-45, 208-214, 1292), les blocs plugin et `statusLine` de `prepare` (268-398), l'appel `check_plugin_destination` (479-480), la branche `Plugin` de `not_written` (617-624). **Garder** `remove_stale` entier, branche `Plugin` comprise.
- `linker/manifest.rs` : supprimer `ProducedBy::plugin()` (80) ; garder `ProducedByKind::Plugin` avec un commentaire de rétention.
- `cli/unlink.rs` : rien hors un éventuel ajustement si `ArtifactKind::Plugin` disparaît (le filtre 781 devient sans objet) ; le message `PLUGIN_DIR not removed` reste (D4).
- Supprimés : `claude_adapter/marketplace_registry.rs`, `compile/ui/` (`armadai-ui-panel.js`, `.test.ts`), tests `link_panel.rs`, `link_status_line.rs`, `link_subagent_status_line.rs`, goldens `claude-ui.txt`, `claude-ui-panel.txt`, `claude-herdr-*.txt` (4) et dans `link_golden.rs` les tests 168, 182, 253, 268, 278, 294, 365, 426, 449, 474 et les helpers `herdr_project`, `ui_golden` (et celui de 542 s'il ne sert qu'eux). Dans les fixtures de golden restantes, toute clé `herdr:`/`ui:` est retirée et le golden ne doit pas bouger.
- Cargo : aucune dépendance ne devient inutile (mesuré : ces modules n'utilisent que std, serde_json, `crate::process`).

**Tests attendus** (nouveau fichier `crates/armadai/tests/link_cleans_previous_ui.rs`)
1. `relink_removes_what_the_previous_version_wrote` (critères 3 et 5) : copie de la fixture, `link --target claude` : code 0 ; `.armadai/plugins/` absent ; `settings.json` sans `statusLine`, `enabledPlugins.armadai-ui@armadai-ui`, `extraKnownMarketplaces.armadai-ui`, et égal **en entier** à la référence sans `ui` de l'étape 0 (clé et hook de l'utilisateur compris) ; le rapport contient chaque ligne `stale <chemin>: removed` attendue (lignes entières, liste exacte) ; le manifeste réécrit commence par `version: 1`. Mutations : (a) supprimer l'appel `merge_into(…, &previous.plugin)` de `merge_settings` : rouge ; (b) retirer `ProducedByKind::Plugin` : rouge (manifeste lu en `Fallback`, fichiers laissés) ; (c) retirer `statusLine` de `gone_keys` (ou faire ignorer `previous.keys`) : rouge. Ce test comble le trou mesuré par la spec (aucun test ne coupait `statusLine` au relink).
2. `unlink_alone_leaves_a_never_linked_project` (critère 3, second scénario) : `unlink` sur la fixture : arbre et `settings.json` identiques à l'état initial de l'étape 0 (avant tout link). Mutation : retirer `remove_from(d, &previous.plugin)` dans `remove_entries` : rouge.
3. `edited_plugin_file_and_status_line_stay` (critère 4) : modifier un fichier du plugin et la valeur de `statusLine` avant le `link` : les deux restent, le rapport nomme chacun (ligne entière : `claude: stale .armadai/plugins/armadai-ui/panel.json: approximated (stale file left in place: edited since link wrote it)` et, décidé par Dimitri, `claude: stale statusLine in .claude/settings.json: approximated (left in place: edited since link wrote it)`) ; un test voisin vérifie qu'une clé `native.claude` modifiée puis retirée ne produit pas la ligne `statusLine`. Mutation : forcer la suppression sans contrôle d'empreinte dans `remove_stale` : rouge.
4. `the_previous_manifest_is_read` (critère 5) : `lookup_target` sur la fixture rend `Found` avec une entrée `Plugin` et un `Owned.plugin` non vide (test unitaire dans `linker/manifest.rs` ou via la sortie de `unlink`). Mutation : renommer la variante `plugin` en serde : rouge.
5. Critère 6 : tous les goldens restants inchangés (`git diff --stat crates/armadai/tests/golden` ne montre que des suppressions). Mutation : retirer une entrée de `grant_entries` puis une de `gate_entry` : un golden rougit pour chacune.
6. `opencode_and_legacy_report_no_ui_or_herdr_line` : projet avec `ui:` et `herdr: true` (encore typés à ce stade), `link --target opencode` puis `codex` : aucune ligne de rapport commençant par `ui` ou `herdr`. Mutation : remettre un des blocs supprimés : rouge.

**Commit** : `refactor(compile): stop compiling ui and herdr, keep the clean-up of older links (#626)` ; fixture et tests dans le même commit (ou `test(link): …` séparé si `lead` préfère).

## Tâche 3 (`cli-specialist`) : commande `herdr`, enregistreur, contrat

**Fichiers** : `cli/mod.rs` (5, 111-115, 561), `main.rs:7`, `flow_status/record.rs` (`label_terminal` 301-329 et son appel 297) ; supprimés : `crates/armadai/src/herdr.rs`, `crates/armadai/src/cli/herdr.rs`, `contracts/herdr-armadai/` (après déplacement de l'exemple), `tests/herdr_cli.rs`, `tests/herdr_contract.rs` ; renommés : `tests/fixtures/herdr-contract/` en `tests/fixtures/flow-status-json/` (retirer `herdr:` de son `project.yaml` s'il y est), `contracts/herdr-armadai/flow-status.example.json` en `tests/golden/flow-status/json.example.json` ; nouveau : `tests/flow_status_json.rs` (D6). `link::targets_of` : le supprimer si `cli/herdr.rs` était son seul appelant (le compilateur le dira).

**Étapes**
- [ ] Retirer le sous-arbre `herdr` de clap et ses modules.
- [ ] Retirer `label_terminal` : `record` écrit la ligne du journal et rend, sans charger le projet.
- [ ] Déplacer l'exemple et la fixture par `git mv`, écrire `flow_status_json.rs`.
- [ ] `flow_record.rs` : remplacer les tests Herdr par un seul test (ci-dessous).

**Tests attendus**
- `flow_status_json.rs::the_example_is_the_document_of_the_fixture` : golden **inchangé** (rename à 100 %). Mutation : renommer une clé du document `--json` (dans le sérialiseur de `flow status`) : rouge.
- `flow_status_json.rs::outside_a_project_flow_status_json_exits_with_its_code` : code attendu en dur (celui de `contract.json`), stdout vide. Mutation : changer le code de sortie hors projet : rouge.
- `flow_record.rs::record_never_calls_hc_in_a_herdr_terminal` (critère 7) : `HC_TERMINAL_ID` posé, faux `hc` dans un `PATH` jetable qui écrit un fichier témoin, `project.yaml` avec `herdr: true` et un flow, événement `Mark` : code 0, stdout vide, ligne de journal égale à celle d'un projet sans `herdr`, fichier témoin absent. Mutation : ajouter dans `record` un `Command::new("hc").arg("label").status()` : rouge.
- `cli_help.rs` ou test existant de l'aide : `armadai herdr watch` et `armadai herdr open-team` : code 2, stderr contient la ligne clap `error: unrecognized subcommand 'herdr'` (ligne entière) ; aucune ligne de `armadai --help` ne contient `herdr`. Mutation : remettre la variante `Herdr` dans l'enum : rouge.

**Commit** : `refactor(cli): remove the herdr commands and the recorder label hook (#626)`

## Tâche 4 (`schema-specialist`) : modèle, avertissements, schéma, codes

**Fichiers** : `crates/armadai-model/src/types.rs` (D1 ; supprimer `Herdr`, son `Deserialize`, `HerdrConfig`, `HerdrSession`, `HERDR_KINDS`, `is_herdr_name`, `herdr_enabled`, `herdr_sessions`, `Ui`, `Ui::is_default` ; `is_false` reste s'il sert à `Sessions`), `check.rs` (supprimer 746-758, 773-831, 1141-1153 et l'import ligne 12 ; garder `nth_key_after`, qui sert à `standards` ; ajouter D2), `lib.rs` (réexports), `schemas/v1/project.schema.json` (régénéré par `cargo run -p armadai-model --example gen_schemas`), `docs/wiki/project-format.md` (exemple 58-67, prose 115-136, table : retirer les lignes 554, 585-588, ajouter les deux codes), `crates/armadai/src/migrate/convert.rs` (98, 100 : `ui: None, herdr: None`).

**Étapes**
- [ ] D1, puis D2 : dans `check`, après les contrôles du manifeste, un `emit` par clé présente, texte exact des contraintes globales, `hint` à `None`.
- [ ] Régénérer le schéma ; vérifier `properties.ui` et `properties.herdr` : valeur libre et `"deprecated": true` ; `$defs` sans `Ui`/`Herdr*`.
- [ ] Tests du modèle : supprimer `tests/herdr.rs`, les tests `ui_*` de `tests/load.rs` (559-705), `ui_is_written_only_when_it_is_not_the_default` et la ligne 368 de `tests/roundtrip.rs` ; dans `crates/armadai/tests` : `validate_new_format.rs:180-190` (`bad-document-folder`) et `list_inspect_init.rs:369` (`validate_rejects_a_non_boolean_ui_status_line`) deviennent des tests d'avertissement (ci-dessous). `validate_new_format.rs:215` ne doit pas changer (noms de champs gardés).
- [ ] `frozen/armadai-audit` : `cargo check --all-targets && cargo test`.

**Tests attendus** (nouveau `crates/armadai-model/tests/ignored_keys.rs`)
- `ui_and_herdr_of_any_value_warn_once_each` : table de cas, une valeur par cas, distinctes : `ui: { panel: "yes", unknown: [1, 2] }`, `ui: ~`, `ui: 7`, `herdr: true`, `herdr: { sessions: [{ name: "-x", kind: "nope" }] }`, `herdr: "text"` ; pour chacun : aucune erreur, exactement un diagnostic `Warning` de code `ignored-ui-key` (resp. `ignored-herdr-key`), message égal au texte décidé, sur la ligne de la clé. Mutations : (a) remplacer `deserialize_with = "present"` par le désérialiseur `bool` par défaut : `~`, `7` et les maps rougissent ; (b) retirer l'`emit` : rouge ; (c) changer un mot du message : rouge. Mesurer en plus `ui: !foo bar` et rapporter le résultat (non bloquant).
- `no_ignored_key_warning_without_the_keys` : projet sans `ui`/`herdr` : aucun diagnostic `ignored-*`. Mutation : émettre sans tester la présence : rouge.
- `the_writer_drops_ui_and_herdr` : lire un `project.yaml` avec les deux clés, réécrire par le writer canonique : texte égal au même projet sans elles. Mutation : retirer `skip_serializing` : rouge (`ui: null` écrit).
- `a_pack_key_warns_the_same` : si `pack.rs` expose la fusion pure (`merge_manifest_values`), fusionner un pack portant `ui:` sur un projet qui n'en a pas, charger, valider : même avertissement. Mutation : retirer l'`emit` `ui` : rouge.
- `schema.rs::committed_schemas_are_up_to_date` reste vert après régénération ; ajouter une assertion : `properties.ui.deprecated == true` et `properties.herdr.deprecated == true`. Mutation : retirer `extend("deprecated" = true)` d'un champ : rouge.
- Dans `crates/armadai/tests` : `validate --json` sur un projet avec les deux clés : code 0, tableau égal à exactement deux objets attendus (sévérité, code, message). Mutation : passer la sévérité à `Error` : rouge.

**Commit** : `feat(model): read ui and herdr as ignored keys with a warning (#626)`

## Tâche 5 (`cli-specialist`) : `link` et `unlink` affichent les avertissements

**Fichiers** : `crates/armadai/src/cli/link.rs` (`load_project` 68-91), `crates/armadai/src/cli/unlink.rs` (20-27 et 766-776).

**Signature**
```rust
// cli/link.rs
/// Prints the warnings `link` and `unlink` show: `grant-*` and the two ignored keys.
pub(crate) fn print_load_warnings(diags: &[armadai_model::Diagnostic])
```
Filtre : `Warning` et (`code.starts_with("grant-")` ou `code == "ignored-ui-key"` ou `code == "ignored-herdr-key"`) ; égalité exacte pour les deux codes (D3). `unlink` affiche une fois, dans `execute` : après `effective::open` sur un succès (`view.validate()`), sinon sur `armadai_model::validate(&root)` ; jamais dans `unlink_via_fallback` (déjà affiché).

**Tests attendus** (dans `crates/armadai/tests`, projet avec `ui:` et `herdr:`)
- `link_prints_the_ignored_key_warnings` (critère 2) : code 0 ; stderr contient exactement les deux lignes rendues (`file:line:col: warning[ignored-ui-key]: ui: this key …`), une fois chacune ; ni `.armadai/plugins/`, ni `statusLine`/`enabledPlugins`/`extraKnownMarketplaces` dans `settings.json`, ni ligne contenant `hc send` ou `hc run` dans `CLAUDE.md`. Mutation : retirer `ignored-ui-key` du filtre : rouge.
- `unlink_prints_the_ignored_key_warnings` : idem sur `unlink`. Mutation : retirer l'appel dans `unlink` : rouge.
- Sans objet (mesuré tâche 5) : `ignored-pack-file` n'est émis que par `init`, jamais par `validate` ; le test unitaire du filtre couvre le préfixe. Ancien texte : - `link_does_not_print_other_ignored_codes` : projet qui produit un `ignored-pack-file` (si un test existant en construit un, le réutiliser) : stderr de `link` inchangé par rapport à avant la tâche. Mutation : filtrer par préfixe `ignored-` : rouge. Si aucun projet de test ne sait produire ce code sans pack réseau, le dire et s'en tenir aux deux premiers tests.

**Commit** : `feat(cli): show ignored ui and herdr keys on link and unlink (#626)`

## Tâche 6 (`cli-specialist`) : documentation et CHANGELOG

**Fichiers** : supprimer `docs/wiki/herdr.md` et `docs/wiki/SUMMARY.md:13` ; `docs/wiki/link.md` (107-112, 167, 179-180, 448-457, 522 : retirer les lignes `ui`/`herdr` ; à 448-457, remplacer la section plugin par deux phrases : `link` et `unlink` retirent ce qu'une version précédente avait écrit, sans manifeste le dossier reste et le message le dit) ; `docs/wiki/flow-status.md` (243-245, 341-356) ; `CLAUDE.md` racine lignes 9 et 40 (commande `herdr`, modules `herdr.rs`/`cli/herdr.rs`) ; `CHANGELOG.md`.

**CHANGELOG** : le fichier n'a pas de section `Unreleased` (tête : `v1.0.0-rc.17`) ; la créer en tête. Texte proposé (à valider par Dimitri, question 1) :

```markdown
## Unreleased

### Changed

- The `ui` keys of `project.yaml` (`status_line`, `subagent_status_line`, `panel`, `flow_band`, `documents`) and the Herdr integration (the `herdr` key, `armadai herdr watch|open-team`, the terminal label set by the flow recorder) are removed. A `ui:` or `herdr:` key, in the project or its pack, is now read and ignored with one warning per key (`ignored-ui-key`, `ignored-herdr-key`): remove it from `.armadai/project.yaml`. The next `armadai link` or `armadai unlink` removes the status line and the `armadai-ui` plugin an earlier version wrote, except what you edited since, which it names. Delete the `herdr-armadai` mod by hand from your Herdr mods folder. The hidden status line commands print nothing and go in the next version. (#626)
```

**Contrôle de fin** : `rg -i herdr` ne trouve plus que `CHANGELOG.md`, les tests d'avertissement et de l'enregistreur, les specs et plans datés (historique). `rg -n 'status_line|flow_band|armadai-ui' crates docs/wiki` : seulement les commentaires de rétention et le message `PLUGIN_DIR`. Pas de test (documentation seule) ; la barrière passe.

**Commit** : `docs: remove the ui and herdr documentation and record the change (#626)`

## Couverture des critères d'acceptation

| Critère | Tâche(s) |
|---|---|
| 1 | T4 (`ignored_keys.rs`, `validate --json`) |
| 2 | T5, T2 test 6 |
| 3, 4, 5 | T2 tests 1 à 4 |
| 6 | T2 test 5 (goldens) |
| 7 | T3 (`flow_status_json.rs`, enregistreur), T1 (`--line`) |
| 8 | T3 (aide, clap), T1 (stubs) |
| 9 | T1 à T6 (suppressions), T6 (contrôle `rg`), barrière et `frozen` en T4 |
| 10 | T6 (CHANGELOG), T4 (schéma) |

L'essai réel (`trial.sh`) est préparé par `validator` après la revue de branche, sur le binaire de 5a4ecd3 puis le nouveau.
