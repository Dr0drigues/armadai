---
type: deliverable
lot: normes-docs
state: final
date: 2026-12-18
kind: spec
---

# Normes de documentation d'une équipe ArmadAI (lot `normes-docs`, lot 1 sur 2)

## 1. Intention

Une équipe qui utilise ArmadAI a produit en quelques semaines plus de 200 documents, répartis en quatre emplacements, sans index : on ne retrouve pas un document, l'état des lots n'existe que dans la conversation du coordinateur (perdu à la compaction), les noms, les en-têtes et les états sont libres. ArmadAI compile déjà l'équipe ; il doit aussi fixer la norme de ses documents : lesquels existent toujours, où, avec quel en-tête, comment ils sont contrôlés puis indexés.

Décisions de Dimitri (journal du lot, `armadai journal show --lot normes-docs`) :

- **Socle de 5 documents** : fiche de run (générée depuis les enregistrements de flows), page équipe (générée depuis `.armadai/`), index (généré), livrable d'étape (écrit par l'agent de l'étape, lié à sa fiche de run), et **un seul journal** de décisions et de leçons, qui est le `armadai journal` existant avec un genre `lesson`. Le journal des versions est hors socle (mainteneurs de packs).
- **Écriture et shell** : pas de hook PostToolUse ; `armadai validate` contrôle en-tête, nom et état de chaque doc, quel que soit son auteur. Un rédacteur sans shell reste un conseil du wiki, pas un contrôle (mesure de l'équipe d'origine : un agent scribe dédié coûte environ 78 000 jetons par écriture).
- ArmadAI n'exécute pas d'agents : la génération se fait dans une commande, jamais à l'exécution.
- graphify : entrée facultative d'une skill d'audit des docs (repli sur `rg`), jamais un graphe commité.
- Dossier `docs/team` par défaut ; clés d'en-tête **en anglais**, ArmadAI ne connaît que celles-ci et l'équipe migre ses en-têtes le jour où elle active `docs` ; `validate` en **erreur** ; journal : seulement `lesson` ; wiki en anglais ; la consigne complète d'écriture va aux agents marqués `docs: write`.
- **Génération hybride** : `link` crée le dossier, écrit la page équipe et compile la consigne ; `armadai docs` génère fiches de run et index.
- **Découpe en deux lots** (relecture par l'équipe d'origine, validée par Dimitri) : ce lot 1 = clé `docs` avec `exclude`, `validate`, page équipe et consigne par `link`, `lesson`, wiki. Le lot 2 = `armadai docs` (§4.8).
- **Exclusions dans ce lot** : `docs.exclude` (globs). L'adoption sur un dossier existant (vieux docs aux noms libres, journal Markdown sans en-tête, instantanés sans type) en dépend.

Sources d'entrée : un brief, un rapport de retour de terrain et une relecture de l'équipe d'origine, qui reste privée ; rien de son nom, de ses chemins ou de ses tickets n'entre dans ce dépôt public.

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs du lot 1**

1. Une clé opt-in `docs` dans `project.yaml` : `dir` (dossier des documents) et `exclude` (globs ignorés).
2. `armadai link`, quand `docs` est déclaré : crée le dossier, écrit `team.md`, compile la consigne d'écriture dans les agents `docs: write`.
3. `armadai validate` contrôle l'en-tête, le nom et l'état de chaque document du dossier non exclu.
4. Le genre `lesson` du journal existant.
5. Une page de wiki, en anglais, qui fixe la norme (en-tête, types, états, noms, qui écrit quoi, conseils).

**Non-objectifs (le lot 2 et plus tard, §4.8)**

- La commande `armadai docs`, les fiches de run, l'index, l'agrégation multi-sessions.
- Remplacement d'une décision (`replaces`) et vues générées du journal.
- Gabarits par type de livrable, plafond de taille, section de résumé imposée.
- Extension du socle par projet (glossaire, doc métier, types propres) ; référencement des docs hors dossier.
- Skill d'audit des docs avec graphify en entrée facultative.

**Anti-objectifs**

