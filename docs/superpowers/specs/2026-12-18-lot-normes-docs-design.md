# Normes de documentation d'une équipe ArmadAI (lot `normes-docs`)

## 1. Intention

Une équipe qui utilise ArmadAI a produit en quelques semaines plus de 200 documents, répartis en quatre emplacements, sans index : on ne retrouve pas un document, l'état des lots n'existe que dans la conversation du coordinateur (perdu à la compaction), les noms, les en-têtes et les états sont libres. ArmadAI compile déjà l'équipe ; il doit aussi fixer la norme de ses documents : lesquels existent toujours, où, avec quel en-tête, comment ils sont indexés et contrôlés. Dimitri a validé, au journal du lot (`armadai journal show --lot normes-docs`) :

- **Q1, « 5 docs »** : fiche de run (générée depuis les enregistrements de flows), page équipe (générée depuis `.armadai/`), index (généré), livrable d'étape (écrit par l'agent de l'étape, lié à sa fiche de run), et **un seul journal** de décisions et de leçons, qui est le `armadai journal` existant avec un nouveau genre `lesson`. Le journal des versions est hors socle (réservé aux mainteneurs de packs).
- **Écriture et shell, « ok pour 1 et 3 »** : l'agent qui écrit les docs n'a pas Bash dans ses outils ; `armadai validate` contrôle en-tête, nom et état de chaque doc, quel que soit son auteur ; pas de hook PostToolUse.
- ArmadAI n'exécute pas d'agents : la génération se fait dans une commande, jamais à l'exécution.
- graphify : entrée facultative d'une skill d'audit des docs (repli sur `rg`), jamais un graphe commité.

