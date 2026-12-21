---
type: deliverable
lot: docs-rework
run: lot#docs-rework
state: final
date: 2026-12-21
kind: plan
---

# Plan du lot docs-rework (#639) : le dépôt applique ses propres normes de documents

- Spec : `docs/design/specs/2026-12-21-docs-rework-design.md` (nom après migration ; tableau « Décisions »).
- Cadre : rendu par `framer` le 2026-12-21 (hors dépôt). Décisions : `armadai journal show --lot docs-rework` (réponses de Dimitri, ligne MANDATE de `lead` qui tranche les questions 1, 3 à 7 du cadre).
- Worktree `armadai-docs3`, branche `feature/docs-rework`, tête de départ c9a67ad.

**Convention d'écriture de ce plan.** Le plan est versionné et le critère 2 exige que `git grep -i` ne trouve plus le nom de l'ancien plugin. Ce nom n'est donc jamais écrit ici : il est noté **`P`**. L'ancien dossier est `docs/P/`. Le script, hors dépôt, contient le nom en clair.

## 0. Mesures de départ (2026-12-21, par `Explore`, worktree à c9a67ad)

| Mesure | Valeur | Écart avec la spec |
|---|---|---|
| fichiers suivis sous `docs/P/` | 74 : `specs` 38, `plans` 29, `archive` 7 | la spec dit 37 specs, 73 en tout : elle ne compte pas sa propre spec, ajoutée depuis |
| documents à migrer | 75 : les 74 et ce plan | ce plan entre au commit T0 |
| journaux de lot (`.armadai/state/journal-*.jsonl`, noms seuls) | 14, c, clean, docs-rework, herdr-mod, herdr-w, herdr, normes-docs-2, normes-docs, saphyr3, v1-a, v1-b, v1-c, v1-d, v1-f | `herdr-w` et `saphyr3` n'ont aucun document |
| mentions du plugin lui-même dans le dossier | 13 lignes « sous-skill requise » à la ligne 3 de 13 plans (11 en anglais, 2 en français), plus `.P/` (dossier local) dans le plan step0, ligne 53 | |
| hors du dossier | ARCHITECTURE:13 et :18, CHANGELOG:580, CLAUDE.md:11 et :43, README:145, `manifest.rs:7`, `tests/link_manifest.rs:2`, wiki `agent-format.md:170` (URL GitHub), `frozen/armadai-audit/README.md:39`, `scope.rs:565`, `:618`, `:663`, `tests/audit_scopes.rs:700` | conforme |
| crate gelé : une assertion porte-t-elle sur le nom ? | non : les 4 lignes écrivent de faux chemins ; l'assertion voisine (`scope.rs:668`) teste `contains("plugins/data")` | R6 devient faible |
| `.github/` | aucune mention | |
| `docs/wiki/team-docs.md` | ne cite pas l'ancien dossier ; ses `docs/team` décrivent le défaut du produit | à ne pas toucher |
| texte compilé de la consigne `docs` | suit `{dir}` (`compile/docs.rs:10` et `:25`) ; `docs/team` n'y figure que dans les tests | aucun code à changer |
| `CLAUDE.md` | `H` dans le worktree, `S` (skip-worktree) dans le checkout principal | voir § 6 |
| `.git/info/exclude` (dossier git commun) | `graphify-out/`, `/data/`, `.graphifyignore`, `.P/`, `/docs/team/` | |
| `.armadai/project.yaml` (checkout principal) | ligne 11 : `docs: {}` | |
| origine du mot dans `.claude/agents/reviewer|guardian|validator.md` | les trois agents sont `from: checker` : la source est `.armadai/templates/checker.md:17` | question ouverte de la spec résolue |

## 1. Contraintes globales (toutes les tâches)

- Règles `armadai-rules` : `/usr/bin/grep` et `/bin/ls` ; rien en arrière-plan ; jamais `git stash` ; `CARGO_TARGET_DIR=<worktree>/target` ; copie jetable par `scratch.sh new|rm` ; essais avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` jetables ; code retour lu, aucun tube qui masque un échec.
- Le script et ses sorties vivent dans le dossier temporaire de session, jamais dans le dépôt. La table du § 3 est sa seule entrée : le script la lit depuis une copie TSV dérivée de ce plan.
- Le contenu des documents ne change pas, à trois exceptions près : l'en-tête, les chemins et liens, et les mentions de `P` (règles du § 4). Deux fichiers sont exclus de toute réécriture automatique : **ce plan** (sa table garde les anciens noms) et **la spec du lot** (réécrite à la main, § 4.4).
- Historique : un commit de déplacement pur (similarité 100 %), puis les en-têtes, puis les liens (spec R5, MANDATE Q1).
- Commits Conventional en anglais, un type par sujet, sans `Co-Authored-By`.
- Aucun chemin absolu de machine dans un fichier versionné (dépôt public).
- Les binaires de mesure se construisent depuis le worktree (`cargo build`, version qui porte `armadai docs`).

## 2. Ordre des tâches

```mermaid
flowchart TD
  T0["T0 lead : commit du plan relu<br/>(table validée par Dimitri)"] --> T1
  T1["T1 cli : script + table<br/>sur copie jetable"] -->|"rapport de la copie : 0 erreur doc-*"| T2
  T2["T2 cli : commit 1<br/>git mv seul, 75 renommages R100"] --> T3
  T3["T3 cli : commit 2<br/>en-têtes"] --> T4
  T4["T4 cli : commit 3<br/>liens, chemins, mentions, spec à la main,<br/>CHANGELOG ; barrière complète"] --> T5
  T5["T5 cli : commit 4<br/>crate gelé : example-plugin"] --> T6
  T6["T6 cli : commit 5<br/>INDEX.md et team.md générés sur copie"] --> T7
  T7["T7 cli : local, hors diff<br/>.armadai agents, skills, checker<br/>(sauvegardes + patch)"] --> R["review puis validate"]
  R --> L["après fusion, lead et Dimitri :<br/>project.yaml, exclude, link, CLAUDE.md"]
