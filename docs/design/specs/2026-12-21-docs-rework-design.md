---
type: deliverable
lot: docs-rework
state: draft
date: 2026-12-21
kind: spec
---

# Le dépôt applique ses propres normes de documents (lot `docs-rework`, issue #639, lot 3 des normes de documentation)

## 1. Intention

ArmadAI impose aux équipes qui l'utilisent un dossier de documents unique (`docs` dans `.armadai/project.yaml`), un en-tête, un nom `<AAAA-MM-JJ>-<lot>-<slug>.md`, un état et un index (lots 1 et 2, #635 et #637). Le dépôt ne s'applique rien de tout cela : 73 documents de spec et de plan vivent dans un dossier qui porte le nom d'un plugin désactivé, aucun n'a d'en-tête, et le nom de l'ancien plugin traîne dans le README, l'architecture, `CLAUDE.md`, le wiki, deux commentaires de code, le crate gelé et l'équipe locale. Dimitri a demandé le 2026-12-21 : « Peut-être faut-il remettre aux normes nos documents? histoire de respecter ce qu'on veut que les consumers appliquent », puis « virons complètement les mentions à [le nom de l'ancien plugin] et retravaillons le dossier docs ». Le plugin est désactivé.

**Décisions de Dimitri (2026-12-21, relayées par `lead`)** : dossier `docs/design` (il a refusé `docs/team` : « je ne vois pas ce que les specs et autres ont à foutre dans un dossier team ») ; versionné sauf `runs/` ; fichiers renommés à la norme ; en-têtes « selon le journal » ; méthode « script + table » ; CHANGELOG réécrit, pas de CI ; crate gelé : renommer le faux nom de plugin. Les neuf questions de la première version sont tranchées (§ « Décisions » en fin de spec).

```mermaid
flowchart LR
  A["l'ancien dossier<br/>specs 37, plans 29, archive 7<br/>0 en-tête"] -->|"git mv + en-têtes + liens"| B["docs/design<br/>(docs: {dir: docs/design, exclude: [runs]})"]
  B --> V["armadai validate : 0 erreur"]
  B --> C["armadai docs --check : 0 écart"]
  A -. "le nom de l'ancien plugin disparaît partout" .-> Z["git grep -il de ce nom : vide"]
```

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs**

1. Un seul dossier de documents, `docs/design`, déclaré par `docs: {dir: docs/design, exclude: [runs]}` dans `.armadai/project.yaml`, contient les specs, les plans, l'archive, `team.md` et `INDEX.md` ; `runs/` reste local et l'index ne le liste pas.
2. Chaque document de ce dossier a un en-tête valide (`type`, `lot`, `state`, `date`, `kind`), un nom conforme à la norme, et `armadai validate` rend 0 erreur sur le dépôt.
3. `armadai docs` génère `INDEX.md` dans ce dossier, et `armadai docs --check` rend 0.
4. Aucune mention du nom de l'ancien plugin dans les fichiers versionnés (dossier, README, ARCHITECTURE, CLAUDE.md, wiki, commentaires de code, tests, crate gelé), hors décision contraire de Dimitri sur l'historique (Q8).
5. Plus aucun lien cassé : les liens (3 liens Markdown, chemins en texte, commentaires de code) pointent vers les nouveaux emplacements.
6. L'équipe locale (`.armadai/`, `.claude/`, non versionnés) ne mentionne plus le mot non plus ; ces modifications sont listées à part (§4.7).

**Non-objectifs**

