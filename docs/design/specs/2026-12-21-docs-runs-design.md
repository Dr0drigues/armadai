---
type: deliverable
lot: docs-runs
state: draft
kind: spec
date: 2026-12-21
---

# `armadai docs` : index seul, filtre de lots, casse des noms, archives (lot `docs-runs`, issue #640)

## 1. Intention

Le lot `normes-docs-2` (#637, rc.19) a livré `armadai docs` : une fiche par lot trouvé dans les enregistrements locaux, plus l'index. Une équipe d'un projet réel (~130 fiches) rapporte cinq frictions (#640). Dimitri a lancé le lot le 2026-12-21 (« lance #640 pendant que la série tourne », après « docs-rework d'abord ») et a tranché le même jour les six questions de produit et le point sur `events` : index seul par `--index-only` **et** une clé de projet (« Option + clé projet ») ; filtre `--lot` explicite (« --lot explicite (Recommandé) ») ; `armadai docs --close` (« armadai docs --close (Recommandé) ») ; casse et suffixe (« Casse + suffixe (Recommandé) ») ; archive gardée et listée (« Gardée et listée (Recommandé) ») ; lots de tâche écartés en ligne de commande (« Ligne de commande (Recommandé) ») ; `events` corrigé dans ce lot (« Corriger ici (Recommandé) »). Cette spec mesure chaque friction contre le code et contre ce dépôt et en tire la conception ci-dessous.

Mesures (binaire installé `armadai 1.0.0-rc.19`, dossiers jetables à `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés ; checkout principal en `--check` seulement) :

| Friction | Constat mesuré |
|---|---|
| 1. index seul | aucune option : `docs` écrit toujours fiches puis index (code : `plan` calcule tout) |
| 2. pas de filtre | checkout principal : `docs --check` veut **112 fiches** (112 lots distincts), dont **51 lots de tâche** (suffixe `-t<N>`, ex. `v1f-t6`), et dit « 115 runs have no lot » ; code retour 1 |
| 3. lot fusionné « en cours » | l'état vient du dernier run (`finished`), seule source ; aucune autre (journal, issue) n'est lue |
| 4. casse | `L5`/`l5` : la ligne `not-written (runs/l5.md is also the sheet of lot L5)` **est bien imprimée** (une par lot, sur stdout, au milieu des lignes, sans marqueur). Elle passe inaperçue parce qu'elle est noyée dans ~130 lignes **et parce qu'elle ne compte pour rien** : `--check` rend 0 une fois l'index et les autres fiches à jour, le compte « N files are different or missing » ne les inclut pas (mesuré, `Y2`/`y2`/`Y2b` : seule `y2b.md` écrite, rc=0). Un collision est donc invisible à la CI. |
| 5. `runs/archive/` | une fiche déplacée dans `runs/archive/x1.md` est réécrite en `runs/x1.md` (le code ne cherche que `runs/<nom>.md`) ; l'index liste les deux (`runs/archive/x1.md` et `runs/x1.md`) |

Observation en plus : chaque ligne de fiche annonce `12568 events`, le même nombre pour tous les lots du checkout principal. `events` est la somme des lignes des sessions qui contribuent, pas des événements du lot : le chiffre est trompeur à l'affichage, et la garde `events` compare donc des totaux de session (R2 du lot 2, aggravé par les sessions longues).

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs**

1. Écrire l'index seul : drapeau `--index-only` et clé de projet `docs.runs: false` (Q1).
2. Choisir les lots dont `armadai docs` écrit une fiche, sans passer par 112 lignes à lire : `--lot` (Q2).
3. Pouvoir fermer un lot : `--close`, la fiche porte un état qui ne dépend plus de la dernière session (Q3).
4. Garder la casse de l'identifiant de lot dans le nom de fiche, sans collision possible, sur disque insensible à la casse (macOS) comme sensible (Q4).
5. Respecter `runs/archive/` : une fiche rangée là est gardée, listée, jamais réécrite ni dupliquée (Q5).
6. Rendre visible tout lot sans fiche : une ligne de synthèse en fin de sortie, comptée par `--check` (la cause de la friction 4).
7. `events` d'une fiche compte les événements du lot, pas ceux des sessions entières, et la garde compare ce nombre ; les fiches rc.19 sont acceptées sans perte (§4.7).

**Non-objectifs**

- Accès réseau, lecture des branches git ou d'un gestionnaire de tickets : `link` et `docs` n'y touchent pas.
- Fusion de sessions de plusieurs machines ; nouvelle source d'enregistrements ; changement de `runs.rs` ou du format des enregistrements.
- Le journal : ses fichiers restent `journal-<lot en minuscules>.jsonl`, donc `Y2` et `y2` y partagent un fichier ; ce problème de casse du journal est **hors de ce lot** (décision de Dimitri, 2026-12-21).
- Reconnaître « lot de tâche » dans le cœur ou par une clé de projet : `-t<N>` est une convention de cette équipe, pas d'ArmadAI ; les lots de tâche s'écartent en ligne de commande (Q6).
- Changer `runs.rs` ou le format des enregistrements (le nouveau `events` se calcule sans eux, §4.7).

**Anti-objectifs**

- Ne jamais détruire ni renommer une fiche existante en silence (celles de l'équipe d'origine sont en minuscules).
- Ne pas changer ce que fait `armadai docs` sans option pour qui n'en veut pas (sauf si Dimitri retient une option qui change le défaut, Q1/Q2).
- Pas d'accès à `.armadai/state/` du journal par `docs` au-delà de ce qu'il lit déjà (enregistrements `claude/`).

## 3. Contraintes

- `armadai-model` pur ; la clé `docs.runs` (Q1) est la seule clé nouvelle de `project.yaml` : elle passe par le type `Docs`, le validateur, `schemas/v1/` (régénéré par `gen_schemas`) et `docs/wiki/project-format.md` ; sortie machine versionnée, champs ajoutés jamais retirés.
- En-tête de fiche : on n'ajoute que des clés optionnelles ; `check_doc` ignore les clés inconnues pour `run` (mesuré au lot 2), donc rc.19 lit encore une fiche nouvelle.
- Règles du lot 1/2 reprises : `--confirm-docs` seul vaut accord, `--force` ne vaut jamais accord (il lève la garde `events` et, depuis ce lot, la fermeture d'une fiche : décision de Dimitri du 2026-12-21, « La rouvre »), sortie déterministe, rien dans `.armadai/` ou `.git/`.
- Tests d'écriture par fichier jetable ; mutations rejouées ; `CHANGELOG.md` (`Unreleased`, #640), wiki `team-docs.md` mis à jour (anglais).

## 4. Conception

Chaque point renvoie à la question tranchée par Dimitri.

### 4.1 Index seul (Q1 : drapeau et clé)

Deux commutateurs, même effet : ne calculer ni n'écrire aucune fiche (ni `kept`, ni `not-written` de fiche, pas de ligne « no recording found »). Combiné à `--check`, ne juge que l'index (ce que la CI veut déjà sans enregistrements). L'index liste les fiches présentes sur disque (il les lit déjà par `documents()`).

- **`armadai docs --index-only`** : pour une exécution.
- **`docs.runs: false`** dans `project.yaml` : pour toujours (`docs.runs` vaut `true` par défaut, absent = `true` : rien ne change pour qui ne la pose pas). Le défaut sans clé ni drapeau reste « fiches puis index ».
- **Crate `armadai-model`** : `Docs` gagne `runs: Option<bool>` (optionnel, absent à l'écriture canonique quand il vaut le défaut) ; schéma `schemas/v1/` régénéré ; la fusion de pack remplace `docs` en bloc (règle existante), donc un `docs.runs` du projet remplace celui du pack avec le reste. Une valeur qui n'est pas un booléen est refusée par le chargeur comme toute clé mal typée : **aucun code de diagnostic nouveau** (mesuré à la tâche 1 : `error[invalid-yaml]: invalid boolean` avec la ligne et la colonne ; décision de Dimitri du 2026-12-21, « Garder le message (Recommandé) »).
- **Conflits** : sous `docs.runs: false` ou `--index-only`, les options `--lot`, `--close` et `--force` n'ont rien à agir : la commande les refuse avec un message qui dit laquelle des deux causes (`docs.runs is false` ou `--index-only`) et sort en code non nul, sans rien écrire. `--confirm-docs` reste valable (index étranger, lien symbolique).
- **Lecture des fiches existantes** : elles restent dans l'index, comme n'importe quel document du dossier ; `docs.runs: false` ne les exclut pas (c'est `docs.exclude`).

### 4.2 Filtre de lots (Q2) et fermeture (Q3)

- `--lot <id|motif>` (répétable) : ne traite que ces lots ; motifs au sens de `docs.exclude` (`*`, `?`). Les fiches des autres lots ne sont ni écrites ni touchées, et ne sont pas `kept` : la sortie ne les cite pas.
- **Fermeture** : `armadai docs --close <lot>` (répétable) écrit la fiche avec `state: final` et la clé d'en-tête optionnelle `closed: true`. Une fiche `closed: true` n'est plus régénérée (`kept (closed)`) ; seul `--force` la reconstruit. Une équipe peut aussi écrire `closed: true` à la main. C'est la source de vérité versionnée de l'état d'un lot fusionné : elle voyage avec la fiche, sans journal local ni réseau.
- Sans `--lot`, tous les lots non fermés sont traités (comportement actuel pour qui n'a rien fermé).

### 4.3 Nom de fiche qui garde la casse (Q4)

Règle de résolution, dans cet ordre :

1. une fiche existante (hors `archive/`) dont l'en-tête `lot:` est exactement ce lot est **la** fiche du lot, quel que soit son nom : les fiches `runs/y2.md` de rc.19 restent à leur place, rien n'est renommé ;
2. sinon le nom est `<lot tel quel>.md` (`runs/Y2.md`) ;
3. si deux lots ne diffèrent que par la casse (ou si le nom est déjà pris par la fiche d'un autre lot), le lot dont l'identifiant est le premier dans l'ordre des octets garde `<lot>.md`, les autres prennent `<lot>_2.md`, `_3`, … (`_` n'est pas dans l'alphabet d'un lot, donc aucun lot ne peut se nommer ainsi) ; l'ordre ne dépend ni de la machine ni du système de fichiers.

La détection de collision se fait sur le nom en minuscules, pour qu'un disque insensible à la casse ne voie jamais deux fiches sur un fichier. La ligne `not-written (… is also the sheet of …)` disparaît (plus de collision par la casse) ; reste le refus d'un lot qui ne commence pas par une lettre ou un chiffre.

### 4.4 `runs/archive/` (Q5)

Le dossier `runs/archive/` est réservé : une fiche dont l'en-tête désigne un lot et qui s'y trouve est **la fiche fermée de ce lot** : elle n'est ni réécrite ni recréée dans `runs/` (`docs: run sheet runs/archive/x1.md: kept (archived)`), `--force` n'y touche pas. L'index la liste dans une section `Archived runs` après `Runs` (plutôt que d'en faire une ligne de `Runs`). Une équipe qui préfère l'ignorer l'exclut déjà avec `docs.exclude: [runs/archive]`.

### 4.5 Rendre visibles les lots sans fiche

Fin de sortie, après l'index : `docs: N lots have no sheet (…)` (raison la plus fréquente), comptée par `--check` comme une différence. Avec 4.3, ne reste que le lot au nom invalide.

### 4.6 Lots de tâche et runs sans lot (Q6 : ligne de commande)

Aucune clé de projet, rien dans le cœur : on écarte les lots de tâche en nommant les autres avec `--lot` (positif, avec motifs). Un motif est complet : `--lot v1f` ne prend pas `v1f-t6`, `--lot 'v1f*'` les prend toutes. Pas d'option d'exclusion dans ce lot. Les runs sans lot gardent leur ligne de compte, une seule, inchangée.

### 4.7 `events` par lot, et les fiches rc.19 (décision « Corriger ici »)

**Défaut mesuré** : `events` = somme des lignes des sessions qui contribuent au lot, donc le même total (12568) sur chaque fiche d'une session partagée. La garde compare des totaux de session.

**Nouvelle définition** : `events` = nombre d'événements `mark` du lot (lignes `mark` des enregistrements dont `lot` vaut l'identifiant du lot, toutes sessions confondues). Ce sont les seules lignes que l'enregistrement attribue à un lot de façon exacte (les `start` et `stop` n'ont pas de lot : `runs()` les rattache par inférence, `runs.rs` n'est pas touché). Le compte ne baisse jamais pour un même lot sur une même machine (un journal ne fait que croître). La garde est inchangée : `events` local < `events` de la fiche ⇒ `kept`. La ligne `written (2 flows, 3 runs, 142 events)` annonce désormais ce nombre. À vérifier au plan : que tout run à lot vient d'au moins une ligne `mark` portant ce lot.

**Marque de la nouvelle définition** : l'en-tête gagne la clé optionnelle `counted: lot` (ignorée par `check_doc`, comme `generated`).

**Fiches rc.19** (sans `counted`) : leur `events` est un total de session, plus grand que le nombre de `mark` du lot ; appliquer la garde telle quelle les laisserait toutes `kept`. Règle de transition proposée, que je retiens plutôt que `--force` une fois par fiche :

- une fiche sans `counted: lot` est **remplacée une fois, sans `--force`**, si **chaque session qu'elle cite** (`### Session <6 caractères>` dans son corps) figure parmi les sessions locales (préfixe de 6 caractères de l'identifiant) ; la ligne dit `written (events now count the lot's own events)` ; le bloc libre est gardé ;
- sinon (une session citée manque sur cette machine, donc une autre machine tenait plus de runs) elle reste `kept (sheet written by rc.19 from sessions this machine does not have; --force to replace it)`.

Pourquoi pas `--force` seul : cent fiches à forcer à la main, et `--force` lève aussi la garde pour celles qu'on voulait protéger. Pourquoi pas une règle sans condition : elle détruirait la protection de la garde précisément pour les fiches venues d'une autre machine. Le critère tient sur le texte même de la fiche, donc sans lecture du journal ni de git.

## 5. Critères d'acceptation

1. `armadai docs --index-only` n'écrit aucune fiche, écrit l'index, n'affiche aucune ligne `run sheet` ni `no recording` ; avec `--check` : code 0 si l'index est à jour, 1 sinon. Avec `--index-only --lot a` : refus, code non nul, rien écrit.
2. `armadai docs --lot a --lot b` n'écrit que les fiches des lots `a` et `b` et l'index ; une fiche d'un autre lot reste intacte, sans ligne.
3. `armadai docs --lot 'v1*'` accepte un motif ; un motif qui ne correspond à aucun lot dit « no lot matches » (le code retour est laissé au plan).
4. `armadai docs --close menu` met `state: final` et `closed: true` à la fiche du lot ; une exécution suivante, avec des enregistrements qui disent « en cours », affiche `kept (closed)` et ne change aucun octet. Une fiche dont `state: final` a été posé à la main (sans `closed`) est gardée de même, y compris une fiche de run générée dont le texte est exactement celui qu'armadai reconstruit des enregistrements locaux, à l'état près (`final` au lieu de `draft`). Un `final` qu'armadai a lui-même déduit des runs finis reste mis à jour (décisions de Dimitri du 2026-12-21, retour de l'équipe). Un livrable ajouté qui cite un run du lot compte comme une activité du lot : la fiche est alors mise à jour (décision de Dimitri du 2026-12-22). Une fiche écrite par rc.19 (sans `counted`) dont `state` a été passé à `final` à la main est gardée de même quand son texte égale la fiche reconstruite à l'état, à la ligne `events` et à la ligne `counted` près ; elle est mise à jour normalement quand le lot reprend (décision de Dimitri du 2026-12-22, « Preuve adaptée »). `--force` la reconstruit. `--close` sur un lot dont la fiche est dans `runs/archive/` ne réécrit jamais l'archive : si elle est déjà fermée (`closed: true`, ou `state: final` ou `obsolete`), `docs: run sheet runs/archive/x1.md: kept (archived, already closed)`, code 0 ; sinon `docs: run sheet runs/archive/x1.md: not-written (archived sheet is not closed: set its state by hand)`, code 1 (décision de Dimitri du 2026-12-22, Q21, sur proposition de l'équipe utilisatrice). `armadai docs --close <lot>` dont la fiche ne peut pas s'écrire (lot qui ne peut pas nommer de fiche, ou toute autre issue `not-written`) garde sa ligne `not-written` et la ligne de synthèse, et la commande sort en code 1, même sans `--check` (décision de Dimitri du 2026-12-22, « Code 1 »).
5. Deux lots `Y2` et `y2` dans les enregistrements donnent deux fiches, `runs/Y2.md` et `runs/y2_2.md`, sur un disque insensible à la casse comme sensible ; aucune ligne `not-written`.
6. Une fiche rc.19 `runs/y2.md` dont l'en-tête dit `lot: Y2` reste `runs/y2.md` et est mise à jour en place, pas dupliquée en `runs/Y2.md`.
7. Une fiche dans `runs/archive/x1.md` n'engendre pas `runs/x1.md` ; la ligne `kept (archived)` s'affiche ; l'index la liste sous `Archived runs`, une seule fois pour ce lot.
8. Un lot sans fiche (nom invalide) fait afficher la ligne de synthèse et fait sortir `--check` en 1.
9. Sans aucune des nouvelles options, la sortie et les fichiers de `armadai docs` sont identiques à rc.19 pour un projet sans fiche fermée, sans archive et sans lots ne différant que par la casse (golden existants inchangés, hors la valeur d'`events` et la ligne `counted: lot` du critère 12 ; décision de Dimitri du 2026-12-21).
10. `validate` rend 0 erreur sur les fiches et l'index écrits (`closed` est ignoré par `check_doc`) ; wiki et `CHANGELOG.md` (#640) à jour ; aucun nom d'équipe réelle dans le diff.
11. Avec `docs: {runs: false}` dans `project.yaml`, `armadai docs` se comporte comme `--index-only` sans le drapeau ; `docs: {runs: true}` ou sans la clé, comme rc.19 ; `docs: {runs: "no"}` est refusé par `armadai validate` (`error[invalid-yaml]: invalid boolean`, avec la ligne et la colonne de la valeur, comme les autres clés booléennes ; décision de Dimitri du 2026-12-21) ; `schemas/v1/` contient la clé et `cargo run -p armadai-model --example gen_schemas` ne produit aucun écart.
12. Une fiche écrite par cette version porte `counted: lot` et un `events` égal au nombre de lignes `mark` du lot : deux lots d'une même session (100 lignes dont 3 `mark` du lot `a` et 2 du lot `b`) donnent `events: 3` et `events: 2`.
13. Une fiche rc.19 (sans `counted`, `events` = total de session) dont toutes les sessions citées existent localement est remplacée sans `--force`, bloc libre gardé, avec la ligne `written (events now count the lot's own events)` ; si une session citée manque, elle reste `kept` et `--force` la remplace. Exception : une telle fiche dont `state` a été passé à `final` à la main, et dont le texte égale la fiche reconstruite à l'état, à la ligne `events` et à la ligne `counted` près, affiche `kept (closed)` et ne change aucun octet ; si le lot a repris depuis, elle est remplacée avec la ligne `written (events now count the lot's own events)` (critère 4, décision du 2026-12-22).

Treize critères : au-dessus de la dizaine ; si le plan coupe, 3 et 5 à 6 (variantes) se vérifient dans les mêmes essais que 2 et 4.

Essai réel avec Dimitri, hors critères comptés : un dossier jetable avec une trentaine de lots dont `Y2`/`y2`, un lot fermé, une archive ; `trial.sh` + `TRIAL.md` selon les règles du dépôt.

## 6. Risques

- **R1, deux commutateurs pour un même effet** : `--index-only` et `docs.runs: false` doivent rester d'accord (mêmes lignes, mêmes refus d'options). Un test les compare ligne à ligne. Le défaut ne change pas pour qui ne pose ni l'un ni l'autre.
- **R1b, clé au schéma** : `docs.runs` ajoute une clé à `project.yaml` : une version d'`armadai` plus ancienne la refuse-t-elle (`docs` est-il strict ?). Mesuré au plan (§1) : `Docs` est strict, rc.19 et antérieurs refusent la clé ; le CHANGELOG le dit.
- **R2, `closed`** : une fiche fermée à tort n'est plus rafraîchie ; se rattrape par `--force` ou en retirant la clé. Un lot rouvert (nouveau run après fermeture) n'est pas détecté : à signaler, pas à deviner.
- **R3, renommage de fiches** : la règle 4.3 évite tout renommage, mais une équipe qui avait `runs/y2.md` pour `y2` et voit arriver `Y2` en reçoit `Y2.md` (casse préservée) : sur macOS `Y2.md` et `y2.md` sont le même fichier, d'où la détection sur le nom en minuscules, testée sur les deux comportements de disque.
- **R4, nouveau `events`** : `mark` seul est la mesure exacte, mais un lot dont les runs avancent sans nouveau `mark` ne fait pas monter le compte ; la garde ne protège alors que ce que les `mark` ont enregistré. Se voit au plan par une fixture de lot à runs inférés sans `mark`.
- **R4b, transition rc.19** : une fiche rc.19 remplacée sans `--force` perd, à la machine près, ce que sa garde protégeait ; la condition « toutes les sessions citées sont locales » limite le risque. Une fiche rc.19 dont la liste des sessions a été éditée à la main peut tromper la règle (bloc libre exclu de la lecture : seules les lignes `### Session` hors du bloc libre comptent).
- **R5, motifs** : `--lot` réutilise les jokers de `docs.exclude` (`*`, `**`, `?`) ; aucun motif ne peut sortir du dossier, car il ne désigne que des identifiants de lots.

## Questions tranchées

Aucune question ouverte. Tranchées par Dimitri le 2026-12-21 : Q1 à Q6 et la correction de `events` (voir §1). Puis, au plan et pendant les tâches (journal du lot) :

| Question | Réponse de Dimitri | Date |
|---|---|---|
| Q7, code retour d'un motif `--lot` sans lot (et `--close` d'un lot inconnu) | « Code 1, rien écrit (Recommandé) » | 2026-12-21 |
| Q8, lots sans fiche sous `--check` | « Ligne à part (Recommandé) » | 2026-12-21 |
| Q9, `--close` sur une fiche que la garde retient | « Refus sans --force (Recommandé) » | 2026-12-21 |
| Q10, nom de la clé d'en-tête | « counted: lot (Recommandé) » | 2026-12-21 |
| Q11, lignes de sortie du plan §6 | « Les adopter (Recommandé) » | 2026-12-21 |
| Q12, critère 9 contre critère 12 | « Sauf events et counted (Recommandé) » | 2026-12-21 |
| Q13, `--force` sur une fiche fermée | « La rouvre (Recommandé) » | 2026-12-21 |
| D3, code de diagnostic de `docs.runs` (critère 11) | « Garder le message (Recommandé) » | 2026-12-21 |
| Fiche `final` gardée, source d'état branchable | « Garde final ici, source à #643 (Recommandé) » | 2026-12-21 |
| Q14, quelles fiches `final` sont gardées | « Seulement le final à la main (Recommandé) » | 2026-12-21 |
| Q15, plusieurs `--close` inconnus | « Tous, une ligne (Recommandé) » | 2026-12-21 |
| Q16, motif `--lot` mal formé | « Calquée sur exclude (Recommandé) » | 2026-12-21 |
| Q17, `final` à la main sur une fiche générée | « Garder si la main est prouvée (Recommandé) » | 2026-12-22 |
| Q18, livrable ajouté après un `final` à la main | « Texte identique + doc (Recommandé) » | 2026-12-22 |
| Q19, fiche rc.19 passée `final` à la main | « Preuve adaptée (Recommandé) » | 2026-12-22 |
| Q20, `--close` d'un lot qui ne peut pas nommer de fiche | « Code 1 (Recommandé) » | 2026-12-22 |

Mesures faites au plan (§1 du plan) : `docs.runs` est refusé par rc.19 et antérieurs (R1b) ; tout run à lot vient d'une ligne `mark` portant ce lot (§4.7).