- Sans `docs` déclaré, `link` est identique à l'octet (fichiers, manifeste, rapport).
- `unlink` ne supprime jamais un document écrit par l'équipe, ni un dossier non vide.
- ArmadAI n'écrase jamais un fichier écrit à la main et ne touche jamais à git (ni ignore, ni commit).
- Aucune génération à l'exécution, aucun hook, aucun accès réseau.
- Aucun nom, chemin, ticket ou société d'une équipe réelle dans la spec, les fixtures ou le wiki.

## 3. Contraintes

- Règles du dépôt (skill `armadai-rules`) : clé de compilation opt-in (absente, `link` n'écrit rien) ; codes de diagnostic en kebab-case, stables, ajoutés à la table de `docs/wiki/project-format.md` ; manifeste en `version: 1`, champs optionnels seulement ; `armadai-model` reste pur (pas de système de fichiers) ; une dépendance nouvelle au lock passe par Dimitri ; rien de privé dans le dépôt public ; chaque changement visible entre dans `CHANGELOG.md`, `Unreleased`.
- Schémas JSON : `project.schema.json` gagne `docs`, le schéma d'agent gagne `docs: write` ; `schema_version` reste à 1.
- Le journal lit déjà « toute chaîne » comme genre ; seul `clap` ferme le genre en écriture : ajouter `lesson` est compatible avec les journaux existants.
- Code, noms de fichiers et messages en anglais ; page de wiki en anglais.
- `link` écrit déjà des fichiers entiers par `linker::manifest::write_files` et les inscrit au manifeste `.armadai/link-manifest.yaml` ; la page équipe suit ce chemin. Le texte des lignes nouvelles du rapport est proposé par le plan et validé par Dimitri.
- Le format natif de chaque cible se vérifie dans la documentation officielle avant d'écrire la consigne ; l'extrait est consigné au plan.

## 4. Conception

### 4.1 Ce qui existe déjà (lu au dépôt)

| Brique | État | Conséquence |
|---|---|---|
| `armadai journal add\|show` | un fichier JSONL par lot sous `.armadai/state/` du checkout principal, ou dans `sessions.journal_dir` ; genres `decision`, `state`, `note` | ajouter `lesson` ; le journal reste local, pas un document versionné |
| `lot` d'un marqueur | nom libre, 1 à 40 caractères `[A-Za-z0-9.-]`, casse significative, aucune notion de tableau de lots | les ids « transverses » sont déjà permis : aucun contrôle de lot de plus |
| Mermaid | `flow_to_mermaid`, `team_to_mermaid` (qui délègue à qui) dans `armadai-model` | la page équipe réutilise ces fonctions, sans nouveau dessin |
| `project.yaml` | `sessions.journal_dir` est la clé voisine ; `ui` et `herdr` retirés (`ignored-*`) ; aucune clé `docs` | `docs.dir` suit `journal_dir` (relatif au parent du `.armadai` résolu) |
| Agents | `journal: read\|write` en frontmatter ; avertissement `journal-without-shell` | `docs: write` suit ce modèle |
| `link` | fichiers natifs des cibles, bloc `CLAUDE.md`, `.opencode/armadai-team.md`, manifeste par fichier (`produced_by`, `outcome`, `sha256`) ; Codex et Copilot reçoivent leur ancienne sortie avec des lignes `not-compiled` | la consigne de journal suit déjà ce chemin ; voir 4.3 |

### 4.2 La clé `docs`

```yaml
docs:                       # optional; absent = nothing written, nothing checked
  dir: docs/team            # optional, default docs/team
  exclude:                  # optional: globs, relative to dir, ignored by validate
    - "journal/**"
    - "old/*.md"
```

- Opt-in : bloc absent, `link` n'écrit rien de plus (octet pour octet), `validate` ne regarde aucun document.
- `dir` : relatif au parent du `.armadai` résolu (liens suivis), comme `journal_dir`. Refus (`invalid-docs-dir`) d'un texte vide ou multi-lignes, d'un chemin absolu, d'un chemin qui sort du projet, ou qui entre dans `.armadai/` ou `.git/`.
- `exclude` : une liste de motifs `*`, `**`, `?`, relatifs à `dir`. Refus (`invalid-docs-exclude`) d'un motif vide, absolu ou contenant `..`. Un fichier qui correspond n'est pas contrôlé par `validate` (et le lot 2 l'ignorera dans l'index). `team.md` n'est jamais exclu. La mise en correspondance se fait dans le binaire ; si elle demande un paquet nouveau au lock, le plan passe par Dimitri.
- Le type et les règles du texte sont purs dans `armadai-model` ; le modèle ne lit pas le disque.
- Versionnement : le dossier est un dossier ordinaire du projet hôte, versionné tant que l'hôte ne l'ignore pas ; ArmadAI n'offre aucun mode et ne touche pas à git. Le wiki dit : **choisissez un dossier hors de l'application si les docs ne doivent pas y être versionnés** (cas réel : un projet dont le dossier est exclu de git et dont `docs/` n'est jamais commité).

### 4.3 `link`, quand `docs` est déclaré

1. Crée `<docs.dir>` s'il manque.
2. Écrit `<docs.dir>/team.md`, fichier entier, par `linker::manifest::write_files`, une fois pour le projet (indépendant des cibles). Contenu : agents (description, palier), un bloc Mermaid par flow, le graphe « qui délègue à qui », les commandes ; fonction pure du modèle, sans date, donc stable. En-tête : `type: team`, `state: final`, `generated: armadai`.
3. Compile la consigne d'écriture des docs : dossier, nom `<AAAA-MM-JJ>-<lot>-<slug>.md`, champs d'en-tête (§4.5), états permis, règle « un livrable dit son run ». Version complète dans les agents qui déclarent `docs: write` (seule valeur acceptée), version courte dans le bloc du coordinateur.

Ce que reçoit chaque cible (mesuré au plan dans la documentation officielle de chaque format, extraits au §0 du plan) :

| Cible | Consigne | Page équipe |
|---|---|---|
| Claude Code | texte dans le corps de `.claude/agents/<id>.md` des agents `docs: write` et dans le bloc `CLAUDE.md` : `compiled` | fichier commun, hors cible |
| OpenCode | même texte dans `.opencode/agents/<id>.md` (le corps est le prompt système) et `.opencode/armadai-team.md` (chargé par `instructions`) : `compiled` | idem |
| Codex | `not-compiled` (« Claude Code and OpenCode only ») ; mise en conformité de la sortie Codex suivie par #631 | idem |
| Copilot | `not-compiled` (« Claude Code and OpenCode only ») ; mise en conformité de la sortie Copilot suivie par #631 | idem |

Rapport : une ligne pour la page équipe (`docs team page`) et, par cible, une ligne `docs instruction` avec statut et raison ; texte exact proposé au plan et validé par Dimitri. Aucun élément n'est dégradé en silence.

Manifeste : `team.md` y est inscrit comme tout fichier entier, le dossier créé dans les dossiers créés ; aucun champ obligatoire nouveau. `unlink` retire `team.md` si son contenu est celui que `link` a écrit (garde par contenu existante ; un fichier modifié à la main reste) et le dossier seulement s'il est vide. Si `docs` disparaît de `project.yaml`, `team.md` devient un fichier périmé que `link` retire (`--dry-run` l'annonce). `--agents` ne touche pas à `team.md`. `link` n'écrit pas un `team.md` qu'il n'a pas écrit (ou modifié depuis), ni à travers un lien symbolique sur le chemin du dossier, sans accord : au terminal, il demande ; sans terminal, une ligne `not-compiled` dit la raison et comment accepter, le reste est compilé. Seul `--confirm-docs` vaut accord sans terminal, jamais `--force`.

```mermaid
flowchart LR
  P[".armadai/<br/>agents, flows, commandes"] -->|"armadai link"| T["team.md"]
  P -->|"armadai link"| K["consigne dans les agents docs: write"]
  K -. "guide" .-> D["livrables écrits par les agents"]
  V["armadai validate"] -. "en-tête, nom, état" .-> D
  V -.-> T
  X["docs.exclude"] -. "ignorés" .-> V
```

### 4.4 Documents et noms (lot 1)

```
<docs.dir>/
  team.md                                  written by link
  <any folder>/<date>-<lot>-<slug>.md      step deliverables, written by agents
```

- **Livrable d'étape** : écrit par l'agent. Nom `<AAAA-MM-JJ>-<lot>-<slug>.md` (`slug` en `[a-z0-9-]`, `lot` avec sa casse) qui redit l'en-tête. Les noms réservés aux fiches de run et à l'index (`runs/`, `INDEX.md`) sont ceux du lot 2 ; un dossier existant qui les utilise les exclut (`exclude`).
- Liens entre documents : Markdown standard et relatifs, jamais `[[…]]`.

### 4.5 L'en-tête commun (clés en anglais)

```yaml
---
type: deliverable        # run | team | index | deliverable   (closed)
lot: platform            # a lot id: any name `is_valid_lot` accepts (no board needed)
lots: [platform, menu]   # optional, multi-lot documents; `lot` is the main one and comes first
run: plan#platform       # `<flow>#<lot>`; optional for a deliverable
state: draft             # draft | final | obsolete   (closed)
date: 2026-12-18         # YYYY-MM-DD, required for a deliverable
kind: analysis           # optional free label of a deliverable
sources: [path or ref]   # optional
generated: armadai       # present only on generated files
---
```

- `state` : une seule liste fermée. Un livrable passe `draft` à `final` ou `obsolete` ; l'état du tableau de tâches de l'hôte n'en est pas un (il reste dans le corps).
- `run` vaut `<flow>#<lot>` ; son lot est `lot` ou l'un des `lots`.
- `type` est fermé ici, `kind` libre. `run` et `index` sont réservés aux documents du lot 2 ; un fichier écrit à la main avec ces types est accepté tel quel.
- Seules les clés anglaises sont connues : l'équipe migre ses en-têtes le jour où elle active `docs`, ou exclut ses vieux fichiers.

### 4.6 Le contrôle par `armadai validate`

La lecture du disque se fait dans le binaire ; l'analyse d'un en-tête et ses règles sont pures dans `armadai-model`. Si `docs` est absent, rien n'est contrôlé. Sinon, chaque `*.md` du dossier non exclu (sous-dossiers compris) est contrôlé. Codes proposés (noms définitifs au plan) :

| Code | Gravité | Cas |
|---|---|---|
| `invalid-docs-dir` | erreur | la clé `docs.dir` |
| `invalid-docs-exclude` | erreur | un motif de `docs.exclude` |
| `doc-missing-header` | erreur | pas d'en-tête YAML |
| `doc-unknown-type` | erreur | `type` hors de la liste ; le message donne la liste |
| `doc-bad-state` | erreur | `state` hors de la liste ; le message donne la liste |
| `doc-bad-run` | erreur | `run` n'est pas `<flow>#<lot>`, ou son lot n'est ni `lot` ni dans `lots` |
| `doc-bad-lot` | erreur | un lot que `is_valid_lot` refuse, ou `lot` absent de `lots` |
| `doc-bad-date` | erreur | `date` absente d'un livrable, ou pas `YYYY-MM-DD` |
| `doc-bad-name` | erreur | le nom d'un livrable ne redit pas la date et le lot de l'en-tête |
| `docs-without-writer` | avertissement | `docs` déclaré, aucun agent `docs: write` |

Les messages disent fichier, ligne et quoi corriger. L'auteur n'est pas contrôlé : un fichier écrit par un script l'est comme les autres. Il n'y a pas d'avertissement sur l'accès au shell d'un rédacteur (retiré sur décision de Dimitri) : la protection est `validate` à la lecture ; « sans shell » est un conseil du wiki.

### 4.7 Le journal : genre `lesson`

`armadai journal add --kind lesson "…"` écrit une entrée ; `show --kind lesson` la relit, `--help` la liste. Aucun autre changement de format : une entrée écrite avant se relit, et une entrée `lesson` lue par une version plus ancienne reste une entrée à genre libre. À vérifier au plan : si les instructions de journal que `link` compile citent la liste des genres, elles gagnent `lesson` (ligne de rapport à faire valider).

### 4.8 Le lot 2 et la suite

**Lot 2 : `armadai docs`**, déjà décidé :

| Élément | Décision |
|---|---|
| Commande | `armadai docs` écrit les fiches de run et l'index ; `--check` n'écrit rien et sort 1 si l'un serait différent ou manquant (pour la CI) ; ne réécrit pas `team.md` (c'est `link`) |
| Fiche de run | **une fiche par lot** (`runs/<lot>.md`), une section par flow, avec un **bloc libre** que l'équipe complète (MR, base, statut) et que la régénération conserve ; une fiche `runs/<lot>.md` existante et non générée (sans `generated: armadai`) voit son contenu passer dans le bloc libre conservé, à la première génération ; `type: run`, `generated: armadai`, `state` `draft` tant qu'un run est en cours ou interrompu, `final` ensuite |
| Contenu d'une section | tableau des étapes (agent, marque, `STATE:`, `REF:`, premier et dernier instant en UTC), boucles prises, liens vers les livrables dont `run:` désigne ce flow et ce lot |
| Index | regroupé **par type puis par `kind`**, pas une table à plat ; liens Markdown standard ; un index écrit à la main par l'équipe est à exclure (`exclude`) ou à remplacer, jamais écrasé en silence (marqueur `generated: armadai`) |
| Garde | compteur `events` dans l'en-tête de la fiche ; refus de remplacer une fiche par une qui repose sur moins d'événements, sauf `--force` |
| Source | les enregistrements `.armadai/state/claude/<session>.jsonl` (locaux à la machine, hors git, écrits par Claude Code seulement) ; `runs.rs` reconstruit les runs d'une session, l'agrégation de plusieurs sessions est du code neuf |
| Risques du lot 2 | fiche régénérée plus pauvre sur une autre machine ; cas limites de l'agrégation (run interrompu, reprise, deux runs du même lot) ; conservation du bloc libre |