- Aucune modification du contenu des specs et des plans au-delà de l'en-tête, du renommage et des liens, sauf le nom de l'ancien plugin lui-même.
- Pas de fiches de run versionnées (décidé : `runs/` reste local) ; pas de `docs.types`, de gabarits (#634) ni de conformité Codex/Copilot (#631).
- Pas de déplacement du wiki (`docs/wiki`, `docs/theme`, `docs/ai-agent-prompt.md` : site de documentation, pas des documents d'équipe).
- Pas de nouveau code dans `armadai` : le lot n'utilise que les commandes livrées.

**Anti-objectifs**

- Ne pas perdre l'historique git des documents (déplacements par `git mv`).
- Ne pas committer ni ignorer quoi que ce soit côté `.armadai/` ou `.claude/` (non versionnés ici).
- Ne pas toucher au comportement du crate gelé `frozen/armadai-audit` : seulement le garder compilable.
- Aucun chemin absolu de machine ni contenu privé dans les documents (règle du dépôt public).

## 3. Contraintes

- Règles `armadai-rules` : dépôt public (rien de privé) ; `frozen/armadai-audit` : ne pas l'étendre, vérifier par `cd frozen/armadai-audit && cargo check --all-targets && cargo test` ; barrière complète avant push (les commentaires de `manifest.rs` et de son test touchent au code) ; entrée `CHANGELOG.md` (`Unreleased`, #639) ; essais avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés.
- Norme du wiki `team-docs.md` : seul un deliverable est nommé par règle ; le nom doit coïncider avec le `date` et le `lot` de son en-tête (`doc-bad-name`) ; `lot` : 1 à 40 caractères `[A-Za-z0-9.-]` ; `state` : `draft`, `final`, `obsolete`.
- Le worktree ne contient pas `.armadai/` ni `.claude/` (ignorés) : les mesures `validate` se font sur une copie jetable. Le `.armadai/project.yaml` du checkout principal porte `docs: {}` (ajouté localement le 2026-12-21) : il devient `docs: {dir: docs/design, exclude: [runs]}` ; la ligne n'est pas versionnée. L'entrée locale `docs/team/` de `.git/info/exclude` n'a plus d'objet (le dossier `docs/team` n'existe pas et n'existera pas) : elle est remplacée par `/docs/design/runs/` (§4.7).
- Wiki : le job `Test sync script` lit tout lien `.md` du wiki comme une source (leçon du lot 2) : un lien du wiki vers un document de spec doit rester une URL absolue vers GitHub, comme aujourd'hui.

## 4. Conception

### 4.1 État mesuré (2026-12-21, master 9949fdf)

| Mesure | Valeur |
|---|---|
| l'ancien dossier, `specs` / `plans` / `archive` | 37 / 29 / 7 documents (73 en tout) |
| documents avec en-tête `---` | 0 sur 73 |
| `docs/wiki` / `docs/theme` / `docs/ai-agent-prompt.md` | 15 / 2 + 6 polices (aucun .md) / 1 |
| noms conformes à `AAAA-MM-JJ-<slug>.md` | 66 sur 66 (specs et plans) ; les 7 de l'archive ont aussi une date |
| `validate`, `docs.dir` sur l'ancien dossier | 73 erreurs, toutes `doc-missing-header` (37 specs, 29 plans, 7 archive) |
| `validate`, `docs.dir: docs` | 89 erreurs (73 + 15 wiki + `ai-agent-prompt.md`) |
| `validate`, `docs.dir: docs` + `exclude: [wiki]` | 74 erreurs |
| `armadai docs --check` (dir `docs`, exclude wiki) | `index ... would write (0 documents)`, `74 documents have no readable header` |
| fichiers versionnés mentionnant le nom de l'ancien plugin | 54 : 40 dans le dossier (29 plans, 10 specs, 4 archive, comptés par `git grep -il`), wiki `agent-format.md`, ARCHITECTURE (2 lignes), CHANGELOG (1), CLAUDE.md (2), README (1), `crates/armadai/src/linker/manifest.rs` (1), `crates/armadai/tests/link_manifest.rs` (1), `frozen/armadai-audit/` (3 fichiers, 5 lignes) |
| liens Markdown réels vers l'ancien dossier | 3 : README:145, ARCHITECTURE:13, wiki agent-format:170 (URL GitHub absolue) |
| chemins en texte vers l'ancien dossier | CHANGELOG:580, ARCHITECTURE:18, CLAUDE.md:11 et :43 (5 chemins), `frozen/armadai-audit/README.md` (1), 2 commentaires de code vers l'archive (`manifest.rs:7`, `link_manifest.rs:2`), plans vers specs (33 références dans 29 plans), specs vers specs (7), archive (4) |
| mentions dans le crate gelé | 4 lignes de données de test (`scope.rs` 3, `audit_scopes.rs` 1) : de faux chemins de cache de plugin `.claude/plugins/cache/official/example-plugin/6.3.0/skills/...`, plus 1 ligne du README ; ce ne sont pas des chemins de documents |
| `.armadai/` local (checkout principal) | `agents/analyst.md` 3, `agents/architect.md` 2, `agents/lead.md` 2, `templates/checker.md` 1, `skills/armadai-rules/SKILL.md` 1, `skills/diagrams/SKILL.md` 2, `skills/briefing/SKILL.md` 2 (plus `state/journal-*.jsonl` et `state/claude/*.jsonl`, historique : à laisser) |
| `.claude/` local | copie compilée par `link` des fichiers ci-dessus (`agents/reviewer`, `guardian`, `validator` en plus : à vérifier à la source), `CLAUDE.md` du dossier 2 lignes |
| règle d'ignorance | pas de règle `docs/team` dans `.gitignore` (lignes `/.armadai/` et `/.claude/` seulement) ; `docs/team/` est ignoré par `.git/info/exclude` local (journal du lot, non revérifié ici) |

Remarque : les noms ne donnent pas le lot de façon fiable. Ils portent parfois `lot-` (`lot-v1a-security-defects`), parfois non (`dogfood-team`, `graph-improvements`) ; le suffixe `-design`, `-frame`, `-research` est le genre du document, pas le lot ; spec et plan d'un même lot ont des dates différentes dans 4 cas (flow-status-watch-animated, models-table-455, v1f, et les lots step1 à step3 dont les plans sont dans l'archive). Les identifiants de lot du journal (`14`, `c`, `v1-a`) ne sont pas ceux des noms.

### 4.2 Dossier cible et déclaration

Décidé : `docs/design`, déclaré `docs: {dir: docs/design, exclude: [runs]}` (ce n'est pas le défaut `docs/team`, donc `dir` est explicite ; `exclude: [runs]` garde les fiches locales hors de l'`INDEX.md` versionné, décision D1 du plan, Dimitri, 2026-12-21). Les 66 specs et plans y entrent avec les 7 documents d'archive ; `team.md` et `INDEX.md` y sont versionnés ; `runs/` reste local. Le wiki, le thème et `ai-agent-prompt.md` restent dehors (`dir` n'est jamais `docs`). Sous-dossiers conservés : `specs/`, `plans/`, `archive/`.

