---
type: deliverable
lot: clean
state: final
date: 2026-12-17
kind: spec
---

# Lot clean : retrait de l'interface Claude (`ui.*`) et de l'intégration Herdr

## 1. Intention

ArmadAI est un compilateur : il ne lance pas d'agents et n'a ni TUI ni interface. Pourtant il porte encore deux couches d'affichage : les clés `ui.*` (panneau, documents, bandeau de flow, barres d'état, plugin `armadai-ui` avec son mod JavaScript) et l'intégration Herdr (clé `herdr`, `herdr watch`/`open-team`, étiquette posée par l'enregistreur de flow, contrat `contracts/herdr-armadai/`). Elles coûtent du code, des tests, des goldens, une page de wiki et une étape de release, pour un affichage qui n'est pas le métier du compilateur.

Dimitri a validé le retrait le 2026-12-17, avec la règle de compatibilité « Avertir et ignorer » : une clé ancienne d'un `project.yaml` existant est lue, ignorée, avec un avertissement qui dit de la retirer ; `link` et `unlink` nettoient ce que les versions précédentes ont écrit. Rien ne casse pour un utilisateur. Ce lot passe avant le lot des normes de documentation.

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs**
1. Retirer `ui.panel`, `ui.documents`, `ui.flow_band`, `ui.status_line`, `ui.subagent_status_line` : compilation, plugin `armadai-ui`, mod JS, commandes cachées `__claude-statusline` et `__claude-subagent-statusline`, chaîne de barre d'état, lecture du registre de marketplaces de Claude Code.
2. Retirer la clé `herdr` de `project.yaml` et tout ce qu'`link` en tirait (texte Herdr du bloc `CLAUDE.md`), les commandes `herdr watch` et `herdr open-team`, le hook d'étiquette de l'enregistreur de flow, `contracts/herdr-armadai/` et son test, la page `docs/wiki/herdr.md`.
3. Garder lisible un `project.yaml` qui porte encore `ui` ou `herdr` : clé lue, ignorée, un avertissement par clé, jamais d'erreur.
4. Faire nettoyer par `link` et `unlink` ce que les versions précédentes ont écrit pour ces clés (fichiers du plugin, entrées de `settings.json`).
5. Dire dans `CHANGELOG.md` et les notes de version ce qui disparaît et ce que l'utilisateur doit faire (retirer les clés, supprimer à la main le mod Herdr installé).

**Non-objectifs**
- `flow status` (y compris `--json`, `--watch`), `flow stats`, `journal`, sessions et l'enregistreur `armadai __record-flow-event` restent tels quels, hors le hook Herdr.
- Le dépôt séparé du mod `herdr-armadai` : aucun code ici (voir section 4.7).
- `frozen/armadai-audit/` : seulement le garder compilable si une dépendance bouge.
- Aucune nouvelle fonctionnalité d'affichage de remplacement.

**Anti-objectifs**
- Casser le chargement d'un projet ancien (le modèle est en `deny_unknown_fields` : supprimer les champs sans règle de lecture le ferait échouer).
- Toucher au gate de délégation, aux niveaux `grant`, aux hooks de ces deux fonctions, ou aux clés `native.claude` de l'utilisateur.
- Laisser un fichier ou une clé d'un ancien `link` orphelin dans un projet.
- Nommer un pack privé ou son contenu dans le dépôt public.

## 3. Contraintes