**Plus tard**

| Lot | Contenu | Pourquoi pas maintenant |
|---|---|---|
| journal | `replaces` (décision remplacée), vue « en vigueur » bornée générée dans le dossier des docs, vue par lot | change le format du journal et demande une migration ; mérite sa spec. En attendant, un pack peut tenir à la main une vue `decisions/latest.md` |
| formalisme | résumé en tête imposé, gabarit par type, plafond de taille | décision de langue des titres et mesure de coût, sur de vrais documents |
| extension | `docs.types` propres au projet, `docs.external` (docs hors dossier listés dans l'index sans être normés) | à brancher une fois le socle utilisé |
| audit | skill d'audit des docs (graphify en entrée facultative, repli `rg`) | la norme doit d'abord exister |

## 5. Critères d'acceptation

1. Sans bloc `docs`, `armadai link` écrit les mêmes fichiers, le même manifeste et le même rapport qu'avant (comparaison octet pour octet sur un projet témoin), et `armadai validate` ne contrôle aucun document.
2. Avec `docs: {}`, `armadai link` crée `docs/team/` et y écrit `team.md`, qui contient l'id de chaque agent et un bloc Mermaid par flow ; le rapport a une ligne `docs team page` et le manifeste inscrit `team.md`.
3. Avec `docs` et un agent `docs: write`, le fichier d'agent compilé pour Claude Code contient la consigne (dossier, nom, champs d'en-tête, trois états) et le bloc `CLAUDE.md` en porte la version courte ; un agent sans `docs: write` n'a pas la version complète. Pour OpenCode, Codex et Copilot, le rapport donne une ligne `docs instruction` par cible avec statut et raison, et le fichier OpenCode contient la consigne si la ligne dit `compiled`.
4. `armadai unlink` retire `team.md` tel que `link` l'a écrit, laisse un `team.md` modifié à la main, et laisse le dossier tant qu'il contient un livrable.
5. `armadai validate` rend une erreur avec code, fichier et valeurs permises pour : en-tête absent, `type` inconnu, `state` inconnu (par exemple `etat` ou `en-cours`), `run` mal formé, nom en désaccord avec `lot` ou `date` ; 0 erreur pour un lot transverse (`platform`) et pour `lots: [platform, menu]`.
6. Un fichier sans en-tête qui correspond à un motif de `docs.exclude` n'est pas signalé ; le même fichier sans motif l'est ; un motif vide, absolu ou avec `..` est refusé avec `invalid-docs-exclude`.
7. `docs.dir` vide, absolu, sortant du projet, ou dans `.armadai/` ou `.git/` est refusé avec `invalid-docs-dir`.
8. `armadai validate` rend l'avertissement `docs-without-writer` quand `docs` est déclaré sans agent `docs: write`, et rien quand il y en a un ; il ne rend aucun avertissement lié au shell d'un rédacteur.
9. `armadai journal add --kind lesson "x"` écrit l'entrée ; `journal show --kind lesson` la rend ; un journal écrit avant le lot se relit sans erreur.
10. La page de wiki (en anglais) décrit la norme et porte la note « choisissez un dossier hors de l'application si les docs ne doivent pas y être versionnés » ; la table de codes de `project-format.md`, les schémas JSON et `CHANGELOG.md` portent les changements ; une recherche des noms de l'équipe d'origine dans le diff ne trouve rien.