`runs/` local : ArmadAI n'ignore ni ne commite jamais rien (règle du lot 1). Décidé : une entrée `/docs/design/runs/` dans `.git/info/exclude`, étape locale hors diff (§4.7). Ce fichier vit dans le dossier git commun : il vaut pour tous les worktrees de ce clone (à mesurer, critère 6) ; un autre clone doit refaire l'entrée.

`.armadai/project.yaml` n'est pas versionné ici : la déclaration `docs` est donc locale, et `validate`/`docs --check` ne peuvent pas la juger en CI (décidé : pas de CI pour l'instant, voir R4). Le dépôt n'exerce la norme que sur le poste de Dimitri tant que l'équipe n'est pas versionnée ; le lot le dit plutôt que de le cacher. `team.md` n'est écrit par `link` que sur un poste où l'équipe est liée : pour le versionner, le plan le génère avec `INDEX.md` sur une copie jetable qui porte `.armadai/` (plan, T6) et le commite ; après la fusion, le `link` du checkout principal le trouve `up-to-date` (plan, § 6).

### 4.3 En-têtes

Pour chaque document, un en-tête de ce modèle :

```markdown
---
type: deliverable
lot: <lot>
state: final
date: 2026-10-09
kind: spec
---
```

- `date` : la date du nom d'origine. `lot` : l'identifiant du journal quand il existe, sinon le nom du fichier sans date ni genre (la table lot par document est un livrable du plan). `state` : `final` pour un lot fusionné, `obsolete` pour l'archive et les documents dépassés. `kind` : `spec`, `plan`, `frame` ou `research`. `run` : omis (aucun run de ces lots n'est enregistré dans le dépôt).
- Les documents qui servent plusieurs lots portent `lots: [<lot>, <autre>]`, `lot` en premier (ex. un document de cadre).