- Règles du dépôt (`armadai-rules`) : barrière complète ; un test ajouté se mute ; un champ rendu inerte se vérifie contre tous ses lecteurs avant adoption (règle du 2026-12-04, voir risque R1) ; manifeste en `version: 1`, champs optionnels seulement, un test lit un manifeste écrit par la version précédente ; un code de diagnostic publié n'est jamais renommé ; texte d'une ligne nouvelle de sortie proposé au plan et validé par Dimitri ; entrée `CHANGELOG.md` sous `Unreleased` avec numéro d'issue ; rien de privé dans le dépôt public.
- `armadai-model` reste pur ; `cargo build -p armadai-core` et `-p armadai-model` passent seuls.
- Essais : `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés.
- Branche `feature/clean-ui-herdr`, base `master` 5a4ecd3.

## 4. Conception

### 4.1 Ce que le dépôt contient aujourd'hui (carte mesurée, à confirmer par le plan)

Mesures de cette étape (lecture du code et `rg -c` par un agent Explore) :

- **Manifeste** (`crates/armadai/src/linker/manifest.rs`) : `ProducedByKind` est un enum fermé (`agent`, `coordinator`, `skill`, `command`, `prompt`, `native`, `plugin`), sans variante attrape-tout. Un `kind` inconnu fait échouer la lecture du manifeste entier, qui est alors traité comme absent (`Lookup::Fallback`) : `unlink` ne touche plus aux fichiers partagés (`settings.json`).
- **Fichiers partagés** : ce que `link` ajoute à `.claude/settings.json` est enregistré en valeurs exactes dans `PatchedFile { kind: SettingsHooks(Owned) }` : `Owned.keys` (dont `statusLine`) et `Owned.plugin` (`enabledPlugins.armadai-ui@armadai-ui`, `extraKnownMarketplaces.armadai-ui`).
- **Nettoyage déjà en place** : `merge_settings` (`compile/claude_settings.rs`) retire par valeur ce que `previous: Owned` possédait et que le nouveau plan ne veut plus (`gone`, `gone_keys`, `merge_into` pour `plugin`) ; `remove_stale` (`cli/link.rs`) supprime les fichiers `Created` du manifeste précédent que le nouveau `link` ne produit plus, si leur empreinte est intacte, y compris les fichiers `Plugin` (confiance à la racine du projet) ; sinon il les laisse et le dit. `unlink` fait de même depuis le manifeste.
- **Herdr** : `link` n'écrit aucun fichier pour Herdr ; il n'écrit que du texte dans le bloc `CLAUDE.md` (paragraphe `### Sessions` de `hc send`, consigne des commandes longues). Le mod est copié à la main par l'utilisateur dans `~/.config/herdr-app/mods/` : ArmadAI n'y écrit jamais.
- **Modèle** : `Manifest.ui: Ui` (`types.rs:116`, `Ui` aux lignes 236-251), `Manifest.herdr: Option<Herdr>` (`types.rs:120`, type `Herdr` à désérialisation manuelle, `HerdrConfig`, `HerdrSession`) ; codes concernés dans `check.rs` : `bad-document-folder` (`ui.documents`), `invalid-herdr-session-name`, `duplicate-herdr-session`, `unknown-herdr-kind` (erreurs), `herdr-session-link-address` (avertissement). Il existe un `Severity::Warning` (`diag.rs`).
- **Avertissements affichés par `link`** : `load_project` (`cli/link.rs`) n'imprime que les avertissements dont le code commence par `grant-` ; `validate` les imprime tous.
- Volumes (mots `herdr`) : `herdr.rs`, `cli/herdr.rs`, `flow_status/record.rs`, `compile/claude.rs` (15), `compile/mod.rs` (4), `opencode.rs`, `legacy_targets.rs`, `migrate/convert.rs`, tests `herdr_cli.rs`, `herdr_contract.rs`, `armadai-model/tests/herdr.rs`, `flow_record.rs` (30), goldens `claude-herdr-*.txt`, `link_golden.rs` (39). Volumes (`ui`) : `claude_settings.rs` (44 lignes liées, fichier de 1848 lignes qui porte aussi le gate et les `grant`), `compile/mod.rs`, `legacy_targets.rs`, `opencode.rs`, `statusline_chain.rs`, `marketplace_registry.rs`, `compile/ui/armadai-ui-panel.js` et son test, tests `link_panel.rs`, `link_status_line.rs`, `link_subagent_status_line.rs`, goldens `claude-ui*.txt`.