```

Chaque flèche est une dépendance dure : T2 s'applique sur la tête laissée par T0, T3 sur celle de T2, etc. T7 ne touche pas la branche et peut tourner en parallèle de T5 et T6. Les étapes « après fusion » sont expliquées au § 6 : les faire avant la fusion créerait un `docs/design/team.md` non suivi dans le checkout principal, qui bloquerait le `git pull` de la fusion.

Domaine : toutes les tâches sont au `cli-specialist`. Choix : le lot ne change que du texte (documents, deux commentaires Rust, quatre chaînes de données de test du crate gelé, consignes locales des agents). Couper `manifest.rs` (domaine adaptateur) dans une tâche à part casserait la règle « un commit de liens » sans rien apporter : le commentaire est réécrit par la même règle mécanique que le reste. Le guardian vérifie que seule la ligne de commentaire change dans ces deux fichiers Rust.

## 3. Table de conversion (approuvée par Dimitri le 2026-12-21)

Règles appliquées (spec § 4.3 et 4.4, décisions Q2 à Q5) :
- `lot` : l'identifiant du journal quand il existe (colonne « source » = J) ; sinon le nom du fichier sans date, sans genre (`-design`, `-frame`, `-research`) et sans préfixe `lot-` (source = N, comme l'exemple de la spec `2026-12-18-normes-docs-design.md`).
- `state` : `final` pour un lot fusionné ; `obsolete` pour l'archive et pour un document dépassé ; `draft` pour le lot en cours.
- `kind` et slug : `spec` (slug `design`), `plan` (slug `plan`), `frame`, `research`.
- `date` : celle du nom d'origine. Pas de `run`, pas de `lots`.
- Ancien chemin relatif à `docs/P/`, nouveau relatif à `docs/design/`. Le sous-dossier ne change pas.
- Colonne « cas » : la ligne portait un choix deviné (a, b ou c), expliqué sous la table. Les trois cas ont été confirmés par Dimitri le 2026-12-21, et la table a été approuvée telle qu'écrite.

### Archive (7)

| # | ancien | nouveau | lot | src | state | kind | date | cas |
|---|---|---|---|---|---|---|---|---|
| A1 | archive/2026-08-20-declarative-agents-design.md | archive/2026-08-20-declarative-agents-design.md | declarative-agents | N | obsolete | spec | 2026-08-20 | |
| A2 | archive/2026-08-20-declarative-agents.md | archive/2026-08-20-declarative-agents-plan.md | declarative-agents | N | obsolete | plan | 2026-08-20 | |
| A3 | archive/2026-08-20-orchestration-policy-gate-design.md | archive/2026-08-20-orchestration-policy-gate-design.md | orchestration-policy-gate | N | obsolete | spec | 2026-08-20 | |
| A4 | archive/2026-08-24-link-manifest-design.md | archive/2026-08-24-link-manifest-design.md | link-manifest | N | obsolete | spec | 2026-08-24 | |
| A5 | archive/2026-10-12-step1-model-validator-migrate.md | archive/2026-10-12-step1-model-validator-migrate-plan.md | step1-model-validator-migrate | N | obsolete | plan | 2026-10-12 | b |
| A6 | archive/2026-10-12-step2-link-claude.md | archive/2026-10-12-step2-link-claude-plan.md | step2-link-claude | N | obsolete | plan | 2026-10-12 | b |
| A7 | archive/2026-10-13-step3-guided-creation-starters.md | archive/2026-10-13-step3-guided-creation-starters-plan.md | step3-guided-creation-starters | N | obsolete | plan | 2026-10-13 | b |

### Plans (30, ce plan compris)

| # | ancien | nouveau | lot | src | state | kind | date | cas |
|---|---|---|---|---|---|---|---|---|
| P1 | plans/2026-10-09-step0-retrait-surfaces.md | plans/2026-10-09-step0-retrait-surfaces-plan.md | step0-retrait-surfaces | N | final | plan | 2026-10-09 | |
| P2 | plans/2026-10-21-step4-opencode.md | plans/2026-10-21-step4-opencode-plan.md | step4-opencode | N | final | plan | 2026-10-21 | |
| P3 | plans/2026-10-21-step4b1-commands.md | plans/2026-10-21-step4b1-commands-plan.md | step4b1-commands | N | final | plan | 2026-10-21 | |
| P4 | plans/2026-10-22-step4-flow-status.md | plans/2026-10-22-step4-flow-status-plan.md | step4-flow-status | N | final | plan | 2026-10-22 | |
| P5 | plans/2026-10-22-step4b0-agent-templates.md | plans/2026-10-22-step4b0-agent-templates-plan.md | step4b0-agent-templates | N | final | plan | 2026-10-22 | |
| P6 | plans/2026-10-23-dogfood-team.md | plans/2026-10-23-dogfood-team-plan.md | dogfood-team | N | final | plan | 2026-10-23 | |
| P7 | plans/2026-10-23-step4b2-concept-to-code.md | plans/2026-10-23-step4b2-concept-to-code-plan.md | step4b2-concept-to-code | N | final | plan | 2026-10-23 | |
| P8 | plans/2026-10-26-flow-status-run-attribution.md | plans/2026-10-26-flow-status-run-attribution-plan.md | flow-status-run-attribution | N | final | plan | 2026-10-26 | |
| P9 | plans/2026-10-27-v1-open-defects.md | plans/2026-10-27-v1-open-defects-plan.md | v1-open-defects | N | final | plan | 2026-10-27 | |
| P10 | plans/2026-11-02-graph-improvements.md | plans/2026-11-02-graph-improvements-plan.md | graph-improvements | N | final | plan | 2026-11-02 | |
| P11 | plans/2026-11-03-pack-management.md | plans/2026-11-03-pack-management-plan.md | pack-management | N | final | plan | 2026-11-03 | |
| P12 | plans/2026-11-04-orchestrator-ui.md | plans/2026-11-04-orchestrator-ui-plan.md | orchestrator-ui | N | final | plan | 2026-11-04 | c |
| P13 | plans/2026-11-04-pack-vars-keys-instances.md | plans/2026-11-04-pack-vars-keys-instances-plan.md | pack-vars-keys-instances | N | final | plan | 2026-11-04 | |
| P14 | plans/2026-11-09-flow-status-watch-animated.md | plans/2026-11-09-flow-status-watch-animated-plan.md | flow-status-watch-animated | N | final | plan | 2026-11-09 | |
| P15 | plans/2026-11-10-models-table-455.md | plans/2026-11-10-models-table-455-plan.md | models-table-455 | N | final | plan | 2026-11-10 | |
| P16 | plans/2026-11-10-retex-orchestration.md | plans/2026-11-10-retex-orchestration-plan.md | retex-orchestration | N | final | plan | 2026-11-10 | a |
| P17 | plans/2026-11-12-lot-sessions.md | plans/2026-11-12-sessions-plan.md | sessions | N | final | plan | 2026-11-12 | a |
| P18 | plans/2026-11-13-lot-c-packs-normes.md | plans/2026-11-13-c-plan.md | c | J | final | plan | 2026-11-13 | |
| P19 | plans/2026-11-16-lot-14-retex-rc13.md | plans/2026-11-16-14-plan.md | 14 | J | final | plan | 2026-11-16 | |
| P20 | plans/2026-11-19-lot-herdr.md | plans/2026-11-19-herdr-plan.md | herdr | J | obsolete | plan | 2026-11-19 | c |
| P21 | plans/2026-11-20-lot-v1a-security-defects.md | plans/2026-11-20-v1-a-plan.md | v1-a | J | final | plan | 2026-11-20 | |
| P22 | plans/2026-12-02-lot-v1b-old-defects.md | plans/2026-12-02-v1-b-plan.md | v1-b | J | final | plan | 2026-12-02 | |
| P23 | plans/2026-12-03-lot-v1c-herdr-followups.md | plans/2026-12-03-v1-c-plan.md | v1-c | J | obsolete | plan | 2026-12-03 | c |
| P24 | plans/2026-12-03-lot-v1d-debt.md | plans/2026-12-03-v1-d-plan.md | v1-d | J | final | plan | 2026-12-03 | |
| P25 | plans/2026-12-04-lot-v1f-recent-defects.md | plans/2026-12-04-v1-f-plan.md | v1-f | J | final | plan | 2026-12-04 | |
| P26 | plans/2026-12-07-lot-herdr-mod.md | plans/2026-12-07-herdr-mod-plan.md | herdr-mod | J | obsolete | plan | 2026-12-07 | c |
| P27 | plans/2026-12-17-lot-clean-ui-herdr.md | plans/2026-12-17-clean-plan.md | clean | J | final | plan | 2026-12-17 | |
| P28 | plans/2026-12-18-lot-normes-docs.md | plans/2026-12-18-normes-docs-plan.md | normes-docs | J | final | plan | 2026-12-18 | |
| P29 | plans/2026-12-21-lot-normes-docs-2.md | plans/2026-12-21-normes-docs-2-plan.md | normes-docs-2 | J | final | plan | 2026-12-21 | |
| P30 | plans/2026-12-21-lot-docs-rework.md (ce plan) | plans/2026-12-21-docs-rework-plan.md | docs-rework | J | draft | plan | 2026-12-21 | en-tête déjà posé |

### Specs, cadres, recherche (38)

| # | ancien | nouveau | lot | src | state | kind | date | cas |
|---|---|---|---|---|---|---|---|---|
| S1 | specs/2026-10-09-step0-retrait-surfaces-design.md | specs/2026-10-09-step0-retrait-surfaces-design.md | step0-retrait-surfaces | N | final | spec | 2026-10-09 | |
| S2 | specs/2026-10-12-step1-model-validator-migrate-design.md | specs/2026-10-12-step1-model-validator-migrate-design.md | step1-model-validator-migrate | N | final | spec | 2026-10-12 | b |
| S3 | specs/2026-10-12-step2-link-claude-design.md | specs/2026-10-12-step2-link-claude-design.md | step2-link-claude | N | final | spec | 2026-10-12 | b |
| S4 | specs/2026-10-13-step3-guided-creation-starters-design.md | specs/2026-10-13-step3-guided-creation-starters-design.md | step3-guided-creation-starters | N | final | spec | 2026-10-13 | b |
| S5 | specs/2026-10-21-step4-opencode-design.md | specs/2026-10-21-step4-opencode-design.md | step4-opencode | N | final | spec | 2026-10-21 | |
| S6 | specs/2026-10-21-step4b1-commands-design.md | specs/2026-10-21-step4b1-commands-design.md | step4b1-commands | N | final | spec | 2026-10-21 | |
| S7 | specs/2026-10-22-step4-flow-status-design.md | specs/2026-10-22-step4-flow-status-design.md | step4-flow-status | N | final | spec | 2026-10-22 | |
| S8 | specs/2026-10-22-step4b0-agent-templates-design.md | specs/2026-10-22-step4b0-agent-templates-design.md | step4b0-agent-templates | N | final | spec | 2026-10-22 | |
| S9 | specs/2026-10-23-dogfood-team-design.md | specs/2026-10-23-dogfood-team-design.md | dogfood-team | N | final | spec | 2026-10-23 | |
| S10 | specs/2026-10-23-step4b2-concept-to-code-design.md | specs/2026-10-23-step4b2-concept-to-code-design.md | step4b2-concept-to-code | N | final | spec | 2026-10-23 | |
| S11 | specs/2026-10-26-flow-status-run-attribution-design.md | specs/2026-10-26-flow-status-run-attribution-design.md | flow-status-run-attribution | N | final | spec | 2026-10-26 | |
| S12 | specs/2026-10-27-v1-open-defects-design.md | specs/2026-10-27-v1-open-defects-design.md | v1-open-defects | N | final | spec | 2026-10-27 | |
| S13 | specs/2026-11-02-flow-status-watch-animated-design.md | specs/2026-11-02-flow-status-watch-animated-design.md | flow-status-watch-animated | N | final | spec | 2026-11-02 | |
| S14 | specs/2026-11-02-flow-status-watch-animated-frame.md | specs/2026-11-02-flow-status-watch-animated-frame.md | flow-status-watch-animated | N | final | frame | 2026-11-02 | |
| S15 | specs/2026-11-02-graph-improvements-design.md | specs/2026-11-02-graph-improvements-design.md | graph-improvements | N | final | spec | 2026-11-02 | |
| S16 | specs/2026-11-03-pack-management-design.md | specs/2026-11-03-pack-management-design.md | pack-management | N | final | spec | 2026-11-03 | |
| S17 | specs/2026-11-03-pack-management-frame.md | specs/2026-11-03-pack-management-frame.md | pack-management | N | final | frame | 2026-11-03 | |
| S18 | specs/2026-11-04-orchestrator-ui-design.md | specs/2026-11-04-orchestrator-ui-design.md | orchestrator-ui | N | final | spec | 2026-11-04 | c |
| S19 | specs/2026-11-04-orchestrator-ui-frame.md | specs/2026-11-04-orchestrator-ui-frame.md | orchestrator-ui | N | final | frame | 2026-11-04 | c |
| S20 | specs/2026-11-04-orchestrator-ui-research.md | specs/2026-11-04-orchestrator-ui-research.md | orchestrator-ui | N | final | research | 2026-11-04 | c |
| S21 | specs/2026-11-04-pack-vars-keys-instances-design.md | specs/2026-11-04-pack-vars-keys-instances-design.md | pack-vars-keys-instances | N | final | spec | 2026-11-04 | |
| S22 | specs/2026-11-04-pack-vars-keys-instances-frame.md | specs/2026-11-04-pack-vars-keys-instances-frame.md | pack-vars-keys-instances | N | final | frame | 2026-11-04 | |
| S23 | specs/2026-11-09-models-table-455-design.md | specs/2026-11-09-models-table-455-design.md | models-table-455 | N | final | spec | 2026-11-09 | |
| S24 | specs/2026-11-10-retex-orchestration-design.md | specs/2026-11-10-retex-orchestration-design.md | retex-orchestration | N | final | spec | 2026-11-10 | a |
| S25 | specs/2026-11-12-lot-sessions-design.md | specs/2026-11-12-sessions-design.md | sessions | N | final | spec | 2026-11-12 | a |
| S26 | specs/2026-11-13-lot-c-packs-normes-design.md | specs/2026-11-13-c-design.md | c | J | final | spec | 2026-11-13 | |
| S27 | specs/2026-11-16-lot-14-retex-rc13-design.md | specs/2026-11-16-14-design.md | 14 | J | final | spec | 2026-11-16 | |
| S28 | specs/2026-11-19-lot-herdr-design.md | specs/2026-11-19-herdr-design.md | herdr | J | obsolete | spec | 2026-11-19 | c |
| S29 | specs/2026-11-20-lot-v1a-security-defects-design.md | specs/2026-11-20-v1-a-design.md | v1-a | J | final | spec | 2026-11-20 | |
| S30 | specs/2026-12-02-lot-v1b-old-defects-design.md | specs/2026-12-02-v1-b-design.md | v1-b | J | final | spec | 2026-12-02 | |
| S31 | specs/2026-12-03-lot-v1c-herdr-followups-design.md | specs/2026-12-03-v1-c-design.md | v1-c | J | obsolete | spec | 2026-12-03 | c |
| S32 | specs/2026-12-03-lot-v1d-debt-design.md | specs/2026-12-03-v1-d-design.md | v1-d | J | final | spec | 2026-12-03 | |
| S33 | specs/2026-12-03-lot-v1f-recent-defects-design.md | specs/2026-12-03-v1-f-design.md | v1-f | J | final | spec | 2026-12-03 | |
| S34 | specs/2026-12-07-lot-herdr-mod-design.md | specs/2026-12-07-herdr-mod-design.md | herdr-mod | J | obsolete | spec | 2026-12-07 | c |
| S35 | specs/2026-12-17-lot-clean-ui-herdr-design.md | specs/2026-12-17-clean-design.md | clean | J | final | spec | 2026-12-17 | |
| S36 | specs/2026-12-18-lot-normes-docs-design.md | specs/2026-12-18-normes-docs-design.md | normes-docs | J | final | spec | 2026-12-18 | |
| S37 | specs/2026-12-21-lot-docs-rework-design.md | specs/2026-12-21-docs-rework-design.md | docs-rework | J | draft | spec | 2026-12-21 | `final` à la fusion (MANDATE Q7) |
| S38 | specs/2026-12-21-lot-normes-docs-2-design.md | specs/2026-12-21-normes-docs-2-design.md | normes-docs-2 | J | final | spec | 2026-12-21 | |

Total : 7 + 30 + 38 = 75. Sur ces 75, 27 gardent leur nom et changent seulement de dossier ; 48 sont renommés.

**Cas confirmés par Dimitri (2026-12-21)**
- **a** (lots #12 et #13) : le titre parle de « lot #12 » et « lot #13 », mais aucun journal ne porte ces ids. Ils prennent le nom du fichier : `retex-orchestration` et `sessions`. Réponse de Dimitri : « Nom du fichier (Recommandé) ».
- **b** (étapes 1 à 3) : la spec, dans `specs/`, est `final` ; son plan, dans l'archive, est `obsolete` (règle « archive = obsolete »). Réponse de Dimitri : « Comme la table (Recommandé) ».
- **c** (fonctionnalités retirées par le lot `clean`, #627) : `herdr`, `v1-c` (suites Herdr) et `herdr-mod` passent en `obsolete`, comme documents dépassés. `orchestrator-ui` reste `final`, car une partie de son livrable vit encore. Réponse de Dimitri : « Comme la table (Recommandé) ».
- Les lots courts du journal (`c`, `14`) donnent des noms peu parlants (`2026-11-13-c-design.md`). La spec fixe le slug au genre (§ 4.4), et `INDEX.md` montre le titre du document à côté du nom.

**Vérifié par construction** : les 75 nouveaux chemins sont distincts deux à deux. Tous les lots respectent `[A-Za-z0-9.-]{1,40}` (le plus long, `step3-guided-creation-starters`, fait 30 caractères). Chaque nom commence par `<date>-<lot>-`, puis un slug non vide. T1 le mesure quand même (`validate`).

## 4. Règles de réécriture (script de T1, appliquées en T4)

### 4.1 Fichiers touchés

Les 75 documents (moins ce plan et la spec du lot, voir § 1), `README.md`, `ARCHITECTURE.md`, `CLAUDE.md`, `CHANGELOG.md`, `docs/wiki/agent-format.md`, `frozen/armadai-audit/README.md`, `crates/armadai/src/linker/manifest.rs`, `crates/armadai/tests/link_manifest.rs`. Aucun autre fichier.

### 4.2 Règles, dans cet ordre

1. **Noms de fichiers** : pour chacune des 48 lignes renommées de la table, l'ancien nom de base (`<ancien>.md`) devient le nouveau. Une occurrence n'est remplacée que si le caractère qui la précède n'est ni une lettre, ni un chiffre, ni `-`, ni `_`. Cette limite gauche empêche qu'un nom en touche un autre. Mesure de sécurité : aucun ancien nom n'est sous-chaîne d'un autre ancien nom avec cette limite (le script le vérifie et s'arrête sinon).
2. **Dossier** : la chaîne `docs/P/` devient `docs/design/`, partout, URL GitHub du wiki comprise. Cela couvre les chemins de fichiers, les dossiers (`docs/P/specs/`), les motifs (`docs/P/plans/*`) et `docs/P/{specs,plans}/`.
3. **Ligne « sous-skill » en anglais** (11 fichiers : A2, A5, A6, A7, P1 à P7) : `P:subagent-driven-development (recommended) or P:executing-plans` devient `subagent-driven-development (recommended) or executing-plans, from an external plugin,`. La phrase obtenue : « Use subagent-driven-development (recommended) or executing-plans, from an external plugin, to implement this plan task-by-task. »
4. **Ligne « sous-skill » en français** (2 fichiers : P8, P9) : `P:subagent-driven-development (recommandé) ou P:executing-plans,` devient `subagent-driven-development (recommandé) ou executing-plans, d'un plugin externe,`.
5. **Dossier local** (P1, ligne 53) : `` `.P/` `` devient `le dossier local d'un plugin externe`.
6. **Contrôle final du script** : après les règles, `git grep -n -i P` doit être vide hors de la spec du lot, et le script s'arrête sinon. Un cas imprévu n'est jamais réécrit à l'aveugle : il remonte à `lead`.

Les règles 3 et 4 suivent la langue de la phrase réécrite : « an external plugin » dans une phrase anglaise, « un plugin externe » dans une phrase française, avec l'article ou la préposition que la phrase demande (« from an external plugin », « d'un plugin externe »). Décision de Dimitri du 2026-12-21 : « Traduire (Recommandé) ».

### 4.3 En-tête (T3)

Le script insère, avant la première ligne de chaque document qui ne commence pas par `---` :

```markdown
---
type: deliverable
lot: <lot>
state: <state>
date: <date>
kind: <kind>
---

```

Les valeurs viennent de la table. Ce plan a déjà son en-tête et n'est pas modifié.

### 4.4 Spec du lot, à la main (T4)

La spec n'est pas passée au script : ses phrases décrivent l'ancien dossier, et les réécrire mécaniquement les rendrait fausses (par exemple « `docs.dir: docs/design` : 73 erreurs »). Règles :
- `docs/P` et `` `docs/P/` `` deviennent « l'ancien dossier » (ou « l'ancien dossier de specs » quand le sens l'exige) ;
- le mot `P` seul devient « le nom de l'ancien plugin » ;
- ligne 66, le faux chemin de cache s'écrit avec `example-plugin`, comme dans le crate gelé après T5 ;
- les chemins qui visent des documents migrés prennent leur nouveau nom (table) ;
- aucune autre phrase ne change, et les chiffres mesurés (37, 73) restent tels quels.

### 4.5 Fichiers hors du dossier

| Fichier:ligne | Après T4 |
|---|---|
| README.md:145 | lien `docs/design/specs/2026-10-09-step0-retrait-surfaces-design.md` |
| ARCHITECTURE.md:13, :18 | idem ; `` `docs/design/specs/` `` |
| CHANGELOG.md:580 | `` `docs/design/specs/2026-10-09-step0-retrait-surfaces-design.md`. `` (la phrase « Spec: » ne cite que le chemin : rien d'autre à reformuler) |
| CLAUDE.md:11, :43 | 5 chemins vers `docs/design/specs/...` (noms inchangés) |
| docs/wiki/agent-format.md:170 | URL GitHub absolue `.../blob/master/docs/design/specs/2026-10-09-step0-retrait-surfaces-design.md` : elle reste absolue (leçon du lot 2) ; elle ne répond qu'une fois fusionnée |
| frozen/armadai-audit/README.md:39 | `docs/design/specs/...` |
| manifest.rs:7, tests/link_manifest.rs:2 | `docs/design/archive/2026-08-24-link-manifest-design.md` |

Entrée `CHANGELOG.md`, ajoutée en T4. Il n'y a pas de section `Unreleased` aujourd'hui : en créer une en tête, avec `### Changed`. Texte proposé :
`- The design documents of the repository (specs, plans, archive) move to docs/design, each with a header and a name that follow the team documentation norms; docs/design/INDEX.md lists them. (#639)`

## 5. Tâches

### T0 (lead) : relecture de la table et commit du plan
- [x] Dimitri a relu la table du § 3 et tranché les questions (2026-12-21, § 8).
- [ ] `lead` (ou le spécialiste qu'il désigne) commite ce plan à son chemin actuel : `docs: plan of the docs-rework lot (#639)`.

### T1 (cli-specialist) : script et table sur une copie jetable
Fichiers : rien dans le dépôt. Dans le dossier temporaire de session : `docs-rework-table.tsv` (dérivée du § 3), `docs-rework.sh` (étapes `mv`, `headers`, `links`, chacune appelable seule), `check-links.sh`.
- [ ] Tirer la TSV du § 3 et vérifier : 75 lignes, chemins d'origine présents (`git ls-files` + ce plan), nouveaux chemins distincts.
- [ ] Copie jetable du worktree (`scratch.sh new docs-rework`). Y copier le `.armadai/` du checkout principal et y poser `docs: {dir: docs/design, exclude: [runs]}` (§ 8, D1). `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` jetables.
- [ ] Y jouer `mv`, `headers`, `links`, puis :
  - `armadai validate` : sortie 0, aucune ligne `doc-*` (mesure de `doc-bad-name`, question ouverte de la spec) ;
  - `git grep -n -i P` : vide ;
  - `check-links.sh` : 0 cassé ;
  - `git diff -M --stat` du seul `mv` : 75 renommages à 100 %.
- [ ] **Vérificateur de liens** (`check-links.sh`) : il relève dans les fichiers du § 4.1 tout chemin `docs/design/…\.md`, tout lien Markdown relatif vers un `.md`, et tout chemin `docs/design/` des deux commentaires Rust. Il vérifie que chacun existe et sort 1 au premier manquant, en le nommant. Il relève aussi, hors de ce plan, tout ancien nom de base renommé encore présent.
  **Mutation** : remplacer dans la copie un lien par un nom inexistant (par exemple `…-designx.md` dans `README.md`). Le script doit sortir 1 et nommer le fichier. Restaurer, puis voir 0.
- [ ] Rapport à `lead` : sorties vues, et tout cas que les règles ne couvrent pas.
- Pas de commit. Guardian : il relit le script et la TSV contre le § 3 (ligne à ligne, sur 10 lignes tirées au hasard et sur toutes les lignes des cas a, b, c), rejoue la mutation du vérificateur et vérifie que la copie est supprimée (`scratch.sh rm`).

### T2 (cli-specialist) : commit 1, déplacement
- [ ] Dans le worktree : `docs-rework.sh mv` (75 `git mv`, aucune édition).
- [ ] `git diff --cached -M --name-status` : 75 lignes `R100`, aucune autre.
- [ ] Commit `docs: move the design documents to docs/design`.
- Guardian : `git show --stat -M HEAD` (75 R100) ; `git ls-files docs/P` vide ; `git log --follow --oneline docs/design/specs/2026-10-09-step0-retrait-surfaces-design.md` remonte avant ce commit.

### T3 (cli-specialist) : commit 2, en-têtes
- [ ] `docs-rework.sh headers` : 74 en-têtes, ce plan déjà muni du sien.
- [ ] `git diff --stat` : 74 fichiers, +8 lignes chacun (7 d'en-tête et 1 vide), 0 suppression.
- [ ] Commit `docs: add a document header to each design document`.
- Guardian : il compare 10 en-têtes tirés au hasard, plus toutes les lignes des cas a, b, c, à la table ; il vérifie que le diff ne contient que des ajouts en tête de fichier.

### T4 (cli-specialist) : commit 3, liens, chemins, mentions
- [ ] `docs-rework.sh links` (§ 4.2), sur les fichiers du § 4.1.
- [ ] Spec du lot à la main (§ 4.4). Entrée `CHANGELOG.md` (§ 4.5).
- [ ] `check-links.sh` : 0. `git grep -n -i P -- ':!frozen'` : vide. `git grep -n 'docs/P'` : vide.
- [ ] Barrière complète, codes retour lus : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`.
- [ ] `.github/scripts/sync-wiki.test.sh`, ou son équivalent local tel que le lance le job `Test sync script` : vert.
- [ ] Commit `docs: point the links and paths to docs/design`.
- Guardian :
  - dans les deux fichiers Rust, seule la ligne de commentaire change (`git diff HEAD~1 -- crates/`) ;
  - le diff des documents ne touche que les lignes qui contenaient un ancien chemin, un ancien nom ou `P` (il vérifie par `git diff --word-diff` sur 5 fichiers, dont P1 et S37) ;
  - l'URL du wiki reste absolue ;
  - aucun chemin absolu de machine n'est ajouté ;
  - il rejoue `check-links.sh`.

### T5 (cli-specialist) : commit 4, crate gelé
- [ ] `scope.rs:565`, `:618` : `.claude/plugins/cache/official/P/6.3.0/…` devient `…/official/example-plugin/6.3.0/…`. `scope.rs:663` : `.claude/plugins/data/P` devient `.claude/plugins/data/example-plugin`. `tests/audit_scopes.rs:700` : idem `cache`.
- [ ] `cd frozen/armadai-audit && cargo check --all-targets && cargo test` : vert.
- [ ] **Mutation** (règle du dépôt, la donnée change) : dans `scope.rs:663`, écrire le dossier sous `.claude/plugins/datax/example-plugin`. Le test `the_plugin_data_directory_gets_no_note` doit rougir, faute de note attendue, ou le constat doit être rapporté s'il reste vert. Restaurer avec une mtime neuve.
- [ ] `git grep -n -i P` : vide sur tout le dépôt.
- [ ] Commit `test: rename the fake plugin in the frozen audit fixtures`.
- Guardian : 4 lignes changées, aucune assertion touchée ; il rejoue la commande du crate.

### T6 (cli-specialist) : commit 5, index et page d'équipe
- [ ] Sur une copie jetable de la tête T5, avec `.armadai/` copié et `docs: {dir: docs/design, exclude: [runs]}` posé : `armadai link --target claude` (écrit `docs/design/team.md`), puis `armadai docs`, une seconde fois `armadai docs` (`up-to-date`), puis `armadai docs --check` : sortie 0.
- [ ] Relire `team.md` avant de le reporter (R7 : il ne doit contenir que des noms d'agents, de flows et de commandes, aucun chemin de machine).
- [ ] Reporter `docs/design/INDEX.md` et `docs/design/team.md` dans le worktree. Commit `docs: add the generated index and team page of docs/design`.
- [ ] Mesure pour l'après-fusion : sur une seconde copie dont le manifeste de link ne connaît pas `docs/design/team.md`, lancer `armadai link --target claude` sans terminal et noter la ligne `docs: team page: …` (`up-to-date`, ou `not-compiled` avec sa raison). Elle dit à `lead` si Dimitri devra répondre oui à la question de `link`.
- Guardian : `INDEX.md` liste 75 documents et `team.md`, aucune fiche `runs/` ; il rejoue `docs --check` sur une copie.

### T7 (cli-specialist) : édition locale de l'équipe (hors diff)
Checkout principal, `.armadai/` (non versionné). Avant toute édition : `bak <fichier>` de chaque fichier (copies horodatées hors dépôt, dans le dossier temporaire de session), et un patch `git diff --no-index` de l'avant à l'après, gardé dans le dossier temporaire pour `validator`.

| Fichier | Lignes | Après |
|---|---|---|
| `.armadai/agents/analyst.md` | 2, 14, 15 | `docs/design/specs/` ; ligne 15, le nom écrit devient `docs/design/specs/<AAAA-MM-JJ>-<lot>-design.md` |
| `.armadai/agents/architect.md` | 2, 15 | `docs/design/plans/` ; ligne 15, `docs/design/plans/<AAAA-MM-JJ>-<lot>-plan.md` |
| `.armadai/agents/lead.md` | 10, 12 | `docs/design/specs/`, `docs/design/plans/` |
| `.armadai/templates/checker.md` | 17 | idem (source de reviewer, guardian, validator, tous `from: checker`) |
| `.armadai/skills/armadai-rules/SKILL.md` | 11 | le chemin du plan dogfood devient `docs/design/plans/2026-10-23-dogfood-team-plan.md` |
| `.armadai/skills/diagrams/SKILL.md` | 3, 30 | `docs/design/` |
| `.armadai/skills/briefing/SKILL.md` | 3, 11 | `docs/design/specs/` ; ligne 11, `<AAAA-MM-JJ>-<lot>-design.md` |

- [ ] `armadai link --target claude` (checkout principal, `docs` encore à `{}`).
- [ ] `/usr/bin/grep -rli P .armadai .claude --exclude='*.jsonl'` : vide.
- [ ] Rapport : la liste avant/après et le chemin du patch.
- Guardian : il rejoue le patch à blanc (`git apply --check` sur les sauvegardes) et vérifie le `grep`.

Note : les noms `<lot>` plutôt que `<sujet>` alignent les consignes sur la norme (`doc-bad-name`). C'est la seule phrase qui change au-delà du chemin. La consigne compilée `## Docs` dit déjà la même chose.

## 6. Après la fusion (lead, avec Dimitri, dans un terminal)

```mermaid
sequenceDiagram
  participant D as Dimitri
  participant G as git (checkout principal)
  participant A as armadai
  D->>G: sauvegarde de CLAUDE.md (bak), puis git update-index --no-skip-worktree CLAUDE.md
  D->>G: git checkout -- CLAUDE.md (retire le bloc local, absent de HEAD)
  D->>G: git pull (master avec docs/design)
  D->>A: project.yaml : docs devient {dir: docs/design, exclude: [runs]}
  D->>G: .git/info/exclude : la ligne /docs/team/ est retirée, /docs/design/runs/ ajoutée
  D->>A: armadai link --target claude (réécrit le bloc de CLAUDE.md, retire docs/team/team.md, docs/design/team.md up-to-date)
  D->>G: git update-index --skip-worktree CLAUDE.md
  D->>A: armadai docs --check (attendu : 0)
  D->>G: git check-ignore -v docs/design/runs/x.md (ignoré) ; git check-ignore docs/design/INDEX.md (rien)
```

Le `git checkout -- CLAUDE.md` est obligatoire. Le `CLAUDE.md` du checkout principal porte le bloc `<!-- armadai:begin -->`, absent de HEAD : sans ce checkout, le `git pull` refuse (« Your local changes … would be overwritten by merge », rc 1). Git propose alors `stash`, que les règles du dépôt interdisent. Le bloc n'a pas à être recopié à la main, puisque `link` le réécrit. La sauvegarde ne sert que de filet. Constat de la revue de branche du 2026-12-21 : la séquence corrigée, rejouée sur un clone, donne `pull` rc 0, `link` rc 0 (ancien `docs/team/team.md` retiré, `team.md` up-to-date, un seul bloc dans `CLAUDE.md`), `docs --check` 0, `runs/` ignoré et `INDEX.md` non ignoré.

Pourquoi après la fusion : avec `docs.dir: docs/design` posé plus tôt, `link` écrirait `docs/design/team.md`, non suivi, dans le checkout principal, et le `git pull` de la fusion refuserait de l'écraser. Si la mesure de T6 donne `not-compiled` pour la page d'équipe, Dimitri répond oui à la question de `link` (le contenu est le même). Facultatif : la ligne `.P/` de `.git/info/exclude` peut partir aussi ; elle ne compte pas dans `git grep`.

## 7. Risques de la spec et leur contrôle

| Risque | Contrôle dans ce plan |
|---|---|
| R1 liens cassés | `check-links.sh` (T1 avec sa mutation, T4, rejoué par guardian et validator) ; `git grep 'docs/P'` vide |
| R2 lot deviné | colonnes « src » et « cas » de la table, approuvée par Dimitri le 2026-12-21 (§ 8, D2) |
| R3 états inventés | règle unique Q3 ; exceptions « b » et « c » confirmées par Dimitri (§ 8, D3) |
| R4 équipe non versionnée | dit dans la PR ; aucun contrôle CI (Q8) |
| R5 historique | T2 commit de `git mv` seul, 75 `R100` vérifiés ; `git log --follow` |
| R6 crate gelé | aucune assertion sur le nom (mesuré) ; commande du crate et mutation en T5 |
| R7 dépôt public | relecture de `team.md` en T6 ; `runs/` hors index et hors git (§ 6) |
| R8 mesure de `docs/design` | `validate` mesuré sur copie dès T1, puis T6 |
| Nouveau : la ligne 1269 du plan step0 cite un ancien dossier `docs/design/` (archivé à l'étape 0) ; après la règle 2, elle citera aussi `docs/design/plans/*` | texte historique, sens lisible par sa date ; le guardian de T4 le constate, sans corriger |
| Nouveau : un `INDEX.md` versionné qui liste les fiches locales `runs/` | `exclude: [runs]` (§ 8, D1) ; le guardian de T6 vérifie qu'aucune fiche n'est listée |

## 8. Décisions de Dimitri (2026-12-21)

Aucune question ouverte. Les réponses sont relayées par `lead` et inscrites au journal (`armadai journal show --lot docs-rework`).

| # | Question | Décision |
|---|---|---|
| D1 | Les fiches `runs/` dans l'index versionné | « exclude: [runs] (Recommandé) » : la déclaration devient `docs: {dir: docs/design, exclude: [runs]}`. Les fiches restent écrites localement et ignorées par git (`.git/info/exclude`), et l'index versionné ne les liste pas. Cela touche T1, T6 et le § 6. |
| D2 | Lot des plans et specs #12 et #13, sans journal (cas a) | « Nom du fichier (Recommandé) » : `retex-orchestration`, `sessions` |
| D3 | États des lots dépassés (cas b et c) | « Comme la table (Recommandé) » : plans d'étapes 1 à 3 de l'archive en `obsolete` ; `herdr`, `v1-c`, `herdr-mod` en `obsolete` ; `orchestrator-ui` en `final` |
| D4 | Remplacement neutre dans les phrases anglaises | « Traduire (Recommandé) » : « an external plugin » dans une phrase anglaise (« from an external plugin »), « un plugin externe » dans une phrase française (« d'un plugin externe ») ; règles 3 et 4 du § 4.2 |
| D5 | La table du § 3 | approuvée telle qu'écrite |

Pourquoi D1 : `INDEX.md` est versionné et `runs/` ne l'est pas. Si l'index listait les fiches, le dépôt contiendrait des liens vers des fichiers absents, et `docs --check` répondrait différemment d'un poste à l'autre, selon les sessions enregistrées sur chacun. Ce dépôt n'a aujourd'hui que 2 sessions enregistrées en local, mais le défaut ne dépend pas de leur nombre.

```mermaid
flowchart LR
  R[runs/ : fiches locales,<br/>ignorées par .git/info/exclude] -.non listées : exclude runs.-> I[INDEX.md versionné :<br/>75 documents + team.md]
  D[specs/, plans/, archive/] -->|listés par kind| I
  T[team.md écrit par link] -->|listé| I
```