### 4.4 Noms

Décidé : renommer. Norme : `<date>-<lot>-<slug>.md`, `date` et `lot` pris de l'en-tête, slug en `a-z0-9-` (`design`, `plan`, `frame`, `research`). Exemples si le lot est le nom sans `lot-` : spec `2026-12-18-normes-docs-design.md`, plan `2026-12-18-normes-docs-plan.md` (le plan gagne le slug `plan`), cadre `2026-11-04-orchestrator-ui-frame.md`. Renommer coûte les 40 chemins en texte entre plans et specs, qu'un script réécrit ; sans renommage, `doc-bad-name` apparaît sur tout document dont le nom n'est pas `<date>-<lot>-<slug>` (mesure : 0 des 73 documents n'est en défaut tant que l'en-tête n'existe pas, car la règle ne s'applique qu'aux documents qui en ont un ; à mesurer sur copie dès que les en-têtes sont posés).

### 4.5 Mentions à retirer

| Où | Action proposée |
|---|---|
| ancien dossier | déplacé ; son nom disparaît |
| README:145, ARCHITECTURE:13 et :18, CLAUDE.md:11 et :43, `frozen/armadai-audit/README.md`, wiki `agent-format.md:170` | chemin réécrit vers le nouveau dossier ; le wiki garde une URL GitHub absolue |
| `manifest.rs:7`, `tests/link_manifest.rs:2` | commentaire réécrit vers le nouvel emplacement de l'archive |
| `frozen/armadai-audit` `scope.rs`, `audit_scopes.rs`, README | faux chemin de plugin renommé en nom neutre (`example-plugin` ou équivalent) ; décidé ; `cargo check --all-targets && cargo test` du crate restent verts |
| CHANGELOG:580 | décidé : chemin et phrase réécrits |
| plans, specs, archive (40 fichiers) | chemin de dossier réécrit ; si le mot vise le plugin et non un chemin, la phrase est reformulée |

### 4.6 Méthode

Décidé : script + table. Un script jetable (hors dépôt, dans le dossier temporaire de session) lit une table `ancien chemin -> lot, state, kind, nouveau nom`, fait les `git mv`, ajoute l'en-tête, puis réécrit les chemins en texte et les liens. La table est relue par Dimitri avant que le script ne soit appliqué. Vérification sur une copie jetable (`scratch.sh`, `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés), puis sur le worktree. Le script n'entre pas dans le dépôt.

### 4.7 Côté local (hors dépôt, à lister dans le rapport)

