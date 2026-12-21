# Lot v1-d : la dette d'avant la clôture v1

## 1. Intention

Dimitri, 2026-11-20 : toutes les issues ouvertes entrent dans la v1, en cinq lots, à traiter avant la clôture #260. v1-a, v1-b et v1-c sont fusionnés. v1-d regroupe cinq issues anciennes (#469, #458, #424, #406, #379), écrites avant le refocus de l'étape 0. Aucune n'a de commentaire. Chacune a été revérifiée dans le code de master `4962990` ; le résultat change le lot : une issue est caduque, deux sont à moitié réglées, une est une fonction et non de la dette. Le lot est donc plus petit que ses issues ne le laissent croire. Dimitri, 2026-12-03 : #469 se livre par documentation de `native` (« Documenter native (Recommandé) »), #458 par le retrait de l'inerte (« Retirer l'inerte (Recommandé) »). Ces deux décisions fixent les critères 6 à 8 et la PR 3 ; l'essai réel est supprimé.

## 2. Objectifs, non-objectifs, anti-objectifs

Objectifs
1. Fermer #406 avec la preuve qu'elle est caduque.
2. #424 : un test rougit dès que la liste de vendeurs de l'invariant d'échelle et les vendeurs que `classify_model_tier` sait classer divergent.
3. #379 : plus aucun test ne prend `env_lock()` (ni ne touche une variable d'environnement) puis la restaure à la main ; tous passent par le garde RAII partagé.
4. #458 : retirer ce qui est encore inerte et que rien ne lit (voir 4.2), et dire pour le reste pourquoi il reste.
5. #469 : documenter `native: {claude: {isolation: worktree}}` (déjà fonctionnel), avec les deux pièges de la doc, et le fixer par un test. Décision de Dimitri, 2026-12-03 : « Documenter native (Recommandé) ».

Non-objectifs
- Aucune modification de `frozen/armadai-audit/`.
- Pas de nouveau champ de `project.yaml`, ni de champ `isolation` dans le modèle, ni de ligne de rapport nouvelle : `isolation` passe par `native.claude`.
- Pas de suppression de `OrchestrationConfig` : `migrate` la lit (voir 4.2).
- Pas de lecture de l'outil `Agent` ni d'autres champs de frontmatter de subagent (`effort`, `memory`, `background`, `maxTurns`...) : hors lot.

Anti-objectifs
- Ne pas casser `migrate` d'un projet hérité : ses fixtures doivent donner le même résultat.
- Ne pas perdre silencieusement de clés dans le fichier de config d'un utilisateur.
- Un test qui ne peut pas échouer : chaque test ajouté est muté.

## 3. Contraintes

- `armadai-rules` : barrière complète ; mutation de chaque test ajouté, rejouée par un tiers ; `armadai-model` reste pur ; un code de diagnostic ajouté entre dans la table de `docs/wiki/project-format.md` ; sortie machine et manifeste versionnés (champs ajoutés, jamais retirés) ; texte visible nouveau validé par Dimitri au plan.
- Les tests d'environnement partagent `env_lock()`, non réentrant : deux gardes sur un thread bloquent sans message.
- Les corps d'issue sont des affirmations anciennes : seules les mesures ci-dessous font foi.

## 4. Conception

### 4.1 Mesure des cinq issues (master `4962990`, worktree `fix/v1d-debt`)

Le dépôt n'a plus que trois crates (`armadai`, `armadai-core`, `armadai-model`) : `armadai-providers` et `orchestration/es/` n'existent plus.

**#406, cinq copies de la branche de résolution de modèle : caduque.** Les quatre sites `crates/armadai-core/src/orchestration/es/{direct,ring,blackboard,hierarchical}.rs` n'existent plus ; `cli/run.rs` ne porte plus la branche (`run_single_agent` et `--pipe` absents) ; la branche `latest:auto` / `raw_model == "latest:auto"` n'apparaît nulle part sous `crates/`. `resolve_tier_placeholder` n'est définie qu'à `crates/armadai-core/src/model_resolution.rs:226` et n'a aucun appelant hors de ce fichier (tests aux lignes 539-580). Copies aujourd'hui : 0. Proposition : fermer, avec ce commentaire de preuve (mesure par grep, reproductible).

**#424, `CLASSIFIED_VENDORS` : inchangée.** `crates/armadai-core/src/model_resolution.rs:1291` (`["anthropic","google","openai"]`, module de tests), un seul lecteur, la boucle de `assert_the_tier_ladder_does_not_invert` (ligne 1342, fonction à 1331). `classify_model_tier` (ligne 18) a trois bras de `match provider` (anthropic 31, google 42, openai). Aucun test ne compare les deux ensembles. Latente, non active (les deux ensembles sont égaux aujourd'hui).