Procédure (hors critères comptés) : essai réel avec Dimitri, `trial.sh` et `TRIAL.md` selon les règles du dépôt, sur un projet jetable : `link`, un en-tête cassé refusé par `validate`, un fichier exclu ignoré, `unlink`.

## 6. Risques

- **R1, dossier non versionné** : une équipe dont le dossier du projet est exclu de git ne versionne ni `team.md` ni ses livrables. ArmadAI ne touche pas à git ; parade : la note du wiki (choisir un dossier hors de l'application) ; vaut doublement pour les fiches de run du lot 2, qui dépendent déjà d'un état local.
- **R2, norme stricte sur de l'existant** : `validate` en erreur fait voir des centaines d'erreurs sur un dossier déjà plein. Parade : `docs.exclude`, et la migration des en-têtes à l'adoption ; à dire dans le wiki. Se verra à l'essai réel sur un dossier existant.
- **R3, `validate` lit le disque** : il ne lisait que `.armadai/` ; il lira un dossier du projet. Un dossier de centaines de fichiers le ralentit ; se verra sur un dossier de 300 fichiers.
- **R4, `link` écrit hors des dossiers de cibles** : `team.md` vit dans le projet, pas sous `.claude/`. `--output`, `--agents`, `unlink`, le contrôle de lien sortant et le rapport doivent le traiter comme un fichier du projet, sans écrire dans `.armadai/` ni `.git/`. Se verra aux tests de manifeste et d'`unlink` (critères 2 et 4).
- **R5, consigne non couverte par une cible** : Codex et Copilot reçoivent `not-compiled` (hypothèse, non mesurée) ; une équipe qui s'en sert n'a pas la consigne, seulement le contrôle de `validate`. À mesurer au plan.
- **R6, noms de clés** : seules les clés anglaises sont connues ; une équipe qui avait des clés françaises migre ou exclut. La migration est un remplacement de texte, à annoncer au wiki.
- **R7, journal local** : le journal reste un état local ; sans la vue du lot « journal », la leçon n'est pas dans le dossier versionné. À dire dans le wiki.
- **R8, motifs d'exclusion** : la syntaxe des globs et son implémentation (paquet existant ou nouveau) peuvent diverger de celle que l'équipe attend. Se verra aux tests de motifs (`*`, `**`, `?`, un dossier, un fichier).

## Questions ouvertes

Décidées par Dimitri (retirées) : dossier `docs/team`, génération hybride, clés en anglais avec migration à l'adoption, `validate` en erreur, journal limité à `lesson`, wiki en anglais, consigne aux agents `docs: write`, `exclude` dans ce lot, avertissement de shell retiré, une fiche par lot avec bloc libre, découpe en deux lots.

1. Texte exact des nouvelles lignes du rapport et des messages : proposé au plan, validé par Dimitri.
2. Statut de la consigne pour OpenCode, Codex et Copilot : mesure au plan dans la documentation officielle de chaque format.
3. Syntaxe des globs de `docs.exclude` : `*`, `**`, `?` proposés ; un paquet nouveau au lock passe par Dimitri.
4. Format de l'index et versionnement : liens Markdown standard sans `[[…]]`, dossier ordinaire de l'hôte sans mode (recommandé) ; une option `docs.links: wiki` est possible plus tard.
5. Où garder les enregistrements des runs (lot 2) : un fichier versionné plutôt que l'état local ? Non tranché.