Éditions à faire dans `.armadai/` du checkout principal : `agents/analyst.md`, `agents/architect.md`, `agents/lead.md`, `templates/checker.md`, `skills/armadai-rules/SKILL.md`, `skills/diagrams/SKILL.md`, `skills/briefing/SKILL.md` ; puis `armadai link --target claude` pour que `.claude/` suive (le mot dans `.claude/agents/reviewer|guardian|validator.md` vient d'une source à retrouver). Les chemins de l'ancien dossier de specs et de plans, dans les agents et les skills, deviennent ceux du nouveau dossier. Rien n'est versionné ; les journaux `.armadai/state/` sont de l'historique et ne changent pas. Étapes locales, hors diff, après la fusion (plan, § 6) : `docs: {}` devient `docs: {dir: docs/design, exclude: [runs]}` dans `.armadai/project.yaml` ; dans `.git/info/exclude` (dossier git commun, donc tous les worktrees de ce clone), l'entrée `docs/team/` est remplacée par `/docs/design/runs/` ; un autre clone refait cette entrée. Les agents `docs: write` (analyst, architect, marqués par Dimitri) écriront alors sous `docs/design` : leur consigne compilée suit le `dir`, et le chemin donné par `lead` à l'appel prévaut (les specs et plans vont sous `specs/` et `plans/`).

## 5. Critères d'acceptation

1. `git ls-files` sur l'ancien dossier ne liste rien et le dossier n'existe plus.
2. `git grep -il` du nom de l'ancien plugin ne rend aucun fichier (CHANGELOG et crate gelé compris, décidés) ; la spec elle-même a été nettoyée du mot en même temps.
3. Les 66 specs et plans et les 7 documents d'archive sont sous `docs/design` (`specs/`, `plans/`, `archive/`), déplacés par `git mv` (`git log --follow` retrouve leur historique).
4. Chaque document du dossier commence par un en-tête `---` avec `type`, `lot`, `state` et `date` valides (`armadai validate`, 0 `doc-missing-header`).
5. `armadai validate` du dépôt, avec `docs: {dir: docs/design, exclude: [runs]}` déclaré, sort 0 et ne rend aucune erreur `doc-*` (mesuré sur une copie avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés).
6. `armadai docs` écrit `docs/design/INDEX.md`, qui liste les 75 documents (les 73 d'origine, cette spec et le plan du lot, mesure du plan) et `team.md` si `link` l'a écrit, sans aucune fiche `runs/` ; une seconde exécution rend `up-to-date` et `armadai docs --check` sort 0. Avec l'entrée `/docs/design/runs/` posée dans `.git/info/exclude` (étape locale), `git check-ignore -v docs/design/runs/x.md` lancé depuis le worktree répond que le chemin est ignoré par ce fichier, et `git check-ignore docs/design/INDEX.md` ne répond rien.
7. Aucun lien Markdown ni chemin en texte du dépôt ne pointe vers un fichier qui n'existe plus : vérification sur les chemins `docs/` de README, ARCHITECTURE, CLAUDE.md, wiki, CHANGELOG, plans, specs, commentaires de code (script de vérification rejoué par `validator`).
8. La barrière complète est verte (`fmt`, `clippy`, `test`, `build -p armadai-core`, `build -p armadai-model`) et le crate gelé aussi (`cd frozen/armadai-audit && cargo check --all-targets && cargo test`).
9. Le wiki se construit comme avant : le job `Test sync script` de la CI reste vert.
10. La liste des modifications locales de `.armadai/` et `.claude/` est dans le rapport, `grep -rli` du nom de l'ancien plugin dans `.armadai .claude` n'y rend plus que les journaux d'historique, et `armadai link --target claude` passe.

Procédure hors critères : l'essai réel avec Dimitri (`trial.sh` + `TRIAL.md`) porte sur `validate` et `docs --check` d'une copie du dépôt migré.

## 6. Risques

- **R1, liens cassés** : 40 renvois entre plans et specs, 3 liens, 8 chemins en texte, 2 commentaires. Un renommage ajoute au risque. Parade : table ancien/nouveau et vérificateur de liens du critère 7.
- **R2, lot deviné** : les noms ne donnent pas le lot ; un mauvais `lot` fausse l'index et la table du plan. Parade : la table est relue par Dimitri.
- **R3, états inventés** : `final` ou `obsolete` d'un ancien document est un jugement. Parade : règle simple (Q3) plutôt qu'un cas par cas.
- **R4, équipe non versionnée** : `.armadai/project.yaml` n'est pas versionné, donc la CI ne peut pas lancer `validate` ni `docs --check` sur le dépôt ; la norme ne tient que localement. Parade : le dire (Q8) ; hors périmètre ici de versionner l'équipe.
- **R5, historique** : un déplacement sans `git mv`, ou un renommage et une édition dans un même commit, brouille `git log --follow`. Parade : un commit de déplacement, puis un commit d'en-têtes et de liens.
- **R6, crate gelé** : renommer une donnée de test casse un test d'audit si le nom entre dans une assertion. Parade : la commande de contrôle du critère 8.
- **R7, dépôt public** : `team.md` (noms d'agents, flows) entre dans le dépôt public ; les fiches de run (agents, REF, sessions) restent locales : l'ignorance de `runs/` (`.git/info/exclude`, décidé) vaut pour tous les worktrees de ce clone mais pas pour un autre clone, qui peut commiter une fiche par erreur tant qu'il n'a pas posé l'entrée ; prix du choix, assumé.
- **R8, mesure de `docs/design`** : `validate` n'a pas été relancé avec `dir: docs/design` (le dossier n'existe pas avant le déplacement). Par construction, le résultat avant en-têtes est celui de `dir` sur l'ancien dossier (73 `doc-missing-header`) ; le résultat après migration est le critère 5, mesuré par le plan.

## Décisions (Dimitri, 2026-12-21)

| Q | Décision |
|---|---|
| Q1 dossier | `docs/design` (`docs/team` refusé) ; versionné « sauf `runs/` » ; `team.md` et `INDEX.md` dedans |
| Q2 noms | renommer à `<date>-<lot>-<slug>.md` |
| Q3 états | « selon le journal » : `final` pour un lot fusionné, `obsolete` pour l'archive et les documents dépassés |
| Q4 lot | identifiant du journal, sinon nom du fichier |
| Q5 kind | `spec`, `plan`, `frame`, `research` |
| Q6 généré | `team.md` et `INDEX.md` versionnés, `runs/` local |
| Q7 méthode | script jetable + table relue par Dimitri avant application |
| Q8 CHANGELOG, CI | CHANGELOG réécrit ; pas de `validate` ni `docs --check` en CI |
| Q9 crate gelé | renommer le faux nom de plugin (4 lignes de test, 1 de README), puis `cargo check --all-targets && cargo test` du crate |
| Q10 `runs/` local | `.git/info/exclude` (`/docs/design/runs/`), pas `.gitignore` ; étape locale hors diff (§4.7) |
| D1 du plan, `runs/` et l'index | « exclude: [runs] (Recommandé) » : `docs: {dir: docs/design, exclude: [runs]}`, pour que l'`INDEX.md` versionné ne liste pas les fiches locales |

Aucune question en attente. Statut : prête pour le cadre (`frame`).

## Historique : première version des questions (avant les réponses du 2026-12-21, caduques sauf le choix retenu)

1. **Dossier cible et versionné ?** (Q1)
   - a) `docs/team` versionné : défaut de la norme, `docs: {}` suffit ; il faut retirer `docs/team/` de `.git/info/exclude`. Recommandé : le dépôt montre l'exemple qu'il demande aux autres.
   - b) `docs/specs` + `docs/plans` : impossible, `dir` est un seul dossier.
   - c) un autre nom de dossier unique (par ex. `docs/lots`) : même effet, déclaration `docs: {dir: docs/lots}`.
   - d) `docs/team` ignoré (ou lien vers un dossier extérieur) : les specs et plans quittent le dépôt public ; coûte l'historique de 73 documents et les liens du README et de CLAUDE.md.
   Change : l'emplacement de tout, la déclaration, la règle d'ignorance.