**#379, restauration d'environnement à la main : à moitié réglée.** Le garde existe (`crates/armadai-core/src/test_support.rs` : `IsolatedConfigDir` l.75, `IsolatedProjectDir` l.169). L'issue en comptait 19 ; il en reste 9 sous `env_lock()` plus 1 sans verrou (mesure de l'analyste, à rejouer au plan) :
- `armadai-core/src/config.rs:459` et `:478` ;
- `armadai-core/src/skill.rs:333` et `:372` (ces deux-là font `remove_var` au lieu de restaurer la valeur d'origine) ;
- `armadai-core/src/registries.rs:743` ;
- `armadai/src/starters_registry/mod.rs:1678` et `:2000` (`LC_ALL`) ;
- `armadai/src/cli/pack_test.rs:463` ;
- `armadai/src/cli/init.rs:812` ;
- `armadai-core/src/starter.rs:845` (`test_env_var_starters_dirs`) : aucun verrou, aucun `serial` ; seule protection, un commentaire (lignes 841-844) qui demande `--test-threads=1`. C'est le pire des dix : un test qui écrit une variable d'environnement en parallèle des autres.
Le cas voisin de l'issue (`ProjectsDirGuard`, `NoHomeGuard`) n'existe plus. Le garde partagé ne couvre peut-être pas `LC_ALL` (variable hors `ARMADAI_*`) : à mesurer au plan, un `with_var` existe (l.114).

**#458, champs inertes : à moitié réglée.**
- Réglé : `RegistriesConfig.agents` et `RegistryKind::Starters` absents (`registries.rs:59-68`) ; `LinkAgent.scope`/`stacks` absents (`linker/mod.rs:38`, aucun `#[allow(dead_code)]` dans `linker/`) ; l'URL `swarm-festai` n'apparaît plus (grep `festai`, hors `target` et `.git`) ; les commentaires « (default: … ) » périmés visés n'existent pas (seul reste `orchestration/mod.rs:89`, `vote_weight`, exact).
- Reste, inerte : `ProjectDefaults.mode` (`crates/armadai-core/src/project.rs:27`, lu seulement par des tests, lignes 588, 600, 607) et `ProjectDefaults.orchestration` / `OrchestrationDefaults` (lignes 30, 40-47, doc « read by no command »).
- Reste, mais lu : `OrchestrationConfig` (`orchestration/mod.rs:105`, dont `timeout` l.149) est lu par `armadai/src/migrate/convert.rs:405` et par les fixtures `migrate/*/.armadai/config.yaml` : l'issue disait « à retirer à l'étape 2 », mais `migrate` en dépend encore. Il reste.
- Reste, et peut-être visible : `UserConfig` (`config.rs:93`) n'a que `starters_dirs` et `model_tiers`, sans `#[serde(flatten)]` : si `config starters-dir add|remove` réécrit le fichier, les clés inconnues (dont la section `audit:` du crate gelé) sont perdues. À reproduire avant tout : le constat de l'issue n'est pas rejoué ici.

**#469, `isolation` : une fonction, pas de la dette.**
- Documentation officielle (lue par un agent le 2026-12-03, `https://code.claude.com/docs/en/sub-agents`, tableau « Supported frontmatter fields » ; extraits via un modèle de lecture, à reprendre mot pour mot dans le plan avant citation) : `isolation` existe, optionnel, une seule valeur, `worktree` : « Set to `worktree` to run the subagent in a temporary git worktree, giving it an isolated copy of the repository. By default, the copy branches from your default branch rather than the parent session's `HEAD`. Claude Code can remove the worktree if the subagent makes no changes ». Page `.../worktrees`, section « Isolate subagents with worktrees » : exemple `isolation: worktree` en frontmatter de `.claude/agents/refactorer.md` ; worktree sans changement supprimé, avec changements conservé jusqu'au balayage périodique (`cleanupPeriodDays`) ; base par défaut la branche par défaut du dépôt distant, sauf `worktree.baseRef: "head"`.
- Deux pièges mesurés dans cette doc, qui touchent notre usage : (a) un subagent isolé part de la branche par défaut, pas de la branche du lot, sauf `worktree.baseRef: "head"` ; (b) il ne charge pas le `CLAUDE.md` ni `.claude/rules/` de son worktree. Un agent de l'équipe qui travaille sur une branche de lot n'y voit donc pas son travail en cours.
- Non lu : la fin de la page sub-agents, la référence des plugins (le champ n'est ni listé ni dit ignoré pour un subagent de plugin).
- Code : `isolation` est absent du modèle (`AgentFront`, `crates/armadai-model/src/types.rs:350-381` : description, title, tier, temperature, tags, skills, slots, capabilities, journal, native, from, vars), de `claude.rs`, `opencode.rs` et du wiki. Mais le passage natif fonctionne déjà : `native.claude` est fusionné dans la frontmatter du subagent par `merge_native` (`compile/mod.rs:65-85`, aucune liste blanche, refus d'une collision avec une clé générée), rapporté « agent X native, merged into the subagent frontmatter » (`claude.rs:~485`). Donc `native: {claude: {isolation: worktree}}` produit aujourd'hui la bonne frontmatter ; ce qui manque est une forme portable, validée et documentée (l'issue disait « non vérifié » en octobre : c'est maintenant vérifié côté doc).
- Autres cibles : OpenCode ne porte aucun équivalent mesuré (rien dans `opencode.rs`, qui n'émet que description, mode, temperature, permission et le natif). Codex et Copilot rapportent par agent et par champ (`legacy_targets.rs:120-185` : `agent {id} capabilities|skills|slot|tier|native`, `not-compiled`). Un champ portable demanderait une ligne `agent {id} isolation` `not-compiled` sur ces trois cibles (raison à valider), comme ces champs-là.

### 4.2 Ce que le lot change, crate par crate

- `armadai-core` (tests) : #424 (test de cohérence des deux ensembles) ; #379 (les dix sites passent par `IsolatedConfigDir`, ou un garde voisin ajouté à `test_support.rs` pour `LC_ALL` si le garde actuel ne le couvre pas). `skill.rs` : la restauration devient fidèle (valeur d'origine).
- `armadai-core` (code) : #458, retrait de `ProjectDefaults.mode` et `.orchestration` / `OrchestrationDefaults` ; un vieux projet qui les déclare doit rester lisible par `migrate` (à mesurer au plan : si le chargeur hérité les refuse une fois retirés, il les ignore explicitement) ; `UserConfig` : clés inconnues conservées si le défaut se reproduit. Décision de Dimitri, 2026-12-03 : « Retirer l'inerte (Recommandé) » (`OrchestrationConfig` reste, `migrate` le lit).
- `armadai` : un test de bout en bout de `link` avec `native: {claude: {isolation: worktree}}` (frontmatter `.claude/agents/<id>.md` contenant `isolation: worktree`).
- `docs/wiki` : la page qui décrit `native` (à identifier au plan) gagne l'exemple `isolation: worktree` et les deux pièges de 4.1.
- `armadai-model` : aucun changement.

### 4.3 Découpage en PR

1. PR tests (#379 + #424) : aucun changement de comportement ; relecture simple.
2. PR dette (#458 restant) : touche le chargeur hérité et la config utilisateur ; indépendante.
3. PR #469 : wiki et un test, indépendante des deux autres.
La PR 1 peut partir seule. Fermeture de #406 : un commentaire d'issue par `lead`, sans PR. #469 se ferme à la fusion de la PR 3.

## 5. Critères d'acceptation

1. #406 : `grep -rn 'raw_model == "latest:auto"' crates/` ne rend aucune ligne, et l'issue est fermée avec cette sortie en commentaire.
2. #424 : ajouter un quatrième bras de vendeur à `classify_model_tier` sans l'ajouter à la liste de l'invariant fait échouer `cargo test -p armadai-core` ; retirer un vendeur de la liste le fait échouer aussi ; sur master, le test est vert.
3. #379 : `grep -rn 'env_lock()' crates/` ne trouve plus de test qui appelle `set_var`/`remove_var` hors d'un garde (la liste de la section 4.1 est vide), y compris `starter.rs`.
4. #379 : un test dont l'assertion échoue après sa modification d'environnement laisse la variable à sa valeur d'origine (test du garde, muté en retirant le `Drop`).
5. #379 : `cargo test --no-fail-fast` passe 5 fois de suite sans échec ni blocage.
6. #458 : `ProjectDefaults.mode` et `.orchestration` / `OrchestrationDefaults` ne sont plus dans `crates/` (grep) ; `armadai migrate` sur chaque fixture de `crates/armadai/tests/fixtures/migrate/` donne la même sortie qu'avant (golden inchangés) ; `OrchestrationConfig` est toujours là, lu par `migrate`.
7. #458 : après `armadai config starters-dir add <dir>` puis `remove <dir>`, un fichier de config contenant une clé inconnue (`audit:`) la contient encore ; si le défaut n'est pas reproduit au plan, ce critère est retiré et l'issue le dit.
8. #469 : un agent avec `native: {claude: {isolation: worktree}}` produit, après `armadai link --target claude`, un `.claude/agents/<id>.md` dont la frontmatter contient la ligne `isolation: worktree` et un rapport « agent <id> native » `compiled` ; un test le fixe (rouge si `merge_native` cesse de transmettre la clé) ; le wiki donne l'exemple et dit les deux pièges (branche de départ, `CLAUDE.md` du worktree non chargé).
9. La barrière complète passe sur chaque PR, `cargo build -p armadai-core` et `-p armadai-model` compris.

## 6. Risques

- Le décompte de #379 (10) vient d'une grep de l'analyste, pas d'une exécution : un site `set_var` sans `env_lock()` peut échapper à la grep ; le critère 3 le vérifie par grep après coup, et le plan rejoue le décompte.
- Retirer `ProjectDefaults.mode` peut rendre illisible un projet hérité qui le déclare : à mesurer sur le chargeur hérité (fixtures `migrate`) avant de retirer ; s'il les refuse, il doit les ignorer explicitement.
- Le piège de base de l'isolation (4.1 a) peut surprendre : un agent isolé ne voit pas la branche du lot. Le wiki doit le dire (critère 8).
- La doc officielle évolue (champs ajoutés par version) ; l'extrait est daté du 2026-12-03 et n'a été lu que par un modèle intermédiaire.

## Questions ouvertes

- Le comportement des subagents de plugin (champ `isolation` supporté ou ignoré) n'est pas lu.
- Le défaut de `UserConfig` (clés perdues) est à reproduire avant d'écrire le correctif.
