---
type: deliverable
lot: normes-docs-2
state: final
date: 2026-12-21
kind: spec
---

# Normes de documentation d'une équipe ArmadAI : `armadai docs` (lot `normes-docs-2`, lot 2 sur 2, issue #636)

## 1. Intention

Le lot 1 (#635, fusionné) a fixé la norme des documents d'équipe : clé `docs`, page équipe, consigne d'écriture, contrôle par `validate`. Il reste ce que l'équipe d'origine tient aujourd'hui à la main : **une fiche par lot qui dit où en sont les runs** (qui a fait quoi, avec quel verdict, quelle branche) et **un index** des documents. Sans eux, l'état des lots n'existe que dans la conversation du coordinateur et un document ne se retrouve pas. Dimitri a validé le périmètre le 2026-12-21 (« ça me va, lance le lot ») après lecture du résumé du §4.8 de la spec du lot 1 ; cette spec le précise contre le code livré. Le 2026-12-21 Dimitri a tranché les neuf points que le code laissait ouverts (« Locaux, fiche = photo », « Index + fiches si possible », « Horaires de session », « Dernier run fini », « Toujours écrit », « Gardé en bloc de code », « --confirm-docs », « Laissés de côté », « Validés tels quels », journal `normes-docs-2`) : elles sont intégrées ci-dessous.

```mermaid
flowchart LR
  S[".armadai/state/claude/&lt;session&gt;.jsonl<br/>(local à la machine, hors git)"] --> D["armadai docs"]
  F["docs.dir : livrables et en-têtes<br/>(versionnés)"] --> D
  D --> R["runs/&lt;lot&gt;.md<br/>fiche + bloc libre"]
  D --> I["INDEX.md<br/>par type puis par kind"]
  D -. "--check : n'écrit rien, sort 1 si différent" .-> CI["CI"]
```

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs**

1. `armadai docs` écrit une fiche de run par lot (`<docs.dir>/runs/<lot>.md`), reconstruite depuis les enregistrements de session, avec un bloc libre que la régénération conserve.
2. Une fiche écrite à la main au même emplacement est reprise dans le bloc libre à la première génération, sans perte.
3. `armadai docs` écrit l'index `<docs.dir>/INDEX.md`, regroupé par type puis par `kind`.
4. `armadai docs --check` n'écrit rien et sort 1 si un fichier serait différent ou manquant (usage CI).
5. Un compteur `events` en en-tête de fiche refuse de remplacer une fiche par une qui repose sur moins d'événements, sauf `--force`.

**Non-objectifs**

- Journal (`replaces`, vues générées), formalisme (résumé, gabarits, plafond), extension (`docs.types`, `docs.external`), skill d'audit : lots suivants (§4.8 du lot 1). Gabarits de livrables : #634. Conformité Codex/Copilot : #631.
- Une source d'enregistrements autre que `.armadai/state/claude/` (OpenCode, Codex et Copilot n'en écrivent pas).
- Réécrire `team.md` (c'est `link`), modifier le recorder, le format du journal ou les enregistrements existants.
- Une génération à l'exécution ou par hook : seule la commande, lancée par l'utilisateur, écrit.

**Anti-objectifs**

- Sans `docs`, aucune écriture, aucun contrôle ; `link`, `unlink`, `validate` restent identiques à l'octet.
- Ne jamais écraser en silence un texte écrit à la main (fiche, bloc libre, index).
- Ne jamais perdre le contenu d'une fiche versionnée parce que la machine n'a pas ses enregistrements.
- Aucun accès réseau, aucun git (ni ignore, ni commit), aucune écriture dans `.armadai/` ou `.git/`.
- Aucun nom, chemin ou ticket d'une équipe réelle dans la spec, les fixtures ou le wiki.

## 3. Contraintes

- `armadai-model` reste inchangé et pur : `check_doc` ignore déjà les clés inconnues, et pour `type: run` et `type: index` ne contrôle que `type` et `state` (mesuré). La lecture du disque et le rendu vivent dans le crate binaire (`cargo test --bin armadai` ou `--test`). Aucune dépendance nouvelle au lock.
- Règles de sécurité d'écriture du lot 1 reprises : `docs.dir` résolu depuis le vrai projet (vue effective), refus de sortir du projet, d'entrer dans `.armadai/` ou `.git/`, question au terminal ou `--confirm-docs` avant d'écrire à travers un lien symbolique ; sans terminal, rien n'est écrit pour ce fichier et une ligne dit pourquoi et comment accepter. Mesure : `link_docs.rs` est câblé sur la clé de manifeste `docs` et sur `team.md` seul ; l'écriture de `armadai docs` réutilise `check_destination` et le schéma de conflit, pas le manifeste (une fiche n'est pas retirée par `unlink`).
- Sortie déterministe : aucune date de génération, aucun nom de machine ; deux exécutions sans changement d'entrée donnent les mêmes octets (condition de `--check`).
- Les événements de deux sessions ne sont jamais fondus en une liste : les marqueurs s'apparient par l'ordre du journal. Mesure : `flow stats --all` concatène pourtant toutes les sessions en un log (commentaire `shortcut:` dans `cli/flow.rs`) ; la fiche ne reprend pas ce raccourci.
- Chaque ligne de sortie nouvelle est celle du §4.6, validée par Dimitri ; un écart se signale, il ne s'invente pas.
- Règles du dépôt : `CHANGELOG.md` (`Unreleased`, numéro d'issue), wiki en anglais, code et messages en anglais, aucun code de diagnostic nouveau prévu.

## 4. Conception

### 4.1 Ce qui existe (lu au dépôt, 2026-12-21)

| Brique | Fait mesuré | Conséquence |
|---|---|---|
| `flow_status/runs.rs` | `runs(project, &[FlowEvent]) -> Vec<Run>` ; `Run { flow, lot: Option<String>, steps: Vec<StepView>, loops, transitions: (ts, from, to, state), finished, interrupted }` ; `StepView { step, agent, mark, state, note, reference }` ; pas de statut « en cours » (c'est ni fini ni interrompu) | **pas d'horodatage par étape ni de début/fin de run** : seulement les `ts` des transitions (Q3) ; un run inféré n'a pas de lot |
| Deux runs du même (flow, lot) | `runs()` n'en dédoublonne aucun ; il n'y en a deux que si le premier est fini sans lien à reprendre | les blocs de la fiche sont par run, sans fusion |
| `flow_status/record.rs` | `ts` en secondes ; `start`, `stop`, `command`, `mark` ; ni prompt ni réponse ; dossier `.armadai/state/claude/` de la racine du projet qui a enregistré (un worktree avec son propre `.armadai/` écrit chez lui) | la fiche ne contient que noms d'agents, d'étapes, de lots, d'états et de `REF:` ; la source est locale |
| Mesure d'une vraie session | 12 270 lignes (2 028 `start`, 478 `mark`) pour une session ; une autre de 465 lignes | lecture en mémoire sans souci |
| OpenCode, Codex, Copilot | aucun enregistrement | la commande dit qu'elle ne lit que Claude Code |
| `docs.rs`, `cli/link_docs.rs` | `project_base`, `Excludes`, `documents()` ; `Consent`, `DocsConflict` (`Foreign`, `Edited`, `Symlink`) | réutilisés |
| clap | pas de variant `Docs` dans `Command` ; `docs` libre comme nom | `armadai docs` est une sous-commande de premier niveau |
| `validate` | un `.md` non exclu sans en-tête valide est en erreur ; aucun traitement spécial de `runs/` ni de `INDEX.md` | fiche et index générés portent un en-tête valide ; l'équipe d'origine les exclut aujourd'hui |

### 4.2 La commande

```
armadai docs [--check] [--force] [--confirm-docs]
```

- `docs` absent de `project.yaml` : refus, rien n'est écrit, code non nul.
- Écrit dans cet ordre : les fiches de run (une par lot), puis l'index (qui les liste).
- `--check` : même calcul, n'écrit rien (aucun dossier créé), compare octet pour octet, code 1 si un fichier serait écrit ou différent, 0 sinon.
- `--force` : lève seulement la garde du compteur `events`. Il ne vaut jamais accord pour un lien symbolique ou un `INDEX.md` étranger : seul `--confirm-docs` (même sens qu'avec `link`).
- Ne touche ni `team.md`, ni les livrables, ni le manifeste ; `unlink` ne retire jamais une fiche ni l'index.
- Écriture par fichier temporaire du même dossier puis renommage.

### 4.3 Reconstruire les runs

1. Lire chaque `.armadai/state/claude/<session>.jsonl` du projet, une session à la fois, et appeler `runs()` avec le projet courant (un flow supprimé ou renommé depuis fait ignorer ses événements).
2. Garder les runs qui ont un `lot`. Les runs sans lot ne donnent pas de fiche ; la commande dit combien sont laissés de côté (Q8).
3. Regrouper par lot, puis par flow ; chaque run est un bloc rattaché à sa session (identifiant court, premier et dernier événement de la session en UTC, comme `flow status --json`).
4. Ordre stable : début de session, puis nom de flow.

Cas limites à tester : run interrompu, run repris (même identifiant d'agent), deux runs du même flow et du même lot, étape du coordinateur (non enregistrée, marque `~`), lots qui ne diffèrent que par la casse.

### 4.4 La fiche `runs/<lot>.md`

Nom : le lot en minuscules (règle du journal ; la casse reste dans l'en-tête). Un lot qui ne commence pas par une lettre ou un chiffre, ou deux lots qui donnent le même nom, ne produisent pas de fiche, et une ligne le dit.

```markdown
---
type: run
lot: menu
state: draft
generated: armadai
events: 142
---

# Runs of lot menu

<!-- armadai:free:start -->
Notes of the team: kept as written when `armadai docs` regenerates this sheet.
<!-- armadai:free:end -->

## deliver: finished

### Session 3f2a9c (2026-12-18 09:15:00 to 2026-12-18 11:42:10 UTC)

| Step | Agent | Mark | State | REF |
|---|---|---|---|---|
| design | architect | done | done | |
| build | dev | done | done | feature/menu |
| guard | qa | done | approved | |

Links taken more than once: build → guard (2).

| Time (UTC) | From | To | State |
|---|---|---|---|
| 2026-12-18 09:15:20 | design | build | done |

Documents of this run: [2026-12-18-menu-plan.md](../2026-12-18-menu-plan.md)
```

- **En-tête** : `type: run`, `lot`, `state`, `generated: armadai`, `events`. `state` : `final` quand le dernier run de chaque flow du lot est terminé, `draft` sinon (Q4). `events` : somme des lignes des sessions qui contribuent à la fiche (un compte, pas un contenu : R2).
- **Bloc libre** : entre `<!-- armadai:free:start -->` et `<!-- armadai:free:end -->`, conservé tel quel. Si les marqueurs d'une fiche générée manquent ou sont abîmés, la fiche n'est pas écrite et une ligne dit pourquoi.
- **Section par flow** : titre `## <flow>: <statut du dernier run>` (`in progress`, `finished`, `interrupted`, comme `flow status`) ; tableau d'étapes (marques et états de `flow status --format md`), boucles, transitions horodatées, liens Markdown relatifs vers les livrables dont l'en-tête dit `run: <flow>#<lot>`.
- **Reprise d'une fiche à la main** (décidée au lot 1) : un `runs/<lot>.md` sans `generated: armadai` voit son corps passer dans le bloc libre à la première génération ; son ancien en-tête est gardé dans le bloc en bloc de code (Q6). Rien n'est supprimé.
- **Garde** : fiche générée dont les enregistrements locaux portent moins d'événements que son `events` : laissée telle quelle (`kept`) ; `--force` la remplace, bloc libre conservé. Sans enregistrement local du lot : laissée telle quelle.
- Une fiche n'est créée que pour un lot dont la machine a au moins un run marqué.

### 4.5 L'index `INDEX.md`

```markdown
---
type: index
state: final
generated: armadai
---

# Index

## Deliverables

### analysis

- [2026-12-18-platform-spec.md](2026-12-18-platform-spec.md): Spec of the platform (2026-12-18, lot platform, final)

### (no kind)

- ...

## Runs

- [runs/menu.md](runs/menu.md): Runs of lot menu (lot menu, draft)

## Team

- [team.md](team.md): ...
```

- Par `type` (Deliverables, Runs, Team), puis par `kind` pour les livrables (`(no kind)` en dernier), tri par chemin ; liens Markdown standard et relatifs, jamais `[[…]]`. Titre : première ligne `# `, sinon le nom du fichier.
- Ne liste que ce que `docs.exclude` n'exclut pas et dont l'en-tête se lit ; un document sans en-tête lisible est compté (ligne du §4.6), `validate` donne le détail. L'index ne se liste pas lui-même.
- Un `INDEX.md` sans `generated: armadai` n'est jamais écrasé en silence : au terminal la commande demande (défaut non) ; sans terminal, ligne `not-written` avec la raison et `--confirm-docs`.
- Les fichiers générés sont écrits que `docs.exclude` les nomme ou non ; l'exclusion ne joue que sur ce que l'index liste (Q5). Une équipe qui excluait `INDEX.md` et `runs` pour le lot 1 les retire pour les voir dans l'index.

### 4.6 Textes visibles (validés par Dimitri le 2026-12-21, tels quels)

Une ligne par fichier (en `--check`, `written` devient `would write`) :

```
docs: run sheet runs/menu.md: written (2 flows, 3 runs, 142 events)
docs: run sheet runs/menu.md: written (hand-written text moved into the free block)
docs: run sheet runs/menu.md: up-to-date
docs: run sheet runs/menu.md: kept (local records hold 90 events, the sheet rests on 142; --force to replace it)
docs: run sheet runs/menu.md: kept (no local record of this lot)
docs: run sheet runs/menu.md: not-written (the free block markers are missing; restore them or delete the sheet)
docs: run sheet for lot Y2: not-written (runs/y2.md is also the sheet of lot y2)
docs: index INDEX.md: written (12 documents)
docs: index INDEX.md: up-to-date
docs: index INDEX.md: not-written (INDEX.md exists and was not written by armadai docs; --confirm-docs replaces it, or exclude it with docs.exclude)
docs: 3 documents have no readable header and are not indexed (armadai validate lists them)
docs: 2 runs have no lot and are left out of the run sheets (start delegations with [flow/step#lot])
docs: no recording found under .armadai/state/claude: run sheets are not written or checked
```

Résumé de `--check` en cas d'écart, sur stderr : `docs: 1 file is different or missing (run armadai docs to write it)`. Aide : `Write the run sheets and the index of the team documents` ; `--check` : `Write nothing; exit 1 if a file would change` ; `--force` : `Replace a run sheet even when the local records hold fewer events than it rests on` ; `--confirm-docs` : `Write even over an INDEX.md armadai docs did not write, or through a symbolic link`.

## 5. Critères d'acceptation

1. Sans bloc `docs`, `armadai docs` refuse sans rien écrire (code non nul) ; `link`, `unlink` et `validate` donnent les mêmes sorties qu'avant le lot (golden existants inchangés).
2. Avec `docs: {}`, un flow et une session enregistrée aux délégations marquées `[<flow>/<step>#menu]`, `armadai docs` écrit `docs/team/runs/menu.md` : en-tête `type: run`, `lot: menu`, `state`, `generated: armadai`, `events: <N>` (N = lignes lues), une section par flow, un tableau d'étapes (agent, marque, état, `REF`), un lien vers chaque livrable dont `run:` désigne ce flow et ce lot.
3. Une seconde exécution sans changement affiche `up-to-date` par fichier et ne change aucun octet ; un texte écrit dans le bloc libre entre deux exécutions est retrouvé identique.
4. Un `runs/menu.md` écrit à la main (sans `generated: armadai`) a son corps entier dans le bloc libre après la première exécution, avec la ligne `hand-written text moved` ; une deuxième exécution ne le duplique pas.
5. Avec des enregistrements locaux de 90 événements et une fiche qui en porte 142, la fiche est inchangée, la ligne `kept (local records hold 90 events…)` s'affiche, code 0 ; avec `--force` elle est remplacée, bloc libre conservé ; sans enregistrement du lot, elle est inchangée (`kept (no local record…)`).
6. `INDEX.md` regroupe les documents par type puis par `kind`, liens Markdown relatifs, sans les fichiers de `docs.exclude`, sans lui-même ; sortie identique d'une exécution à l'autre.
7. Un `INDEX.md` à la main n'est pas écrasé : sans terminal la ligne `not-written (…)` s'affiche et le fichier est inchangé ; avec `--confirm-docs` il est remplacé.
8. `armadai docs --check` n'écrit rien (aucun fichier ni dossier créé) : 0 quand l'index et les fiches vérifiables sont à jour, 1 avec la ligne de résumé quand l'un est différent ou manquant ; sans enregistrement local, seul l'index est jugé et la ligne `no recording found…` s'affiche (cas d'une CI).
9. Un `docs.dir` atteint par un lien symbolique, ou une fiche ou un index qui est un lien, n'est pas écrit sans `--confirm-docs` ; rien n'est écrit dans `.armadai/` ou `.git/` ; `armadai validate` rend 0 erreur sur une fiche et un index générés ; les lots `Y2` et `y2` ne produisent pas deux fiches sur un même fichier.
10. Le wiki `team-docs.md` (anglais) décrit la commande, la fiche, le bloc libre, l'index, `--check` en CI, la garde `events`, la limite multi-machine et le retrait des exclusions `INDEX.md` et `runs` à l'adoption ; `CHANGELOG.md` porte l'entrée (#636) ; une recherche des noms de l'équipe d'origine dans le diff ne trouve rien.

Procédure (hors critères comptés) : essai réel avec Dimitri, `trial.sh` et `TRIAL.md` selon les règles du dépôt, sur un projet jetable avec une session enregistrée fabriquée : génération, bloc libre conservé, fiche à la main reprise, garde et `--force`, `--check` sans enregistrement.

## 6. Risques

- **R1, sources locales, sorties versionnées** : la fiche est versionnée, ses sources non (`state/` ignoré, Claude Code seulement). Sur une autre machine ou en CI les enregistrements manquent : la fiche ne peut être ni reconstruite ni jugée par `--check`. Parades du lot : fiche existante jamais détruite, garde `events`, `--check` limité à l'index sans enregistrement. Deux machines qui ont chacune des runs différents du même lot ne se fondent pas (Q1, Q2).
- **R2, garde `events` approximative** : compte, pas contenu ; une machine aux journaux plus longs mais d'autres runs remplace une fiche plus riche. Se verra à l'essai avec deux jeux d'enregistrements.
- **R3, agrégation** : run interrompu puis repris ailleurs, deux runs du même flow et lot, lot sans marqueur, étape du coordinateur. Une fixture de session par cas ; aucune fusion d'événements entre sessions.
- **R4, bloc libre** : un marqueur supprimé ferait perdre le texte à la régénération. Parade : refus d'écrire, testé en retirant chaque marqueur.
- **R5, nom de fichier du lot** : lots sensibles à la casse sur un disque qui ne l'est pas. Parade : règle du journal, refus nommé.
- **R6, contenu versionné** : noms d'agents, étapes, lots, `REF:` (branches, MR) et identifiants de session entrent dans un dossier qui peut être poussé. Le wiki le dit, comme pour le journal.
- **R7, `docs.exclude` hérité du lot 1** : une équipe qui exclut `runs` et `INDEX.md` ne les voit pas dans l'index ; dit dans « Adopting an existing folder ».
- **R8, `runs.rs` non touché** : tout besoin de donnée qu'il n'expose pas (horodatage par étape) est un changement du cœur de `flow status` (Q3), à éviter ici.

## Questions ouvertes

Décidées par Dimitri le 2026-12-21 (retirées) : enregistrements locaux, la fiche est une photo versionnée (Q1) ; `--check` juge l'index toujours et les fiches seulement si des enregistrements locaux existent (Q2) ; horaires au niveau session et transitions horodatées, `runs.rs` inchangé (Q3) ; `final` quand le dernier run de chaque flow du lot est fini (Q4) ; fichiers générés toujours écrits, l'exclusion ne joue que sur l'index (Q5) ; ancien en-tête gardé en bloc de code dans le bloc libre (Q6) ; `--confirm-docs` pour `INDEX.md` étranger et lien symbolique (Q7) ; runs sans lot laissés de côté avec une ligne (Q8) ; textes du §4.6 validés tels quels (Q9).

1. À vérifier au plan, sans enjeu de produit : code retour d'une erreur de projet de la commande, aligné sur les commandes voisines.