2. **Renommer les fichiers selon la norme ?** (Q2)
   - a) Oui, `<date>-<lot>-<slug>.md` (spec `-design`, plan `-plan`, cadre `-frame`) ; recommandé : c'est le seul moyen que `doc-bad-name` serve à quelque chose ; coût : réécrire environ 50 références, `git log --follow` suffit à garder l'historique.
   - b) Non, garder les noms : aucun lien à réécrire, mais le nom ne vaut plus la règle que nous imposons (le lot n'y est pas) ; `validate` rendrait `doc-bad-name` à moins d'exclure les anciens.
3. **États des documents passés et archivés ?** (Q3)
   - a) `final` pour tout lot fusionné, `obsolete` pour l'archive (7 documents) et pour les documents dépassés ; recommandé.
   - b) `final` pour les 73.
   - c) cas par cas, document par document (coûte une table plus longue à relire).
4. **Quel `lot` pour les anciens documents ?** (Q4)
   - a) l'identifiant du journal quand il existe (`v1-a`, `14`, `c`...), sinon le nom du fichier sans date ni genre (`step0-retrait-surfaces`, `dogfood-team`) ; recommandé.
   - b) toujours le nom du fichier sans date ni genre.
   - c) un lot générique par époque (`step0`..`step4`, `v1`) : un document de cadre ou de recherche rejoint son lot par `lots:`.