### 4.2 Modèle (`armadai-model`) : lire, ignorer, avertir

- `ui` et `herdr` restent acceptés à la lecture **avec n'importe quelle valeur** (y compris une valeur qui ne respecte plus l'ancien format) : aucune erreur de structure, aucun contenu validé. Les anciens codes d'erreur (`bad-document-folder`, `invalid-herdr-session-name`, `duplicate-herdr-session`, `unknown-herdr-kind`) ne sont plus émis ; ils quittent la table de `docs/wiki/project-format.md` (retirés, pas renommés).
- Les types `Ui`, `Herdr`, `HerdrConfig`, `HerdrSession`, `herdr_enabled`, `herdr_sessions` disparaissent du modèle ; il ne garde qu'un champ opaque par clé (le plan choisit la forme), non écrit par le writer canonique : un `project.yaml` réécrit par `armadai` perd ces clés.
- Un avertissement `Severity::Warning` par clé présente, sous deux codes : `ignored-ui-key` et `ignored-herdr-key` (kebab-case, sans verbe d'action, ajoutés à la table de `project-format.md`). Texte proposé, à valider par Dimitri (question 1) :
  - Décidé par Dimitri (2026-12-17, « Une ligne par clé ») : une ligne par clé, `ui: this key is no longer supported by ArmadAI and is ignored; remove it from .armadai/project.yaml`, même forme pour `herdr`.
  - Une clé venue d'un pack porte le même avertissement (décidé : « Même avertissement »).
- `validate`, `link` et `unlink` affichent ces avertissements sur stderr ; `link` doit donc afficher aussi ces deux codes (aujourd'hui seuls ceux en `grant-` sortent de `load_project`). Le code retour reste 0. `--json` de `validate` les porte avec leur code.
- `herdr-session-link-address` disparaît : un `session_link` est toujours un `SendMessage`.
- Schéma JSON (`schemas/v1/project.schema.json`, régénéré par l'exemple `gen_schemas`) : `ui` et `herdr` y restent, marqués obsolètes (`deprecated`), sans contenu décrit.
- `migrate` n'écrit plus `ui`/`herdr` (`convert.rs`).

### 4.3 Compilation (`crates/armadai`)

- Claude : plus de plugin, de mod, de `statusLine`, de clés `enabledPlugins`/`extraKnownMarketplaces`, plus de lignes de rapport `ui.*` ni `ui marketplace`, plus de texte Herdr dans le bloc `CLAUDE.md`. Les hooks du gate, des `grant` et de l'enregistrement de flow (`flow_status_entries`, `gate_entry`, `grant_entries`, `GRANT_GUARD_RULES`) ne changent pas d'un octet.
- OpenCode, Codex, Copilot : plus aucune mention de `ui`/`herdr` (lignes `not-compiled` éventuelles incluses) ; les lecteurs de `ui` dans `opencode.rs` et `legacy_targets.rs` sont à examiner un par un avant de les retirer (risque R1).
- `ProducedByKind::Plugin`, `Owned.plugin`, `PatchKind::SettingsHooks` et la logique de retrait par valeur **restent**, en lecture seule, avec un commentaire disant qu'ils servent à nettoyer le travail des versions précédentes. Le manifeste reste en `version: 1`.
- `statusline_chain.rs`, `marketplace_registry.rs`, `cli/link.rs::marketplace_warning` et `drop_plugin`, `found_plugin`, `keep_users_plugin`, `keep_users_status_line`, `plugin_files`, `plugin_settings_keys` (écrivains) sont supprimés ; les chemins qui ne servaient qu'au retrait restent.
- Enregistreur de flow (`flow_status/record.rs` autour des lignes 301-327) : le hook d'étiquette Herdr est retiré ; l'enregistreur continue d'écrire exactement les mêmes événements, ne rien imprimer, sortir 0.
- CLI : `herdr` quitte l'arbre des commandes (`cli/mod.rs`, `main.rs`), `armadai herdr` devient « unrecognized subcommand » de clap ; `__claude-statusline` et `__claude-subagent-statusline` restent une version comme commandes cachées muettes : aucune sortie, code 0, sans lire l'état de flow ; elles sont retirées à la version suivante (décidé par Dimitri, « Muettes une version »). Le plan les marque d'un commentaire de retrait.

### 4.4 Nettoyage des fichiers déjà écrits : par le manifeste

Constat : le mécanisme existe. Il n'y a pas de logique de retrait nouvelle à écrire, seulement à ne pas détruire.

- **Premier `link` après mise à jour** (le plan `compile` ne produit plus ni plugin ni `statusLine`) : `remove_stale` retire les fichiers `armadai-ui` dont l'empreinte est intacte et les dossiers vides que `link` avait créés ; `merge_settings` retire de `settings.json` `statusLine` et les deux clés de plugin que le manifeste possédait ; un fichier ou une valeur modifiés depuis sont laissés en place et rapportés (ligne `stale ...`, statut `approximated`). Tout est affiché dans le rapport de `link`.
- **`unlink` direct** après mise à jour (sans `link` entre) : mêmes retraits depuis le manifeste ; les entrées `Plugin` et `Owned.plugin` sont encore comprises, c'est pourquoi ces types restent.
- **Sans manifeste** (clone neuf, manifeste illisible) : `unlink` retombe sur son repli (`Lookup::Fallback`), qui ne touche pas aux fichiers partagés ; ce repli se contente de ne rien casser. Le plan décide si le repli reconnaît par contenu exact les fichiers du plugin ; ce n'est pas exigé.
- **Texte Herdr du bloc `CLAUDE.md`** : le bloc est réécrit à chaque `link` : le texte disparaît au premier `link`. Le mod Herdr installé à la main sous `~/.config/herdr-app/mods/` n'est jamais écrit ni supprimé par ArmadAI ; les notes de version disent de le retirer.
- **Mod/plugin d'un projet dont l'utilisateur a modifié les fichiers** : laissés, signalés.
- Les `settings.json` d'utilisateurs qui n'ont pas relancé `link` gardent un `statusLine` qui appelle `armadai __claude-statusline` : la commande muette ne casse rien jusqu'au prochain `link`, qui retire la clé.

### 4.5 Ce qui reste intact (à prouver, pas à supposer)

Lecture de l'état de flow, `flow status`/`stats`/`--json`, `journal`, sessions, `__record-flow-event`, `__claude-policy-gate`, `__claude-grant`, `policy.grants`, `pack`, `models`, `graph`. Les commandes cachées de barre d'état lisaient l'état de flow : le plan vérifie quelles fonctions partagées (`cli/flow.rs:618,663`, rendu `flow status --line`) servent aussi à `flow status` avant de supprimer quoi que ce soit.

### 4.6 Documentation

- Supprimer `docs/wiki/herdr.md` et son entrée de `SUMMARY.md` ; retirer `ui`/`herdr` de `link.md`, `project-format.md` (exemple de manifeste, prose, table des codes), `flow-status.md`.
- `CHANGELOG.md`, `Unreleased`, sous `Changed` : une entrée par retrait (clés `ui.*`, intégration Herdr, commandes cachées), une pour la règle d'avertissement, avec numéro d'issue (à ouvrir par `lead`).
- Mesuré : aucun script ni `.mise.toml` ne met à jour `contracts/herdr-armadai/contract.json` (sa `provenance` est écrite à la main, `armadai 1.0.0-rc.17`), et `.github` ne cite ni herdr ni ui. L'affirmation « la release met à jour le contrat » est donc fausse ; seule la doc de release éventuelle est à vérifier par le plan.
- Aussi à nettoyer : `CLAUDE.md` de la racine (lignes 9 et 40, liste des commandes et mention de `herdr.rs`), le dossier de fixtures `crates/armadai/tests/fixtures/herdr-contract`, les mentions dans `list_inspect_init.rs` et `validate_new_format.rs`.
- Le contrat disait que les clés de `flow status --json` ne sont jamais renommées : le retrait du test `herdr_contract.rs` n'enlève pas cette stabilité, qui reste couverte par le critère 7 (comparaison avant/après).
- Trou de couverture mesuré : aucun test existant ne coupe `ui.status_line` puis relance `link` pour vérifier le retrait de `statusLine` (seul `unlink` est testé) ; le critère 3 le comble avec un test neuf, à muter.
- La skill `armadai-rules` contient des règles Herdr et de mod tiers (essai Herdr, extension d'un outil tiers, appel d'un outil tiers) devenues sans objet : `framer` les révise avec Dimitri, hors de ce lot de code ; `lead` relance `armadai link` après.

### 4.7 Le mod `herdr-armadai` (dépôt public séparé)

Aucun code ici. Fait : à la demande de Dimitri, le dépôt GitHub `herdr-armadai` est déjà archivé (2026-12-17, lecture seule, public) ; pas de changement de README possible ni demandé. Le mod continue de fonctionner avec les versions d'ArmadAI antérieures à ce lot ; les notes de version le disent.

## 5. Critères d'acceptation

Tous se jouent dans un projet temporaire avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` jetables.

1. `armadai validate` sur un `project.yaml` portant `ui:` (avec n'importe quelle valeur, dont une invalide à l'ancien format) et `herdr:` rend le code 0 et imprime exactement un avertissement `ignored-ui-key` et un `ignored-herdr-key`, textes validés par Dimitri ; sur un projet sans ces clés, aucun avertissement de ce genre.
2. `armadai link --target claude` sur ce même projet rend 0, imprime les mêmes deux avertissements, n'écrit ni `.armadai/plugins/`, ni `statusLine`, ni `enabledPlugins`, ni `extraKnownMarketplaces`, et le bloc `CLAUDE.md` ne contient aucune consigne `hc send`/`hc run`.
3. Un projet lié par la version précédente avec `ui.panel`, `ui.flow_band`, `ui.status_line` et `ui.subagent_status_line` (manifeste écrit par `master` 5a4ecd3), puis `armadai link` avec la nouvelle version : le rapport liste les retraits (`stale ...: removed`), `.armadai/plugins/armadai-ui/` n'existe plus, `settings.json` n'a plus `statusLine` ni les deux clés de plugin et garde chacune de ses autres clés et ses hooks. Même scénario avec `armadai unlink` seul : état identique à un projet jamais lié.
4. Même scénario, mais un fichier du plugin et la valeur de `statusLine` modifiés à la main avant le `link` : ils restent en place et le rapport les nomme.
5. Le manifeste de la version précédente est lu sans retomber sur `Lookup::Fallback` (test avec un manifeste écrit par la version précédente, entrées `plugin` et `Owned.plugin` comprises) ; le manifeste écrit par la nouvelle version reste `version: 1`.
6. Hooks du gate (`__claude-policy-gate`), des `grant` (`__claude-grant`, règles `deny` de garde) et de l'enregistrement de flow : les `settings.json` produits par la nouvelle version sont identiques octet pour octet à ceux de `master` 5a4ecd3 sur des projets `policy.delegation: strict`, avec `policy.grants` et avec flows (goldens inchangés sur ces parties).
7. `armadai flow status --json`, `flow status` et `flow stats` sur un journal d'exemple donnent la même sortie qu'avant ; `armadai __record-flow-event` écrit les mêmes événements, ne rend rien sur stdout et sort 0, y compris dans un terminal Herdr simulé (variable `HC_TERMINAL_ID` posée, faux `hc` dans `PATH` : le faux `hc` n'est jamais appelé).
8. `armadai herdr watch` et `armadai herdr open-team` rendent l'erreur clap « unrecognized subcommand » ; `armadai --help` ne cite ni `herdr` ni `ui` ; les deux commandes cachées de barre d'état n'impriment rien et rendent 0, même avec un état de flow présent.
9. Le dépôt ne contient plus `contracts/herdr-armadai/`, `docs/wiki/herdr.md`, `compile/ui/`, `statusline_chain.rs`, `marketplace_registry.rs`, ni les tests `herdr_cli.rs`, `herdr_contract.rs`, `link_panel.rs`, `link_status_line.rs`, `link_subagent_status_line.rs` ; `rg -i herdr` ne trouve que `CHANGELOG.md`, les tests des avertissements et les notes d'historique ; la barrière passe (fmt, clippy, tests, builds `armadai-core` et `armadai-model`) et `frozen/armadai-audit` compile (`cargo check --all-targets`).
10. `CHANGELOG.md` (`Unreleased`, `Changed`) décrit chaque retrait avec numéro d'issue, dit de retirer `ui:` et `herdr:` du `project.yaml` et de supprimer à la main le mod Herdr installé ; le schéma `schemas/v1/project.schema.json` est régénéré sans erreur de test et marque les deux clés obsolètes.

Essai réel avec Dimitri : un script `trial.sh` joue les critères 1 à 4 et 6 à 8 sur un projet jetable lié par le binaire précédent puis par le nouveau, et imprime `OK`/`DIFFERENT` par bloc. Aucun outil tiers n'est lancé.

## 6. Risques

- **R1 : un lecteur de `ui` oublié.** `compile/mod.rs` (12 mentions), `legacy_targets.rs` (8) et `opencode.rs` (8) lisent `ui` ou en parlent ; avant de les retirer, le plan liste chaque lecteur (règle du 2026-12-04). Visible par : un test de golden OpenCode/Codex/Copilot qui change.
- **R2 : `claude_settings.rs` mélange le plugin, le gate et les `grant`.** Visible par : critère 6 (goldens des hooks inchangés). Mutation attendue : retirer une entrée de gate ou de `grant` doit faire rougir.
- **R3 : manifeste illisible.** Supprimer `ProducedByKind::Plugin` ou `Owned.plugin` ferait lire le manifeste précédent comme absent et laisserait des fichiers (critère 5).
- **R4 : barre d'état orpheline.** Un `settings.json` non relié appelle une commande cachée : neutralisée par les commandes muettes d'une version ; elles doivent être retirées à la version suivante (à suivre).
- **R5 : un pack privé porte `ui:`.** Ses utilisateurs recevront l'avertissement sans pouvoir le corriger eux-mêmes ; le pack se met à jour de son côté. Les packs ne sont jamais nommés ici.
- **R6 : dépendance cachée du flow status.** Visible par : critère 7 ; le plan nomme les fonctions partagées avant suppression.
- **R7 : dépendances devenues inutiles** (parseur de registre, etc.) : à retirer de `Cargo.toml` seulement si le lock rétrécit sans paquet nouveau.

## Questions ouvertes

- Questions 1 à 4 tranchées par Dimitri le 2026-12-17 (texte des avertissements, commandes muettes une version, dépôt du mod déjà archivé, même avertissement pour un pack) : voir 4.2, 4.3, 4.7.
- Forme exacte du champ opaque `ui`/`herdr` dans le modèle (plan).
- Le repli sans manifeste doit-il reconnaître par contenu les fichiers du plugin (plan, non exigé).
- Numéro d'issue du lot (à ouvrir par `lead`).
- Contrôles non faits à cette étape : internes de `remove_patch` (`compile/patch.rs:357`), lecteurs de `ui` dans `opencode.rs`/`legacy_targets.rs` (le rapport dit qu'ils ne font que rapporter `not-compiled` via `UI_CLAUDE_ONLY` et `herdr_long_commands_not_compiled` de `compile/mod.rs` : à confirmer), doc de release.