Réponses de Dimitri à la première version de cette spec : dossier `docs/team` par défaut ; **génération hybride** (`link` crée le dossier, écrit la page équipe et compile dans les agents la consigne d'écriture des docs ; `armadai docs`, avec `--check`, régénère fiches de run et index depuis les enregistrements) ; clés d'en-tête en anglais ; `validate` en erreur ; journal : seulement `lesson` ; page de wiki en anglais.

Sources d'entrée : un brief et un rapport de retour de terrain de l'équipe, qui reste privée ; rien de son nom, de ses chemins ou de ses tickets n'entre dans ce dépôt public.

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs de ce lot**

1. Une clé opt-in `docs` dans `project.yaml` qui déclare le dossier des documents de l'équipe.
2. `armadai link`, quand `docs` est déclaré : crée le dossier, écrit `team.md`, et compile dans les agents la consigne d'écriture des docs (nom, en-tête, état).
3. Une commande `armadai docs` (avec `--check`) qui génère les fiches de run (`runs/`) et `INDEX.md`.
4. Un contrôle par `armadai validate` de l'en-tête, du nom et de l'état de chaque document du dossier.
5. Le genre `lesson` du journal existant.
6. Une page de wiki, en anglais, qui fixe la norme (en-tête, types, états, noms, qui écrit quoi).

**Non-objectifs (reportés, voir §4.8)**

- Remplacement d'une décision (`replaces`) et vues générées du journal.
- Gabarits par type de livrable, plafond de taille, section de résumé imposée.
- Extension du socle par projet (glossaire, doc métier, types propres) ; référencement des docs hors dossier.
- Skill d'audit des docs avec graphify en entrée facultative.
- Sortie `--json` de `armadai docs`.

**Anti-objectifs**

- Sans `docs` déclaré, `link` est identique à l'octet (fichiers, manifeste, rapport).
- `unlink` ne supprime jamais un document écrit par l'équipe, ni un dossier non vide.
- ArmadAI n'écrase jamais un fichier écrit à la main et ne touche jamais à git (ni ignore, ni commit).
- Aucune génération à l'exécution, aucun hook, aucun accès réseau.
- Aucun nom, chemin, ticket ou société d'une équipe réelle dans la spec, les fixtures ou le wiki.

## 3. Contraintes

- Règles du dépôt qui pèsent (skill `armadai-rules`) : clé de compilation opt-in (absente, `link` n'écrit rien) ; codes de diagnostic en kebab-case, stables, ajoutés à la table de `docs/wiki/project-format.md` ; manifeste et sorties machine versionnés (rien de retiré ni renommé) ; `armadai-model` reste pur (pas de système de fichiers) ; rien de privé dans le dépôt public ; chaque changement visible entre dans `CHANGELOG.md`, `Unreleased`.
- Le schéma `schemas/v1/project.schema.json` gagne une clé `docs` (régénéré par l'exemple `gen_schemas`), `schema_version` reste à 1.
- Le journal lit déjà « toute chaîne » comme genre (`journal.rs`) ; seul `clap` ferme le genre en écriture. Ajouter `lesson` est donc compatible avec les journaux existants.
- Code, noms de fichiers et messages en anglais ; page de wiki en anglais (décidé).
- `link` écrit déjà des fichiers entiers par `linker::manifest::write_files` et inscrit chacun au manifeste `.armadai/link-manifest.yaml` (`version: 1`, champs optionnels seulement) ; la page équipe suit ce chemin. Le texte des lignes nouvelles du rapport est proposé par le plan et validé par Dimitri.
- Le format natif de chaque cible se vérifie dans la documentation officielle avant d'écrire la consigne (règle de l'équipe) ; l'extrait est consigné au plan.

## 4. Conception

### 4.1 Ce qui existe déjà (lu au dépôt)

| Brique | État | Conséquence |
|---|---|---|
| `armadai journal add\|show` | un fichier JSONL par lot sous `.armadai/state/` du checkout principal, ou dans `sessions.journal_dir` ; genres `decision`, `state`, `note` ; `show --lot --kind --last --json` | ajouter `lesson` ; le journal reste local (état), pas un document versionné |
| Enregistrement des flows | les hooks écrivent `.armadai/state/claude/<session>.jsonl` (début, fin, marqueur `[flow/step#lot]`, `STATE:`, `REF:`) ; `flow_status/runs.rs` reconstruit les runs **d'une session**, purement | la fiche de run s'appuie sur cette fonction pure ; l'agrégation de plusieurs sessions est à écrire (voir risque R1) |
| `lot` d'un marqueur | nom libre, 1 à 40 caractères `[A-Za-z0-9.-]`, casse significative, aucune notion de tableau de lots | les ids « transverses » sont déjà permis : aucun contrôle de lot à ajouter |
| Mermaid | `flow_to_mermaid`, `TeamGraph` (qui délègue à qui) dans `armadai-model` ; `armadai graph` | la page équipe réutilise ces fonctions, sans nouveau dessin |
| `project.yaml` | `sessions.journal_dir` est la clé voisine ; `ui` et `herdr` retirés (`ignored-*`) ; aucune clé `docs` | `docs.dir` suit le modèle de `journal_dir` (chemin relatif au parent du `.armadai` résolu, code `invalid-…-dir`) |
| `link` | écrit les fichiers natifs des cibles, un bloc dans `CLAUDE.md` (coordinateur, délégation, consigne de journal quand `sessions.journal`), `.opencode/armadai-team.md` ; manifeste par fichier (`produced_by`, `outcome`, `sha256`) ; Codex et Copilot reçoivent leur ancienne sortie avec des lignes `not-compiled` pour ce qu'ils ne couvrent pas | modèle direct pour la consigne (la consigne de journal suit déjà ce chemin) ; voir 4.3 |

### 4.2 La clé `docs`

```yaml
docs:                       # optional; absent = nothing generated, nothing checked
  dir: docs/team            # optional, default docs/team
```

- Opt-in : bloc absent, `link` n'écrit rien de plus (octet pour octet), `armadai docs` répond qu'il n'est pas activé (code retour non nul), `validate` ne regarde aucun document.
- `dir` : relatif au parent du `.armadai` résolu (liens suivis), comme `journal_dir`. Refus (`invalid-docs-dir`) d'un texte vide ou multi-lignes, d'un chemin absolu, d'un chemin qui sort du projet, ou qui entre dans `.armadai/` ou `.git/` (zone gérée par `pack update` et `link`).
- Pure dans `armadai-model` : le type, la règle du texte, le code. Le modèle ne lit pas le disque.
- Versionnement : le dossier est un dossier ordinaire du projet hôte. Il est versionné tant que l'hôte ne l'ignore pas ; ArmadAI n'offre aucun mode et ne touche pas à git. Recommandation : le versionner (la fiche de run perdue à la compaction est le problème, git est la trace).

### 4.3 Qui génère : `link` pour ce qui vient de `.armadai/`, `armadai docs` pour le reste (hybride, décidé)

Règle de partage : ce qui ne dépend que de `.armadai/` se compile par `link` (reproductible) ; ce qui dépend des enregistrements de sessions, état qui change à chaque session, se génère par `armadai docs`.

**`armadai link`, quand `docs` est déclaré**

1. Crée `<docs.dir>` s'il manque.
2. Écrit `<docs.dir>/team.md`, fichier entier, par `linker::manifest::write_files`, une fois pour le projet (il ne dépend d'aucune cible).
3. Compile la consigne d'écriture des docs : nom `<AAAA-MM-JJ>-<lot>-<slug>.md`, en-tête (§4.5), états permis, dossier, règle « un livrable dit son run ». Elle va :
   - dans le bloc du coordinateur de la racine, en version courte ;
   - dans les agents qui déclarent `docs: write` (clé de frontmatter, calquée sur `journal: write`), en version complète. Voir Questions ouvertes (Q1).

Ce que reçoit chaque cible (à confirmer au plan dans la documentation officielle de chaque format ; extrait consigné au plan) :

| Cible | Consigne | Page équipe |
|---|---|---|
| Claude Code | texte dans le corps de `.claude/agents/<id>.md` des agents `docs: write` et dans le bloc `CLAUDE.md` du coordinateur : `compiled` | fichier commun, hors cible |
| OpenCode | même texte dans les fichiers d'agents d'OpenCode et dans `.opencode/armadai-team.md` : `compiled` si le fichier natif porte un prompt (à vérifier), sinon `approximated` avec la raison | idem |
| Codex | non mesuré. Hypothèse : `not-compiled`, raison « consigne de docs non couverte par cette cible », comme les autres éléments que Codex ne couvre pas encore | idem |
| Copilot | idem Codex | idem |

Rapport de conformité : une ligne pour la page équipe (`docs team page`) et, par cible, une ligne `docs instruction` avec son statut et sa raison ; texte exact proposé au plan et validé par Dimitri. Aucun élément n'est dégradé en silence.

Manifeste (`.armadai/link-manifest.yaml`, `version: 1`) : `team.md` y est inscrit comme tout fichier entier (`produced_by`, `outcome`, `sha256`), le dossier créé dans les dossiers créés ; aucun champ nouveau obligatoire. `unlink` retire `team.md` si son contenu est celui que `link` a écrit (garde existante par contenu : un fichier modifié à la main reste), et le dossier seulement s'il est vide, donc jamais un livrable ni une fiche. Si `docs` disparaît de `project.yaml`, le `team.md` devient un fichier périmé que `link` retire (et que `--dry-run` annonce). `--agents` ne touche pas à `team.md`, comme il ne touche pas à `CLAUDE.md`.

**`armadai docs`** (une seule action dans ce lot)

| Option | Rôle |
|---|---|
| (aucune) | écrit `runs/*.md` et `INDEX.md`, imprime une ligne par fichier : `written`, `unchanged` ou `refused (<raison>)` |
| `--check` | n'écrit rien ; code 1 si une fiche ou l'index serait différent ou manquant, et le dit ; pour la CI |

`armadai docs` ne réécrit pas `team.md` : c'est `link` qui le tient (`link --dry-run` montre son écart). L'index le liste s'il existe. Pas de commande inverse : fiches et index appartiennent à l'équipe une fois écrits.

```mermaid
flowchart LR
  P[".armadai/<br/>agents, flows, commandes"] -->|"armadai link"| T["team.md"]
  P -->|"armadai link"| K["consigne dans les agents<br/>(Claude, OpenCode ; Codex, Copilot à mesurer)"]
  S["state/claude/*.jsonl<br/>enregistrements de flows"] -->|"armadai docs"| R["runs/&lt;flow&gt;__&lt;lot&gt;.md"]
  K -. "guide" .-> D["livrables écrits<br/>par les agents"]
  D -->|"armadai docs"| I["INDEX.md"]
  T --> I
  R --> I
  D -. "run: lie" .-> R
  V["armadai validate"] -. "contrôle en-tête, nom, état" .-> D
  V -.-> T
  V -.-> R
```

### 4.4 Les documents et leurs noms

```
<docs.dir>/
  INDEX.md                          generated
  team.md                           generated
  runs/<flow>__<lot>.md             generated, one per marked run
  <anything else>/<date>-<lot>-<slug>.md   written by the team: step deliverables
```

- `__` sépare flow et lot : ni un id de flow (`[a-z0-9-]`) ni un lot (`[A-Za-z0-9.-]`) n'en contiennent, donc le nom se lit sans ambiguïté. Pas de `#` dans un nom de fichier : il casse les liens de plusieurs éditeurs.
- Une fiche de run n'existe que pour un run marqué avec un lot (sans lot on ne peut pas dire qu'il s'agit du même run d'une session à l'autre).
- **Page équipe** (écrite par `link`) : agents (description, palier), un bloc Mermaid par flow, le graphe « qui délègue à qui », les commandes. Pure fonction du modèle, sans date : stable.
- **Fiche de run** : en-tête, tableau des étapes (agent, marque, état `STATE:`, `REF:`, premier et dernier instant en UTC), boucles prises, liens vers les livrables dont `run:` désigne ce run (calculés en lisant les en-têtes).
- **Index** : un tableau trié (type, lot, nom), une ligne par document du dossier : titre (premier `# `), type, lot, état, date, lien Markdown relatif. Liens Markdown standard, pas de `[[…]]` : ils se lisent aussi sur une forge et dans Obsidian.
- **Livrable d'étape** : écrit par l'agent. Le nom `<AAAA-MM-JJ>-<lot>-<slug>.md` (`slug` en `[a-z0-9-]`, `lot` avec sa casse) doit redire l'en-tête.
- Un fichier généré porte `generated: armadai` en en-tête. `armadai docs` refuse (`refused`) d'écrire `INDEX.md` ou `runs/*` s'il existe sans ce marqueur ; `link` refuse d'écrire un `team.md` qu'il n'a pas écrit, comme pour tout fichier (`--force` pour passer outre).

### 4.5 L'en-tête commun (clés en anglais, décidé ; valeurs des listes fermées proposées)

```yaml
---
type: deliverable        # run | team | index | deliverable   (closed)
lot: platform            # a lot id: any name `is_valid_lot` accepts (no board needed)
lots: [platform, menu]   # optional, multi-lot documents; `lot` is the main one and must be the first
run: plan#platform       # `<flow>#<lot>`; required for a run sheet, optional for a deliverable
state: draft             # draft | final | obsolete   (closed)
date: 2026-12-18         # YYYY-MM-DD
kind: analysis           # optional free label of a deliverable (analysis, plan, guide...)
sources: [path or ref]   # optional
generated: armadai       # present only on generated files
events: 12               # run sheets only: number of recorded events the sheet was built from
---
```

- `state` : une seule liste fermée pour tous. Un livrable passe `draft` à `final` ou `obsolete`. Une fiche de run est `draft` tant que le run n'est pas fini ou est interrompu, `final` ensuite ; l'état « du tableau de tâches » de l'hôte n'est pas un état de document (il reste dans le corps).
- `run` vaut `<flow>#<lot>` (le marqueur sans l'étape) ; son lot doit être `lot` ou l'un des `lots`.
- Les clés sont en anglais, comme `project.yaml` (décidé ; l'équipe d'origine utilisait `etat`, à migrer).
- `type` fermé dans ce lot ; `kind` libre permet les « dix types » de l'équipe sans les figer.

### 4.6 Le contrôle par `armadai validate`

La lecture du disque se fait dans le binaire (`crates/armadai`) ; l'analyse d'un en-tête et ses règles sont pures dans `armadai-model`. Si `docs` est absent, rien n'est contrôlé. Sinon, chaque `*.md` du dossier (sous-dossiers compris) est contrôlé. Codes proposés (noms définitifs au plan) :

| Code | Cas |
|---|---|
| `invalid-docs-dir` | la clé `docs.dir` |
| `doc-missing-header` | pas d'en-tête YAML |
| `doc-unknown-type` | `type` hors de la liste ; le message donne la liste |
| `doc-bad-state` | `state` hors de la liste ; le message donne la liste |
| `doc-bad-run` | `run` n'est pas `<flow>#<lot>`, ou son lot n'est ni `lot` ni dans `lots` |
| `doc-bad-lot` | un lot que `is_valid_lot` refuse, ou `lot` absent de `lots` quand `lots` existe |
| `doc-bad-name` | le nom d'un livrable ne redit pas la date et le lot de l'en-tête |
| `docs-writer-has-shell` (avertissement, proposition) | un agent `docs: write` n'a pas `capabilities.shell: deny` |
| `docs-without-writer` (avertissement, proposition) | `docs` déclaré, aucun agent `docs: write` |

Gravité : erreur (décidé). Les messages disent fichier, ligne et quoi corriger. L'auteur du fichier n'est pas contrôlé : un fichier écrit par un script reste contrôlé comme les autres.

### 4.7 Le journal : genre `lesson`

`armadai journal add --kind lesson "…"` écrit une entrée de genre `lesson` ; `show --kind lesson` la relit, `--help` la liste. Aucun autre changement de format : une entrée écrite par la version précédente se relit, une entrée `lesson` lue par l'ancienne version reste une entrée à genre libre. À vérifier au plan : les instructions de journal que `link` compile pour le coordinateur citent-elles la liste des genres ? Si oui, elles gagnent `lesson` (ligne de rapport à faire valider selon la règle des sorties nouvelles).

### 4.8 Ce qui attend, et dans quel ordre

| Lot suivant | Contenu | Pourquoi pas maintenant |
|---|---|---|
| journal | `replaces` (id d'une décision remplacée), vue « en vigueur » bornée générée dans le dossier des docs, vue par lot | la plus grosse valeur après le socle (la lecture trop longue du journal), mais elle change le format du journal et demande une migration de l'existant ; elle mérite sa spec |
| formalisme | résumé en tête imposé, gabarit par type, plafond de taille | demande une décision de langue des titres et une mesure de coût ; à décider sur les premiers vrais documents |
| extension | `docs.types` propres au projet, `docs.external` (docs hors dossier, sorties d'outils tiers listées dans l'index sans être normées) | à brancher une fois le socle utilisé |
| audit | skill d'audit des docs (graphify en entrée facultative, repli `rg`) | la norme doit d'abord exister et être contrôlée |

Rédacteur sans Bash (décision « ok pour 1 et 3 ») : l'agent sans shell est déjà possible (`capabilities.shell: deny`). **Proposition à valider à la relecture de la spec** : `validate` avertit (`docs-writer-has-shell`, avertissement, calqué sur `journal-without-shell`) quand un agent `docs: write` n'a pas `capabilities.shell: deny`, y compris quand la clé manque (« garder le défaut de la cible » veut dire shell permis, donc tout). Un second avertissement, `docs-without-writer`, quand `docs` est déclaré sans aucun agent `docs: write`. Noms de codes définitifs au plan. L'avertissement ne garantit rien : le contrôle d'en-tête, de nom et d'état de `validate` reste la protection contre un contournement par shell.

## 5. Critères d'acceptation

1. Sans bloc `docs`, `armadai link` écrit les mêmes fichiers, le même manifeste et le même rapport qu'avant (comparaison octet pour octet sur un projet témoin), `armadai validate` ne contrôle aucun document, et `armadai docs` s'arrête avec un message qui dit d'ajouter `docs:` (code non nul).
2. Avec `docs: {}`, `armadai link` crée `docs/team/` et y écrit `team.md`, qui contient l'id de chaque agent et un bloc Mermaid par flow de `.armadai/flows/` ; le rapport a une ligne `docs team page` et le manifeste inscrit `team.md`.
3. Avec `docs` et un agent `docs: write`, le fichier d'agent compilé pour Claude Code contient la consigne (dossier, nom `<AAAA-MM-JJ>-<lot>-<slug>.md`, champs d'en-tête, trois états) et le bloc `CLAUDE.md` en porte la version courte ; un agent sans `docs: write` n'a pas la version complète. Pour OpenCode, Codex et Copilot, le rapport donne une ligne `docs instruction` par cible avec son statut et sa raison, et le fichier OpenCode contient la consigne si la ligne dit `compiled`.
4. `armadai unlink` retire `team.md` tel que `link` l'a écrit, laisse un `team.md` modifié à la main, et laisse le dossier tant qu'il contient un livrable ou une fiche.
5. `armadai docs` écrit `<d>/INDEX.md` et `<d>/runs/<flow>__<lot>.md` pour chaque run marqué des enregistrements de la fixture, imprime une ligne par fichier, code 0.
6. Une fiche de run contient une ligne par étape du flow avec l'agent, la marque, l'état `STATE:` et la `REF:` lus dans l'enregistrement ; `type: run`, `run: <flow>#<lot>`, `state: final` si le run est fini, sinon `draft`.
7. Relancée sans nouvel événement, `armadai docs` rend `unchanged` partout et `--check` sort 0 ; après un événement ajouté à l'enregistrement, `--check` sort 1, nomme la fiche, et n'écrit rien.
8. `armadai docs` refuse d'écrire un `INDEX.md` sans `generated: armadai`, et refuse de remplacer une fiche de run par une qui repose sur moins d'événements (`events`), sauf `--force` ; dans les deux cas le fichier existant reste intact.
9. Un livrable `<d>/x/2026-12-18-platform-audit.md` avec `run: plan#platform` apparaît dans l'index et dans la fiche `runs/plan__platform.md`.
10. `armadai validate` rend une erreur avec le code, le fichier et la liste des valeurs permises pour : en-tête absent, `type` inconnu, `state` inconnu (par exemple `en-cours`), `run` mal formé, nom en désaccord avec `lot` ou `date` ; et rend 0 erreur pour un lot transverse (`platform`) et pour `lots: [platform, menu]`.
11. `docs.dir` vide, absolu, sortant du projet, ou dans `.armadai/` ou `.git/` est refusé avec `invalid-docs-dir` par `validate`.
12. (Proposition à valider.) `armadai validate` rend l'avertissement `docs-writer-has-shell` pour un agent `docs: write` dont `capabilities.shell` n'est pas `deny` (absent compris), et rien pour un agent `docs: write` avec `shell: deny` ; il rend `docs-without-writer` (avertissement) si `docs` est déclaré et qu'aucun agent n'est `docs: write`.
13. `armadai journal add --kind lesson "x"` écrit l'entrée ; `journal show --kind lesson` la rend ; un journal écrit avant le lot se relit sans erreur.
14. La page de wiki (en anglais) décrit la norme, la table de codes de `project-format.md`, le schéma JSON et `CHANGELOG.md` portent les changements ; une recherche des noms de l'équipe d'origine dans le diff ne trouve rien.
15. Essai réel avec Dimitri (script `trial.sh` et `TRIAL.md` selon les règles du dépôt) : génération sur un projet jetable, `--check` rouge puis vert, un en-tête cassé refusé par `validate`.

Quinze critères : au-dessus de la dizaine que recommande la règle de la spec ; à la relecture, couper (le 5 à 9 se groupent en un seul « fiches et index », le 14 et le 15 sont de procédure) ou découper le lot.

## 6. Risques

- **R1, source des fiches locale** : les enregistrements vivent dans `.armadai/state/`, par machine et hors git, et seul Claude Code les écrit. Une fiche régénérée sur une autre machine pourrait être plus pauvre que celle commitée. Parade du lot : compteur `events` et refus de rétrécir (critère 8). Reste vrai : un run joué ailleurs n'apparaît pas ; à dire dans le wiki. Se verra à l'essai réel.
- **R2, agrégation multi-sessions** : `runs.rs` reconstruit les runs d'une session ; relier les sessions d'un même `<flow>#<lot>` est du code neuf, avec des cas limites (run interrompu, reprise, deux runs du même lot). Se verra aux tests sur un enregistrement de plusieurs sessions.
- **R3, norme stricte sur de l'existant** : `validate` en erreur (décidé) fait voir des centaines d'erreurs à une équipe qui active `docs` sur un dossier déjà plein. Parade : un dossier neuf, ou migrer avant d'activer ; à dire dans le wiki.
- **R7, `link` écrit hors des dossiers de cibles** : `team.md` vit dans le projet (`docs/team/`), pas sous `.claude/`. Il faut que `--output`, `--agents`, `unlink`, le contrôle de lien sortant et le rapport le traitent comme un fichier du projet, sans écrire dans `.armadai/` ni `.git/` (`invalid-docs-dir`). Se verra aux tests de manifeste et d'`unlink` (critère 4).
- **R8, consigne non couverte par une cible** : Codex et Copilot reçoivent un rapport `not-compiled` (hypothèse, non mesurée) ; une équipe qui s'en sert n'a pas la consigne, seulement le contrôle de `validate`. À mesurer au plan.
- **R4, validate qui lit le disque** : `validate` ne lisait que `.armadai/` ; il lira un dossier du projet. Un dossier énorme ralentit `validate` ; se verra sur un dossier de 300 fichiers.
- **R5, noms de clés** : choisir `state` contre `etat` casse les documents déjà écrits par l'équipe ; la migration est un remplacement de texte, mais elle est à annoncer.
- **R6, journal local** : le journal reste un état local ; sans la vue générée (lot suivant), la leçon n'est pas dans le dossier versionné. À dire dans le wiki pour ne pas promettre plus.

## Questions ouvertes

Décidés par Dimitri (retirés des questions) : dossier `docs/team`, génération hybride, clés en anglais, `validate` en erreur, journal limité à `lesson`, wiki en anglais.

1. Décidé par Dimitri : la consigne complète va aux agents marqués `docs: write` (clé de frontmatter calquée sur `journal: write`), le coordinateur en reçoit la version courte. Reste à valider à la relecture : les deux avertissements de `validate` (§4.8, critère 12).
2. Texte exact des nouvelles lignes du rapport et des messages : proposé au plan, validé par Dimitri.
3. Statut de la consigne pour OpenCode, Codex et Copilot : mesure au plan dans la documentation officielle de chaque format.
4. Versionnement : le dossier suit le dépôt de l'hôte, sans option (recommandé). Non posé comme question tant que Dimitri ne demande pas un mode « dépôt propre » ou « aucun ».
5. Format de l'index : Markdown, liens standard, sans `[[…]]` (recommandé) ; une option `docs.links: wiki` est possible plus tard.
6. Extension par projet (types propres, glossaire, docs hors dossier) : reportée au lot « extension » (§4.8).
7. Conservation d'une fiche de run : la fiche est écrite depuis les enregistrements locaux ; faut-il, plus tard, enregistrer les runs dans un fichier versionné plutôt que dans l'état local ? Non tranché, hors lot.