5. **Valeurs de `kind` ?** (Q5)
   - a) `spec`, `plan`, `frame`, `research` (le genre du document) ; recommandé : l'index se regroupe alors par genre.
   - b) pas de `kind` : l'index met tout dans `(no kind)`.
   - c) en plus `archive` pour les 7 documents d'archive (au lieu d'un sous-dossier).
6. **`team.md`, `INDEX.md` et fiches de run : versionnés ou non ?** (Q6)
   - a) versionner `team.md` (écrit par `link`) et `INDEX.md` (écrit par `docs`), pas de fiche de run (elles dépendent d'enregistrements locaux, voir le wiki) ; recommandé.
   - b) versionner tout, fiches de run comprises (noms d'agents, REF, identifiants de session dans un dépôt public).
   - c) ne rien versionner de généré : ajouter `team.md`, `INDEX.md` et `runs/` à l'ignorance ; l'index n'est alors jugé que sur le poste.
   `team.md` n'est écrit que par `link`, donc il n'apparaît que si l'équipe est liée ici.
7. **Script ou à la main ?** (Q7)
   - a) un script jetable hors dépôt, avec une table `ancien -> lot, state, kind, nouveau nom` relue par Dimitri ; recommandé : 73 documents et environ 50 références, le risque d'oubli est à la main.
   - b) à la main, document par document : plus lent, mêmes résultats.
   - c) script à garder dans `scripts/` pour les consommateurs qui adoptent la norme : hors périmètre, à ouvrir en issue.
8. **CHANGELOG et wiki : l'historique ?** (Q8)
   - a) CHANGELOG:580 : réécrire le chemin (le lien doit rester utile) et la phrase ; les entrées des versions publiées gardent leur sens sans le mot ; recommandé. Le wiki n'a que la ligne d'`agent-format.md`, à corriger.
   - b) garder l'historique du CHANGELOG tel quel (c'est de l'histoire) et ne corriger que ce qui est cliquable ; le critère 2 en garde alors une ligne.
   - Et : faut-il ajouter `armadai validate` et `armadai docs --check` à la CI ? Comme `.armadai/` n'est pas versionné, ce serait un contrôle sans projet ; recommandé : non pour ce lot, en parler quand l'équipe sera versionnée (R4).
9. **Crate gelé `frozen/armadai-audit` ?** (Q9)
   - a) renommer le faux chemin de plugin des 4 lignes de test et la ligne du README, puis vérifier `cargo check --all-targets && cargo test` du crate ; recommandé : « complètement » le demande, et c'est de la donnée de test.
   - b) ne pas y toucher (gelé), le critère 2 garde ces fichiers.

## Questions ouvertes

- Q1 à Q10 : tranchées (tableau « Décisions »). Aucune question restante.
- À mesurer au plan : `git check-ignore -v` depuis un worktree avec l'entrée posée (non mesuré ici : l'entrée n'est pas posée et `.git/info/exclude` est hors périmètre de l'analyse).
- À mesurer au plan, sans enjeu produit : `doc-bad-name` sur les 73 documents une fois les en-têtes posés ; origine de la mention dans `.claude/agents/reviewer|guardian|validator.md` (source dans `.armadai/` introuvable par le seul `grep` des fichiers) ; un `docs.dir` hors défaut a-t-il un impact sur `link` (`team.md`) ?
- La règle d'ignorance locale (`.git/info/exclude`) n'a pas été relue ici : le journal du lot la dit, non mesurée ; sans objet pour `docs/team`.
