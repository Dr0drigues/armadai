---
type: deliverable
lot: herdr-mod
state: obsolete
date: 2026-12-07
kind: plan
---

# Plan du lot herdr-mod (2026-12-07)

Spec : `docs/superpowers/specs/2026-12-07-lot-herdr-mod-design.md` (commit c1395f2). Cadre : établi par `framer` le 2026-12-07 (hors dépôt). Ses réponses de Dimitri (section 6) et sa correction de la spec (section 7) sont reprises ici. Journal : `armadai journal show --lot herdr-mod`.

Deux dépôts :
- **armadai**, branche `feat/herdr-mod`, une PR : **A1** ;
- **herdr-armadai** (`Dr0drigues/herdr-armadai`, public, MIT, vide), quatre PR : **M1** (le cœur), **M2** (les transcripts), **M3** (la couche ArmadAI), **M4** (le thème pirate, ajouté le 2026-12-07 après M2).

Ordre : A1, puis M1, M2, M3, M4. M3 a besoin du contrat d'A1. M1 répond au besoin de départ. M4 habille ce que M1 à M3 affichent ; le tag `v0.1.0` se pose après la fusion de M4 (spec §1 et §4.6).

**État (2026-12-08, essai de M4.4 joué, M4.5 construite).**
- **Essai de M4** (Dimitri, 2026-12-08, sur `e7b15a0`) : six points en échec (pavillon trop grand, coffre illisible, ligne `working` mal alignée, CPU à 19,6 % pour 15 %, noms d'agents remplacés par l'adresse du terminal, mouvement non jugeable). Validation rejetée, retour au plan.
- **M4.4** (section 5, après « Fin de M4 ») : cinq tâches de correction, M4.4a à M4.4e, et l'essai de M4.4 (moins de 10 minutes). **À refaire** : M4.4a (nouveau), M4.4b (reprend 6 des 32 images de M4.2b), M4.4c (reprend la voie de M4.3 et retire `port.svg`), M4.4d (nouveau), M4.4e (reprend `shipBox` de M4.3). M4.2a, et le reste de M4.2b et de M4.3, ne sont pas à refaire.
- **Q20 répondue (2026-12-08)** : (a), seuls les navires actifs s'animent.
- **Essai de M4.4** (Dimitri, 2026-12-08, sur `d576206`) : 104 OK, 5 écarts ; corrigés par **M4.5** (section 5, après l'essai de M4.4).
- **Prochaines étapes** : M4.5 (revue `guardian`), revue de branche, validator, essai court de M4.5.

**État antérieur (2026-12-08, M4 construite).**
- **M4.2a, M4.2b et M4.3** : faites, sur la branche `feature/m4-theme` de herdr-armadai, tête `e7b15a0`, 189 tests, commit de test qui fixe les titres des images compris (M4.3, table des tests). La revue de branche a rejeté le plan seul (le code est bon) : corrigé ici.
- **Prochaines étapes** : nouvelle revue de branche, validator, puis l'essai de M4 (fin de M4.3).

**État antérieur (2026-12-08, M4.1 mesurée).**
- **M3** : fusionnée (herdr-armadai PR #3, squash `2e46ce5`, essai de Dimitri 52 OK, 0 DIFFERENT ; journal, 2026-12-08 09:15).
- **M4.1** : jouée par Dimitri le 2026-12-08 (Herdr 0.1.20), en deux passes (la seconde en `--cpu-only` après un redémarrage de Herdr). Résultats en §8.4 ; décisions Q15 et Q16 en §9. Ce qu'elles changent : M4.2a (vérificateur maison), M4.2b (deux images de même silhouette), M4.3 (boîte relative du navire, mode par `settings()?.dark`), essai de M4 (points 4 et 8). Le journal du lot a été relu pour cette mise à jour (15 dernières entrées, par Explore).
- **Prochaine étape** (alors) : M4.2a, sur une branche `feature/m4-theme` tirée de `master` de herdr-armadai (M3 y est fusionnée).

**État (2026-12-07, M4 ajouté).**
- **M1** et **M2** : fusionnées.
- **M3** (`feature/m3-armadai`, tête `d69499d`) : M3.1 et M3.2 construites. Les sections M3.1 et M3.2 ci-dessous décrivent le code de `90c8173`, relu le 2026-12-08, plus `d69499d` (vérification du contrat fichier par fichier). La revue de branche a rejeté le plan (il ne décrivait pas ce code) : corrigé ici. Prochaines étapes : nouvelle revue de branche, validator, puis l'essai de M3 (liste à la fin de M3.2).
- **M4** : planifiée en section 5, tâches M4.1 à M4.3. M4.1 (mesure) peut se jouer avant la fusion de M3 ; les commits de M4 partent d'une branche tirée de `master` après la fusion de M3.
- Le journal du lot n'a pas été relu par l'architecte pour cette mise à jour (aucun outil de commande) : les décisions de M4 viennent du brief de lead, daté du 2026-12-07, et sont en §9, Q12.

Les textes visibles nouveaux sont marqués **[texte validé]**. Dimitri les a validés le 2026-12-07 ; ses réponses sont en section 9, « Décisions ». Si une mesure d'A1.1 impose de changer un texte, il revient à Dimitri avant d'entrer dans un golden.

**État (2026-12-07, 14:46).**
- **M1** : publiée. herdr-armadai PR #1 fusionnée (`fc77a17`), `master` protégé. Le plan aligné sur M1 a été fusionné dans armadai (PR #613). Les lignes « M1 » ci-dessous sont l'état de 13:15, gardé pour mémoire.
- **M2** (`feature/m2-transcripts`, tête `b4a7d09`, plan à `6373813` et suivants) :
  - M2.1 : construite (`4a0f4c8`), rejetée par guardian, corrigée (`504bb95`), puis approuvée ;
  - M2.2 : construite (`1b38a1b`), puis complétée par `5381435` :
    - `isClaude` et `pruneClaude` ;
    - le drapeau `reading` ;
    - la phrase `CLAUDE_CONFIG_DIR` du README ;
    - la ligne Metrics du CHANGELOG ;
  - la revue de branche est **rejetée** sur deux points :
    - (1) le test de non-fuite a un trou par la `version` : corrigé en `7705850` puis `b4a7d09` (canaux `version`, par la question et par la réponse, et coût couverts par `with-content.jsonl`, mutations rouges), avec la levée du drapeau `reading` si `cx.spawn` lève ;
    - (2) le plan ne décrivait pas `5381435`, et la section de l'essai contredisait « Tes agents réels » : corrigé ici (M2.2, l'essai de M2, §9 Q4 et Q11) ;
  - prochaines étapes : nouvelle revue de branche, validator, puis l'essai de M2 (fin de M2.2).

**État antérieur (2026-12-07, 13:15).**
- **A1** : fusionnée (PR #611, validée sur `abaade8`, essai de Dimitri 6/6).
- **herdr-armadai** :
  - amorce faite : `master` réécrit avec l'identité d'auteur d'armadai, à `18697dc` ;
  - `.gitignore` validé avec `/trial*/`.
- **M1** (`feature/m1-core`) :
  - M1.1 à M1.3 sont approuvées par guardian, avec leurs suites (tête `58edcd5`) ;
  - la revue de branche par reviewer est **rejetée** :
    - (1) le test de contenu accepte encore `exec` alors que le README dit « only `hc` » : `exec` doit être fermé en M1 ;
    - (2) `main.js` écrit `ArmadaiView` et `armadai-root` hors d'`armadai-name.js` : `/armadai/i` doit être refusé dans `main.js`, sauf dans l'import de `MOD_NAME` ;
    - (3) le plan ne décrit plus le code : corrigé ici (§3.1, §5.1, M1.1 à M1.3, §9 Q4, et la question « `"-c"` » avant M2) ;
    - (4) les libellés de durée sont validés (§9 Q4).
  - Correctifs (1) et (2) : faits en un commit (`ae3df32`), revue de branche approuvée.
- **Prochaine étape** :
  - nouvelle revue de M1 par reviewer, puis validator ;
  - puis l'essai de M1 (liste de ce qu'il doit observer à la fin de M1.3).
- **Règle du lot**, posée par Dimitri : « avant de commit/push, on fera une passe sur .gitignore ». Les deux `.gitignore` ont été relus par Dimitri.

---

## 0. Corrections de la spec

| Spec | Correction | Source |
|---|---|---|
| §4.3 « `exec("armadai", ["--version"])` une fois, résultat gardé » | `armadai --version` n'est appelé qu'après la détection d'un premier projet (un `.armadai/project.yaml` lisible), avec `cwd` = la racine de ce projet, une fois par démarrage du mod. Avant cette détection, aucun appel. | Dimitri, 2026-12-07 (cadre §6.1 et §7) ; règle (b) d'`armadai-rules` |
| Critère 7 « le faux `armadai` n'est appelé qu'avec `flow status --json` » | Il est appelé avec `--version` (une fois, après la première détection, `cwd` = la racine) puis avec `flow status --json` (`cwd` = la racine, une fois par cycle). Aucun autre appel. | idem |
| §3, champs de `mod.json` : « `title` » | AGENTS.md n'a pas de clé `title` au premier niveau de `mod.json`. `title` n'existe que dans une entrée `palette` (l. 1130). Le mod n'en met pas. | extrait 2.2 |
| §4.1 « `hc get --json` `created_ms` », §4.2 « champ `foreground` » | Ni AGENTS.md ni `herdr.d.ts` ne documentent `hc get`, `created_ms` ni `foreground`. On les mesure en A1.1. S'ils sont absents, on prend le repli de la section 6. | extraits 2.4 et 2.6 |
| §4.7 test de contenu | Ajout : aucun `exec`, `hc` ni écriture tant que `checking()` est vrai. `init()` tourne pour de vrai pendant `herdr-app check` (extrait 2.3). | extrait 2.3 |
| §4.5 « fixture copiée avec la version d'armadai en en-tête » | Un document JSON n'a pas d'en-tête. La provenance et la licence de la fixture sont portées par `contract.json` (clé `files`). La fixture reste un document réel de `flow status --json`, inchangé. | Dimitri, 2026-12-07, Q10 « contracts/herdr-armadai/ (Recommandé) » |
| Branche du clone `herdr-armadai` | Le clone local est sur une branche `main` sans commit. Le tronc sera `master` (cadre §6.6). | mesure Explore du 2026-12-07 |
| §4.6, plan M3.2 et §9 Q11 : « tag à la fusion de M3 » | Le tag `v0.1.0` se pose après la fusion de M4. M3.2 et Q11 sont corrigés ici. | Dimitri, 2026-12-07 (« Après, avant la 0.1.0 ») |
| §4.8 « qui les dessine : question ouverte » (M4.2) | Décidé : un constructeur dessine, Dimitri valide chaque image à l'essai. Le dessin est 100 % original (brief de l'artiste en M4.2b). | Dimitri, 2026-12-07 |
| §4.8 « sous-dossier ou préfixe de nom, tranché en M4.1 » | Décidé : un sous-dossier par mode, `light/` et `dark/`. M4.1 mesure seulement que Herdr les lit ; s'il ne les lit pas, retour à Dimitri. **Mesuré le 2026-12-08 : lus tous les deux, `herdr-app check` rend 0 avec eux (§8.4, C).** | Dimitri, 2026-12-07 |
| §3 et §6 « comment lire le mode clair ou sombre » ; cadre §2 (lecture hors du dossier) | AGENTS.md l. 1411 documente `settings()` « with `dark`: the appearance now » (extrait 2.8) : c'est une donnée de l'API, pas un fichier. Aucune lecture hors du dossier du mod n'est ajoutée, le README ne change pas sur ce point. M4.1 mesure la valeur et le re-rendu au changement de mode. **Mesuré le 2026-12-08 : `settings().dark` vaut `false` puis `true` quand macOS passe en sombre, et `themes()` dit la même chose ; le re-rendu sans réouverture n'est pas mesuré (§8.4, F), il se revoit à l'essai de M4 (critère 16).** | lecture du 2026-12-07 par l'architecte, extrait 2.8 ; mesure M4.1 |
| §4.8 « plus il travaille longtemps, plus il est loin du port » | La position du navire ne change qu'à un redessin du panneau : à chaque changement des données vives de Herdr ou au `cx.notify()` des minuteries de données (3 s). Elle n'avance pas en continu. Le déplacement est une fonction pure `drift(inStateMs)`, bornée. | cadre M4 §2 |
| §4.8 « jauge ronde » du contexte | Le non-objectif « pas de pourcentage de remplissage du contexte » tient : la jauge ne se remplit pas d'une fraction inventée. Forme retenue : question Q13 pour Dimitri. | spec §2, non-objectifs |
| Critère 13 « quatre jeux de silhouettes différents » | Un test sur des fichiers ne voit pas une forme. Il prouve que les contenus diffèrent (empreintes sha256 distinctes deux à deux, par mode). La forme se juge à l'essai (critère 14). | cadre M4 §2 |
| Critère 17 « capture en niveaux de gris que le script produit » | Pas de capture : Dimitri juge à l'œil, à l'essai, en passant son écran en niveaux de gris (réglage d'accessibilité de macOS) ou en regardant la première image fixe. | Dimitri, 2026-12-07 |
| Critère 18 « borne proposée à fixer à la mesure M4.1 » ; « ne consomme pas notablement plus que sans animation » | **Borne fixée le 2026-12-08** : avec 10 agents, l'animation native coûte au plus **15 % d'un cœur** au processus Herdr, panneau visible ; Herdr réduit, le coût retombe **près de zéro : 1 % d'un cœur au plus** (Q18 ; 0,5 % mesuré). La mesure M4.1 donne 13,6 % visible pour 10 lignes, contre 0,9 % pour des images fixes : l'animation coûte donc « notablement plus » qu'une liste, et c'est accepté. **La spec est à aligner par `analyst`** (critère 18 et l'anti-objectif « ne doit pas alourdir le panneau au point de coûter plus qu'une liste », §2). | Dimitri, 2026-12-08, Q16 (« Fluide, limite 15 % (Recommandé) ») ; mesure §8.4 |
| Critère 19 « liste fixée au plan » | La liste est en M4.2a. Le README ne peut donc pas citer le mod de référence : c'est voulu (rien n'en est repris). | cadre M4 §2 ; Dimitri valide la liste à la relecture du plan |
| Critère 20 « exactement les 13 textes » | `labels.js` porte d'autres textes (`—`, `no session found in ~/.claude`, `unknown format (…)`, ligne de limite, `Close`) qui restent inchangés. Le test compare en entier les 13 valeurs thématisées et leur emplacement ; il ne prétend pas que `labels.js` n'a que celles-là. | cadre M4 §2 |
| §6 « réglage de mouvement réduit (aucun trouvé) » | Pas de réglage en 0.1.0 ; le README dit la limite (texte en Q12). Un réglage viendra après 0.1.0. | Dimitri, 2026-12-07 |

---

## 1. Contraintes globales (toutes les tâches)

Chaque spécialiste charge `armadai-rules` avant de commencer. Ce qui suit ne la recopie pas : cela précise ce qu'elle exige pour ce lot.

1. **Mesure, pas raisonnement.** Chaque test ajouté ou changé a sa mutation nommée dans sa tâche. On la joue, on constate le rouge, on restaure, puis on reporte la sortie vue.
   - Côté Rust : on restaure avec une mtime neuve (`touch`), et on lance `cargo build` avant tout essai au binaire.
   - Côté JS : `node --test` n'a pas de cache, donc la règle de mtime ne s'applique pas. Une mutation se restaure par `git checkout -- <fichier>`, jamais par `git stash`.
2. **Barrière armadai** (A1) : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`. On utilise un `CARGO_TARGET_DIR` privé au worktree. On lit le code retour de chaque commande, sans aucun tube.
3. **Barrière herdr-armadai** (M1 à M3), à lancer à la racine du clone : `mise exec -- npm ci`, `mise exec -- npx biome ci .`, `mise exec -- node --test`. Même règle de code retour. `herdr-app check` ne se lance qu'en local, par le validator (sauf A1.1). La CI n'a pas Herdr.
4. **Outils tiers dans les tests.**
   - armadai : faux `hc` et faux `herdr-app` en tête de `PATH`, qui journalisent leurs appels. Les tests existants `link_never_calls_herdr_tools` et `herdr_cli.rs` servent de modèle.
   - herdr-armadai : aucun test ne lance un processus. `host.js` est le seul module qui importe `herdr`. Tous les autres modules reçoivent leurs effets en paramètre (`exec`, `hc`, `readTextFile`, `now`). Les tests leur passent de **faux `hc`** et de **faux `armadai`** : des fonctions qui journalisent `{cmd, args, cwd}` et rendent une sortie fixée. « Hors projet : aucun appel » se vérifie sur ce journal.
   - L'essai réel (validator) utilise un vrai faux exécutable `armadai` journalisé dans le `PATH`.
5. **Temps.**
   - Aucun test JS ne lit l'horloge : `now` est injecté.
   - Une borne réelle (essai) se fixe par rapport au seuil du défaut (critères 4, 5, 8 : 10 s, 2 s), et sa stabilité se vérifie sur 5 passes.
6. **Lecture seule de Herdr.**
   - Rien n'est écrit dans `~/.config/herdr-app` ni dans `~/.local/share/herdr-core`.
   - Seule exception : `~/.config/herdr-app/mods/trial-armadai/`, par chemin exact, par `trial.sh`, retiré par `trash` à la fin. Le script compare la liste de `mods/` avant et après.
   - Les éléments de Herdr créés s'appellent tous `trial-*`. Leur liste est imprimée avant le premier.
   - Chaque essai réel est un `trial.sh` accompagné d'un `TRIAL.md`, en anglais (code, messages, sorties). Le script imprime `OK` ou `DIFFERENT` par bloc, `OBSERVED:` pour un bloc qui ne fait que relever, puis un résumé à coller. Lead résume à Dimitri en français.
   - Source : règle d'`armadai-rules`, Dimitri, 2026-12-07 (« Passer en anglais (Recommandé) »). Elle vaut pour les essais à venir. Les mesures d'A1.1 (§4, §8.1 à §8.3) ont été jouées avant elle et gardent leurs noms `essai-*`.
7. **Rien de privé** dans les deux dépôts publics : aucun chemin de machine, aucun nom de projet réel, aucun texte de conversation dans les fixtures. Les fixtures de transcripts portent les clés réelles, des valeurs inventées et aucun texte.
8. **Licences.** Le mod ne copie aucun code d'armadai. Seuls `contract.json` et `flow-status.example.json` traversent d'un dépôt à l'autre (spec §4.5).
9. **Commits.** Conventional Commits, un seul type par sujet, en anglais. Aucun `Co-Authored-By`.
   - **Passe `.gitignore` avant commit et push** (Dimitri, 2026-12-07 : « avant de commit/push, on fera une passe sur .gitignore ») :
     - armadai : aucun push de `feat/herdr-mod` avant la tâche A1.4 ;
     - herdr-armadai : aucun commit avant que Dimitri ait relu le `.gitignore` de §5.0.
   - armadai : lead commite, pas pendant qu'un agent construit dans le même worktree.
   - herdr-armadai : même règle, une branche `feature/*` par PR, squash sur `master`.
10. **Domaines de herdr-armadai.** Répartition décidée par Dimitri (Q6, « adapter + cli (Recommandé) ») :
    - `adapter-specialist` prend tout ce qui lit un format tiers : API Herdr, transcripts de Claude Code, contrat d'armadai. Cela couvre `host.js`, les modules de données, le test de contenu et les tests de contrat.
    - `cli-specialist` prend ce que l'utilisateur voit et manipule : la vue (`main.js`, `mod.json`), les libellés, le README, le CHANGELOG et l'outillage du dépôt.
    - Raison : `adapter-specialist` a pour consigne de vérifier chaque format natif dans la documentation officielle. Ici, cette documentation est `herdr.d.ts`.

---

## 2. Extraits de la documentation officielle (Herdr.app)

Ils ont été lus le **2026-12-07**, en lecture seule, par un agent Explore. Il s'agit des copies locales écrites par l'app à chaque démarrage. La version de l'app, `0.1.20`, vient de `update-notes.json` (`"last_run": "0.1.20"`) : AGENTS.md ne porte aucune ligne de version.

Les fichiers lus :

| Fichier | Modifié le | Taille | Lignes |
|---|---|---|---|
| `~/.config/herdr-app/AGENTS.md` | 2026-12-04 09:07:54 | 94 383 octets | 1511 |
| `~/.config/herdr-app/herdr.d.ts` | 2026-12-04 08:35:54 | 31 003 octets | 560 |
| `~/.config/herdr-app/gpui-kit.d.ts` | 2026-11-25 | 797 752 octets | non compté |

Les extraits sont recopiés mot pour mot. Les agents suivants les vérifient ici et ne relisent pas les pages. Un passage manquant se consigne à la suite, avec sa date.

### 2.1 Confiance, mods tiers, interdits
AGENTS.md l. 1488-1490 :
> Mods are trusted code: commands and network access (including `fetch`) are unrestricted.
> Other built-ins: `localStorage` (shared by mod and props), `console.log`, `fetch`,
> `import * as fs from "fs/promises"` (read in home, write under `~/.config/herdr-app`).

AGENTS.md l. 668-670 :
> 1. Read the recipe and every file before writing anything. Before adding,
>    tell the person if a mod reaches the network, runs programs (`exec`,
>    `hc`) or reads files outside its own folder.

AGENTS.md l. 39-41 :
> You can't: use HTML, CSS, a web view, Node APIs or `setTimeout`; draw
> outside your block except through overlays; change how a terminal itself
> draws text; read or change other mods' code at run time.

### 2.2 Structure d'un mod, dock, rechargement
AGENTS.md l. 1116-1120 :
> ```
> ~/.config/herdr-app/mods/<name>/
>   main.js       the mod's view, if it has one
>   link.js       the terminal link handler, if it has one
>   mod.json      where it first appears: { "place": "right" | "left" | "top" | "bottom" | "none", "size": 320 }
>   *.js, *.svg   more modules ("./ui.js"), its own icons
> ```

AGENTS.md l. 1138-1151 :
> - The first time Herdr sees a folder, it docks one copy per `mod.json` into
>   the shown layout (`"none"`: only where a layout or another mod puts it).
>   After that, the layouts decide. Saving any file reloads every copy in place
>   (not files the app writes: `jsconfig.json`, `.d.ts`, hidden ones,
>   `node_modules`). The old build's tasks and timers stop: a loop ends at its
>   next `cx` use. A broken save keeps the old version running and shows in
>   `herdr-app status`; its top-level code has already run, so keep side effects
>   on `globalThis` out of the module's top level.
> - A copy starts the first time it shows, then stays alive while its block is in
>   the layout, shown or not (a hidden column, the other child of a stack, a pane
>   in another tab or behind a zoom): switching back finds it as it was. Its
>   timers keep running while hidden, so poll gently. […]

AGENTS.md l. 1129-1133 (palette) :
> - `"palette"` in `mod.json` adds entries each time the command palette opens.
>   For example, `"palette": [{ "title": "TUI sessions", "command": "mod.open", "args": { "name": "tui-sessions" }, "words": "agents" }]`.
>   […] Use `mod.open {name}` to open a mod as an overlay, […]

### 2.3 Vérification
AGENTS.md l. 58-62 :
> - `herdr-app check <mod folder>` loads a mod once and checks its initial
>   description and eager native elements, including virtual lists and motion.
>   It does not lay out the mod or run deferred rows, nested renders, or later
>   async states. Never call a mod done without a passing check; also try it
>   in the app.

AGENTS.md l. 1221-1224 :
> `init()` runs for real during a check. Import `checking` from `"herdr"` and
> use `if (checking()) return;` before starting helpers or writing files.
> `checking()` is true throughout a check and false in a live window.
> `exec`, `hc` and `writeTextFile` still run during checks and warn when called.

### 2.4 exec, hc, fichiers
herdr.d.ts l. 4-17 :
> ```ts
> export interface ExecResult {
>   code: number;
>   stdout: string;
>   stderr: string;
> }
>
> /** Runs a program with the user's real environment (HOME, PATH, auth). 8 MiB output.
>  *  `timeout`: milliseconds, defaults to 30,000, capped at 600,000 (10 minutes).
>  *  `on`: on that machine (a space's `machine`) through herdr-core, its home by default.
>  *  Rejects when it can't start (not installed, no such folder, the machine is unreachable). */
> export function exec(command: string, args?: string[], options?: { cwd?: string; on?: string | null; timeout?: number }): Promise<ExecResult>;
>
> /** Runs `hc` (herdr-core) with the given arguments. Add "--json" for machine output. */
> export function hc(args: string[]): Promise<ExecResult>;
> ```

herdr.d.ts l. 27-29 :
> ```ts
> /** Reads UTF-8 text (up to 1 MiB), or null if absent. Runs off the UI thread.
>  *  `on`: from that machine (a space's `machine`). */
> export function readTextFile(path: string, options?: { on?: string | null }): Promise<string | null>;
> ```

AGENTS.md l. 1459-1462 et 1470-1474 :
> - Files: `readTextFile(path, { on })` (here, or on that machine),
>   `writeTextFile(path, text, expected)` (here only), and
>   `watchFolder(dir)` (here only; poll a remote space's folder): resolves with the changed paths the next time anything
>   under `dir` changes. […]
>   The returned promise also has `cancel()`: keep it and cancel when you stop
>   showing the folder. […]
>   `cx.spawn(async (cx) => { for (;;) { await watchFolder(dir); this.reload(); cx.notify(); } })`.

AGENTS.md l. 1468 :
> At most 64 folders can have pending watches at once; further folders reject.

### 2.5 Données vives et re-rendu
AGENTS.md l. 1264-1267 :
> - `main.js` default-exports a class extending `View`. `init(props, cx)` runs
>   once; `render(cx)` describes the UI and runs again after `cx.notify()` and
>   whenever Herdr's live data changes (spaces, agents, terminals, focus,
>   theme, shared state). Don't poll those.

herdr.d.ts l. 166-210 (extrait) :
> ```ts
> export interface Program {
>   /** The table's key, e.g. "claude", "nvim", "shell", "program" (not listed), "agent". */
>   key: string;
>   […]
>   shell: boolean;
>   agent: boolean;
> }
>
> export interface AgentInfo {
>   address: string;
>   pane: string;
>   […]
>   status: Status;
>   /** Epoch milliseconds when the agent's reported state last changed.
>    *  Looking at a done agent leaves this alone. Null if the core omits the initial
>    *  time (as with older cores for remote agents). */
>   since: number | null;
>   /** What the agent reported (OSC 7501 `app`), e.g. "claude-code", "pi", "codex". */
>   app: string | null;
>   program: Program;
>   /** The terminal's title. */
>   title: string;
>   […]
> }
>
> /** Terminals whose program reports a status (agents), in space, tab, pane order. Live. */
> export function agents(): AgentInfo[];
> ```

herdr.d.ts l. 263-270 :
> ```ts
> /** Every core terminal as `hc ls --json` describes it (address, argv, name, template, parent,
>  *  labels, state, ...), with `status` as a plain word, the agent's report in `report`, and
>  *  `program` (see Program). […] Live. */
> export function terminals(): (Record<string, any> & TerminalSelectionState)[];
> ```

herdr.d.ts l. 235-237 (`PaneInfo`) :
> ```ts
>   /** Its live folder, and the git branch there. */
>   cwd: string | null;
>   branch: string | null;
> ```

AGENTS.md l. 160-169 :
> - **Agents** are terminals whose program reports a status (OSC 7501):
>   `working`, `blocked`, `idle`, or `done` […]
> - **Sub-agents** are terminals an agent started with `hc run`: the core
>   records the starter as `parent` (see `terminals()`). […] They belong to their
>   parent's tab without a pane; the default sidebar shows them,
>   `terminal.peek` opens one, `terminal.keep` gives one a pane.

AGENTS.md l. 146-149 :
> - Every terminal is a core terminal. Herdr labels the ones it starts with
>   `herdr.space=<id>` and `herdr.tab=<id>`. **A terminal with those
>   labels shows up there**, even one you start yourself:
>   `hc run --keep --label herdr.space=<id> --label herdr.tab=<id> -- claude`.

### 2.6 hc
AGENTS.md l. 1499-1500 :
> - `hc ls --json`, `hc read t3 --lines 50`, `hc run --json --cwd <dir> --label k=v -- <cmd>`,
>   `hc label t3 k=v`, `hc send t3 "text"`, `hc wait t3`. `hc --help` for all.

`hc get`, `created_ms` et `foreground` n'apparaissent dans aucun des trois fichiers (recherche du 2026-12-07). `hc run --bg` est utilisé par `armadai herdr open-team` (`crates/armadai/src/cli/herdr.rs`) mais n'est pas documenté dans AGENTS.md.

### 2.7 Fenêtres, overlays, minuteries
herdr.d.ts l. 445-447 (`OverlaySpec.layout`) :
> ```ts
>   /** Blocks as in layouts/*.json (`{ terminal: "t7" }` blocks too), instead of `mod`. Its mods get
>    *  `props().overlay`. Esc goes to its terminals (agents use it), so give it a way to close.
>    *  Closes itself when its terminal ends. */
> ```

AGENTS.md l. 1441-1443 :
> A window can hold a layout, terminals too: a terminal keeps its presses
> (selecting text), so give it a mod block to drag by, a title bar:
> `openOverlay({ kind: "window", key: "t7", width: 600, height: 400, layout: { type: "column", children: [{ type: "block", size: { px: 28 }, content: { mod: "my-titlebar" } }, { type: "block", content: { terminal: "t7" } }] } })`.

AGENTS.md l. 1301-1305 :
> Timers are for data (a clock, a fetch), and only as often
> as what they show changes. Mod timers keep running while the window is
> hidden. To pause a stream or poll, check `window()?.visible` in the timer
> and stop when it turns false. Read it in `render` and restart when true.
> `window()` is null when there is no window (`herdr-app check`), so use `?.`.

gpui-kit.d.ts l. 20669-20673 :
> ```ts
>     /**
>      * Calls `handler(cx)` every `ms`. The interval is measured from the end of
>      * one call, so a slow handler delays the next tick instead of stacking.
>      */
>     every(ms: number, handler: (cx: AsyncContext) => void, opts?: import("gpui-shell").TaskOptions): Task;
> ```

Les lignes 940 à 1059 d'AGENTS.md (non lues par la spec) traitent des clés de `settings.json`. Elles ne disent rien de `hc run`, des étiquettes, de `terminals()` ni de `foreground`. La seule mention d'un lien symbolique (l. 1021-1023) concerne `~/.local/bin/herdr-app`, pas `mods/`.

### 2.8 Images, animation, mode clair ou sombre (M4)
Lus le **2026-12-07** par l'architecte (outil de lecture, sans écriture), dans les mêmes copies locales (herdr-app 0.1.20). Recopiés mot pour mot.

AGENTS.md l. 1152-1155 :
> - Images and SVGs are referenced from `~/.config/herdr-app`:
>   `image("mods/<name>/logo.svg")` (full color), `svg("mods/<name>/icon.svg")`
>   (tinted with the text color). Saving an asset under `mods/` updates every
>   mod showing it, including images that were missing or invalid on first load.

gpui-kit.d.ts l. 20321-20338 :
> ```ts
>   /**
>    * A vector image from the application's own directory.
>    *
>    * The path resolves against the application root […] not against the file that asked for it, the way a web
>    * application's public directory works. It inherits the surrounding text
>    * color unless it sets its own.
>    */
>   export function svg(path: string): NativeElement;
>
>   /**
>    * A full-color image from the application's own directory.
>    *
>    * Unlike `svg`, this preserves the source image's colors instead of using it
>    * as a theme-tinted icon mask. SVG, PNG, JPEG and other GPUI image formats
>    * are supported by the host image loader.
>    */
>   export function image(path: string): NativeElement;
> ```

AGENTS.md l. 1292-1306 :
> - Use `theme()` colors so the mod follows the user's theme.
> - **Animate natively, never with a timer.** Every redraw of a mod redraws
>   the whole window, so `cx.timer.every(90, () => cx.notify())` for a
>   spinner costs real battery. Use `.frames(["⠋", "⠙", …], 90)` (shows
>   each string in turn as the element's text), `svg(arc).spin(900)` (turns
>   an icon once every 900 ms: a ring spinner, e.g.
>   `mods/workspace-chrome/spinner.svg`), or `.loop("opacity", { from:
>   0.4, to: 1, period: 1200 })` (also width, height, left, top), and
>   `.transition(...)` for changes: they run without your script and stop
>   when not shown. Timers are for data (a clock, a fetch), and only as often
>   as what they show changes. Mod timers keep running while the window is
>   hidden. To pause a stream or poll, check `window()?.visible` in the timer
>   and stop when it turns false. Read it in `render` and restart when true.
>   `window()` is null when there is no window (`herdr-app check`), so use `?.`.
>   See `herdr.d.ts` for what each platform reports.

AGENTS.md l. 1405-1412 (extrait) :
> `theme()` (every color by
>   name: background (the terminals', cards), canvas (behind cards), chrome
>   (sidebars, bars), surface, popover, raised, hover, selected, border,
>   input (a stronger border), foreground, muted, dim, accent,
>   accent_foreground, solid and solid_foreground (a primary button),
>   selection, working, blocked, done, idle, unknown, ansi0..15; light and
>   dark themes name the same ones), `settings()` (with `dark`: the
>   appearance now), […]

herdr.d.ts l. 370-379 :
> ```ts
> /** Every theme color by name: background (the terminals'), surface, canvas (behind cards),
>  *  chrome (sidebars and bars), popover, raised, hover, selected, border, input, foreground,
>  *  muted, dim, accent, accent_foreground, solid and solid_foreground (a primary button: ink on
>  *  paper, paper on ink), selection, working, blocked, done, idle, unknown, ansi0..ansi15.
>  *  Light and dark themes name the same colors, so a mod that uses them follows both. */
> export function theme(): Record<string, string>;
>
> /** Every theme `app.theme` can use (presets, then `themes/*.json`), each with its colors and
>  *  whether it's light. */
> export function themes(): { name: string; light: boolean; colors: Record<string, string> }[];
> ```

Dans l'extrait de gpui-kit, `[…]` remplace une incise entre tirets cadratins (règle de rédaction du dépôt) ; elle dit que cette racine est « the directory passed to gpui-shell ».

Non trouvé dans ces lectures : la signature de `settings()` dans `herdr.d.ts` (seule AGENTS.md la cite) ; un sous-dossier sous `mods/<name>/` pour une image (les exemples sont à plat) ; une limite de taille d'image ; une préférence « mouvement réduit ». M4.1 mesure les trois premiers points. Résultats (2026-12-08, §8.4) : la valeur de `settings().dark` est vue ; un sous-dossier est lu ; la limite de taille n'a pas été cherchée (les images de la sonde font moins de 8 KiO, la limite du plan).

---

## 3. Diagrammes

### 3.1 Les modules du mod et ce que chacun a le droit d'appeler

```mermaid
flowchart LR
  subgraph herdr["Herdr.app"]
    LIVE["agents() terminals() panes()"]
    EXEC["exec / hc / readTextFile / watchFolder"]
  end
  MAIN["main.js (View, vues)"] -->|import| HOST["host.js (seul import de 'herdr')"]
  HOST --> LIVE
  HOST --> EXEC
  MAIN -->|instantanés + now| CORE["agents.js, metrics.js, labels.js (cœur, purs)"]
  MAIN -->|MOD_NAME| NAME["armadai-name.js (cœur : nom du dossier du mod)"]
  MAIN -->|exec, readTextFile injectés| TR["sessions.js, transcript.js (M2, purs)"]
  MAIN -->|"runArmadai(args, cwd), read(path) injectés"| LAYER["armadai-detect.js, armadai-flows.js (M3)"]
  LAYER -->|noms de clés| CONTRACT["armadai-contract.js (copie de contract.json)"]
  TR -->|"tail -c 4194304"| EXEC
  LAYER -->|"runArmadai : --version, flow status --json"| EXEC
  CORE -.->|"aucune chaîne 'armadai'"| CORE
```

Seuls `main.js` et `host.js` importent `herdr`, `gpui-kit`, `gpui-base` ou `gpui-shell`. Tout le reste est pur et se teste sous `node --test` avec des fonctions injectées.

Le préfixe `armadai-` marque la couche ArmadAI, à une exception près : **`armadai-name.js` fait partie du cœur**. Il ne contient qu'une ligne, `export const MOD_NAME = "armadai";`, qui donne le nom du dossier du mod (le mod s'appelle `armadai`). Ce nom ne dépend pas d'ArmadAI. `trial.sh` réécrit cette ligne dans la copie d'essai.

Le test de contenu interdit la chaîne `armadai` (sans tenir compte de la casse) partout ailleurs que dans les fichiers `armadai-*`, `mod.json` et `main.js`. Dans `main.js`, elle n'est permise que dans l'import de `MOD_NAME` ; c'est le correctif en cours de la revue de M1. Le cœur ne dépend donc d'aucun nom d'ArmadAI (anti-objectif 3).

### 3.2 Séquence d'un rafraîchissement du mod

```mermaid
sequenceDiagram
  participant H as Herdr (données vives)
  participant V as main.js (View)
  participant C as agents.js / metrics.js
  participant D as armadai-detect.js
  participant F as armadai-flows.js
  participant T as sessions.js / transcript.js
  participant X as host.js (exec, hc, readTextFile)
  H->>V: render(cx) à chaque changement de agents(), terminals(), panes()
  V->>C: instantané (agents, terminals, now)
  C-->>V: lignes Agents, Commandes longues, temps par état
  V->>D: cwd des panes des agents
  D->>X: readTextFile(<dir>/.armadai/project.yaml), en remontant, cache par cwd
  X-->>D: texte ou null
  alt aucun projet pour aucun agent
    D-->>V: couche invisible, aucun appel à armadai
  else premier projet détecté
    D->>X: exec("armadai", ["--version"], {cwd: racine}), une fois
    X-->>D: code 0, sinon rejet (couche invisible)
    D-->>V: racines et agents de chaque racine
  end
  loop cx.timer.every(3000), sauf si window()?.visible === false ou checking()
    V->>X: hc(["read", t, "--lines", "40"]) par commande en cours affichée
    V->>F: une fois par racine
    F->>X: exec("armadai", ["flow", "status", "--json"], {cwd: racine})
    X-->>F: stdout
    F-->>V: runs (schema vérifié), sinon « schéma inconnu »
  end
  Note over V,F: watchFolder(<racine>/.armadai/state/claude) relance F aussitôt
  loop cx.timer.every(10000), mêmes gardes
    V->>T: par agent Claude Code
    T->>X: hc(["get", t, "--json"]) puis readTextFile(<config>/sessions/<pid>.json)
    T->>X: exec("tail", ["-c", "4194304", <transcript>])
    X-->>T: fin du transcript
    T-->>V: modèle et 4 compteurs, sinon « — » ou format non reconnu
  end
```

Le diagramme montre trois choses.
- **Les listes viennent de Herdr sans polling.** Le cœur se recalcule à chaque `render`.
- **La couche ArmadAI reste derrière la détection.** Tant qu'aucun `project.yaml` n'est lu, la branche `alt` ne fait aucun `exec` d'`armadai`, `--version` compris. C'est la correction de §4.3.
- **Seuls deux minuteurs font des `exec`.** Le premier tourne toutes les 3 s (`hc read`, `flow status`), le second toutes les 10 s (transcripts). Ils s'arrêtent tous deux fenêtre cachée et pendant `herdr-app check`.

Le chemin `hc get` → `sessions/<pid>.json` dépend de la mesure A1.1 ; le repli est en section 6.

### 3.3 La consigne côté armadai

```mermaid
flowchart LR
  PY[".armadai/project.yaml (herdr: true)"] -->|herdr_enabled()| CL["compile/claude.rs"]
  CL -->|"### Long commands (Herdr)"| MD["CLAUDE.md (bloc ArmadAI)"]
  CL -->|ligne approximated| REP["rapport de link"]
  MD -->|le modèle suit ou non| AG["agent Claude Code"]
  AG -->|"hc run --json --bg --label armadai.job=<nom> -- <cmd>"| HC["herdr-core"]
  HC -->|terminal enfant, parent = l'agent| MOD["mod : Commandes longues"]
```

`link` écrit du texte et rien d'autre : il n'appelle ni `hc` ni `herdr-app`. Le test existant `link_never_calls_herdr_tools` le garde. La forme exacte de l'appel `hc run` (`--bg`, `--keep`) dépend de A1.1.

### 3.4 M4 : d'où vient chaque image, et ce qui l'anime

```mermaid
flowchart LR
  H["host.js : agents(), settings(), theme()"] -->|"status, inStateMs, dark"| MAIN["main.js (vues)"]
  MAIN -->|"status, dark"| FR["frames.js (cœur, pur) : shipImage, shipMotion, fuseFrames"]
  MAIN -->|"dark"| CH["armadai-chart.js (couche, pur) : chartFrames"]
  FR -->|"'light/ship-sail.svg', ..."| MAIN
  CH -->|"'dark/chart.svg', ..."| MAIN
  MAIN -->|"image('mods/' + MOD_NAME + '/' + fichier)"| IMG["light/*.svg, dark/*.svg (dossier du mod)"]
  MAIN -->|"pose : ticks pair ou impair, au rafraîchissement de 3 s (M4.6)"| POSE["coque BOB_PX, vagues SLIDE_PX, étincelle un cycle sur deux"]
  L["labels.js : at anchor, under sail, flag up, in port, ..."] -->|mot d'état| MAIN
```

Ce qu'il faut regarder :
- **Aucune horloge dans `frames.js`** : il reçoit l'état et le mode, rend des noms de fichiers. Le temps passe dans l'animation native (`.loop` seul, aux périodes d'`ANIM` : fondu, tangage, vagues, étincelle), que Herdr arrête quand l'élément n'est pas dessiné. **Remplacé par M4.6** : aucun `.loop` ni `ANIM` dans le mod ; poses au rafraîchissement de 3 s ; le test de contenu refuse `.loop(`.
- **Le chemin d'image se construit dans `main.js`**, à partir de `MOD_NAME` : la copie d'essai `trial-armadai` montre donc ses propres images.
- **La carte au trésor reste dans la couche** (`armadai-chart.js`) ; navires, jauge, butin et canon sont dans le cœur (`frames.js`).
- **Le mode vient de `settings()?.dark`** (extrait 2.8), lu dans `render`, qui est relancé quand le thème change (extrait 2.5). M4.1 a vu la valeur suivre macOS (`false`, puis `true`) ; elle n'a pas vu le re-rendu d'une vue restée ouverte (chaque capture rouvrait l'overlay) : c'est le point 6 de l'essai de M4.
- **Images par `image()` seulement**, jamais `svg()` : `svg()` teint tout le dessin d'une seule couleur (§8.4, B).

Le navire d'un agent selon son état (une image par état depuis M4.5 ; `working` alterne deux poses à chaque rafraîchissement de 3 s depuis M4.6) :

```mermaid
stateDiagram-v2
  idle: idle = at anchor (ship-anchor)
  working: working = under sail (ship-sail, vagues sous la coque, deux poses au rafraîchissement de 3 s)
  blocked: blocked = flag up, needs you (ship-flag, voile rouge, immobile)
  done: done = in port (ship-port)
  [*] --> idle
  idle --> working
  working --> blocked
  blocked --> working
  working --> done
  done --> idle
  working --> idle
```

Les transitions sont celles que Herdr rapporte (`agents()`), le mod ne les décide pas ; le diagramme ne montre que le dessin associé à chaque état. **Avant M4.4e** (Q20 depuis : seuls `working` et `blocked` bougent), tout navire, quel que soit son état, avait le fondu entre ses deux images et le tangage (`.loop("top")`, `shipBox` de `main.js`) ; seul le sillage est propre à `working`. **Remplacé par M4.5** : plus de fondu ; `working` tangue avec ses vagues, les autres états sont immobiles.

**Changé par M4.4 (2026-12-08)** : plus de `port.svg` ; le sillage est à gauche du navire, dans une voie où le navire ne bouge plus (M4.4c) ; selon Q20, seuls les navires `working` (fondu, tangage, vagues) et `blocked` (fondu) s'animent (M4.4e). **Remplacé par M4.5** : plus de voie ni de fondu, vagues sous la coque, une image par navire.

---

## 4. PR A1 (armadai, `feat/herdr-mod`)

### Tâche A1.1 : mesures dans Herdr.app (`adapter-specialist`)

**But.** Mesurer les cinq points que la spec laisse ouverts, avant tout code :
- `hc run` : son code retour, si le terminal reste après la fin, et ce que fait `hc wait` ;
- la distinction entre agent et commande ;
- la présence de `labels` dans `terminals()` et dans `hc ls --json` ;
- `foreground` dans `hc get --json` ;
- si Herdr suit un lien symbolique dans `mods/`.

En plus, on mesure la lecture d'un `.armadai` qui est un lien, le comportement de `hc run` sans `--bg`, et ce que l'app écrit d'elle-même.

**Qui joue quoi.**
- L'architecte ne joue rien et le spécialiste non plus.
- Le spécialiste écrit le script ci-dessous dans un dossier jetable (`scratch.sh new herdrmod-mesures-script`), avec un `MESURES.md` court. Il complète uniquement ce que la sortie de `hc --help` impose de corriger.
- Lead remet le script à Dimitri, qui le lance dans un terminal de **sa** Herdr.app et colle le résumé. Il se lance depuis une racine qui a `.claude/skills/armadai-rules/scripts/scratch.sh`. `/.claude/` est ignoré par git : le worktree ne l'a que si `link` y a tourné. Sinon, on le lance depuis le checkout principal d'armadai, et le script le vérifie.
- Le spécialiste consigne les résultats en section 8 de ce plan, datés, avec la sortie vue. Il en tire les conséquences listées en 8.2.

**Éléments créés** (imprimés par le script avant le premier) :
- les terminaux `essai-run-a`, `essai-run-b`, `essai-run-c` et `essai-run-d`, enfants du terminal qui lance le script ;
- le lien `~/.config/herdr-app/mods/essai-armadai` ;
- une overlay du mod de sonde, qui se ferme seule ;
- un dossier jetable sous `$TMPDIR`.

Le script retire le lien par chemin exact et tue les terminaux par leur id.

**Écrit** : rien dans le dépôt. Les résultats vont en section 8 de ce plan, et lead commite `docs: herdr-mod measurements in the lot plan`.

**Le script** (`mesures-herdr.sh`). Le spécialiste n'en corrige la syntaxe que sur la foi de `help-*.txt`, et il note chaque correction.

```bash
#!/usr/bin/env bash
# mesures-herdr.sh: lot herdr-mod, task A1.1. Reads Herdr, writes only in a scratch folder
# and at the exact path ~/.config/herdr-app/mods/essai-armadai (a symlink, removed at the end).
set -u
need() { command -v "$1" >/dev/null || { echo "ABSENT: $1"; exit 2; }; }
need hc; need herdr-app; need jq; need perl
[ -n "${HC_TERMINAL_ID:-}" ] || { echo "run this in a terminal of Herdr.app"; exit 2; }
[ -f .claude/skills/armadai-rules/scripts/scratch.sh ] || { echo "run from the armadai worktree root"; exit 2; }
MODS="$HOME/.config/herdr-app/mods"; LINK="$MODS/essai-armadai"
if [ -e "$LINK" ] || [ -L "$LINK" ]; then echo "$LINK already exists: stop"; exit 2; fi
OUT=$(bash .claude/skills/armadai-rules/scripts/scratch.sh new herdrmod-mesures) || exit 2
cat <<EOF
Elements created: terminals essai-run-a, essai-run-b, essai-run-c, essai-run-d (children of $HC_TERMINAL_ID);
symlink $LINK -> $OUT/probe; one overlay of mod essai-armadai (closes itself); folder $OUT.
EOF
read -r -p "Enter to go on, Ctrl-C to stop " _
lim() { perl -e 'alarm shift; exec @ARGV' "$@"; }          # macOS has no timeout(1)
entry() { hc ls --json | jq --arg t "$1" '[.. | objects | select(.address? == $t or .id? == $t)] | first'; }
idof() { jq -r '.address // .id // .terminal // empty' <<<"$1"; }

# 0. versions and manuals
{ herdr-app --version; hc --version; } >"$OUT/versions.txt" 2>&1
for c in "" run get wait read label kill rm; do hc $c --help >"$OUT/help-${c:-hc}.txt" 2>&1; done
herdr-app commands >"$OUT/herdr-app-commands.txt" 2>&1
/bin/ls -la "$MODS" >"$OUT/mods-before.txt"; touch "$OUT/t0"; sleep 1

# 1. hc run --bg: id, labels, parent, foreground, read during and after, hc wait
jA=$(lim 20 hc run --json --bg --name essai-run-a --label essai.job=essai-a -- \
      sh -c 'echo essai-start; sleep 8; echo essai-end; exit 3' 2>"$OUT/run-a.err"); echo "$?" >"$OUT/run-a.code"
echo "$jA" >"$OUT/run-a.json"; TA=$(idof "$jA")
sleep 2
[ -n "$TA" ] && hc label "$TA" essai.flow=f1 essai.step=s1 >"$OUT/label-a.txt" 2>&1
sleep 1
entry "$TA" >"$OUT/ls-a-during.json"
hc get "$TA" --json >"$OUT/get-a-during.json" 2>&1
hc read "$TA" --lines 5 >"$OUT/read-a-during.txt" 2>&1
FG=$(jq -r '[.. | objects | .foreground? // empty][0] // empty | if type=="object" then (.pid // empty) else . end' "$OUT/get-a-during.json" 2>/dev/null)
[ -n "$FG" ] && /bin/ps -o pid=,command= -p "$FG" >"$OUT/fg-a.txt" 2>&1
t1=$(date +%s); lim 30 hc wait "$TA" >"$OUT/wait-a.txt" 2>&1; echo "code=$? seconds=$(( $(date +%s) - t1 ))" >"$OUT/wait-a.code"
sleep 2
entry "$TA" >"$OUT/ls-a-after.json"; hc get "$TA" --json >"$OUT/get-a-after.json" 2>&1
hc read "$TA" --lines 5 >"$OUT/read-a-after.txt" 2>&1

# 2. hc run --bg --keep: still there after the end?
jB=$(lim 20 hc run --json --bg --keep --name essai-run-b -- sh -c 'echo essai-b; exit 4' 2>"$OUT/run-b.err")
TB=$(idof "$jB"); sleep 3
entry "$TB" >"$OUT/ls-b-after.json"; hc read "$TB" --lines 5 >"$OUT/read-b-after.txt" 2>&1
lim 30 hc wait "$TB" >"$OUT/wait-b.txt" 2>&1; echo "code=$?" >"$OUT/wait-b.code"

# 3. hc run without --bg: does it block until the end, what does it print?
t1=$(date +%s); lim 20 hc run --json --name essai-run-c -- sh -c 'sleep 3; echo essai-c; exit 5' \
  >"$OUT/run-c.out" 2>"$OUT/run-c.err"; echo "code=$? seconds=$(( $(date +%s) - t1 ))" >"$OUT/run-c.code"

# 4. probe mod: agents() vs terminals(), labels, reading through a symlinked .armadai
mkdir -p "$OUT/probe" "$OUT/real-armadai" "$OUT/proj"
echo 'essai: 1' >"$OUT/real-armadai/project.yaml"; ln -s "$OUT/real-armadai" "$OUT/proj/.armadai"
echo '{ "place": "none" }' >"$OUT/probe/mod.json"
cat >"$OUT/probe/main.js" <<EOF
import { View, div } from "gpui-kit";
import { agents, terminals, readTextFile, writeTextFile, checking, props, closeOverlay } from "herdr";
const OUT = "$OUT";
export default class Probe extends View {
  init(p, cx) {
    if (checking()) return;
    cx.spawn(async (cx) => {
      const ag = new Set(agents().map((a) => a.address));
      const rows = terminals().map((t) => {
        const mine = String(t.name || "").startsWith("essai-");
        return { address: mine ? t.address : null, essai: mine, in_agents: ag.has(t.address),
          program_agent: t.program ? t.program.agent : null, program_key: t.program ? t.program.key : null,
          has_parent: t.parent != null, keys: Object.keys(t).sort(),
          labels: mine ? (t.labels ?? null) : null, state: t.state ?? null, status: t.status ?? null };
      });
      const viaLink = await readTextFile(OUT + "/proj/.armadai/project.yaml");
      await writeTextFile(OUT + "/probe.json", JSON.stringify({ rows, via_link: viaLink }, null, 2));
      this.done = true; cx.notify();
      const o = props() && props().overlay; if (o) closeOverlay(o);
    });
  }
  render() { return div().child(this.done ? "essai-armadai: written" : "essai-armadai: measuring"); }
}
EOF
herdr-app check "$OUT/probe" >"$OUT/check-dir.txt" 2>&1; echo "code=$?" >"$OUT/check-dir.code"
# re-run block 1 shortly so a live essai terminal exists while the probe reads terminals()
jD=$(lim 20 hc run --json --bg --name essai-run-d --label essai.job=essai-d -- sh -c 'sleep 20' 2>/dev/null); TD=$(idof "$jD")
[ -n "$TD" ] && hc label "$TD" essai.flow=f2 essai.step=s2 >/dev/null 2>&1
ln -s "$OUT/probe" "$LINK"
herdr-app check "$LINK" >"$OUT/check-link.txt" 2>&1; echo "code=$?" >"$OUT/check-link.code"
herdr-app do mod.open --name essai-armadai >"$OUT/open.txt" 2>&1; echo "code=$?" >"$OUT/open.code"
for _ in $(seq 1 30); do [ -f "$OUT/probe.json" ] && break; sleep 1; done
if [ ! -f "$OUT/probe.json" ]; then
  echo "probe.json missing: does an essai-armadai overlay show? Copy its text here, then Enter."
  read -r PROBE_SEEN; echo "$PROBE_SEEN" >"$OUT/probe-seen.txt"
fi

# 5. foreground pid of each agent terminal -> does <~/.claude>/sessions/<pid>.json exist? (booleans only)
hc ls --json | jq -r '[.. | objects | select(has("address")) | .address] | .[]' 2>/dev/null | while read -r a; do
  pid=$(hc get "$a" --json 2>/dev/null | jq -r '[.. | objects | .foreground? // empty][0] // empty | if type=="object" then (.pid // empty) else . end')
  [ -n "$pid" ] && [ -f "$HOME/.claude/sessions/$pid.json" ] && echo "session-file-for-foreground=yes" || echo "session-file-for-foreground=no"
done | sort | uniq -c >"$OUT/fg-sessions.txt"

# 6. what the app wrote by itself since t0 (paths only), cleanup by exact id / path
find "$HOME/.config/herdr-app" "$HOME/.local/share/herdr-core" -maxdepth 3 -newer "$OUT/t0" -print >"$OUT/written-by-app.txt" 2>/dev/null
[ -L "$LINK" ] && rm -- "$LINK"                      # the symlink alone, never its target
for t in "$TA" "$TB" "$TD"; do [ -n "$t" ] && { hc kill "$t"; hc rm "$t"; } >/dev/null 2>&1; done
TC=$(hc ls --json | jq -r '[.. | objects | select(.name? == "essai-run-c") | (.address // .id)][0] // empty')
[ -n "$TC" ] && { hc kill "$TC"; hc rm "$TC"; } >/dev/null 2>&1
/bin/ls -la "$MODS" >"$OUT/mods-after.txt"

echo "== SUMMARY (paste this) =="
echo "versions: $(tr '\n' ' ' <"$OUT/versions.txt")"
echo "1 run --bg: code=$(cat "$OUT/run-a.code") json-keys=$(jq -c 'keys' <<<"$jA" 2>/dev/null) id=$TA"
echo "1 ls during: keys=$(jq -c 'keys' "$OUT/ls-a-during.json") labels=$(jq -c '.labels' "$OUT/ls-a-during.json") parent=$(jq -c '.parent' "$OUT/ls-a-during.json") state=$(jq -c '.state' "$OUT/ls-a-during.json") argv=$(jq -c '.argv' "$OUT/ls-a-during.json")"
echo "1 get during: keys=$(jq -c 'keys' "$OUT/get-a-during.json" 2>/dev/null) labels=$(jq -c '.labels' "$OUT/get-a-during.json" 2>/dev/null) created_ms=$(jq -c '.created_ms' "$OUT/get-a-during.json" 2>/dev/null) foreground=$FG -> $(cat "$OUT/fg-a.txt" 2>/dev/null)"
echo "1 read during: $(tr '\n' '|' <"$OUT/read-a-during.txt")"
echo "1 wait: $(cat "$OUT/wait-a.code") out=$(tr '\n' '|' <"$OUT/wait-a.txt")"
echo "1 after end: ls=$(jq -c '{state, exit_code: (.exit_code // .exit // null)}' "$OUT/ls-a-after.json") read=$(tr '\n' '|' <"$OUT/read-a-after.txt")"
echo "2 --keep after end: ls=$(jq -c '{state}' "$OUT/ls-b-after.json") read=$(tr '\n' '|' <"$OUT/read-b-after.txt") wait=$(cat "$OUT/wait-b.code")"
echo "3 run without --bg: $(cat "$OUT/run-c.code") out=$(tr '\n' '|' <"$OUT/run-c.out")"
echo "4 probe: $(jq -c '.rows' "$OUT/probe.json" 2>/dev/null || cat "$OUT/probe-seen.txt") via_link=$(jq -c '.via_link' "$OUT/probe.json" 2>/dev/null)"
echo "4 check dir=$(cat "$OUT/check-dir.code") link=$(cat "$OUT/check-link.code") open=$(cat "$OUT/open.code") $(head -1 "$OUT/open.txt")"
echo "5 foreground -> sessions file: $(tr '\n' ' ' <"$OUT/fg-sessions.txt")"
echo "6 written by the app since t0: $(wc -l <"$OUT/written-by-app.txt") paths; mods/ unchanged: $(diff -q "$OUT/mods-before.txt" "$OUT/mods-after.txt" >/dev/null && echo yes || echo NO)"
echo "folder kept for the record: $OUT (remove with scratch.sh rm once read)"
```

**Ce qu'il faut relever** (section 8.1), avec la décision que chaque mesure commande :

| # | Mesure | Ce qu'elle décide |
|---|---|---|
| 1 | Clés de la sortie de `hc run --json --bg`, et le nom du champ d'id | la consigne (`<id>`), puis `agents.js` |
| 1 | `labels` dans l'entrée `hc ls --json` pendant l'exécution, et dans `hc get --json` | le badge M3 : lu dans `terminals()`, ou repli par `hc get` toutes les 3 s ; correction de la phrase du wiki « `hc ls --json` does not carry them » |
| 1 | `parent` égal au terminal lanceur ; forme de `argv` et de `state` | la liste des Commandes longues |
| 1 | `created_ms` et `foreground` dans `hc get --json` ; le pid désigne-t-il `sh` ou `sleep` | la durée d'une commande ; l'appariement M2 |
| 1 | Code et durée de `hc wait` : attend-il la fin (environ 6 s) ? rend-il le code 3 ? | le texte de la consigne (« follow it with `hc wait` ») |
| 1 | Entrée et `hc read` après la fin, sans `--keep` | l'état « terminé » et la dernière sortie du critère 4 |
| 2 | Même chose avec `--keep` | faut-il `--keep` dans la consigne pour lire la sortie après la fin ? |
| 3 | `hc run` sans `--bg` bloque-t-il, et que rend-il ? | `--bg` dans la consigne |
| 4 | Sonde : `in_agents` faux et `has_parent` vrai pour `essai-*`, valeurs de `program.agent` et de `program.key`, présence de `labels` dans `terminals()` | la règle agent / commande de `agents.js` |
| 4 | `via_link` non nul | un `.armadai` qui est un lien se lit par `readTextFile` |
| 4 | `check-link` à 0 et `probe.json` écrit à travers le lien | Herdr suit un lien dans `mods/` ; `trial.sh` pourra relier au lieu de copier |
| 4 | `open` à 0 | `herdr-app do mod.open --name` ouvre un mod `place: "none"` (forme pour `trial.sh`) |
| 5 | Nombre de terminaux dont le pid de premier plan a un fichier `sessions/<pid>.json` | appariement par pid (6.2), ou repli par `cwd` |
| 6 | Chemins écrits par l'app depuis t0 ; `mods/` inchangé | ce que l'app écrit d'elle-même pendant un essai (question Q5) |

**Tests et mutation.** Aucun test : c'est une mesure. Le guardian relit le script : chemins exacts, aucun `rm -r`, aucune écriture hors du dossier jetable et du lien.

### Tâche A1.2 : le contrat et son test (`cli-specialist`)

`flow status` est une commande. Cette tâche passe avant A1.3, qui lit le contrat.

**Fichiers.**
- `contracts/herdr-armadai/contract.json`, nouveau, à la racine du dépôt.
- `contracts/herdr-armadai/flow-status.example.json`, nouveau. C'est le golden produit par le test.
- `crates/armadai/tests/fixtures/herdr-contract/project/.armadai/…`, nouveau. Le projet d'essai inventé : un flow `review` avec les étapes `write` et `check`, deux agents génériques.
- `crates/armadai/tests/fixtures/herdr-contract/log.jsonl`, nouveau. Une session `s1` avec un lot, une étape rejetée et une boucle, pour que chaque clé ait au moins une valeur.
- `crates/armadai/tests/herdr_contract.rs`, nouveau.
- `docs/wiki/herdr.md` : une section « The Herdr mod » (où trouver le mod, son contrat, version de Herdr lue). Texte à la section 9, Q4.
- `CHANGELOG.md` : aucune entrée dans cette tâche (voir A1.3).

**Forme de `contract.json`.** C'est une sortie lisible par une machine : elle porte donc une version, et on n'y fait qu'ajouter.

```json
{
  "contract": "armadai.herdr-contract/1",
  "provenance": "armadai 1.0.0-rc.16",
  "license": "MIT",
  "files": {
    "contract.json": "interface facts of armadai, MIT",
    "flow-status.example.json": "output of armadai flow status --json on an invented test project, MIT"
  },
  "binary": "armadai",
  "project_marker": ".armadai/project.yaml",
  "labels": { "flow": "armadai.flow", "step": "armadai.step", "job": "armadai.job" },
  "flow_status": {
    "args": ["flow", "status", "--json"],
    "schema": "armadai.flow-status/1",
    "exit_code_outside_project": 1,
    "keys": {
      "schema": "string",
      "session": "object|null",
      "session.last_event_at": "string|null",
      "runs": "array",
      "runs[].flow": "string",
      "runs[].lot": "string|null",
      "runs[].status": "string",
      "runs[].steps": "array",
      "runs[].steps[].step": "string",
      "runs[].steps[].agent": "string",
      "runs[].steps[].sign": "string",
      "runs[].steps[].state": "string|null",
      "runs[].loops": "array",
      "runs[].loops[].from": "string",
      "runs[].loops[].to": "string",
      "runs[].loops[].times": "number"
    }
  }
}
```

Le spécialiste vérifie le type de chaque clé dans `crates/armadai/src/flow_status/json.rs` (`run`, l. 57-85) et dans le type `Run` : `lot` et `state` peuvent-ils être `null` ? Il corrige le tableau et le note. La provenance est la version d'armadai qui livre ce fichier, celle de `crates/armadai/Cargo.toml` ; un test vérifie l'égalité avec `env!("CARGO_PKG_VERSION")` (décision de Dimitri, « Version du Cargo.toml »). `license` et `files` répondent à la spec §4.5.

**Tests** (`tests/herdr_contract.rs`, avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` jetables) :

| Test | Ce qu'il fait | Mutation qui doit le faire rougir |
|---|---|---|
| `every_contract_key_is_in_the_document_with_its_type` | Lance `armadai flow status --session s1 --json` sur la fixture. Pour chaque chemin de `keys`, exige **au moins une** valeur (pas de vérité vide sur un tableau vide), et que chaque valeur trouvée ait un type de l'union. | renommer `"lot"` en `"batch"` dans `json.rs` ; remplacer `"times": times` par `"times": times.to_string()` ; vider `loops` de la fixture |
| `the_example_is_the_document_of_the_fixture` | Égalité exacte avec `flow-status.example.json` (`UPDATE_GOLDEN=1` régénère, comme `link_golden`). | ajouter un champ à `run()` |
| `outside_a_project_flow_status_json_exits_with_the_contract_code` | Lance `flow status --json` dans un dossier vide. Le code doit égaler `exit_code_outside_project` et stdout doit être vide. | dans `cli/flow.rs`, rendre `Ok(())` hors projet sous `--json` |
| `the_contract_is_versioned_and_names_its_files` | `contract` vaut `armadai.herdr-contract/1`, `license` vaut `MIT`, `provenance` vaut `armadai ` + `env!("CARGO_PKG_VERSION")`, et `files` liste exactement les deux fichiers du dossier. | retirer `license` ; changer la version de `provenance` ; ajouter un troisième fichier dans le dossier |
| `the_example_holds_nothing_private` | Aucun chemin absolu, ni `/Users/` ni `/home/`, aucun `@`, dans l'exemple ni dans la fixture. Le précédent est `replay_fixtures_hold_nothing_private` (`flow_replay.rs`). | mettre un chemin absolu dans une note de la fixture |

Le contrat se lit à l'exécution par `env!("CARGO_MANIFEST_DIR")` + `../../contracts/herdr-armadai`, comme `crates/armadai-model/tests/schema.rs`, et jamais par `include_str!` hors du crate : le crate doit rester publiable.

**Commits.**
- `test: herdr-armadai contract of flow status --json`
- `docs: the herdr-armadai mod and its contract in the herdr wiki page`

### Tâche A1.3 : constantes d'étiquettes et consigne des commandes longues (`adapter-specialist`)

**Fichiers.**
- `crates/armadai/src/herdr.rs`. On ajoute :

  ```rust
  pub(crate) const LABEL_FLOW: &str = "armadai.flow";
  pub(crate) const LABEL_STEP: &str = "armadai.step";
  pub(crate) const LABEL_JOB: &str = "armadai.job";
  ```

  `label_step` les utilise (`format!("{LABEL_FLOW}={flow}")`). Le test unitaire `the_labels_are_those_of_the_contract` lit `contracts/herdr-armadai/contract.json` à l'exécution (`CARGO_MANIFEST_DIR`) et compare les trois constantes. Le crate étant binaire seul, ce test vit dans `herdr.rs`.
- `crates/armadai/src/compile/claude.rs` :
  - une fonction `long_commands_section(project) -> Option<String>`, qui rend `Some` seulement si `project.manifest.herdr_enabled()`, et utilise `LABEL_JOB` ;
  - son appel à côté de `sessions_section` (l. 565) ;
  - sa ligne de rapport à côté de celles du session link (l. 248-258).
- `crates/armadai/src/compile/mod.rs` : la ligne `not-compiled` des autres cibles, sur le modèle de `session_link_not_compiled` (l. 145-157, `report::UI_CLAUDE_ONLY`), comme Dimitri l'a décidé (Q2, « Claude + autres cibles »).
- `crates/armadai/tests/link_golden.rs`, avec deux tests nouveaux :
  - `the_herdr_long_commands_section_matches_its_golden` ;
  - `herdr_long_commands_report_lines` (lignes exactes, quatre cibles).
- `crates/armadai/tests/golden/link/claude-herdr-long-commands.txt`, nouveau.
- Les trois golden herdr existants, régénérés, puis relus ligne à ligne : seul le paragraphe nouveau et sa ligne de rapport doivent apparaître.
- `docs/wiki/herdr.md` :
  - dans « What `link` writes », une sous-section « Long commands » : texte validé en §9, Q4 (« La raccourcir ») ;
  - dans « Flow label », ajouter la version de la mesure 8.1 à « `hc ls --json` does not carry them » : texte écrit cité en §8.2.
- `CHANGELOG.md` : l'entrée `Unreleased / Changed` (Q3).

**Texte de la section** : **[texte validé]**, section 9, Q1, mot pour mot. Lignes de rapport : Q2, option a. Entrée CHANGELOG : Q3. Si A1.1 impose un changement (`--bg`, `--keep`, `hc wait`), le texte revient à Dimitri avant le golden.

**Tests et mutations.**

| Test | Mutation |
|---|---|
| `the_herdr_long_commands_section_matches_its_golden` | supprimer l'appel à `long_commands_section` ; changer `LABEL_JOB` |
| les golden **sans** herdr existants, inchangés (critère 9 : diff nul) | retirer la condition `herdr_enabled()`, ce qui fait rougir tous les golden sans herdr |
| `herdr_long_commands_report_lines` | changer le statut `Approximated` en `Compiled` ; retirer la ligne des autres cibles |
| `link_never_calls_herdr_tools` (existant, garde le critère 9) | sans changement de code ; sa mutation est déjà au plan du lot herdr, à rejouer une fois (ajouter un `Command::new("hc")` dans `long_commands_section`) |
| `herdr_long_commands_without_a_coordinator_is_reported_not_compiled` (`claude.rs`) | changer sa raison ; retirer le `push` |
| `the_labels_are_those_of_the_contract` | changer `LABEL_STEP` en `"armadai.stage"` |
| `a_mark_under_herdr_labels_the_terminal` (existant, `flow_record.rs` l. 401, littéraux inchangés) | il doit rester vert après le passage aux constantes, et rougir si `LABEL_FLOW` change |

**Commit** : `feat: long commands run with hc run under herdr`.

### Tâche A1.4 : passe `.gitignore` avant le push (`cli-specialist`)

**Pourquoi.** Règle du lot posée par Dimitri : « avant de commit/push, on fera une passe sur .gitignore ». Tant que lead n'a pas soumis le résultat à Dimitri et que Dimitri ne l'a pas relu, `feat/herdr-mod` ne se pousse pas.

**Ce que le spécialiste mesure** dans le worktree, en lecture seule, sur les commits d'A1.1 à A1.3 :
- `git status --ignored --porcelain` : aucun dossier de cible, aucune copie jetable, aucun journal, aucun `node_modules` ni fichier de mesure (`mesures-herdr.sh`, `MESURES.md`, `probe.json`) dans le worktree. Ces fichiers vivent sous `$TMPDIR`, jamais dans le dépôt.
- `git check-ignore -v` sur chaque fichier que le lot ajoute doit ne rien rendre, car ces fichiers doivent être suivis :
  - `contracts/herdr-armadai/contract.json`
  - `contracts/herdr-armadai/flow-status.example.json`
  - `crates/armadai/tests/fixtures/herdr-contract/log.jsonl`
  - `crates/armadai/tests/fixtures/herdr-contract/project/.armadai/project.yaml`
  - `crates/armadai/tests/herdr_contract.rs`
  - `crates/armadai/tests/golden/link/claude-herdr-long-commands.txt`
  - `docs/superpowers/plans/2026-12-07-lot-herdr-mod.md`
- `git diff --stat master...HEAD` : la liste des fichiers suivis par la branche, rien d'autre que ce que le plan nomme.

**Ce qu'il propose.** Le `.gitignore` actuel (lu le 2026-12-07) :
- ignore `/target/`, `/.armadai/` et `/.claude/` (à la racine seulement) et `book/` ;
- réintègre `crates/armadai/tests/fixtures/**/.armadai/`, donc la fixture du contrat est suivie ;
- ne nomme ni `contracts/` (qui doit rester suivi), ni `node_modules/`, ni `graphify-out/` et `.graphifyignore`, qui ne doivent jamais être commités (`armadai-rules`).

La proposition, à soumettre à Dimitri par lead avant tout changement :

```gitignore
# Local knowledge graph (never committed)
graphify-out/
.graphifyignore
```

`node_modules/` n'est pas ajouté : le lot n'introduit aucun outillage Node dans armadai. Le spécialiste rapporte la sortie des trois commandes, le diff proposé et ce qu'il trouverait à ajouter de plus.

**Écrit** : rien avant la relecture de Dimitri. Ensuite, si Dimitri valide un ajout, `.gitignore` reçoit un commit `chore: ignore local graphify output`.

**Tests et mutation.** Aucun test. La vérification est la sortie des trois commandes, relue par le guardian, qui refait `git status --ignored` lui-même.

**Revue et validation d'A1.** Le reviewer relit la branche. Le validator joue la barrière, rejoue les mutations et vérifie les critères 9 et 10 (côté armadai). L'essai réel d'A1 est la mesure A1.1 ; la consigne suivie par un vrai agent se voit à l'essai de M1. Lead pousse la branche, après A1.4 et la relecture de Dimitri, puis ouvre la PR.

---

## 5. Dépôt herdr-armadai

### 5.0 Amorce (lead, avant M1, pas une tâche de spécialiste)

**Première étape : soumettre le `.gitignore` à Dimitri, avant tout commit** (règle du lot, Dimitri, 2026-12-07). Lead lui soumet le texte ci-dessous et n'écrit rien dans le clone avant sa réponse :

```gitignore
# Node
node_modules/
npm-debug.log*

# Editors and OS
.DS_Store
.idea/
.vscode/
*.swp
*~

# Local only, never committed
/.armadai/
/.claude/
graphify-out/
.graphifyignore
/trial*/
```

Raison de chaque ligne :
- `node_modules/` : l'outillage Biome, installé par `npm ci`. Le `package-lock.json`, lui, est suivi.
- `/.armadai/` et `/.claude/` : une équipe locale éventuelle, à la racine seulement, comme dans armadai.
- `/trial*/` : un dossier d'essai laissé par erreur à la racine. Les essais vivent sous `$TMPDIR`. Le nom suit la règle du 2026-12-07 « Passer en anglais » . Le `.gitignore` a été validé par Dimitri (« ok »), puis cette ligne remplacée par `/trial*/` (« Remplacer par /trial*/ (Recommandé) », 2026-12-07) ; poussé dans herdr-armadai (`56439ca`, `5803db3`).

Rien d'autre n'est ignoré. `contract/`, `test/fixtures/` et `mods/` doivent rester suivis : un test de M1.1 le vérifie (voir M1.1).

**Ensuite**, une fois le `.gitignore` relu, dans le clone, sur une branche `master` neuve (`git switch -c master` ; le clone est sur une `main` sans commit) :
- `LICENSE` MIT, ligne `Copyright (c) 2026 Dr0drigues` (Q9) ;
- `README.md` d'une ligne ;
- `.gitignore` tel que Dimitri l'a validé ;
- un commit `chore: initial commit`, poussé, puis `master` défini comme branche par défaut (`gh repo edit --default-branch master`).

La protection de `master` (PR obligatoire, squash seul, vérifications `lint`, `test` et `commits` exigées) se pose après la fusion de M1.1, quand les noms des vérifications existent. C'est un réglage du dépôt de Dimitri : lead le fait avec son accord, déjà donné (cadre §6.6).

### 5.1 Structure

```
herdr-armadai/
  .githooks/commit-msg          Conventional Commits (written from scratch, Q8)
  .github/workflows/ci.yml      jobs lint, test, commits (PR)
  .github/scripts/check-commits.sh  PR title + each commit through the hook (M1.1)
  .github/workflows/contract.yml  workflow_dispatch + weekly schedule (M3)
  .mise.toml                    node = "24.23.0"
  package.json  package-lock.json  biome.json  .gitignore
  LICENSE  README.md  CHANGELOG.md
  contract/contract.json  contract/flow-status.example.json   (M3, copies)
  mods/armadai/
    mod.json  main.js  host.js
    agents.js  metrics.js  labels.js  armadai-name.js   (M1, core)
    sessions.js  transcript.js                  (M2, core)
    armadai-contract.js  armadai-detect.js  armadai-flows.js   (M3, layer)
    frames.js                                   (M4, core)
    armadai-chart.js                            (M4, layer)
    light/*.svg  dark/*.svg                     (M4, images; the same names in both)
  test/*.test.js  test/fixtures/…
```

Depuis M4, le dossier du mod n'est plus plat : il admet exactement deux sous-dossiers, `light/` et `dark/`, de fichiers `.svg` simples (décision de Dimitri, 2026-12-07 ; règle d'entrées en M4.2a).

Dans M1, `test/` contient :
- `agents.test.js`, `metrics.test.js`, `labels.test.js` ;
- `content.test.js` ;
- `hook.test.js`, `gitignore.test.js`, `ci-commits.test.js`.

`armadai-name.js` est un fichier du cœur malgré son préfixe (§3.1).

Jusqu'à M3, le mod est un dossier plat : AGENTS.md documente `"./ui.js"` à côté de `main.js`, pas de sous-dossier. Le contrat est copié en module JS (`armadai-contract.js`), car l'import d'un `.json` par QuickJS n'est pas documenté. Un test vérifie que ce module égale `contract/contract.json`.

### 5.2 Choix de l'outillage JS (question Q7)

| Option | Paquets nouveaux | Coût |
|---|---|---|
| **Biome**, `@biomejs/biome` épinglé exact | 1 paquet, plus ses binaires de plateforme optionnels | lint et format en un seul outil, une seule config ; `biome ci .` échoue sur format et lint ; ne résout pas les imports, donc `herdr` et `gpui-kit` introuvables ne gênent pas |
| ESLint + Prettier | une dizaine de paquets directs, un arbre de plusieurs centaines | deux configs, plugins, et `eslint-plugin-import` à neutraliser pour `herdr` |
| oxlint + dprint | 2 outils | lint seul pour oxlint, un second outil pour le format |
| aucun (`node --check`) | 0 | pas de format, ce qui ne répond pas à « Plus un linter » |

**Recommandation : Biome**, épinglé exact (`--save-exact`), `package-lock.json` commité, `npm ci` en CI. C'est un paquet nouveau, validé par Dimitri (Q7, « Biome + hook neuf (Recommandé) »).

### Tâche M1.1 : outillage du dépôt (`cli-specialist`, branche `feature/m1-core`)

**Fichiers.**
- `.mise.toml` : `node = "24.23.0"`, la version 24 exacte relevée par `mise latest node@24` au moment de la tâche.
- `package.json` : `"type": "module"`, `"private": true`, `"engines": {"node": ">=24 <25"}`. Les scripts :
  - `"test": "node --test"`
  - `"lint": "biome ci ."`
  - `"format": "biome format --write ."`
- `devDependencies` : `"@biomejs/biome": "2.6.10"`, épinglé exact.
- `biome.json` : `linter.rules.preset: "recommended"`, indentation 2 espaces, `files.includes: ["**", "!**/node_modules"]`.
- `.gitignore` : déjà posé par l'amorce §5.0, tel que Dimitri l'a validé. Il n'est pas modifié ici ; tout ajout repasse par Dimitri.
- `.githooks/commit-msg` : écrit de zéro (Q8). Il reprend la même règle, `^(feat|fix|refactor|docs|test|chore|ci|perf|style|build|revert)(\(.+\))?!?: .+`, laisse passer `Merge `, et son message est en anglais.
- `.github/workflows/ci.yml` :
  - déclenché par `push` sur `master` et par `pull_request`, avec `permissions: contents: read` ;
  - trois jobs, tous sur `actions/checkout@v7` :
    - `lint` : `jdx/mise-action@v5`, `npm ci`, puis `npx biome ci .` ;
    - `test` : `jdx/mise-action@v5` (Node lu dans `.mise.toml`), puis `node --test` ;
    - `commits` : sur PR seulement, avec `fetch-depth: 0`. Il lance `bash .github/scripts/check-commits.sh` avec `PR_TITLE` et `BASE_REF` passés par l'environnement, jamais interpolés dans le script (protection contre l'injection).
- `.github/scripts/check-commits.sh` (`set -eu`) :
  - il passe le titre de la PR, puis le sujet de chaque commit de `git rev-list --no-merges "origin/$BASE_REF..HEAD"`, au hook `.githooks/commit-msg`, par un fichier `mktemp` ;
  - la liste est calculée avant la boucle, pour qu'un échec de `rev-list` arrête le script (`set -e` ne voit pas un échec dans la liste d'un `for`) ;
  - il n'a pas d'expression régulière à lui : c'est celle du hook.
- `CHANGELOG.md` : Keep a Changelog, section `Unreleased` (texte en Q11).
- `README.md` : un squelette avec les sections Install, What it reads and runs, ArmadAI layer, License. M1.3, M2.2 et M3.2 les remplissent.

**Tests.** Ces trois tests lancent `bash` ou `git` sur le dépôt ou sur un dépôt jetable, et aucun outil tiers.

`test/hook.test.js` lance le hook comme un vrai script : code 0 attendu pour un message accepté, 1 pour un message refusé.

| Messages essayés | Résultat attendu |
|---|---|
| `feat: x`, `fix: y`, `feat(core)!: x`, `Merge branch` | accepté (code 0) |
| `feature: x`, `feat x`, `feat:x`, message vide | refusé (code 1) |

Mutation : retirer `fix` de la liste du hook fait rougir le cas `fix: y`.

`test/gitignore.test.js` lance `git check-ignore --no-index -q` et compare le code exact : 1 (non ignoré) ou 0 (ignoré).

| Chemins essayés | Résultat attendu |
|---|---|
| `mods/armadai/main.js`, `contract/contract.json`, `test/fixtures/transcript/basic.jsonl`, `package-lock.json` | non ignorés (code 1) |
| `node_modules/x` | ignoré (code 0) |

Mutation : ajouter `contract/` ou `*.json` au `.gitignore` d'une copie de travail fait rougir le test. On restaure ensuite par `git checkout -- .gitignore`.

`test/ci-commits.test.js` lance `check-commits.sh` dans un dépôt jetable dont `origin/main` est le premier commit.

| Cas | Résultat attendu |
|---|---|
| sujet `feat: x`, `BASE_REF=main` | code 0 |
| sujet `feature: x` | code non nul |
| titre de PR `nope` | code non nul |
| `BASE_REF=nope` (`rev-list` échoue) | code non nul |

Mutation : remettre `rev-list` dans la liste du `for` fait rougir le dernier cas.

Avant le premier push de la branche, le spécialiste rapporte `git status --ignored --porcelain` : aucun fichier de mesure ni d'essai, aucun `node_modules` suivi.

**Commit** : `build: node 24, biome and the commit hook`, puis `ci: lint, test and commit checks`.

### Tâche M1.2 : données du cœur (`adapter-specialist`)

**Fichiers et interfaces** (signatures JS ; tout est pur, sauf `host.js`) :

```js
// host.js: the only module besides main.js that imports "herdr". Thin pass-through, no logic.
export { agents, checking, closeOverlay, exec, hc, openOverlay, panes, props, readTextFile, run, terminals, theme, watchFolder, window } from "herdr";

// agents.js
/** @returns {{agents: object[], commands: object[]}} */
export function snapshot({ agents, terminals, panes, now });
// agent row   = { address, name, status, since, inStateMs, programName, cwd }
//   name = pane_name || title || address
// command row = { address, parent, argv, state, startedMs, endedMs, exitCode, running, labels }
//   startedMs = created_ms, endedMs = finished_ms, exitCode = exit_code (null when absent), running = state === "live"
// a command = a terminal with a parent that is absent from agents() (rule fixed by A1.1, 8.2)

// metrics.js
export function createStateClock();                      // { last, states, totals }: time per state since the mod started
export function tick(clock, agents, now);               // returns a new clock, pure (no shared totals object)
export function commandDuration(row, now, firstSeenMs = null, firstFinishedMs = null);
// start = created_ms, else firstSeenMs (first time the mod saw the command);
// end = now while running, else finished_ms, else firstFinishedMs (first time the mod saw it finished); null when either is unknown
```

`labels.js` (cœur, pur) porte tous les textes affichés : les libellés validés en Q4, `formatDuration` et `stateTimes` (§9, Q4). `armadai-name.js` (cœur) exporte `MOD_NAME` (§3.1).

`host.js` ré-exporte aussi `exec`, `readTextFile`, `run` et `watchFolder`, que `main.js` n'importe pas en M1. Le test de contenu ferme `exec` et `readTextFile` en M1, quel que soit `host.js`.

**Tests** (`test/agents.test.js`, `test/metrics.test.js`, `test/content.test.js`) :

| Test | Mutation |
|---|---|
| un terminal à `parent`, absent de `agents()`, devient une commande ; un agent n'en devient jamais une | inverser la condition `!agentSet.has(t.address)` |
| `inStateMs === now - since`, et `since: null` donne `null`, pas 0 | remplacer `now - since` par `now - (since ?? 0)` |
| cumul par état : deux `tick` working puis un idle donnent les bonnes sommes, avec des valeurs distinctes deux à deux | ne pas ajouter le dernier intervalle |
| durée d'une commande finie, figée à `endedMs` | utiliser `now` à la place de `endedMs` |
| **test de contenu** (`test/content.test.js`) sur `mods/armadai/*`, détaillé ci-dessous | un cas refusé par règle (liste ci-dessous) ; chaque cas doit rougir, avec un message qui nomme le fichier |

**Test de contenu, tel que le code l'applique** (`58edcd5`, plus le correctif de la revue de M1, `ae3df32`) :
- **Mots interdits partout** (expressions régulières `\b…\b`) : `fetch`, `writeTextFile`, `localStorage`, `eval`, `Function`, `globalThis`, `constructor`, `self`, `sh -c`, `"-c"`, `fs/promises`, `import(` (import dynamique).
- **Imports et exports** :
  - aucun `as` dans une liste d'import ou d'export, ni `* as` ;
  - aucun ré-export (`export {…} from`, `export * from`) hors de `host.js` ;
  - `herdr`, `gpui-kit`, `gpui-base` et `gpui-shell` importés seulement par `main.js` et `host.js`.
- **`hc`, `exec` et `run`** :
  - jamais utilisés autrement qu'en appel direct (`const h = hc`, `hc.call(…)` refusés) ;
  - `hc(` seulement avec `"ls"`, `"get"` ou `"read"` en premier élément ;
  - `run(` seulement avec `"terminal.peek"` ou `"agent.focus"`.
- **Fermés en M1** :
  - `readTextFile`, sous toute forme ;
  - `exec`, sous toute forme : correctif de la revue de M1 (`ae3df32`), qui remplace l'ancienne liste `tail|armadai`.

  M2 et M3 les rouvrent chacun avec une liste explicite d'appels permis.
- **`main.js`** :
  - chaque `exec`, `hc` et `openOverlay` est précédé, dans la même méthode, de `if (checking()) return;`. Les commentaires sont blanchis avant ce contrôle, pour qu'une garde citée en commentaire ne compte pas ;
  - `/armadai/i` n'apparaît que dans l'import `import { MOD_NAME } from "./armadai-name.js"` : correctif fait (`ae3df32`) (`ArmadaiView` et `armadai-root` sont à renommer).
- **Nom du mod** (`nameViolations`) :
  - `armadai-name.js` est exactement `export const MOD_NAME = "armadai";` ;
  - `main.js` l'importe et n'écrit pas `"armadai"` en littéral.
- **Ailleurs** : la chaîne `armadai` (sans tenir compte de la casse) est interdite hors des fichiers `armadai-*`, de `main.js` et de `mod.json`.
- **Entrées du dossier** (`entryViolations`) : tout ce qui n'est pas un fichier simple `.js`, `.json` ou `.svg` (sous-dossier, lien, fichier caché, `.mjs`, `.txt`) est refusé, et nommé dans le message.

Le test compare des **appels entiers** (l'appel et son premier argument), pas des fragments. Le dossier du mod doit contenir `host.js`, `agents.js`, `metrics.js`, `labels.js` et `main.js`, pour qu'une liste vide ne passe pas en silence.

Limite, dite dans le README (texte validé en §9, Q4) : ce test lit le texte source. Il protège d'une dérive accidentelle, pas d'un changement hostile.

**Commit** : `feat: core data of the armadai mod (agents, long commands, Herdr metrics)`.

### Tâche M1.3 : vues du cœur (`cli-specialist`)

**Fichiers.**
- `mods/armadai/mod.json` : `{ "place": "right", "size": 360 }`, sans `palette` (spec §6).
- `mods/armadai/main.js` :
  - la classe `View` ;
  - trois sections : **Agents**, **Long commands**, **Metrics** ;
  - le clic sur un agent ou une commande ouvre `openOverlay({ kind: "window", key: `${MOD_NAME}-${address}`, width: 0.6, height: 0.55, layout: { type: "column", children: [ { type: "block", size: { px: 28 }, content: { mod: MOD_NAME, props: { role: "titlebar", terminal: address } } }, { type: "block", content: { terminal: address } }, { type: "block", size: { px: 120 }, content: { mod: MOD_NAME, props: { role: "lines", terminal: address } } } ] } })` ; le troisième bloc (`role: "lines"`, décision de Dimitri du 2026-12-07 « Ajouter les lignes », critère 3 de la spec) lance son propre minuteur de 3 s, lit `hc read <terminal> --lines 40` dès l'ouverture puis toutes les 3 s, gardé par `if (checking()) return;` puis par la fenêtre visible, et s'arrête avec son overlay (documenté par Herdr, observé à l'essai) ; la fonction pure `readTargets({ role, terminal, commands, max })` (`agents.js`) choisit les terminaux lus, avec son test (`81168be`). Une commande en cours dont la fenêtre est ouverte est lue deux fois par cycle (liste et fenêtre) : accepté ;
  - **nom du mod** : `MOD_NAME`, importé d'`armadai-name.js`, seul endroit où il est écrit. `props()` ne donne pas le nom du mod : la sonde du 2026-12-07 a lu `{"overlay":"mod-trial-x"}` pour une copie ouverte par `mod.open`. Décision de Dimitri : « Sonde puis réécriture (Recommandé) ». `trial.sh` réécrit donc la ligne de `MOD_NAME` dans la copie d'essai ;
  - **barre de titre** : le même mod, quand `props()?.role === "titlebar"`. `init` ne lance alors aucun minuteur. Elle montre `<nom>, <état>` (`windowTitle`) et le bouton `Close`, qui appelle `closeOverlay(props().overlay)` ;
  - les 40 dernières lignes de `hc read` s'affichent dans la ligne d'une commande en cours, pour 8 commandes au plus par cycle (`MAX_READS`, marqué `shortcut:`) ;
  - le minuteur de 3 s (`hc read`) ne tourne que si `!checking()` et `window()?.visible !== false` ;
  - l'horloge des états (`tick`) avance dans `render()`, qui tourne à chaque changement des données vives de Herdr, et pas sur un minuteur ;
  - aucun texte visible écrit en dur : tout vient de `labels.js`.
- `mods/armadai/labels.js` :
  - `ABSENT` (`—`), `SECTIONS`, `CLOSE`, `STATES` ;
  - `commandState`, `windowTitle`, `formatDuration`, `commandName`, `stateTimes` ;
  - testé par `test/labels.test.js`.
- `mods/armadai/armadai-name.js` : `export const MOD_NAME = "armadai";`.
- `README.md` : les sections Install et « What it reads and runs », validées par Dimitri (« Tel quel (Recommandé) »), avec ses deux retouches validées (§9, Q4) ; la version de Herdr essayée.

**Libellés** : **[texte validé]**, Q4, en anglais, tels quels.

**Tests.** La vue ne se teste pas sous `node --test`, puisqu'elle importe `gpui-kit`. Elle est couverte par le test de contenu de M1.2 et, côté validator, par `herdr-app check` puis l'essai. Le spécialiste lance `herdr-app check` sur une copie jetable de `mods/armadai` (hors de `~/.config/herdr-app`) seulement si A1.1 a montré que `check` n'écrit rien dans les dossiers de Herdr ; sinon, c'est le validator qui le lance.

**Commit** : `feat: agents, long commands and metrics views`.

**Revue, validation et essai de M1.** Le reviewer, puis le validator. L'essai (`trial.sh` + `TRIAL.md`, éléments `trial-*`, copie `mods/trial-armadai/`) suit la règle d'essai et Q5 :
- un agent d'essai dans un dossier sans ArmadAI ;
- `hc run -- sh -c 'sleep 30; echo fini'` (critères 3, 4, 5) ;
- un vrai agent Claude dans un projet `herdr: true` pour voir si la consigne d'A1 est suivie (observation, pas un critère) ;
- les critères 1 et 2 (faux `armadai` journalisé : aucun appel).

Ce que l'essai de M1 doit observer (`OBSERVED:` ou `OK`), d'après la revue de branche. Ces points ne se testent pas sous `node` :
- **`terminals()`** : `argv`, `created_ms`, `finished_ms` et `exit_code` sont-ils présents dans l'entrée d'une commande `hc run` ? A1.1 ne les a vus que dans `hc get --json`. S'ils manquent, la durée retombe sur `firstSeenMs` et `firstFinishedMs`, et l'état sur `finished` sans code ;
- **barre de titre de la copie d'essai** : dans `mods/trial-armadai/` (avec `MOD_NAME` réécrit en `trial-armadai` et `mod.json` en `place: "none"`), le clic ouvre une fenêtre dont la barre de titre est rendue par la copie d'essai, et non par un mod `armadai` installé ; `props()?.role` y vaut `titlebar` ; `Close` ferme la fenêtre ;
- **minuteur fenêtre réduite** : fenêtre de Herdr réduite, aucun appel `hc read` pendant au moins deux cycles (3 s), puis reprise au retour ;
- **rendu gpui-kit** : `herdr-app check` rend 0 sur la copie, et les trois sections s'affichent avec les libellés validés (Q4), les durées comprises (`42s`, `3m 05s`, `working 3m 05s · idle 40s`).

PR `feat: core views of the armadai mod`.

### Tâche M2.1 : lecture des transcripts (`adapter-specialist`, branche `feature/m2-transcripts`)

**Rappel de la revue de M1 (reviewer, à faire dans cette tâche)** : `ae3df32` a retiré `exec` du contrôle de garde `checking()` (`guardViolations`), puisque tout `exec` est refusé en M1. En rouvrant la forme exacte `exec("tail", ["-c", "4194304", <variable>])`, remettre `exec` dans ce contrôle de garde, avec sa mutation (un `exec("tail", …)` hors garde doit rougir).

Interfaces livrées (`feature/m2-transcripts`, `504bb95`). Elles suivent l'option a de 6.2 : appariement par le pid de premier plan seulement, **aucun repli par `cwd`**, aucun `readdir`, aucune valeur `ambiguous`.

```js
// sessions.js (pure, effects injected)
export function sessionFile(configDir, pid);   // `${configDir}/sessions/${pid}.json`; throws "not a pid" unless pid is a positive integer
export function transcriptPath(configDir, cwd, sessionId); // every "/" and "." of cwd -> "-"
/** By the foreground pid only: {sessionId, cwd, version} or {none: "absent"}. No fallback by cwd. */
export async function sessionFor(address, { get, read });
//   get(address) -> JSON text of `hc get <address> --json` (field `foreground`)
//   read(pid)    -> text of the session file of that pid
//   absent when: no integer foreground.pid, unreadable or non-JSON file, file pid != foreground pid,
//   sessionId not /^[\w-]+$/, empty cwd, or any exception
export async function metricsFor(address, { get, read, tail, configDir }); // readTail of the transcript's last 4 MiB, or {none: "absent"}

// transcript.js (pure)
/** Last assistant usage and last cost-state of the window; every key optional, a wrong type gives null. */
export function readTail(text); // -> { model, input, output, cacheRead, cacheCreate, context, costUSD, version, recognised }
//   each line is JSON.parse'd in try/catch: the partial first line and any non-JSON line are skipped, never thrown

// main.js
async loadClaude(address);  // `if (checking()) return {none: "absent"}`; configDir = `${home()}/.claude`; wires
//   get  = hc(["get", a, "--json"]).stdout
//   read = readTextFile(sessionFile(configDir, pid))   (renamed readSession in M3.2, e375b31)
//   tail = exec("tail", ["-c", "4194304", path]), stdout when code 0, else null
```

`host.js` exporte aussi `home`.

**Règles ajoutées au test de contenu** (`test/content.test.js`) :
- **`EXEC_TAIL`** = `/\bexec\("tail", \["-c", "4194304", [A-Za-z_]\w*\]\)/g`.
  - Dans `main.js` seulement, les appels de cette forme exacte sont retirés du texte avant toutes les autres règles. `"-c"` reste donc refusé partout ailleurs, et tout autre `exec` est refusé.
  - Formes refusées par test : `"4194303"`, `"-n"`, `cat`, un argument de plus (`"-f"`), un chemin littéral, une option `{ cwd }`, la même forme hors de `main.js`, et `"-c"` ailleurs dans `main.js`.
- **`READ_SESSION`** = `/\breadTextFile\(sessionFile\(configDir, [A-Za-z_]\w*\)\)/g`.
  - Seul l'appel exact `readTextFile(sessionFile(configDir, <id>))`, dans `main.js`, est admis. Tout autre `readTextFile` est refusé.
  - Formes refusées par test : un suffixe (`+ "/../../../etc/hosts"`, `.replace(…)`), `sessionFile("/etc", pid)`, un chemin littéral, la mention nue, et l'appel exact hors de `main.js`.
- **Garde `checking()`** : elle couvre de nouveau `exec` et `readTextFile`, en plus de `hc` et `openOverlay` (rappel de la revue de M1, fait). Elle s'applique au texte brut, donc aussi aux formes admises.
- **Appelants de `loadClaude`** : toute méthode qui appelle `loadClaude(` (hors sa déclaration `async loadClaude(`) doit d'abord rendre la main sur `if (checking()) return` **et** sur `if (window()?.visible === false) return`. Trois corps refusés par test : sans l'une des deux gardes, ou sans aucune.

**`"-c"` : tranché le 2026-12-07 (option a, reprise par lead sous mandat, journal 13:20 ; appliqué par `EXEC_TAIL` ci-dessus).** Le test de contenu de M1 refuse `"-c"` partout, pour écarter `sh -c`. Or cet appel en a besoin. M2 rouvre `exec`, fermé en M1.

| Option | Ce que fait le test | Coût |
|---|---|---|
| a. **appel entier autorisé** | M2 rouvre `exec` avec une seule forme permise : `exec("tail", ["-c", "4194304", <variable>])`, littéraux exacts et troisième élément un identifiant. Le test retire d'abord du texte chaque appel qui correspond exactement à cette forme, puis applique les règles de M1, `"-c"` compris, au reste. | une expression régulière de plus ; `"-c"` reste refusé partout ailleurs ; une mutation par écart (un autre nombre, `"-n"`, une autre commande) |
| b. `"-c"` permis dans tout `exec("tail", …)` | exception par commande | `exec("tail", ["-c", …, "-f", …])` passerait ; plus large que le besoin |
| c. `tail -c4194304` (option et valeur collées) | aucune exception | contourne la règle au lieu de l'ouvrir ; le test ne dit plus ce qui est permis |
| d. retirer `"-c"` des mots interdits | aucune exception | `sh -c` reste refusé, mais `exec("bash", ["-c", …])` ne serait plus refusé que par la liste des commandes |

**Recommandation : a.** La spec permet déjà `tail -c` (§4.2 et §4.7, « `exec` limité à `hc`, `armadai flow status --json`, `armadai --version`, `tail -c` ») : ce n'est pas un nouveau choix de conception, et il n'y a pas de question pour Dimitri. M2.1 écrit la forme permise et ses mutations :
- `"4194303"` au lieu de `"4194304"` ;
- `"-n"` au lieu de `"-c"` ;
- `exec("cat", …)` ;
- `"-c"` ailleurs dans le fichier.

Chacune doit rougir. M3 ajoute de la même façon ses deux formes d'`armadai` (`--version`, `flow status --json`).
- `context` = `input + cacheRead + cacheCreate`.
- `costUSD` vient de la dernière ligne `cost-state` dans la fenêtre, sinon `null`.
- `recognised: false` si la fenêtre ne contient aucune ligne `assistant` avec `usage`.
- `version` vient de la dernière ligne qui porte `version`, sinon de la session.
- Le dossier de config est `~/.claude` (`home()`). `CLAUDE_CONFIG_DIR` n'est pas suivi.

**Fixtures** (`test/fixtures/transcript/`), avec les clés réelles, des valeurs inventées distinctes deux à deux et aucun texte réel :
- `basic.jsonl` ;
- `cost-outside-window.jsonl` ;
- `renamed-usage.jsonl` (`usage` renommé en `token_usage`) ;
- `partial-first-line.jsonl` ;
- `wrong-types.jsonl` (`input_tokens: "12"`) ;
- `with-content.jsonl` (un `message.content` aux mots inventés, pour le test de non-fuite).

| Test (`transcript.test.js`, `sessions.test.js`) | Mutation |
|---|---|
| les quatre compteurs, le modèle et le coût viennent de la **dernière** ligne `assistant` et de la dernière ligne `cost-state` (deux lignes à valeurs distinctes) | prendre la première ligne |
| `context` = la somme des trois | omettre `cacheCreate` |
| aucune ligne `cost-state` dans la fenêtre : coût `null` | rendre `0` |
| clé renommée : `recognised: false`, la version lue, aucun nombre inventé | rendre `0` au lieu de `null` |
| type faux : cette valeur devient `null`, les autres restent | `Number(x)` au lieu d'un contrôle `typeof` |
| première ligne partielle écartée, la suivante lue (`try/catch` par ligne, aucune exception) | sortir du `catch` par `throw` au lieu de `continue` |
| fenêtre vide : non reconnue | `recognised: true` par défaut |
| « no text of the conversation reaches the output, even when the line carries one » : sortie égale, champ par champ, à `{model: null, input: 15, output: 26, cacheRead: 37, cacheCreate: 48, context: 100, costUSD: null, version: "9.9.9", recognised: true}` | renvoyer `message` ou la ligne entière |
| la session est celle du pid de premier plan | lire un autre pid |
| aucune session si `foreground` (un objet `{argv, cwd, name, pid}`) manque ou si son `pid` n'est pas un entier, si le fichier manque, n'est pas du JSON, porte un autre pid ou un `sessionId` hors de `/^[\w-]+$/`, ou si `get` ne rend pas du JSON | retirer le contrôle `s?.pid !== pid` |
| `sessionFile` refuse tout pid qui n'est pas un entier positif (`"../x"`, `"1"`, `0`, `-3`, `1.5`, `null`) | accepter une chaîne |
| `transcriptPath` sur un cwd avec `/` et `.` ; le `_` reste non décidé (spec) | ne remplacer que les `/` |
| `metricsFor` lit la fin du transcript de la session ; sans session, aucun `tail` ; `tail` qui ne rend rien donne `absent` | appeler `tail` avant `sessionFor` |
| règles `EXEC_TAIL`, `READ_SESSION`, garde `checking()` et appelants de `loadClaude` (ci-dessus) | chaque forme refusée listée doit rougir |

**Commit** : `feat: Claude Code transcript metrics`, puis `test: pin the session read, the transcript output and the loadClaude guard` (correctifs du rejet de guardian).

### Tâche M2.2 : vue des tokens (`cli-specialist`)

Livré dans `1b38a1b`, puis complété par `5381435` :
- **`isClaude(row)`** (`agents.js`, pur) : `row.programKey === "claude"`. C'est le seul prédicat pour Claude Code, utilisé par `claudeAgents` et par `metricRow`. `programKey` est `program.key` de `agents()`, ajouté à la ligne d'agent.
  - La valeur `"claude"` vient de la documentation (`herdr.d.ts`, extrait 2.5 : « e.g. "claude", "nvim", … ») et n'a **pas été mesurée**. L'essai de M2 la relève.
  - Test : vrai pour `claude` seulement, faux pour `pi` et pour `null`.
- **`claudeAgents(rows)`** (`agents.js`, pur) : `rows.filter(isClaude)`.
  - Test : sur `t1` (key `claude`), `t2` (`pi`), `t3` (nom sans key) et `t4` (sans `program`), seul `t1` est rendu.
- **`pruneClaude(results, rows)`** (`agents.js`, pur) : ne garde que les résultats des adresses qui sont encore des agents Claude Code ; les autres sont retirés.
  - Test : sur des résultats `t1`, `t2`, `t3` et des lignes `t1` (`claude`) et `t2` (`pi`), seul `t1` est gardé, et l'objet d'entrée n'est pas modifié.
- **`claudeLines(m)`** (`labels.js`, pur) donne les lignes sous un agent Claude Code dans Metrics. Textes validés en §9, Q4.
  - Avant la première lecture : `—`.
  - Session absente : `no session found in ~/.claude`.
  - Format non reconnu : `unknown format (Claude Code <version>)`.
  - Sinon, deux lignes : `<model> · context <n> · cost $<n.nn>`, puis `input <n> · output <n> · cache read <n> · cache created <n>`. Toute valeur `null` s'affiche `—`.
- **`TRANSCRIPT_LIMIT`** = `last 4 MiB of the transcript; totals are not complete`, affichée sous Metrics quand au moins un agent Claude Code est listé.
- **`refreshClaude(cx)`** (`main.js`) :
  - un minuteur de 10 s (`CLAUDE_MS = 10000`), lancé dans `init` hors des rôles `titlebar` et `lines`, plus une première lecture immédiate ;
  - il rend la main sur `checking()` puis sur `window()?.visible === false` ;
  - il rend aussi la main si une passe précédente lit encore (drapeau `this.reading`, posé avant `cx.spawn`, levé dans un `finally` de la passe, et aussi par `try { … } catch (e) { this.reading = false; throw e; }` autour de `cx.spawn`) : une passe plus longue que le minuteur ne s'empile pas ;
  - il élague `this.claude` par `pruneClaude` avant la passe ;
  - il appelle `loadClaude` pour chaque agent de `claudeAgents`, et range `{none: "absent"}` sur une exception.
  - Ces gardes ne sont couvertes que par la règle de texte « appelants de `loadClaude` » du test de contenu, et par l'essai : la vue ne se teste pas sous `node`. Le journal (14:44) note que les mutations du câblage de `main.js` restent vertes. Une exception levée par `cx.spawn` lui-même ne laisse plus le drapeau `reading` levé (`7705850`).
- **`metricRow`** : les deux lignes de tokens ne s'ajoutent sous la ligne d'un agent que si `isClaude(a)`.
- **README** (texte validé en §9, Q4) :
  - une puce sur ce qui est lu pour un agent Claude Code, avec la phrase `CLAUDE_CONFIG_DIR` ;
  - la phrase « starts no program other than `hc` … and `tail -c 4194304` on a transcript ».
- **CHANGELOG** : la ligne Metrics de `Added` est complétée (coût, `no session found in ~/.claude`, `unknown format (Claude Code <version>)`). Décision « Compléter (Recommandé) », texte en §9, Q11.

**Commit** : `feat: token and context view`.

**Essai de M2** (`trial.sh` + `TRIAL.md`, `mods/trial-armadai/`). Décision de Dimitri, 2026-12-07 : « Tes agents réels (Recommandé) » (§9).
- Dimitri regarde dans le panneau un de ses agents Claude Code réels, déjà lancés.
- Le mod n'en lit que des nombres (tokens, coût), le nom du modèle et la version de Claude Code.
- Le script ne lit ni ne copie aucun transcript ni fichier de session : il ne relève ni clé ni valeur.
- Le cas sans session se joue avec une session lancée sous un `CLAUDE_CONFIG_DIR` jetable.

Le critère 6 de la spec se vérifie par la comparaison à l'œil du point 5 ; les quatre compteurs restent couverts par les tests unitaires.

Ce que l'essai doit observer (`OBSERVED:`, ou `OK` sur une réponse de Dimitri), et qui ne se teste pas sous `node` :
1. **`program.key`** : la valeur réelle pour un agent Claude Code. Si ce n'est pas `"claude"`, aucune ligne de tokens ne s'affiche, et `isClaude` est à corriger.
2. **Le câblage** :
   - les deux lignes de tokens apparaissent sous un agent Claude Code, et sous aucun autre agent ;
   - la ligne de limite n'apparaît que si un agent Claude Code est listé ;
   - sous un agent Claude Code, `—` s'affiche d'abord, puis les chiffres en moins de 10 s.
3. **Pas de gel** : le panneau reste réactif pendant les lectures (listes, clics, fenêtre d'un terminal).
4. **Pendant un outil Bash et sur `--resume`** :
   - pendant qu'un agent exécute un outil Bash, le `foreground` de son terminal est l'enfant (A1.1, §8.2) : on note ce que montre la ligne (`no session found in ~/.claude` ou les derniers chiffres) ;
   - après un `claude --resume`, on note si les chiffres suivent la session reprise.
5. **Modèle et chiffres** comparés à l'œil avec ce que montre Claude Code dans cet agent (modèle, et contexte ou coût s'il les affiche).
6. **`no session found in ~/.claude`** pour une session lancée avec un `CLAUDE_CONFIG_DIR` jetable, dans sa propre commande (règle d'essai de `claude`).
7. **Fenêtre cachée et `check`** :
   - Herdr réduit : aucune lecture pendant deux cycles de 10 s au moins, puis reprise au retour ;
   - `herdr-app check` rend 0 sur la copie d'essai.

### Tâche M3.1 : couche ArmadAI, données (`adapter-specialist`, branche `feature/m3-armadai`)

Construite (`c756aa2`, puis `7b8e854`). Ce qui suit décrit ce code, lu le 2026-12-07 dans le clone (`mods/armadai/armadai-detect.js`, `armadai-flows.js`, `test/content.test.js`, `test/armadai-detect.test.js`, `biome.json`).

**Fichiers.**
- `contract/contract.json` et `contract/flow-status.example.json` : **copies octet pour octet** de celles d'armadai (tag qui contient A1, sinon `master`, dit dans le CHANGELOG). Un test les épingle par leur empreinte sha256. `biome.json` ignore `contract` (`"files": { "includes": ["**", "!**/node_modules", "!contract"] }`), pour que le formateur ne les réécrive jamais.
- `mods/armadai/armadai-contract.js` : `export default { … }`, égal à `contract/contract.json`.
- `mods/armadai/armadai-detect.js`. Les effets injectés sont `read(path)` (un lecteur de texte) et `runArmadai(args, cwd)` (le binaire `armadai`) ; l'état gardé s'appelle `memo` :

  ```js
  /** Root of the ArmadAI project of a cwd: the cwd, then at most 12 parents, stopping at home (included). Cached per cwd; a failing read counts as absent. */
  export async function projectRoot(cwd, { read, home, cache });
  /** The binary check, once (memo.ready), only after a first root is found, cwd = that root (spec §4.3 corrected). A rejecting runner gives false. */
  export async function binaryReady(root, { runArmadai, memo });
  /** The root the layer works on for a cwd, or null: no project (no call at all), or no binary. */
  export async function layerRoot(cwd, { read, runArmadai, home, cache, memo });
  ```

- `mods/armadai/armadai-flows.js` :

  ```js
  export function projectFlowStatus(doc);        // the document reduced to the contract's keys; a wrong type throws
  export function parseFlowStatus(stdout);       // -> {schema, session, runs} | {unknownSchema} | {error}
  export async function flowStatus(root, { runArmadai }); // runArmadai(FS.args, root); never throws: {error} on failure
  /** One refresh cycle: one flowStatus per project root of `cwds`, whatever the number of agents in it. */
  export async function flowsByRoot(cwds, io);  // io = the layerRoot io; -> Map(root -> flowStatus result)
  export function badge(terminal);               // `${labels[LABELS.flow]}/${labels[LABELS.step]}`, or null
  export function jobName(terminal);             // labels[LABELS.job] or null
  ```

  Chaque nom d'étiquette, de schéma et d'argument passe par `armadai-contract.js`, et la forme du document aussi : `projectFlowStatus` ne recopie que les clés de `flow_status.keys`. Aucun littéral de clé n'apparaît dans `armadai-detect.js` ni `armadai-flows.js`.
- `test/content.test.js` : **`layerViolations`**, une garde nouvelle sur les fichiers `armadai-*.js` (hors `armadai-contract.js` et `armadai-name.js`). `runArmadai` n'y est appelé que sous deux formes exactes, `runArmadai(["--version"], root)` et `runArmadai(FS.args, root)` ; `read` sous une seule, `read(markerPath(dir))`. Tout autre usage des deux noms (alias, référence gardée, argument passé à une autre fonction) est refusé, sauf dans un objet de paramètres ou d'arguments (`{ runArmadai, memo }`). Un test applique la garde aux vrais fichiers de la couche, après y avoir glissé un appel hors forme.
- `.github/workflows/contract.yml` :
  - déclenché par `workflow_dispatch` et `schedule: "0 6 * * 1"` ;
  - lit le dernier tag d'armadai avec `gh release list --repo Dr0drigues/armadai --limit 1` ;
  - récupère de ce tag, par `curl -fsSL` sur `raw.githubusercontent.com`, les deux fichiers `contracts/herdr-armadai/contract.json` et `contracts/herdr-armadai/flow-status.example.json` ;
  - compare chacun de son côté à sa copie dans `contract/` (`d69499d`) : un avertissement par fichier absent du tag, un échec si un fichier présent diffère, une sortie à 0 seulement si aucun ne diffère (six cas mesurés par le constructeur, puis par la revue de branche).

**Tests** (`test/armadai-*.test.js`, faux `read` et faux `runArmadai` qui journalisent `path`, puis `{args, cwd}`) :

| Test | Mutation |
|---|---|
| hors projet (aucun `project.yaml` jusqu'au home) : **aucun** appel à `runArmadai`, `--version` compris (critère 2, règle (b)) ; `layerRoot` rend `null` | appeler `binaryReady` avant la détection |
| un projet : `--version` une fois, dans la première racine trouvée ; trois cwd sur deux racines ne donnent qu'un seul `--version` (`memo`) | ne pas garder `memo.ready` |
| `flowsByRoot` : `flow status --json` avec `cwd` = la racine, une fois par racine et par cycle ; deux agents de la même racine donnent un seul appel (critère 7) | supprimer le regroupement par racine (`Set`) |
| remontée bornée à 12 niveaux et arrêtée au home (home avec ou sans `/` final) | borne à 13 ; ne pas s'arrêter au home |
| **`.armadai` lien, réinterprété** : le faux lecteur répond pour le chemin logique, comme l'app (mesure 8.1 : `readTextFile` suit le lien). Le test exige que **seul** `<cwd>/.armadai/project.yaml` soit demandé : aucune résolution de lien par le mod, aucun second chemin. Que l'app suive vraiment le lien se revoit à l'essai de M3. | demander un chemin résolu ou un second chemin (le journal des lectures diffère) |
| lecture qui lève : comptée absente, et mise en cache par cwd | propager l'erreur ; ne pas mettre en cache |
| `armadai` absent (`runArmadai` rejette) ou code non nul : couche invisible, aucun message, aucune exception | propager l'erreur |
| `schema` inconnu donne `unknownSchema` ; un type faux donne `{error}` | ignorer `schema` ; retirer le contrôle de type de `project` |
| contrat (côté mod, critère 10) : `armadai-contract.js` égale `contract/contract.json` ; les deux copies ont l'empreinte sha256 épinglée ; `parseFlowStatus(example)` ne lit que des chemins de `keys` (Proxy qui journalise les clés lues ; toute clé hors du contrat fait échouer) | lire `runs[].steps[].note` dans `armadai-flows.js` ; changer un octet d'une copie |
| `badge` et `jobName` lisent les noms du contrat | écrire `"armadai.flow"` en dur, ce qui doit faire rougir le test de littéraux |
| `layerViolations` : chaque forme refusée de sa liste de cas, et un appel hors forme glissé dans les vrais `armadai-detect.js` et `armadai-flows.js` | accepter tout appel `runArmadai(` ; retirer le contrôle « usage autre qu'un appel ou un paramètre » |

**Commit** : `feat: ArmadAI layer data (detection, flow status, labels)`.

### Tâche M3.2 : couche ArmadAI, vues (`cli-specialist`)

Construite ; ce qui suit décrit `90c8173`, relu le 2026-12-08 (`mods/armadai/main.js`, `armadai-flows.js`, `armadai-lines.js`, `test/content.test.js`, `README.md`, `CHANGELOG.md`).

**Fonctions ajoutées à la couche** (`armadai-flows.js`, pures) :

```js
/** The folder the recording hooks write in: `${root}/.armadai/state/claude`, the first segment taken from contract.project_marker. */
export function stateFolder(root);
/** One refresh cycle: the project root of each agent that has one, and the status of each root. */
export async function layerCycle(agents, io);   // -> { byAgent: Map(address -> root), flows: Map(root -> flowStatus result) }
/** The badge of an agent row, only for an agent that belongs to a project of the layer. */
export function agentBadge(row, byAgent);       // byAgent.has(row.address) ? badge(row) : null
/** The job name of a command row, only for a command whose parent belongs to a project of the layer. */
export function commandJob(row, byAgent);       // byAgent.has(row.parent) ? jobName(row) : null
```

**Module nouveau `armadai-lines.js`** (couche, pur) : `flowLines(result)` rend `{text, sub}[]` : une ligne par run (`<flow> #<lot>: <status>`), une par étape (`<sign> <step> (<agent>) <state>`), une par boucle (`<from> -> <to> x<times>`) ; `armadai flow status: unknown schema <schema>` pour un schéma inconnu ; aucune ligne sur `{error}` (la vue montre alors `—`). **Ce module lit les clés en clair** (`item.flow`, `item.lot`, `item.status`, `s.sign`, `s.step`, `s.agent`, `s.state`, `l.from`, `l.to`, `l.times`), contrairement à `armadai-detect.js` et `armadai-flows.js`. Il est protégé autrement : il ne reçoit que le document déjà réduit par `projectFlowStatus` aux clés du contrat, et le test `flowLines reads only paths of the contract's keys` (`test/armadai-flows.test.js`) l'enveloppe dans le Proxy `spy`, qui journalise chaque clé lue sous forme de chemin (`runs[].steps[].step`) ; le test échoue ensuite si un chemin lu n'est pas dans `flow_status.keys`, et exige que `runs[].loops[].times` ait été lu. Le Proxy ne refuse rien pendant la lecture : la vérification se fait après.

**Tests de M3.2** (`test/armadai-flows.test.js`, mesurés par les noms le 2026-12-08) :

| Test | Mutation |
|---|---|
| `flowLines writes runs, steps and loops from the example, and nothing from a failure` | écrire `x ${l.times}` ; rendre une ligne sur `{error}` |
| `flowLines reads only paths of the contract's keys` | lire `s.note` dans `armadai-lines.js` |
| `layerCycle: agents of one project share one call, an agent outside gets nothing (criterion 7)` | appeler `flowStatus` par agent |
| `layerCycle with no project makes no call and returns empty maps` | appeler `binaryReady` sans racine |
| `the state folder of a root is its .armadai/state/claude` | `state/codex` |
| `the badge shows for an agent of a project only; the job name for a command of such an agent only` | retirer `byAgent.has(…)` de `agentBadge` ou de `commandJob` |
| `the files under contract/ are byte copies of armadai's (a reformat goes red)` (empreintes en clair, celles d'armadai `ea3be15`) | reformater `contract/contract.json` |

**Vue (`main.js`).**
- Ordre des sections : Agents, Long commands, Metrics, puis **Flows après Metrics** (**[texte validé]**, 2026-12-07), affichée seulement si au moins une racine a un statut.
- **Effets de la couche** : `layerIo()` rend `null` sous `checking()`, sinon un seul objet :

  ```js
  layerIo() {
    if (checking()) return null;
    return {
      runArmadai: (args, cwd) => exec("armadai", args, { cwd }),
      read: (path) => readTextFile(path),
      home: home(),
      cache: this.roots,
      memo: this.binary,
    };
  }
  ```

  `runArmadai` et `read` sont seulement passés à `layerCycle(rows, io)`, jamais appelés par `main.js` (contrainte du reviewer de M3.1).
- **Cycle** : `refreshLayer(cx)` lance `layerCycle` dans le minuteur `REFRESH_MS` existant (3 s), sans minuteur à lui ; il rend la main sous `checking()` (par `layerIo()`), si un cycle tourne déjà (`layerBusy`, levé dans un `finally`, et par un `catch` autour de `cx.spawn`), ou fenêtre cachée.
- **Surveillance** : `syncWatches` garde un `watchFolder(stateFolder(root))` par racine affichée et annule celui d'une racine partie ; `armWatch` rend la main sous `checking()` et fenêtre cachée, réarme la surveillance après chaque changement et relance `refreshLayer`. Un refus (plus de 64 surveillances) ou un dossier absent laisse le cycle de 3 s faire le travail.
- **Fenêtre cachée** : `refresh` appelle `stopWatches()` (toutes les surveillances annulées) et vide le cache des racines (`this.roots.clear()`), pour relire les projets au retour ; un cycle en cours ne réarme aucune surveillance si la fenêtre s'est cachée pendant qu'il tournait. Ce comportement de la vue ne se teste pas sous `node` : il se revoit à l'essai.
- **Badge** : `agentBadge(a, this.layer.byAgent)` sur la ligne d'un agent ; **nom de commande** : `commandJob(c, this.layer.byAgent) ?? commandName(c)`.
- **Lecteur de session renommé** : dans `loadClaude`, l'effet passé à `metricsFor` s'appelle `readSession` (et non plus `read`) : `readSession: (pid) => readTextFile(sessionFile(configDir, pid))`. `sessions.js` prend `readSession` ; ainsi `read(` est refusé dans `sessions.js` comme dans tout fichier hors de la couche et de `main.js`, sans exception par fichier.

**Règles ajoutées au test de contenu** (`test/content.test.js`) :
- **Formes d'effets dans `main.js`** : `EXEC_ARMADAI` = `/\brunArmadai: \(args, cwd\) => exec\("armadai", args, \{ cwd \}\),?/g` et `READ_PATH` = `/\bread: \(path\) => readTextFile\(path\),?/g`. `formViolations` exige chacune **exactement une fois** dans `main.js` (« appears N times, expected 1 ») et refuse chacune dans tout autre fichier. Elles sont retirées du texte avant les autres règles ; la garde `checking()` s'applique au texte brut, donc à elles.
- **`main.js`** :
  - tout appel `read(` restant est refusé (`forbidden read( call`) ;
  - un `read` sorti d'un objet est refusé (`read taken out of an object`) : `io.read`, `const { read } = io`, `const { read: r } = io` ;
  - `nameViolations` admet les imports de `./armadai-flows.js`, `./armadai-lines.js` (et des autres modules `armadai-*`) dont les noms importés ne contiennent pas `armadai` ; un `runArmadai` restant tombe sous le refus de `/armadai/i`.
- **Hors de `main.js` et des fichiers `armadai-*`**, sans exception par fichier : `runArmadai` refusé (`runArmadai outside the layer`), accès membre `.read` refusé (`member read outside the layer`), appel `read(` refusé (`read call outside the layer`).
- **Dans la couche** (`layerViolations`) : en plus des formes exactes de M3.1, tout accès membre `.read` ou `.runArmadai` (`io.read(…)`, `o?.runArmadai`, `const f = io.read`) est refusé (`member access`), y compris glissé dans les vrais `armadai-flows.js` et `armadai-detect.js`.
- **`watchFolder`** : seulement `watchFolder(stateFolder(<ident>))`, seulement dans `main.js`, derrière `if (checking()) return` (la garde couvre désormais `watchFolder`), et jamais autrement qu'en appel direct. Refusés par test : `watchFolder("/")`, `watchFolder(root)`, `watchFolder(stateFolder(root) + "/..")`, `watchFolder(stateFolder(a.b))`, un second argument, la forme hors de `main.js`, hors garde, et `const w = watchFolder`.

| Mutation | Refus attendu |
|---|---|
| une seconde copie de la forme `EXEC_ARMADAI` dans `main.js` | `the runArmadai form appears 2 times, expected 1` |
| `x: exec("armadai", ["rm"], { cwd })` ajouté | `forbidden exec` |
| `{ cwd: "/" }` à la place de `{ cwd }` | `forbidden exec`, mention d'`armadai`, forme 0 fois |
| `y: this.io.read("/etc/hosts")` | `forbidden read( call` |
| `io.runArmadai(["x"], r)` dans une fonction de `main.js` | mention d'`armadai` hors de l'import |
| `readTextFile(path + "x")` dans la forme | `forbidden readTextFile`, forme 0 fois |
| `layerIo` sans sa garde | `exec call not behind checking()` |
| la forme d'effets dans `agents.js` ou `armadai-flows.js` | `the … form outside main.js` |
| `io.read("/etc/hosts")` dans `agents.js` ; `(read) => read(1)` dans `agents.js` ; `io?.runArmadai` dans `labels.js` ; `read(1)` dans `sessions.js` | `member read`, `read call`, `runArmadai outside the layer` |
| `const { read: r } = io;` dans `main.js` | `read taken out of an object` |
| `io.read(…)` glissé dans `armadai-flows.js` | `read member access` |

**Formes de contournement laissées ouvertes**, sous mandat (2026-12-07) : la déstructuration dans les paramètres d'une fonction, dans la couche comme hors d'elle (`{ read: x }` dans les paramètres d'une fonction de `sessions.js`, relevé par la validation de M3), et l'accès par crochets (`io["read"]`) ne sont pas refusés. C'est cohérent avec la portée que le README donne au test (« it guards against an accidental drift, not against a hostile change ») ; ce n'est pas une garde contre un changement hostile.

**README, « ArmadAI layer »** : **[texte validé]**, 2026-12-07, recopié de `90c8173` :

> The layer only shows for an agent whose folder, or one of its parents (at most 12 levels up, and not above your home folder), holds `.armadai/project.yaml`, and only when an `armadai` binary is in your `PATH`. Otherwise nothing of it is visible and it runs nothing. It calls the `armadai` binary, which has its own license and is not redistributed by this mod: `armadai --version` once (after the first project is found), then `armadai flow status --json` every 3 seconds and whenever its state folder changes, once per project root, in that root. It reads `<ancestor of the agent's folder>/.armadai/project.yaml` (existence only) and watches `<root>/.armadai/state/claude` for changes. It shows the flows (runs, steps, loops), a `<flow>/<step>` badge from the labels of the agent's terminal, and the name of a long command from its `armadai.job` label. The names it relies on (labels, keys of `flow status --json`) come from `contract/contract.json`, copied from armadai at the commit named in the changelog.
>
> While Herdr's window is hidden, the layer runs nothing and watches nothing.
>
> An agent working in a git worktree that has no `.armadai` folder of its own shows no badge and no flows: in this version, the layer does not follow a worktree back to its main checkout.

Fin de la phrase de « What it reads and runs », **[texte validé]**, 2026-12-07 : « …and starts no program other than `hc`, with the verbs `ls`, `get` and `read` only, `tail -c 4194304` on a transcript, and `armadai` with `--version` and `flow status --json` only (see ArmadAI layer). »

**Limite des worktrees** : décision de Dimitri (2026-12-07) : elle est dite dans le README pour 0.1.0 ; suivre un worktree jusqu'à son checkout principal se cadrera plus tard.

**CHANGELOG** : la ligne de la couche et celle de la provenance du contrat (commit `ea3be15`), **[texte validé]**, recopiées en §9, Q11. **Pas de version ni de tag à la fusion de M3** : `v0.1.0` se pose après la fusion de M4 (spec §4.6, Dimitri, « Après, avant la 0.1.0 »).

**Commit** : `feat: flows view and ArmadAI badges`.

**Essai de M3** (`trial.sh` + `TRIAL.md`, copie `mods/trial-m3/`, éléments `trial-*`). Contraintes :
- **Moins de 10 minutes au total** (Dimitri, 2026-12-07 : « Tes tests sont trop long »).
- **Une capture par étape**, avec ses questions posées tout de suite (Dimitri, 2026-12-08 : « ça copies un screenshot par étape et les questions spécifiques données par image plutôt […] ça évite de me demander de retenir ») ; aucune phase « regarde, puis réponds de mémoire ». Cette règle vaut aussi pour la sonde de M4.1 et l'essai de M4.
- **Le faux `armadai` est appelé par un chemin absolu**, que `trial.sh` réécrit dans la copie d'essai (dans la forme `EXEC_ARMADAI` de la copie seulement). Raison : `exec` de Herdr prend l'environnement réel de l'utilisateur (AGENTS.md l. 1444 : « `exec(cmd, args, { cwd, on, timeout })` (the user's real environment; […]) »), et une app lancée par le Finder charge le `PATH` du shell de connexion (AGENTS.md l. 1024 : « Finder launches load the login shell's PATH, with the usual install folders as a fallback. ») : un `PATH` posé par le script n'atteint pas le mod.

Ce que l'essai observe (liste du reviewer de la branche) :
1. Critère 2 : un agent hors projet n'a ni badge ni Flows, et le faux `armadai` ne journalise aucun appel pour lui.
2. Critère 7 : deux agents, l'un dans un projet `herdr: true` et l'autre non ; seul le premier a la couche ; le faux `armadai` reçoit `--version` une fois, puis `flow status --json`, `cwd` = la racine, une fois par cycle.
3. Critère 8 : la section Flows, après Metrics, liste runs, étapes et boucles comme `flow status --json` les rend (`write -> check x2`), et change en 10 s au plus après une délégation marquée (surveillance du dossier d'état, sinon cycle de 3 s) ; le badge suit un `hc label` en 10 s au plus.
4. Le nom `armadai.job` remplace la ligne de commande d'une commande longue lancée par un agent du projet.
5. Fenêtre de Herdr réduite : aucun appel au faux `armadai` pendant au moins deux cycles, puis reprise au retour.
6. `.armadai` lien d'un worktree : lu (le test unitaire ne simule que le chemin logique) ; un worktree sans `.armadai` propre n'a pas de couche, comme le dit le README.
7. `herdr-app check` rend 0 sur la copie d'essai.

### M4 : thème pirate (spec §4.8, critères 11 à 20)

Une PR, branche `feature/m4-theme`, tirée de `master` **après la fusion de M3** (M4.2a touche le même test de contenu que M3.2, et M4.3 habille la vue Flows). Seule M4.1 se joue avant, car elle ne commite rien.

Règles propres à M4, en plus de la section 1 :
- **Originalité** (Dimitri, 2026-12-07 : « 100% original (je suis très à cheval sur la propriété intellectuelle) ») : aucune image n'est faite d'après une image existante, l'œuvre d'un artiste, le mod de référence ou une franchise. Personne ne recopie la palette ni les noms du mod de référence. Le constructeur qui dessine ne l'ouvre pas.
- **Animation native d'abord** : `.loop("opacity")` pour le fondu entre deux images, `.loop("left"|"top")` pour le tangage et les vagues ; ni `.spin`, ni `.transition`, ni `.frames` (le test de contenu les refuse, M4.3). Aucune minuterie d'animation. Si M4.1 ou l'essai juge le natif trop pauvre, lead s'arrête et revient à Dimitri avec le coût mesuré : personne n'adopte une minuterie. M4.1 a mesuré que le natif coûte environ six fois plus qu'une minuterie de 500 ms (13,6 % contre 1,9 % d'un cœur, 10 lignes) ; Dimitri a gardé le natif, sous une borne de 15 % (Q16). **Remplacé par M4.6** : aucun `.loop` ni `ANIM` dans le mod ; poses au rafraîchissement de 3 s ; le test de contenu refuse `.loop(`.
- **Borne de CPU** (critère 18, Q16) : 15 % d'un cœur au plus pour le processus Herdr, 10 agents, panneau visible ; 1 % au plus Herdr réduit (Q18). Le coût est par image dessinée, pas par ligne (§8.4) : une animation de plus par navire ne le multiplie pas, mais la marge mesurée n'est que de 1,4 point. Un constructeur qui ajoute une animation hors de la liste de M4.3 le signale.
- **Contenu d'un SVG** : liste fermée (M4.2a). 8 KiO au plus par fichier. Un seul texte admis : le `<title>` de chaque image (M4.2a, point 2, « Titre » ; Dimitri, 2026-12-08, « Autoriser un titre »).
- **Textes** : les 13 textes validés (§9, Q12), dans `labels.js` seulement. Tout texte nouveau passe par Dimitri avant d'entrer dans le code (Q12 et Q14). Les titres des images sont des textes nouveaux : §9, Q19.
- **Mesures de processus** : `/bin/ps`, jamais `ps`.

#### Tâche M4.1 : mesures dans Herdr (`adapter-specialist`)

**Faite le 2026-12-08.** Résultats en §8.4. Ce qui suit décrit la sonde telle qu'elle a été planifiée.

**But.** Mesurer avant tout dessin ce que Herdr rend et ce que coûte chaque mécanisme, et évaluer `svglint`. Rien n'est commité : les sondes vivent seulement dans la copie d'essai `~/.config/herdr-app/mods/trial-armadai/` (règle d'essai), écrite et retirée par `trial.sh`.

**Qui joue quoi.** Le spécialiste écrit `trial.sh` et `TRIAL.md` (anglais) dans un dossier jetable (`scratch.sh new herdrmod-m4-probe`). Lead les remet à Dimitri, qui lance le script dans un terminal de sa Herdr.app et colle le résumé. Le spécialiste consigne les résultats en §8.4, datés, avec la sortie vue. L'évaluation de `svglint` se joue par le spécialiste lui-même, hors de Herdr (voir le point 7).

**La sonde.** Un mod `trial-armadai` (`place: "none"`, ouvert par `herdr-app do mod.open --name trial-armadai`) que le script écrit dans la copie d'essai, avec des images de sonde dessinées par le script (formes géométriques simples, jetables, jamais commitées). Elle **n'écrit aucun fichier** : elle affiche ce qu'elle lit, et le script pose ses questions à Dimitri (`y/n` ou texte), qu'il relève en `OBSERVED:`. Elle n'a besoin d'aucun agent réel : elle dessine N lignes factices.

**Éléments créés** (imprimés avant le premier) : le dossier `~/.config/herdr-app/mods/trial-armadai/` (avec `light/` et `dark/`), une overlay de ce mod, un dossier jetable sous `$TMPDIR`. Le script compare la liste de `mods/` avant et après, retire le dossier par `trash` sur son chemin exact.

**Ce qu'il faut relever** (§8.4), avec la décision que chaque mesure commande :

| # | Mesure | Ce qu'elle décide |
|---|---|---|
| 1 | `image("mods/trial-armadai/light/a.svg")` d'un SVG multicolore : affiché, couleurs gardées, taille rendue pour un `viewBox` donné et un `.w()`/`.h()` | `image()` pour les navires ; sinon retour à Dimitri avant tout dessin (spec §4.8) |
| 2 | Le même fichier par `svg()` : teinté d'une seule couleur ? Que fait `text_color` à un SVG multicolore ? | consigné seulement (la décision `light/`/`dark/` est prise) |
| 3 | **Sous-dossiers** `light/` et `dark/` : l'image s'y lit ; `herdr-app check` rend 0 avec ces deux dossiers | la règle d'entrées de M4.2a ; s'ils ne sont pas lus, retour à Dimitri |
| 4 | **Fondu natif** : deux `image()` superposées, la seconde en `.loop("opacity", {from: 0, to: 1, period: 1600})` : le fondu se voit-il, y a-t-il un scintillement au premier affichage ? | le fondu à deux images ; un scintillement revient à Dimitri |
| 5 | **Tangage** : `.loop("top", {from: 0, to: 2, period: 2400})` et `.loop("left", …)` sur une image dans une ligne : bouge-t-elle sans décaler ses voisines ? Faut-il un positionnement absolu ? | la mise en page d'une ligne de la flotte |
| 6 | **Mode** : valeur de `settings()?.dark` (affichée), puis Dimitri change le mode de Herdr : la valeur et l'image affichée changent-elles sans recharger ? `themes()` donne-t-il `light` du thème courant ? | la lecture du mode dans `render` ; si `settings()` n'a pas `dark`, repli par `themes()`, consigné |
| 7 | **`svglint` 4.2.1** (hors Herdr, dans le dossier jetable, `npm install --no-save svglint@4.2.1`) : peut-il exprimer chaque point de la liste fermée de M4.2a (éléments, attributs par élément, valeurs, `url(#id)` seul, refus des commentaires, `<!DOCTYPE>`, instructions de traitement, entités) et refuser un XML mal formé (balise non fermée, balises croisées) ? Combien de paquets ajoute-t-il au lock (`npm ls --all --parseable` compté) ? | Q15 : `svglint` en devDependency, ou le petit vérificateur strict ; aucun paquet n'entre au lock avant la réponse de Dimitri |
| 8 | **CPU** : `/bin/ps -o %cpu= -p <pid de Herdr>` chaque seconde, panneau visible, pour 1, 5 et 10 lignes, dans trois cas : images fixes, animation native (fondu + tangage par ligne), et minuterie de référence (`cx.timer.every(500)` qui échange les images, **sonde seulement**, jamais adoptée) ; 2 passes de 10 s par cas (version courte : Dimitri, 2026-12-08, « Version courte (Recommandé) », après « Tes tests sont trop long » ; on rallonge seulement si les passes diffèrent de plus d'environ 30 %, `--passes` et `--pass-secs` restent des options) ; moyenne et maximum | la borne du critère 18, que Dimitri fixe sur cette mesure (Q16, après M4.1) |
| 9 | Fenêtre de Herdr réduite 10 s en animation native puis 10 s en images fixes (version courte, même décision) : le CPU des cas « natif » retombe-t-il au niveau des images fixes ? | la phrase « stop when not shown » vérifiée |

Le spécialiste trouve le pid de Herdr par `/bin/ps -axo pid=,comm=` et le nomme dans `TRIAL.md` ; il ne devine pas le nom du processus.

**Tests et mutation.** Aucun test : c'est une mesure. Le guardian relit `trial.sh` : chemin exact de la copie, aucun `rm -r`, aucune écriture hors de la copie et du dossier jetable, aucune lecture de contenu de conversation.

#### Tâche M4.2a : test de contenu, images et règles de M4 (`adapter-specialist`)

Faite avant les images, pour qu'elles naissent sous la garde. Fichiers : `test/content.test.js`, un module nouveau `test/svg-rules.js`, le **vérificateur maison** (hors d'un fichier `*.test.js` : importer un fichier de test rejoue ses tests), et ses cas dans `test/svg.test.js` (Q15, Dimitri, 2026-12-08, « Vérificateur maison ») : aucun paquet nouveau au lock, `svglint` n'entre pas.

**1. Entrées du dossier du mod** (`entryViolations`, change). Aujourd'hui elle n'admet que des fichiers simples `.js`, `.json` ou `.svg` à la racine du mod. Elle admet désormais exactement :
- à la racine : des fichiers simples `.js`, `.json`, `.svg`, non cachés (inchangé) ;
- deux dossiers réels, `light` et `dark` (pas un lien : `Dirent.isDirectory()` est faux pour un lien), qui ne contiennent que des fichiers simples `.svg`, non cachés, sans sous-dossier ;
- `light/` et `dark/` portent **les mêmes noms de fichiers** (chaque image a ses deux versions).

`readEntries` descend dans ces deux dossiers seulement ; `readMod` lit leurs fichiers sous le nom `light/<f>` et `dark/<f>`, pour que toutes les règles (dont `svgViolations`) les voient.

| Mutation | Refus attendu (message qui nomme l'entrée) |
|---|---|
| un troisième dossier `extra/` | `extra: not a plain .js, .json or .svg file` (message inchangé) |
| `light/` qui est un lien vers un dossier | refusé |
| un `.js` ou un `.png` dans `dark/` | refusé |
| un sous-dossier `light/x/` | refusé |
| un `.hidden.svg` dans `light/` | refusé |
| `ship-sail-1.svg` dans `light/` seulement | nom sans sa paire, nommé |
| `readEntries` qui ne descend plus dans `light/` | le test « les dossiers sont lus » rougit (sur un dossier jetable en M4.2a ; l'assertion « au moins un fichier dans `light/` et dans `dark/` du vrai mod » est ajoutée par M4.2b, voir là) |

**2. Contenu d'un SVG** (`svgViolations(name, text)`, nouveau, appliqué à chaque `.svg` du dossier, racine comprise). Liste fermée (décision de Dimitri, 2026-12-07) :
- **Forme** : le fichier commence par `<svg ` et n'est fait que de balises et d'espaces : aucun texte entre les balises **sauf le texte du seul `<title>`** (voir « Titre » ci-dessous), aucun commentaire `<!--`, aucune `<!DOCTYPE`, aucune instruction `<?`, aucune section `<![CDATA[`, aucune entité `&`. Chaque balise ouverte est fermée dans l'ordre (pile), ou auto-fermée. 8192 octets au plus.
- **Éléments admis** : `svg`, `g`, `defs`, `path`, `rect`, `circle`, `ellipse`, `line`, `polyline`, `polygon`, `linearGradient`, `radialGradient`, `stop`, et `title` à la seule place décrite ci-dessous. Tout autre est refusé, en particulier `text`, `style`, `use`, `image`, `script`, `foreignObject`, `a`, `metadata`, `desc`, et tout nom à préfixe (`sodipodi:namedview`).
- **Titre** (ajouté le 2026-12-08 ; décision de Dimitri, « Autoriser un titre », après que `npx biome ci .` a refusé les 32 images par `lint/a11y/noSvgWithoutTitle` ; options écartées : couper la règle pour les images, sortir les dossiers de Biome). Forme étroite, pour garder ce que la règle « aucun texte » protégeait :
  - **où** : chaque `.svg` du dossier du mod (racine, `light/`, `dark/`) porte un `title`, et un seul, **premier enfant** de `<svg>` : entre `<svg …>` et `<title>`, des espaces seulement. Un `title` ailleurs (second `title`, dans un `g`, après une forme) est refusé ; un fichier sans `title` premier enfant aussi. « Exactement un » découle de « seulement comme premier enfant » plus « obligatoire » ;
  - **écriture** : exactement `<title>texte</title>` : aucun attribut, jamais auto-fermé (`<title/>`), aucun élément dedans ;
  - **texte** : `^[A-Za-z]+(?:(?:, | |-)[A-Za-z]+)*$`, de 1 à 48 caractères (40 au départ ; porté à 48 par lead sous mandat le 2026-12-08, pour le titre de 42 caractères de Q19) : des mots de lettres ASCII séparés par une espace, `, ` ou `-`. Donc ni chiffre, ni `/`, `:`, `.`, `'`, `#`, `(`, `&`, `<`, `>`, ni espace en tête, en fin ou doublée, ni caractère hors ASCII, ni titre vide (Biome refuse aussi un titre vide) ;
  - **`role` et `aria-*`** restent refusés, comme tout attribut hors liste, sur `svg`, sur `title` et ailleurs : le titre est la seule voie ouverte ;
  - pourquoi cette forme : sans `/`, `:`, `.` ni chiffre, un titre ne peut porter ni chemin de machine, ni URL, ni `data:`, ni nom de fichier, ni version ou date d'éditeur. Les noms interdits sont cherchés dans tout le texte du fichier, titre compris (point 5, déjà vrai : `nameListViolations` lit le fichier entier). Les mots que les règles du dossier refusent dans tout fichier, par exemple `run`, `hc`, `exec`, `self`, `eval`, `fetch`, `timer`, `armadai`, le sont aussi dans un titre, avec leur propre message : les titres de Q19 les évitent ;
  - texte de chaque titre : §9, Q19 (tranchée le 2026-12-08 ; 16 titres, le même en `light/` et en `dark/` ; table en M4.2b).

Extrait de la documentation de Biome, lu le 2026-12-08 par l'architecte (https://biomejs.dev/linter/rules/no-svg-without-title/, lu au travers de l'outil de lecture de page, qui résume : les phrases ci-dessous sont celles qu'il a citées entre guillemets) : la règle « accepts a non-empty `<title>` as the first child » ; avec un rôle d'image, « an `aria-label` attribute, or an `aria-labelledby` value that matches a child element's `id` » ; « Decorative SVGs marked with `aria-hidden="true"` or `role="presentation"` are ignored ». Exemple refusé par la page : un `<title>` dans un `<g>` après deux `<rect />`. La page ne dit pas si elle vise les fichiers `.svg` seuls ; c'est mesuré par lead (`npx biome ci .` refuse les 32 fichiers). **À mesurer par le constructeur de M4.2b** : `mise exec -- npx biome ci .` rend 0 avec les titres.

Le titre dans le vérificateur (`svgViolations`) :

```mermaid
flowchart LR
  OPEN["balise ouvrante lue"] -->|"el = title"| WHERE{"pile = [svg] et aucun enfant de svg avant ?"}
  WHERE -->|"non"| R1["refus : title not the first child of svg"]
  WHERE -->|"oui"| FORM{"sans attribut, pas auto-fermé ?"}
  FORM -->|"non"| R2["refus : title with attributes or self-closing"]
  FORM -->|"oui"| TXT["lecture collante : texte puis </title>"]
  TXT -->|"autre chose qu'un texte puis </title>"| R3["refus : title not closed right after its text"]
  TXT -->|"texte hors forme, ou > 48"| R4["refus : title text outside its form"]
  TXT -->|"ok"| NEXT["suite : la règle « aucun texte » vaut pour tout le reste"]
  END["fin du fichier"] -->|"aucun title premier enfant"| R5["refus : no title as the first child of svg"]
```

Ce qu'il faut regarder : le texte du titre est consommé par la branche `title` seule ; partout ailleurs, `text between tags` reste refusé tel quel. Messages proposés (préfixés du nom du fichier, comme les autres) : `no <title> as the first child of <svg>`, `<title> not the first child of <svg>`, `<title> with attributes or self-closing`, `<title> not closed right after its text`, `title text outside its form`.
- **Attributs admis, avec la forme de leur valeur** :
  - `xmlns`, sur `svg` seulement, valeur exacte `http://www.w3.org/2000/svg` (la seule occurrence de `http` admise) ;
  - `viewBox` (quatre nombres), `width`, `height`, `x`, `y`, `x1`, `y1`, `x2`, `y2`, `cx`, `cy`, `r`, `rx`, `ry`, `fx`, `fy`, `offset`, `stroke-width` : un nombre, éventuellement suivi de `%` ;
  - `d` : lettres de commande de chemin, chiffres, espaces, `,`, `.`, `-`, `e` ; `points` : chiffres, espaces, `,`, `.`, `-` ;
  - `fill`, `stroke`, `stop-color` : `#` suivi de 3, 4, 6 ou 8 chiffres hexadécimaux, `none`, `currentColor`, ou `url(#<id>)` (pour `fill` et `stroke` seulement) ;
  - `opacity`, `fill-opacity`, `stroke-opacity`, `stop-opacity` : un nombre entre 0 et 1 ;
  - `fill-rule` : `nonzero` ou `evenodd` ; `stroke-linecap` : `butt`, `round`, `square` ; `stroke-linejoin` : `miter`, `round`, `bevel` ; `gradientUnits` : `userSpaceOnUse` ou `objectBoundingBox` ;
  - `id`, sur `linearGradient` et `radialGradient` seulement : `^[a-z][a-z0-9-]*$`, et chaque `url(#id)` désigne un `id` du même fichier.
- Tout autre attribut est refusé, en particulier `style`, `class`, `href`, `xlink:href`, `transform`, `on*`, et tout attribut à préfixe (`inkscape:label`). Les attributs géométriques et `stroke-width`, `stop-color`, `offset` sont la part « formes » et « dégradés » de la liste de Dimitri ; `transform` en est exclu (non demandé ; un dessin s'écrit en coordonnées absolues).

Comme aucun texte n'est admis et que chaque valeur a sa forme, `data:`, `@import`, une adresse `http(s)`, un chemin de machine (`/Users/…`) ou une métadonnée d'éditeur ne peuvent pas passer : chacun a quand même son cas de test.

| Mutation (un fichier par cas, chaque refus nomme le fichier) | Critère |
|---|---|
| `<script>`, `<image href="x.png"/>`, `<foreignObject>` | 12 |
| `<a href="https://x">`, `fill="url(http://x)"` | 12 |
| `<text>x</text>` | Dimitri |
| `<style>@import url(x.css);</style>` | Dimitri |
| `<use href="other.svg#a"/>` | Dimitri |
| `fill="url(data:image/png;base64,AA)"` | Dimitri |
| `<rect onload="x()"/>` | Dimitri |
| `<!DOCTYPE svg>` en tête ; `<!-- /Users/x/drawing.svg -->` | Dimitri |
| `<sodipodi:namedview/>`, `inkscape:label="x"`, `<metadata/>` | Dimitri |
| `id="Users-x"` sur un `rect` ; `transform="rotate(3)"` | liste fermée |
| fichier de 8193 octets | 8 KiO |
| `<g><rect/>` (balise non fermée) ; `<g><path></g></path>` (croisées) | 12, XML bien formé |
| `fill="url(#nope)"` sans dégradé `nope` | liste fermée |

Le vérificateur se teste aussi en positif : un SVG qui utilise chaque élément et chaque attribut admis passe. Mutation du vérificateur lui-même : retirer la pile (les balises croisées passent) ou ajouter `text` à la liste doit faire rougir un cas.

**Cas du titre** (ajoutés le 2026-12-08 par l'`adapter-specialist`, dans `test/svg.test.js` ; un fichier par cas, chaque refus comparé en ligne entière, nom du fichier compris) :

| Refusé | Message attendu |
|---|---|
| aucun `title` | `no <title> as the first child of <svg>` |
| `<rect/>` puis `<title>Ship</title>` | `<title> not the first child of <svg>` (et `no <title> as the first child of <svg>`) |
| deux `title` de suite | `<title> not the first child of <svg>` |
| `<g><title>Ship</title></g>` premier enfant | `<title> not the first child of <svg>` (et `no <title> …`) |
| `<title lang="en">Ship</title>` ; `<title/>` | `<title> with attributes or self-closing` |
| `<title>Ship<rect/></title>` | `<title> not closed right after its text` |
| `<title></title>` ; ` Ship` ; `Ship ` ; `Ship  at` | `title text outside its form` |
| `/Users/x/ship.svg` ; `https x` avec `:` ; `data:image` ; `ship.svg` ; `Ship 2` ; `Ship v1` avec un chiffre ; `Ship's` ; `Ship (old)` ; `Navire à l'ancre` (hors ASCII) | `title text outside its form` |
| un titre de 49 caractères | `title text outside its form` |
| `role="img"`, `aria-label="Ship"`, `aria-hidden="true"` sur `svg` ; `id="t"` sur `title` | `attribute … not in the list` (ou `<title> with attributes…`), message existant |
| `<desc>Ship</desc>` | `element <desc> not in the list` |
| `<rect/>x` (texte hors du titre, le titre étant présent) | `text between tags`, inchangé |
| `<title>Black Pearl at anchor</title>` | `forbidden name "black pearl"` (`nameListViolations`, point 5) |

Acceptés : `<title>Ship at anchor</title>` premier enfant ; le même avec un saut de ligne entre `<svg …>` et `<title>` ; un titre avec `, ` et `-` (`Ship, flag up-high`) ; un titre de 48 caractères exactement ; le plus long titre réel, `Ship with flag up, needs you, second frame` (42) ; et, pour le point 4, `themeViolations("light/a.svg", <svg avec <title>Ship at anchor</title>>)` rend `[]`.

Fixtures existantes : chaque SVG de fixture qui doit passer (`TRIVIAL` de `content.test.js`, le SVG positif « chaque élément et attribut » de `svg.test.js`, …) reçoit un titre ; les listes exactes attendues qui changent (par exemple « the rules read the .svg files of light/ and dark/ as well as the root », où `icon.svg` vaut `<g/>`) sont mises à jour ligne à ligne, et chaque ligne ajoutée est nommée dans le rapport. Le positif « chaque élément » ajoute `title`.

Mutations du vérificateur, chacune doit rougir un cas nommé : retirer le contrôle « premier enfant » (rouge : `rect` puis `title`, deux `title`) ; rendre le titre facultatif (rouge : aucun `title`) ; élargir le texte à `[^<>&]*` (rouge : chemin, `:`, chiffre) ; retirer la borne de 48 (rouge : 49 caractères) ; la ramener à 40 (rouge : le titre de 42) ; ajouter `role` aux attributs connus (rouge : `role="img"`) ; laisser la branche `title` avaler tout texte jusqu'à `</title>` quel qu'il soit (rouge : `<title>Ship<rect/></title>`) ; faire lire à la règle des textes thématisés tout le texte d'un fichier au lieu de ses seuls littéraux (rouge : le positif `themeViolations` avec `Ship at anchor`).

**Commit** (en plus des deux de M4.2a, sur la même branche) : `test: one plain title as the first child of each SVG`.

**3. Minuteries** (critère 15). Dans tout le dossier du mod, `cx.timer.every(` n'est admis que dans `main.js` et seulement sous deux formes, `cx.timer.every(REFRESH_MS,` et `cx.timer.every(CLAUDE_MS,` ; `setInterval`, `setTimeout` et toute autre méthode de `cx.timer` sont refusés. `frames.js` et `armadai-chart.js` n'importent rien d'autre que des modules du mod et ne lisent pas l'horloge (`Date`, `performance` refusés dans ces deux fichiers). Mutations : `cx.timer.every(90, (cx) => cx.notify())` dans `main.js` ; le même dans `frames.js` ; `Date.now()` dans `frames.js`. Chacune rougit.

**4. Textes thématisés** (critère 20, partie « seulement dans `labels.js` »). Les 13 textes, écrits comme littéral (`"at anchor"`, `'at anchor'` ou dans un gabarit), sont refusés dans tout fichier autre que `labels.js`. Mutation : `.child("Fleet")` dans `main.js` rougit. Les titres des images (Q19) reprennent des mots thématisés (`Ship at anchor`) : la règle ne lit que les littéraux entre guillemets et laisse les `.svg` de côté, un titre ne la touche donc pas ; le cas positif du titre (point 2) le fixe. Si un fichier porte déjà l'un de ces mots comme littéral pour un autre usage (une clé JSON, par exemple `"context"`), le spécialiste le signale avec la ligne au lieu d'élargir une exception.

**5. Noms interdits** (critère 19). Un test parcourt chaque fichier du dossier du mod (SVG compris), `README.md` et `CHANGELOG.md`, sans tenir compte de la casse, et refuse chaque nom de la liste ci-dessous. Il ne parcourt pas `test/` (le test porte la liste). Liste proposée, **à valider par Dimitri à la relecture du plan** (Q14) :
- le mod de référence et son auteur : `herdr-middle-earth`, `middle-earth`, `middle earth`, `joaovitorwoliveira` ;
- le monde de ce mod : `tolkien`, `hobbit`, `mordor`, `gandalf`, `frodo`, `sauron`, `lotr` ;
- franchises pirates connues : `pirates of the caribbean`, `jack sparrow`, `black pearl`, `davy jones`, `barbossa`, `one piece`, `luffy`, `straw hat`, `monkey island`, `guybrush`, `lechuck`, `sea of thieves`, `captain hook`, `peter pan`, `assassin's creed`, `black sails`.

Les mots génériques du thème (`pirate`, `ship`, `anchor`, `flag`, `treasure`, `jolly roger`) ne sont pas interdits : ce sont des mots communs, pas des noms d'œuvres. Le test ne prouve pas l'originalité, il attrape un nom copié. Il lit le fichier entier, donc le titre d'une image aussi (cas `Black Pearl at anchor` du point 2). Mutation : ajouter `Gandalf` à un SVG (dans un `id`, ce que `svgViolations` refuse aussi) ou `Black Pearl` au README ; chacune rougit avec le nom et le fichier.

**Commits** : `test: closed list for the SVG files and the light and dark folders`, puis `test: timers, themed labels and forbidden names`.

#### Tâche M4.2b : les images (`cli-specialist`, le dessinateur)

Le constructeur dessine les SVG à la main, en écrivant leur texte, dans la liste fermée de M4.2a. Il lance `node --test` à chaque fichier. Il ne touche à aucun fichier JS du mod. Seule exception, dans les tests : il ajoute à `test/content.test.js` l'assertion « au moins un fichier dans `light/` et dans `dark/` du vrai mod », reportée de M4.2a (revue de M4.2a, 2026-12-08).

**Brief du dessinateur** (à lui remettre tel quel) :
- Tu dessines de zéro. Tu ne regardes, ne décalques et ne t'inspires d'aucune image existante : ni le mod de référence de Herdr que la spec cite, ni l'œuvre d'un artiste, ni un film, un jeu, un livre illustré ou une marque. Tu ne cherches pas d'images en ligne. Tu n'ouvres pas le dépôt du mod de référence. Tu n'emploies aucun nom de la liste de M4.2a.
- Style : silhouettes simples, géométriques, lisibles à 32 px de haut, `viewBox="0 0 48 32"` pour les navires, `0 0 32 32` pour le reste. Ta propre palette : quelques couleurs franches, choisies par toi.
- **Chaque état a une silhouette qui le distingue sans couleur ni mouvement** : `idle` ancre visible sous la coque, voiles ferlées ; `working` voiles gonflées ; `blocked` pavillon haut, grand, avec un `!` dessiné (formes, pas de texte) ; `done` quai ou jetée et coffre. La première image de chaque état, seule et en gris, doit suffire.
- Deux images par état : la seconde ne diffère que par un détail que le fondu fera vivre (voile plus gonflée, pavillon déplacé, `!` plus grand, reflet).
- Les deux images d'un état ont **la même silhouette et le même fond** : le fondu pose la seconde par-dessus la première, opacité de 0 à 1 (mesure M4.1, D) ; tout ce que la première dessine hors de la seconde resterait visible au sommet du fondu.
- Le dessin remplit son `viewBox` : la vue l'affiche dans une boîte de même rapport (3:2 pour un navire, 1:1 pour le reste). Un autre rapport serait réduit avec des bandes vides (mesure M4.1, A).
- `dark/` reprend les mêmes dessins pour un fond sombre (traits et contours plus clairs) ; `light/` pour un fond clair. Les deux sont lisibles sur `theme().surface` de chaque mode.
- Pas de texte, pas de commentaire, pas de métadonnée ; 8 KiO au plus par fichier. Seule exception : le `<title>` de chaque image, premier enfant de `<svg>`, au texte exact de Q19 (forme en M4.2a, point 2, « Titre »).

**Reprise du 2026-12-08 (titres).** Les 32 dessins existent déjà (non commités, branche `feature/m4-theme` de herdr-armadai). Après le commit du titre dans le vérificateur (M4.2a) et la réponse de Dimitri à Q19, le `cli-specialist` :
- ajoute à chaque fichier son titre, premier enfant de `<svg>`, identique en `light/` et `dark/` (dans son générateur, c'est la fonction qui écrit la balise `<svg …>` qui le pose, avec le titre propre au nom du fichier). Titres **[texte validé]**, Q19 (Dimitri, 2026-12-08, « 2e image distinguée ») :

  | Fichier | Titre |
  |---|---|
  | `ship-anchor-1.svg` | `Ship at anchor` |
  | `ship-anchor-2.svg` | `Ship at anchor, second frame` |
  | `ship-sail-1.svg` | `Ship under sail` |
  | `ship-sail-2.svg` | `Ship under sail, second frame` |
  | `ship-flag-1.svg` | `Ship with flag up, needs you` |
  | `ship-flag-2.svg` | `Ship with flag up, needs you, second frame` |
  | `ship-port-1.svg` | `Ship in port` |
  | `ship-port-2.svg` | `Ship in port, second frame` |
  | `waves.svg` | `Waves` |
  | `cannon.svg` | `Cannon` |
  | `spark.svg` | `Fuse lit` |
  | `gauge.svg` | `Context gauge` |
  | `chest.svg` | `Loot` |
  | `chart.svg` | `Chart` |
  | `chart-mark.svg` | `Mark on the chart` |
  | `port.svg` | `Port` (retiré par M4.4c) |

- ne change aucun dessin ;
- lance `node --test` (vert, dont « the mod folder has no violation » et les noms interdits) et `mise exec -- npx biome ci .` (code 0, sortie vue, à reporter : c'est la mesure de l'extrait de Biome) ;
- mutation : retire le titre d'un fichier du vrai mod, constate le rouge de « the mod folder has no violation » avec la ligne `no <title> as the first child of <svg>`, restaure ;
- commite `feat: pirate images, light and dark`, sans push.

**Fichiers** (mêmes noms dans `light/` et `dark/`, soit 2 × 16 = 32 fichiers) :

| Fichier | Sert à |
|---|---|
| `ship-anchor-1.svg`, `ship-anchor-2.svg` (une seule image `ship-anchor.svg` depuis M4.5, de même pour les trois suivants) | `idle`, à l'ancre |
| `ship-sail-1.svg`, `ship-sail-2.svg` | `working`, sous voiles |
| `ship-flag-1.svg`, `ship-flag-2.svg` | `blocked`, pavillon haut |
| `ship-port-1.svg`, `ship-port-2.svg` | `done`, au port |
| `waves.svg` | vagues d'un navire `working`, sous la coque dans la boîte du navire depuis M4.5, décalées de `SLIDE_PX` un rafraîchissement sur deux depuis M4.6 |
| `cannon.svg`, `spark.svg` | commande longue ; l'étincelle de la mèche, affichée un rafraîchissement sur deux tant qu'elle tourne (M4.6) |
| `gauge.svg` | jauge du contexte (forme en Q13) |
| `chest.svg` | butin (coût) ; le fichier s'appelle `chest.svg` et non `loot.svg` : le littéral `"loot.svg"` dans un `.js` déclenchait la règle des textes thématisés (`loot` est l'un des 13), Dimitri, 2026-12-08 : « Renommer chest.svg (Recommandé) » ; le titre reste `Loot` |
| `chart.svg`, `chart-mark.svg` | carte au trésor et sa ✕ (couche ArmadAI) ; `chart-mark.svg` marque l'étape courante (M4.3, « Chart ») |
| `port.svg` | le port, point de départ de la dérive d'un navire `working` ; **retiré par M4.4c** (2026-12-08), il n'y a plus que 2 × 15 fichiers |

**Tests.** Ceux de M4.2a, verts sur les 32 fichiers ; plus, dans `test/frames.test.js` (écrit en M4.3, voir ce test) les empreintes distinctes.

**Validation.** Dimitri valide chaque image à l'essai de M4, une à une. Une image refusée retourne à cette tâche.

**Commit** : `feat: pirate images, light and dark`.

#### Tâche M4.3 : les vues habillées et le README (`cli-specialist`)

**Fichiers et interfaces.**

```js
// Replaced by M4.5 and M4.6: no ANIM, no drift, no trailWidth; shipFrames is now shipImage (one image per state).
// frames.js (core, pure: no clock, no host import)
export const SHIPS = { idle: "anchor", working: "sail", blocked: "flag", done: "port" };
/** The two images of a ship, `light/ship-sail-1.svg`-style, or null for a status with no ship (`unknown`). */
export function shipFrames(status, dark);      // -> [first, second] | null
/** The cannon and its spark while the command runs; the spark is absent once it is finished. */
export function fuseFrames(running, dark);     // -> { cannon, spark: string|null }
export function asset(name, dark);             // `${dark ? "dark" : "light"}/${name}`
export const ICONS = { gauge: "gauge.svg", chest: "chest.svg", waves: "waves.svg", port: "port.svg" };  // port retiré par M4.4c
export const DRIFT_MAX_PX = 20;
export const DRIFT_FULL_MS = 600000;           // 10 min
export const TRAIL_MIN_PX = 12;
/** How far from port a working ship has drifted: 0 at 0 ms, DRIFT_MAX_PX from DRIFT_FULL_MS on, null -> 0. */
export function drift(inStateMs);
/** The width of the waves between the port and a working ship: max(TRAIL_MIN_PX, drift(inStateMs)). */
export function trailWidth(inStateMs);
export const ANIM = { fade: 1600, bob: 2400, waves: 3000, spark: 800 }; // loop periods, ms

// armadai-chart.js (layer, pure)
export function chartFrames(dark);             // -> { chart, mark }

// labels.js (core): the 13 themed texts, the rest unchanged
export const STATE_WORDS = { idle: "at anchor", working: "under sail", blocked: "flag up", done: "in port" };
export const NEEDS_YOU = "needs you";
export const SECTIONS = { agents: "Fleet", commands: "Cannons", metrics: "Hold", flows: "Chart" };
export const FUSE_LIT = "fuse lit";
export const FUSE_OUT = "fuse out";
export const CONTEXT = "context";
export const LOOT = "loot";
```

- `commandState` rend `fuse lit`, `fuse out (exit <n>)` ou `fuse out` (Q12, forme composée).
- `claudeLines` rend `<model> · context <n> · loot $<n.nn>` puis la ligne des quatre compteurs, inchangée.
- `windowTitle` prend le mot d'état thématisé.
- `stateTimes` : selon Q17.
- `main.js` :
  - le mode se lit une fois par `render` : `const dark = settings()?.dark === true` ; aucun repli par `themes()` (M4.1, F : les deux lectures concordent dans les deux modes) ; `host.js` ré-exporte `settings` ;
  - chaque image s'affiche par `image(\`mods/${MOD_NAME}/${file}\`)`, **jamais `svg()`** (M4.1, B : une seule teinte), avec `.w()` et `.h()` posés tous les deux au rapport du `viewBox` (M4.1, A) ;
  - **tailles** (constantes de `main.js`, choisies par le constructeur) : navire 36 × 24 dans une boîte de 36 × 26 (`SHIP_W`, `SHIP_H + BOB_PX`, `BOB_PX = 2`) ; port 20 ; canon 24 ; étincelle 12, posée à `left(CANNON_PX - SPARK_PX)` dans la boîte du canon ; icônes (jauge, coffre, marque) 14 ;
  - **boîte du navire** (M4.1, D et E ; diagramme en §8.4) : un `div().relative().flex_none()` de taille fixe ; dedans, les deux images en `.absolute().top(0).left(0)`, la seconde en `.loop("opacity", {from: 0, to: 1, period: ANIM.fade})` ; le tangage `.loop("top", …)` se pose sur un élément **dans cette boîte relative**, jamais sur une image libre dans la ligne (E1 : elle ne bouge pas). La boîte garde 2 px de plus que l'image dans le sens du mouvement, pour que le tangage ne soit pas rogné et ne pousse aucune voisine ;
  - **Sillage** (remplacé par M4.4c, puis par M4.5 : vagues sous la coque, plus de voie) (décidé sous mandat après la revue de M4.3, 2026-12-08) : les vagues ne sont pas sous le navire mais **entre le port et le navire**, parce que navire et vagues sont tous deux opaques (sous le navire, l'un cacherait l'autre). La ligne d'un agent `working` est, dans l'ordre : `port.svg`, puis une boîte `div().relative().flex_none().overflow_hidden()` de largeur `trailWidth(inStateMs)` qui contient `waves.svg` en `.absolute()` avec `.loop("left", {…, period: ANIM.waves})`, puis la boîte du navire. `trailWidth = max(TRAIL_MIN_PX = 12, drift)` : 12 px dès le premier rendu (les vagues se voient tout de suite, jamais une boîte de 0 px), puis la dérive, jusqu'à 20 px (`DRIFT_MAX_PX`) après `DRIFT_FULL_MS` (10 min). Un agent qui n'est pas `working` n'a ni port dessiné (une place vide de 20 px) ni sillage ; la largeur de la ligne est fixe (`PORT_PX + DRIFT_MAX_PX + SHIP_W`) ;
  - les animations sont celles d'`ANIM` (fondu, tangage, vagues, étincelle), et pas d'autres (borne de CPU, Q16). Le sillage est une **quatrième** animation au-delà de ce que M4.1 a mesuré (fondu et tangage seulement) : son coût se mesure au point 8 de l'essai ;
  - **Fleet** : par agent, le navire, le mot d'état, le sillage (largeur `trailWidth(inStateMs)`, depuis `port.svg`, retiré par M4.4c), la ligne `needs you` sous un agent `blocked`, le temps dans l'état, le programme ;
  - **Cannons** : le canon, l'étincelle tant que la commande tourne, `fuse lit` ou `fuse out`, durée, code de sortie, dernières lignes (inchangées) ;
  - **Hold** : jauge et `context <n>`, butin et `loot $<n.nn>`, temps par état, ligne de limite ;
  - **Chart** (couche) : la carte, puis les runs et étapes de M3.2 ; l'étape courante est marquée en remplaçant le préfixe `"● "` de sa ligne d'étape par l'image `chart-mark.svg` (`chartFrames(dark).mark`). Le `●` est le signe de l'étape en cours dans le texte que rend la couche ; la projection du contrat n'a pas de champ `mark`, seulement `step`, `agent`, `sign` et `state` ;
  - aucune donnée de M1 à M3 ne disparaît (critère 14) ; aucun texte en dur.
- `README.md` : la section « Look » (texte en Q12, à valider) : dessiné de zéro, sous MIT ; la limite du mouvement réduit ; aucun nom de la liste de M4.2a. **Aucune ligne pour les titres** : le README ne décrit pas le contenu des SVG, les titres ne s'affichent pas dans le panneau (`image()`), et le README ne dit rien du lint ; une phrase de plus serait un texte nouveau à faire valider, sans rien apprendre à l'utilisateur.
- `CHANGELOG.md` : l'entrée de M4 (Q12, à valider).

**Tests.**

| Test | Mutation |
|---|---|
| `frames.test.js` : pour chacun des 4 états et des 2 modes, `shipFrames` rend 2 fichiers qui existent dans le dossier du mod et diffèrent l'un de l'autre (critère 13) | renommer un fichier ; rendre deux fois la même image |
| les 8 fichiers de navire d'un mode ont des empreintes sha256 distinctes deux à deux (critère 13, corrigé en §0) | copier `ship-anchor-1.svg` sur `ship-port-1.svg` |
| pour chaque état, le jeu `light` et le jeu `dark` sont différents, en nom et en empreinte (critère 16) | faire ignorer `dark` à `shipFrames` |
| `shipFrames("unknown", false)` rend `null` | rendre le navire `idle` par défaut |
| `fuseFrames(false, …)` n'a pas d'étincelle ; `fuseFrames(true, …)` en a une ; chaque fichier cité par `fuseFrames`, `asset`, `chartFrames` existe | inverser `running` |
| `drift` : `0` à 0 ms et pour `null` ; la moitié de `DRIFT_MAX_PX` à la moitié de `DRIFT_FULL_MS` ; `DRIFT_MAX_PX` à `DRIFT_FULL_MS` et au double | retirer la borne `Math.min` |
| `trailWidth` : `TRAIL_MIN_PX` (au moins 8, moins que `DRIFT_MAX_PX`) à 0 ms, pour `null` et à 30 s ; `DRIFT_MAX_PX` à `DRIFT_FULL_MS` et au double ; chaque fichier d'`ICONS` existe dans les deux modes | retirer le `Math.max` (0 px au départ) |
| `content.test.js`, règles ajoutées en M4.3 : aucun appel `svg(` dans un `.js` du mod (« svg() is refused in a mod script, image() is not ») ; chaque période de `.loop` vaut `ANIM.fade`, `ANIM.bob`, `ANIM.waves` ou `ANIM.spark` (« a loop period must be an ANIM key ») ; l'expression d'import admise par `nameViolations` couvre `./armadai-chart.js` (`armadai-(?:detect\|flows\|lines\|chart)`) | `svg("…")` dans `main.js` ; `period: 1200` dans `main.js` (remplacé par M4.6 : `.loop(` refusé) |
| `content.test.js`, règle ajoutée sous mandat après la revue de branche de M4 (2026-12-08) : `.spin(`, `.transition(` et `.frames(` sont refusés dans tout `.js` du mod, pour que les animations soient celles d'`ANIM` et pas d'autres (borne de CPU, Q16) | `.spin(900)` sur l'image du canon dans `main.js` ; le même avec `.transition(` puis `.frames(` |
| titres des images, ajouté sous mandat après la revue de branche de M4 (2026-12-08, commit de test seul) : le `<title>` de chacun des 16 fichiers est égal, en entier, à celui de la table de M4.2b (Q19), et identique en `light/` et en `dark/` | changer `Ship in port` en `Ship at port` dans `dark/ship-port-1.svg` seul ; échanger les titres de `ship-anchor-2.svg` et `ship-sail-2.svg` |
| chaque période d'`ANIM` vaut au moins 100 ms (minimum de Herdr, extrait 2.8) | `fade: 50` |
| `labels.test.js` : les 13 textes comparés en entier (`STATE_WORDS`, `SECTIONS`, `NEEDS_YOU`, `FUSE_LIT`, `FUSE_OUT`, `CONTEXT`, `LOOT`), et distincts deux à deux (un `Set` de 13) (critère 20) | changer `under sail` en `sailing` ; donner à `Hold` la valeur `Cannons` |
| `commandState` : `fuse lit`, `fuse out (exit 3)`, `fuse out` sur trois lignes distinctes | rendre `running` |
| `claudeLines` : la première ligne porte `loot $1.25` pour un coût de 1.25 | garder `cost` |
| les autres textes de `labels.js` sont inchangés (`—`, `no session found in ~/.claude`, ligne de limite, `Close`) | changer `Close` |

La vue ne se teste pas sous `node` : elle est couverte par le test de contenu (minuteries, textes, `checking()`) et par l'essai.

**Commits** : `feat: ship frames and themed labels`, puis `feat: pirate theme for the panel`, puis `docs: the look of the mod in the README and the changelog`.

**Essai de M4** (`trial.sh` + `TRIAL.md`, copie `mods/trial-armadai/`, éléments `trial-*`) :
1. `herdr-app check` rend 0 sur la copie habillée ; liste de `mods/` changée seulement par `trial-armadai/` (critère 11).
2. Quatre agents d'essai, un par état (`idle`, `working`, `blocked`, `done`) : Dimitri voit le navire de chaque état et son mot (critère 14), puis **valide chaque image une à une** (`OBSERVED:` par fichier, oui ou non).
3. Toutes les données de M1 à M3 restent visibles (critère 14) : temps dans l'état, modèle, contexte, coût, commande, durée, flow.
4. Le fondu, le tangage, les vagues et l'étincelle bougent, sans ralentir le panneau (critère 15). Les vagues forment un sillage **entre le port et chaque navire `working`**, visible dès son premier rendu (12 px), et bougent **de gauche à droite** : `.loop("left")` n'a pas été confirmé en clair à M4.1 (E4 rapporté « up/down », les captures montrent un petit déplacement horizontal), une capture par moment et une question l'établissent.
5. Herdr réduit : les lectures de 3 s et 10 s s'arrêtent comme avant ; l'animation reprend au retour (critère 15).
6. Dimitri change le mode de Herdr **le panneau restant ouvert** (M4.1 rouvrait l'overlay à chaque capture et n'a pas vu ce cas) : images et couleurs suivent, sans recharger ; aucun état illisible (critère 16). Il regarde les navires, **et aussi le canon, la jauge, le coffre et la carte**.
7. Niveaux de gris, à l'œil, sans capture : un `blocked` se distingue d'un `idle` par la forme et le mot (critère 17).
8. CPU avec 10 agents, avec et sans animation, 5 passes. Les passes animées comptent **des agents `working`, donc leur sillage** : le sillage est une quatrième animation que M4.1 n'a pas mesurée (fondu et tangage seulement), et le script dit combien des 10 agents sont `working` dans sa sortie. Mesure comparée à la borne de Q16 (critère 18) : `OK` si chaque passe animée, panneau visible, reste à 15 % d'un cœur au plus ; Herdr réduit, `OK` si chaque passe animée reste à 1 % d'un cœur au plus, sinon `DIFFERENT` (§9, Q18 ; 0,5 % mesuré à M4.1), avec le coût des images fixes réduites relevé à côté en `OBSERVED:`. Même méthode qu'à M4.1 : temps CPU du processus divisé par le temps écoulé, en % d'un cœur.

9. **Canon et mèche** : une commande longue `trial-*` lancée par `hc run` se voit en cours (`fuse lit`, l'étincelle qui pulse), puis finie (`fuse out (exit <n>)`, plus d'étincelle). Ce point montre `cannon.svg` et `spark.svg`.
10. **Jauge et coffre** : ils ne s'affichent que pour une session Claude Code reconnue ; un agent `trial-*` à configuration jetable montre « no session found ». L'essai regarde donc un des agents réels de Dimitri, comme à l'essai de M2 (« Tes agents réels (Recommandé) »), et `TRIAL.md` dit que `gauge.svg` et `chest.svg` se valident ainsi.
11. **Carte et sa ✕** : un projet jetable avec `herdr: true`, une session et une étape en cours `●`, comme à l'essai de M3 (un faux `armadai` appelé par un chemin absolu dans la copie d'essai). Dimitri vérifie que `chart-mark.svg` remplace le `●` de l'étape en cours, et voit `chart.svg`.
12. **Lignes thématisées** : `needs you` sous un agent `flag up` ; le titre de la fenêtre d'un agent (`<nom>, under sail`) ; la ligne de Hold en mots thématisés (`context <n>`, `loot $<n.nn>`).

**Forme de l'essai** (Dimitri, 2026-12-08 : une capture par étape, ses questions posées aussitôt) : `trial.sh` avance étape par étape ; à chaque étape, il dit quoi regarder, Dimitri prend une capture et répond aux questions de l'étape avant la suivante. Les points 1 à 12 se regroupent en étapes pour tenir **sous 10 minutes** en tout ; la mesure de CPU (point 8) tourne sans intervention.

**Leçons de l'essai de M3**, à reprendre dans `trial.sh` :
- un `CLAUDE_CONFIG_DIR` jetable doit contenir `.claude.json` avec `{"hasCompletedOnboarding":true,"theme":"dark"}`, sinon Herdr ne classe jamais l'agent ;
- la hauteur de l'overlay peut couper les sections du bas (Hold, Chart) : `TRIAL.md` dit de l'agrandir, ou l'étape le vérifie avant la capture.

Les agents d'essai sont des terminaux `trial-*` dont le programme rapporte un état (OSC 7501, extrait 2.5). La forme exacte de ce rapport n'est pas dans les extraits du plan : le validator la lit dans AGENTS.md, la consigne ici (extrait daté) avant d'écrire `trial.sh`, ou revient à lead si elle n'y est pas.

**Fin de M4.** Revue de branche (`reviewer`), validation (`validator`), essai. Après la fusion, lead pose le tag `v0.1.0` (Q11).

#### M4.4 : corrections après l'essai de M4 (2026-12-08)

**Origine.** L'essai de M4 (Herdr 0.1.20, branche `feature/m4-theme`, tête `e7b15a0`) a échoué sur six points ; la validation est rejetée, retour au plan. Preuves, hors dépôt : `trial.sh`, `TRIAL.md` et `shots/` de l'essai, relus le 2026-12-08 par l'architecte (captures `01-sheet-light`, `02-fleet-a`, `04-window`, `06-sheet-dark`) et par Explore (script, M3 comprise). Décisions : mots de Dimitri et arbitrage de lead, rapportés par le brief de lead du 2026-12-08.

| # | Constat (mesuré) | Décision | Tâche |
|---|---|---|---|
| 1 | `ship-flag-1/2`, clair et sombre : le pavillon couvre le tiers haut droit de l'image, hors d'échelle | Dimitri : « Comme le fanion, en rouge » | M4.4b |
| 2 | `chest.svg`, clair et sombre : une pile de pièces et une gemme verte, pas un coffre | coffre fermé, couvercle et serrure | M4.4b |
| 3 | ligne d'un agent `working` : le navire est décalé de 12 à 20 px vers la droite par rapport aux autres navires, et le port commence au bord gauche de la colonne (capture `02-fleet-a`, ligne `t6q`) ; Dimitri : « mal alignées et ça fait un peu trop » | lead : plus d'image de port dans la ligne ; les vagues seules, dans la même colonne que les autres navires | M4.4c |
| 4 | CPU, 10 agents d'essai (5 `working`) et 2 agents réels : **19,6 %** animé visible (borne 15 %), **7,5 %** sans `.loop`, 0,5 % réduit | Dimitri : réduire l'animation pour tenir 15 %, borne inchangée, puis remesurer | M4.4d, M4.4e |
| 5 | lignes et titre de fenêtre : `t6p`, `t6q`, `t6r`, `t6s` au lieu de `trial-anchor`… ; titre `t6r, flag up` ; Q4a sans réponse possible | trouver le fautif, corriger au bon endroit | M4.4a |
| 6 | Q2b « cannot tell » (glissement, fondu, tangage) | rendre le mouvement jugeable à l'essai suivant | essai de M4.4 |

**Lecture des mesures, avant les tâches.**
- **Point 3, la cause** (déduit de `main.js` 376-390 et de la capture) : la voie fait `LANE_PX = PORT_PX + DRIFT_MAX_PX + SHIP_W` = 76 px. Un agent non `working` y met une place vide de 20 px puis le navire (navire à 20 px du bord). Un agent `working` y met le port (20 px), le sillage (12 à 20 px) puis le navire (navire à 32 à 40 px du bord). Rien ne déborde de la voie : c'est le navire qui se déplace, et le port qui occupe la place vide des autres. Sur `02-fleet-a`, le groupe de `t6q` fait 112 px affichés pour 68 px CSS (rapport 1,65, le même que les 60 px affichés d'un navire de 36 px).
- **Point 4, la part fixe** : 19,6 − 7,5 = **12,1 points** pour l'animation, soit ce que M4.1 a mesuré (13,6 − 0,9 = 12,7). L'animation n'a pas coûté plus cher qu'à M4.1 ; c'est le **coût sans animation qui est passé de 0,9 % à 7,5 %**. M4.1 a aussi montré que le coût natif est par image redessinée, presque pas par ligne (11,9 % pour 1 ligne, 13,6 % pour 10) : retirer une sorte de `.loop` tant qu'une autre tourne gagne sans doute peu (déduit, l'essai le mesure, variante « fondu seul »). Le levier sûr est donc double : ramener la part fixe vers 1 %, et n'animer que ce qui en a besoin, pour qu'un panneau sans agent `working` ni `blocked` ne coûte que sa part fixe.
- **Point 4, les suspects de la part fixe** (déduits, à mesurer en M4.4d) : la sonde de M4.1 ne lisait ni transcript, ni `flow status`, ni `hc read` ; le vrai mod, si. Dans l'ordre de probabilité : (i) `refreshClaude`, toutes les 10 s, relit jusqu'à 4 MiO de transcript par agent Claude Code reconnu (deux agents réels pendant l'essai) et les analyse ligne à ligne, même quand le fichier n'a pas changé ; (ii) `refresh`, toutes les 3 s : `hc read` des commandes, `flow status --json` de la couche, `cx.notify()` et donc un `render` complet (une trentaine d'images) ; (iii) une boucle de veille de dossier (`armWatch`) : si le faux `armadai` de l'essai écrit son journal dans le dossier surveillé, chaque appel relance `refreshLayer`, qui rappelle le faux `armadai`.
- **Point 5, le fautif est le mod**, pas le script. `agents.js:18` lit `a.pane_name || a.title || a.address`. `trial.sh` nomme des **onglets** (`tab.new --name trial-sail`) et ses agents ne posent aucun titre de terminal (OSC 7501 ne porte que `state` et `app`, extrait de `herdr.d.ts` l. 195, cité plus bas) : `pane_name` est nul, `title` est vide, la ligne prend l'adresse. Le mod ne lit jamais `tab_name`, que `AgentInfo` fournit. Le défaut date de M1.2 (`agents.js`) : l'essai de M3 montrait déjà `t58`, `t59`, `t5b` pour les onglets `trial-in`, `trial-link`, `trial-out` (captures `01-layer.png` et `02-flows.png` de M3, relues par Explore). Les agents réels montrent leur nom parce que leur terminal a un titre.

Extrait de `~/.config/herdr-app/herdr.d.ts` (Herdr 0.1.20, lu par Explore le 2026-12-08), `AgentInfo` :
> l. 185-187 : `tab: string;` `tab_index: number;` `tab_name: string;`
> l. 195 : `/** What the agent reported (OSC 7501 \`app\`), e.g. "claude-code", "pi", "codex". */`
> l. 198-201 : `/** The terminal's title. */ title: string;` `/** Its pane's name (\`pane.rename\`), or null. */ pane_name: string | null;`

Et `TabInfo` (l. 113-116) : `/** Its name, or its position ("2") when nobody named it. */ name: string;` `/** Someone named it (tab.rename, tab.new {name}). */ named: boolean;`. `AgentInfo` n'a pas de `named` : un onglet sans nom donne `tab_name` = sa position.

**La ligne d'un agent, avant et après (M4.4c).**

```mermaid
flowchart LR
  subgraph AVANT["avant : voie de 76 px (PORT_PX + DRIFT_MAX_PX + SHIP_W)"]
    A1["non working : vide 20 px"] --> A2["navire 36 px, à 20 px du bord"]
    W1["working : port.svg 20 px"] --> W2["vagues 12 à 20 px"] --> W3["navire 36 px, à 32 à 40 px du bord"]
  end
  subgraph APRES["après : voie de 56 px (DRIFT_MAX_PX + SHIP_W), navire calé à droite"]
    B1["non working : vide 20 px"] --> B2["navire 36 px, à 20 px du bord"]
    X1["working : vide 20 - trailWidth"] --> X2["vagues trailWidth, 12 à 20 px"] --> X3["navire 36 px, à 20 px du bord"]
  end
```

Ce qu'il faut regarder : après, le navire est au même endroit sur toutes les lignes ; seules les vagues, à sa gauche, occupent la place que les autres lignes laissent vide, et ne dépassent jamais le bord de la voie (`trailWidth` vaut au plus `DRIFT_MAX_PX`). La dérive ne déplace plus le navire, elle allonge le sillage.

**Contraintes de M4.4** (en plus de §1) : les règles SVG de M4.2a restent entières (`test/svg-rules.js` : liste fermée d'éléments, 8 KiO au plus, un `<title>` simple premier enfant, titres de Q19, parité clair/sombre, périodes d'`ANIM` seules, aucun `svg()`, aucune minuterie de plus) ; tout dessin est 100 % original (brief du dessinateur de M4.2b, inchangé) ; code et textes en anglais ; aucun tiret cadratin ; chaque tâche se construit sur `feature/m4-theme` de herdr-armadai, puis passe par `guardian`. Ordre : M4.4a, M4.4b et M4.4d sont indépendantes ; M4.4c puis M4.4e (toutes deux dans `main.js`, jamais en même temps).

##### Tâche M4.4a : le nom d'un agent retombe sur son onglet (`adapter-specialist`)

`agents.js` lit le format de Herdr (§1, point 10).

- **Fichiers** : `mods/armadai/agents.js`, `test/agents.test.js`.
- **Changement** (une ligne, `agents.js:18`) : `name: a.pane_name || a.title || a.tab_name || a.address`. Le titre du terminal passe avant l'onglet, pour que deux agents d'un même onglet (volets partagés) gardent des noms distincts et que les agents réels ne changent pas de nom ; l'onglet passe avant l'adresse. Un onglet sans nom donne sa position (`"2"`) : c'est ce qu'affiche Herdr lui-même, et c'est accepté (pas de jointure avec `spaces()`, aucune API de plus à ouvrir dans `host.js` ni dans le test de contenu).
- La ligne de Hold (`main.js:511`) et le titre de fenêtre (`main.js:567`) lisent `a.name` : ils suivent sans changement.
- [ ] ajouter `tab_name` aux valeurs par défaut de la fixture d'`agents.test.js` (valeur distincte de toutes les autres, par exemple `"tab-1"`) ;
- [ ] tests (ci-dessous), rouges avant le changement ;
- [ ] changement, verts ; barrière herdr-armadai (§1, point 3).

| Test | Mutation |
|---|---|
| un agent sans nom de volet ni titre (`pane_name: null`, `title: ""`, `tab_name: "trial-sail"`) a pour nom `trial-sail` | retirer `a.tab_name ||` (le nom redevient l'adresse) |
| un agent avec `title: "titled"` et `tab_name: "tab-x"` a pour nom `titled` ; avec `pane_name: "named"` en plus, `named` | placer `a.tab_name` avant `a.title` |
| le test existant « an empty title falls back to the address » passe `tab_name: ""` et rend toujours l'adresse | retirer `|| a.address` |

**Commit** : `fix: an agent row falls back to its tab name`.

##### Tâche M4.4b : le pavillon et le coffre redessinés (`cli-specialist`, le dessinateur)

- **Fichiers** : `mods/armadai/light/ship-flag-1.svg`, `ship-flag-2.svg`, `chest.svg`, et les trois mêmes dans `dark/`. Aucun autre fichier, aucun JS.
- Brief du dessinateur de M4.2b, inchangé (dessin de zéro, aucune image existante, aucun nom de la liste de M4.2a), plus :
  - **Pavillon** (`blocked`) : un fanion de **la même taille et à la même place** que celui des autres navires (`ship-anchor-*`, `ship-sail-*`), **rouge**, avec un `!` dessiné en formes (une barre et un point, pas de texte). Le grand pavillon disparaît.
  - **Silhouette en gris** (critère 17, Q1c et Q6b de l'essai) : le `!` devient trop petit pour porter seul la différence. Elle tient par la coque et les voiles, à 36 × 24 : `idle` garde l'ancre sous la coque et ses voiles ferlées (trois barres) ; `blocked` n'a **pas d'ancre**, et une seule voile **affalée** (un trapèze qui pend du mât, bord bas en biais) au lieu des barres ferlées ; `working` garde ses voiles gonflées ; `done` son quai. Deux différences de forme entre `idle` et `blocked` (ancre, voile), aucune ne dépend de la couleur. L'architecte juge que le critère 17 tient ainsi ; l'essai le vérifie en gris (étape 1).
  - Seconde image du pavillon : même silhouette, le fanion déplacé d'un ou deux pixels (il flotte) ; rien d'autre ne change.
  - **Coffre** (`chest.svg`, 32 × 32) : un coffre **fermé** vu de face, couvercle bombé, corps rectangulaire, deux ferrures verticales, une plaque de serrure au centre ; quelques pièces au pied, au choix. Pas de gemme. Le titre reste `Loot`, le nom de fichier `chest.svg`.
- [ ] dessiner les 6 fichiers, `node --test` après chacun ;
- [ ] `mise exec -- npx biome ci .` (code 0, sortie vue) ;
- [ ] aucun test nouveau : les règles de M4.2a et les empreintes distinctes de M4.3 couvrent ces fichiers ; la forme se juge à l'essai.

| Test existant qui doit tenir | Mutation à jouer |
|---|---|
| `frames.test.js` : les 8 navires d'un mode ont des empreintes distinctes deux à deux | copier le nouveau `dark/ship-flag-1.svg` sur `dark/ship-flag-2.svg` : rouge |
| `content.test.js` : titres de Q19, identiques en clair et en sombre | changer `Loot` en `Chest` dans `dark/chest.svg` seul : rouge |
| `svg-rules.js` : liste fermée d'éléments | ajouter un `<text>!</text>` dans `light/ship-flag-1.svg` : rouge |

**Commit** : `fix: a pennant-sized flag and a closed chest`.

##### Suite de M4.4b : seul le pavillon est rouge (M4.4b2, 2026-12-08)

Dimitri, après la planche de M4.4b (« Seul ce fanion en rouge ») : tous les navires avaient déjà un fanion rouge. Les fanions de `ship-anchor`, `ship-sail` et `ship-port` (clair et sombre, 12 fichiers) passent à l'or de la maison (`#e0a21c` clair, `#f5b83d` sombre) ; le point rouge de la voile de `ship-sail` passe au brun. Test `redViolations()` (`test/content.test.js`) : le rouge de `needs you` n'apparaît que dans `ship-flag-*`. Fait en `612b3f4` (`fix: only the flag-up pennant is red`), approuvé par `guardian`. Points laissés à l'essai : contraste de l'or sur le ciel clair (2,0 pour 1) ; un rouge voisin (`#d93a41`) ou court (`#d34`) passerait le test. L'essai de M4.4 montre les 8 navires, pas seulement les 3 images de M4.4b.

##### Tâche M4.4c : le sillage tient dans la colonne des navires, sans image de port (`cli-specialist`)

- **Lecteurs de `port.svg`** (mesure Explore du 2026-12-08, à revérifier par `/usr/bin/grep -rn "port.svg\|ICONS.port\|PORT_PX" mods test`) : `frames.js:22` (`ICONS.port`), `main.js:385` (la ligne `working`), `content.test.js:565` (titre), `frames.test.js:82` (le compte `4 + 2 + 2`). Rien d'autre ne dessine le port : **`port.svg` est retiré** des deux dossiers.
- `PORT_PX` dimensionne encore le titre de Chart (`main.js:323`) et la hauteur de la boîte des vagues (`main.js:366`) : il est renommé selon ce qu'il dimensionne (`CHART_PX`, `WAVES_BOX_PX`, 20 tous les deux), pour qu'aucun nom ne parle d'un port absent.
- `main.js`, `lane` : `LANE_PX = DRIFT_MAX_PX + SHIP_W` (56) ; la voie est un `h_flex().flex_none().justify_end().items_center().w(LANE_PX)` ; un agent `working` y met `this.trail(…)` puis `this.shipBox(…)`, les autres `this.shipBox(…)` seul. Le navire est ainsi calé à droite, au même endroit sur chaque ligne (diagramme ci-dessus).
- `frames.js` : `ICONS = { gauge, chest, waves }` ; le commentaire de `trailWidth` dit « the width of the waves to the left of a working ship ».
- Textes : `/usr/bin/grep -rni "port" README.md CHANGELOG.md` ; une phrase qui décrit le port d'où part le navire est retirée ou revient à lead (texte validé, Q12) ; `in port` (mot d'état) ne change pas.
- [ ] tests changés (ci-dessous), rouges ; changement, verts ; barrière.

| Test | Mutation |
|---|---|
| `content.test.js` : la table `IMAGE_TITLES` n'a plus `port.svg`, le compte passe de 16 à 15 (« the 15 image titles… ») | laisser `light/port.svg` en place : rouge (`image not in the title table`) |
| `frames.test.js:82` : `3 + 2 + 2` fichiers | remettre `port: "port.svg"` dans `ICONS` sans le fichier : rouge (fichier absent) |
| `frames.test.js` (existant) : `trailWidth` vaut au plus `DRIFT_MAX_PX` à `DRIFT_FULL_MS` et au double, donc le sillage tient dans `LANE_PX - SHIP_W` | retirer le `Math.min` de `drift` : rouge |

L'alignement lui-même ne se teste pas sous `node` (la vue) : il se juge à l'essai, étape 2.

**Commit** : `fix: the wake fits the ship column, without a port image`.

##### Tâche M4.4d : trouver d'où viennent les 7,5 % sans animation (`adapter-specialist`)

Les lectures (transcripts, `hc`, `flow status`, veille de dossier) sont du domaine des formats tiers.

- **Mesure au niveau de `node`, sans Herdr** : un banc de test (`test/cost.test.js`, faux `hc`, faux `armadai`, faux `readTextFile` et fausse veille, injectés comme ailleurs) rejoue **une minute** du montage de l'essai : 10 agents d'essai dont 5 `working`, 2 agents Claude Code reconnus avec un transcript de 4 MiO chacun (fixture générée en mémoire, aucun texte réel), 2 commandes, une racine ArmadAI. Il compte, par minute : appels `exec` (par commande), appels `hc` (par verbe), octets lus par `readTextFile`, appels de `cx.notify()`, rappels de `refreshLayer` par la veille. Le banc imprime ces nombres ; le constructeur les reporte tels quels dans son rendu.
- **Puis** : chaque nombre qui dépasse ce que le plan prévoit (§1, Q4 : 1 `flow status` par cycle de 3 s, 1 lecture de transcript par agent et par 10 s) est un défaut, corrigé dans cette tâche avec son test. Deux corrections attendues si la mesure les confirme :
  - **veille qui s'entretient** (suspect iii) : un `refreshLayer` déclenché par la veille ne se relance pas sur sa propre écriture ; test : 1 minute de banc, `flow status` appelé au plus 20 fois (une fois par cycle de 3 s) ; mutation : brancher la veille sur un dossier où le faux `armadai` écrit ;
  - **transcript relu inchangé** (suspect i) : ne relire un transcript que si sa taille a changé depuis la lecture précédente. Si cela demande une API que le test de contenu n'ouvre pas encore (par exemple `stat` de `fs/promises`), le constructeur **s'arrête et revient à lead** : ouvrir une API est une décision de Dimitri (règle (b) d'`armadai-rules`, test de contenu). Test : deux cycles de 10 s sur un transcript inchangé, `readTextFile` appelé une seule fois ; mutation : retirer la comparaison de taille.
- Ce que le banc ne voit pas (le coût de dessin de Herdr) se mesure à l'essai (variantes « fixe » et « fixe sans lecture Claude ») ; le constructeur dit dans son rendu laquelle des hypothèses (i), (ii), (iii) sa mesure soutient ou écarte.
- [ ] banc, nombres reportés ; [ ] corrections confirmées par le banc, rouges puis vertes ; [ ] barrière.

**Commits** : `test: a one-minute cost bench of the refresh cycles`, puis, s'il y a lieu, `perf: …` (un par correction).

##### Tâche M4.4e : n'animer que les navires qui travaillent ou attendent (`cli-specialist`)

Selon la réponse de Dimitri à Q20 ; écrite pour la recommandation (a).

- **Fichiers** : `mods/armadai/frames.js`, `mods/armadai/main.js`, `test/frames.test.js`.
- `frames.js` (pur) : `export const MOTION = { idle: [], working: ["fade", "bob", "waves"], blocked: ["fade"], done: [] };` et `export function shipMotion(status)` qui rend la liste (`[]` pour un état inconnu).
- `main.js`, `shipBox` : la boîte `.loop("top")` n'est posée que si `bob` est dans la liste, la seconde image (fondu) n'est posée que si `fade` y est ; sans `fade`, une seule image, la première. Le sillage ne change pas (déjà propre à `working`). L'étincelle du canon ne change pas.
- Effet attendu (déduit de M4.1) : un panneau sans agent `working` ni `blocked` n'a plus aucun `.loop` et ne coûte que sa part fixe ; avec des agents `working`, le gain dépend de la variante « fondu seul » de l'essai.
- [ ] tests, rouges ; changement, verts ; barrière.

| Test | Mutation |
|---|---|
| `shipMotion` : la table entière, comparée par `deepEqual` pour les 4 états, et `[]` pour `"unknown"` | donner `["fade"]` à `idle` ; rendre `MOTION.working` pour un état inconnu |
| `content.test.js` (existant) : chaque `.loop` a une période d'`ANIM` | `period: 1200` dans `shipBox` (remplacé par M4.6 : `.loop(` refusé) |

**Commit** : `perf: animate only the ships that work or wait`.

##### Essai de M4.4 (le validator réécrit `trial.sh` et `TRIAL.md` ; sous 10 minutes en tout)

Même montage qu'à l'essai de M4 (10 agents d'essai dont 5 `working`, onglets `trial-*`, les deux agents réels de Dimitri), même règle : une capture par étape, copiée dans le presse-papiers, et les questions de l'étape posées sur cette image, aussitôt ; rien à retenir d'une étape à l'autre.

1. **Planche claire, 3 images refaites** (environ 1 min) : `ship-flag-1`, `ship-flag-2`, `chest`, à côté de `ship-anchor-1` pour l'échelle, puis la même planche en gris. Questions : le fanion a-t-il la taille de celui des autres navires, rouge avec un `!` ? le coffre se lit-il comme un coffre ? en gris, le navire `flag up` se distingue-t-il du navire `at anchor` par sa forme ?
2. **Flotte** (environ 1,5 min) : capture du panneau. Questions : les lignes s'appellent-elles `trial-anchor`, `trial-sail`, `trial-flag`, `trial-port` ? tous les navires sont-ils dans une même colonne, le navire `under sail` compris ? les vagues sont-elles à gauche du navire `under sail`, sans port et sans déborder ? Puis Dimitri clique la ligne `trial-sail` : le titre de la fenêtre est-il `trial-sail, under sail` (Q4a rejouée) ? Close la ferme-t-il ?
3. **Mouvement, jugeable** (environ 1,5 min) : la copie d'essai ouvre une **planche de mouvement** (un `main.js` propre à l'essai, comme la planche des images) : quatre lignes, chacune avec **une seule** animation, le navire `working` dessiné à 4 fois sa taille (144 × 96) : « fade », « bob », « waves », « spark ». Une capture, puis une question par ligne, en regardant cette ligne seule 5 secondes : le fondu change-t-il l'image ? le navire monte-t-il et descend-il ? les vagues glissent-elles de gauche à droite ? l'étincelle pulse-t-elle ? Puis : est-ce fluide, sans saccade ?
4. **Planche sombre** (environ 1 min) : Dimitri passe macOS en sombre ; la planche de l'étape 1 en sombre, puis en gris ; mêmes trois questions.
5. **CPU, sans intervention** (environ 4 min, `--cpu-only` possible seul) : panneau réel, visible :
   - animé, 5 passes de 10 s : `OK` si chacune ≤ 15 % (critère 18) ;
   - réduit, 3 passes : `OK` si chacune ≤ 1 % (Q18) ;
   - au retour, 1 passe ;
   - trois variantes de diagnostic, 3 passes chacune, en `OBSERVED:` : « fixe » (les `.loop` retirés, comme à l'essai de M4), « fixe sans lecture Claude » (`CLAUDE_MS` porté à une heure dans la copie d'essai), « fondu seul » (les `.loop` autres que le fondu retirés).
   Le script imprime à la fin un tableau de 5 lignes (animé, réduit, fixe, fixe sans lecture Claude, fondu seul), à côté des chiffres de l'essai de M4 (19,6 ; 0,5 ; 7,5) et de M4.1 (13,6 ; 0,5 ; 0,9). Ce que chaque écart dit : fixe − fixe sans lecture Claude = coût des transcripts ; animé − fixe = coût de l'animation ; animé − fondu seul = ce que rapporte de retirer des sortes de `.loop`.

Total : environ 5 minutes avec Dimitri, 4 sans lui. Les étapes 2 à 6 de l'essai de M4 qui étaient `OK` (cannons, Hold, Chart, mode panneau ouvert) ne sont pas rejouées : M4.4 ne touche ni leurs données ni leurs textes ; le changement de mode panneau ouvert se revoit en passant à l'étape 4.

**Si l'animé dépasse encore 15 %** : retour à Dimitri avec le tableau de l'étape 5 ; les options suivantes (moins de sortes de `.loop`, animation par la minuterie de 3 s au lieu du natif, ce qui reviendrait sur Q16) se décident sur ces chiffres, pas avant.


#### M4.5 : corrections après l'essai de M4.4 (2026-12-08)

Essai de M4.4 sur `d576206` : 104 OK, 5 écarts. CPU visible animé 18,4 % (borne 15) : base 6,1, transcripts 0,6, fondu 11,4, tangage et vagues 0,3. La question du `stat` des transcripts est close (0,6 point). Décisions de Dimitri (journal du lot, 2026-12-08) :

| # | Écart | Décision |
|---|---|---|
| 1 | Q1b : « red sails instead of pennant » | `ship-flag` : voile pendante rouge, « ! » blanc |
| 2 | Q1c : fanions dorés trop petits | tous les fanions retirés ; seul `ship-flag` porte du rouge fort, et un test rougit s'il le perd |
| 3 | Q2b : navires décalés par la voie des vagues | vagues sous la coque, dans la boîte du navire ; plus de voie ; tout navire au bord gauche du canon |
| 4 | CPU 18,4 % | fondu retiré : `working = ["bob","waves"]`, `blocked` immobile ; étincelle du canon inchangée |
| 5 | Q2a : lignes `t7q`… | le nom de l'onglet passe avant le titre du terminal (qui vaut l'id) ; un onglet nommé d'après son programme ne compte pas |
| 6 | (MANDATE) | les 8 images `-2` inutilisées sont supprimées ; `ship-X-1.svg` devient `ship-X.svg` ; `shipFrames` devient `shipImage` |

Construit par `cli-specialist` (`65cba32`, `956c8d4`, `8a125ea`, `a530156`, `60fad6e`). Première revue `guardian` rejetée : image dessinée, rouge hors voile et bornes des vagues non testés, aller-retour du défilement des vagues (trou à droite), reste de la dérive dans `frames.js`, plan non suivi (ce paragraphe).

Essai court de M4.5 (moins de 10 minutes) : noms des lignes, alignement des navires avec le canon, vagues sous la coque à l'œil, voile rouge à taille réelle, CPU animé visible sous 15 %.

#### M4.6 : corrections après l'essai de M4.5 (2026-12-08)

Essai de M4.5 sur `b43c05c` : 72 OK, 2 écarts. CPU visible animé 20,6 %, sans `.loop` 7,8 %, réduit 0,5 % : Herdr redessine toute la fenêtre tant qu'**un** `.loop` tourne ; le partage de M4.4 (« fondu 11,4 ») était mal lu, retirer le fondu ne gagnait rien. Lignes Claude Code réelles nommées `1` et `1` (onglets numérotés). Décisions de Dimitri (journal, 2026-12-08) : (1) « Mouvement à 3 s » : aucun `.loop` dans le mod, étincelle du canon comprise (lead, même règle) ; un navire `working` alterne deux poses (coque `BOB_PX`, vagues `SLIDE_PX`) à chaque rafraîchissement de 3 s déjà en place, compteur `ticks` dans `main.js`, aucune minuterie de plus ; un test de contenu refuse `.loop(` ; (2) « Préfixer par l'espace » : une ligne nommée d'après son onglet se lit `<space_name> / <tab_name>` ; (3) le test des fanions lit tous les éléments dessinés. Construit par `cli-specialist` (`be963f5`, `c9ccd10`, `4f07a8d`, 210 tests). Spec alignée (note M4.6, critères 15, 18 et 21). Essai très court de M4.6 : CPU visible sous 15 %, mouvement à 3 s jugé à l'œil, noms des lignes réelles.

---

## 6. Conceptions qui dépendent de A1.1

### 6.1 Agent ou commande
- **Si** l'entrée `essai-*` a `in_agents: false` et `has_parent: true` : la règle de `agents.js` est « parent présent et absent de `agents()` ».
- **Si** `program.agent` diffère de `in_agents` : on garde `agents()`, qui est documenté (extrait 2.5), et on consigne l'écart.

### 6.2 Terminal et session Claude Code

| Option | Condition | Coût |
|---|---|---|
| a. par pid de premier plan : `hc get` → `sessions/<pid>.json` lu directement | mesure 5 > 0 | aucune liste de dossier, aucun `fs/promises` |
| b. repli par `cwd` unique : `fs/promises.readdir(<config>/sessions)` | `foreground` absent, ou pid ≠ claude | une API de plus permise par le test de contenu, en lecture seule |
| c. aucune métrique de transcript | ni a ni b | le critère 6 devient « — » pour tous ; à remonter à Dimitri |

Recommandation : **a**, et **b** en repli seulement si la mesure l'impose. Le plan est alors mis à jour, sans question de plus : la spec l'a décidé (§4.2).

### 6.3 Étiquettes
- **Si** `labels` est présent dans `terminals()` : le badge et `jobName` se lisent sans appel.
- **Sinon** : `hc(["get", t, "--json"])` par agent d'une racine ArmadAI dans le minuteur de 3 s, et le test de contenu permet déjà `get`.

### 6.4 Consigne
- `--bg` entre dans la consigne si la mesure 3 montre que `hc run` bloque.
- `--keep` y entre si la mesure 2 montre que la sortie se perd sans lui.
- « follow it with `hc wait` » y entre si la mesure 1 montre que `hc wait` attend la fin et rend son code.
- Tout écart au texte de Q1 revient à Dimitri.

---

## 7. Récapitulatif des tâches

| # | Dépôt / PR | Domaine | Dépend de | Commit(s) |
|---|---|---|---|---|
| A1.1 | armadai / A1 | adapter-specialist | aucune | (lead) `docs: herdr-mod measurements in the lot plan` |
| A1.2 | armadai / A1 | cli-specialist | aucune | `test: …contract…`, `docs: …wiki…` |
| A1.3 | armadai / A1 | adapter-specialist | A1.1, A1.2 | `feat: long commands run with hc run under herdr` |
| A1.4 | armadai / A1 | cli-specialist | A1.3 ; relecture de Dimitri avant le push | (si ajout validé) `chore: ignore local graphify output` |
| 5.0 | herdr-armadai | lead | `.gitignore` relu par Dimitri | `chore: initial commit` |
| M1.1 | herdr-armadai / M1 | cli-specialist | 5.0 | `build: …`, `ci: …` |
| M1.2 | herdr-armadai / M1 | adapter-specialist | M1.1, A1.1 | `feat: core data…` |
| M1.3 | herdr-armadai / M1 | cli-specialist | M1.2 | `feat: agents, long commands and metrics views` |
| M2.1 | herdr-armadai / M2 | adapter-specialist | M1, 6.2 | `feat: Claude Code transcript metrics` |
| M2.2 | herdr-armadai / M2 | cli-specialist | M2.1 | `feat: token and context view` |
| M3.1 | herdr-armadai / M3 | adapter-specialist | M2, A1 fusionnée | `feat: ArmadAI layer data…` |
| M3.2 | herdr-armadai / M3 | cli-specialist | M3.1 | `feat: flows view and ArmadAI badges` |
| M4.1 | herdr-armadai / M4 (rien de commité) | adapter-specialist | aucune (jouable avant la fusion de M3) | faite le 2026-12-08 ; résultats commités dans armadai (`docs: herdr-mod plan records the M4.1 measurements`) |
| M4.2a | herdr-armadai / M4 | adapter-specialist | M3 fusionnée, M4.1, Q15 (toutes faites) | `test: closed list for the SVG files and the light and dark folders`, `test: timers, themed labels and forbidden names`, puis (2026-12-08, titre) `test: one plain title as the first child of each SVG` |
| M4.2b | herdr-armadai / M4 | cli-specialist (dessinateur) | M4.2a (titre compris), Q13, Q19 | `feat: pirate images, light and dark` |
| M4.3 | herdr-armadai / M4 | cli-specialist | M4.2b, Q12, Q17 | `feat: ship frames and themed labels`, `feat: pirate theme for the panel`, `docs: the look of the mod in the README and the changelog` |
| M4.4a | herdr-armadai / M4 | adapter-specialist | essai de M4 | `fix: an agent row falls back to its tab name` |
| M4.4b | herdr-armadai / M4 | cli-specialist (dessinateur) | essai de M4 | `fix: a pennant-sized flag and a closed chest` |
| M4.4c | herdr-armadai / M4 | cli-specialist | essai de M4 | `fix: the wake fits the ship column, without a port image` |
| M4.4d | herdr-armadai / M4 | adapter-specialist | essai de M4 | `test: a one-minute cost bench of the refresh cycles`, puis `perf: …` s'il y a lieu |
| M4.4e | herdr-armadai / M4 | cli-specialist | M4.4c, Q20 | `perf: animate only the ships that work or wait` |
| M4.6 | herdr-armadai / M4 | cli-specialist | essai de M4.5 | `refactor: no native animation, poses change at each 3 s refresh; …` (et 2 autres) |
| M4.5 | herdr-armadai / M4 | cli-specialist | essai de M4.4 | `feat: red sail for a ship that needs you, waves under the hull, no pennant and no fade` (et 4 autres) |
| tag | herdr-armadai | lead | M4 fusionnée | `v0.1.0` |

Revue et validation : `reviewer` puis `validator`, une fois par PR (A1, M1, M2, M3, M4). On suggère à lead de les marquer comme des lots distincts (`herdr-mod-a1`, `herdr-mod-m1`, …), pour que `flow status` les sépare.

---

## 8. Mesures relevées (rempli par A1.1)

### 8.1 Résultats de A1.1 (2026-12-07, herdr-app 0.1.20, hc 0.1.23)

Source : le résumé que Dimitri a collé, gardé hors dépôt. Le dossier brut a été supprimé (pas de `--keep-dir`) : ce qui n'est pas dans le résumé n'est pas connu. **Mesuré** = vu dans ce résumé. **Déduit** = dit comme tel.

**Mesuré**

| # | Mesure | Valeur vue |
|---|---|---|
| 1a | `hc run --json --bg` | code 0 ; sortie `{"address":"t4q","agent":"sh","cwd":…,"name":"essai-run-a","parent":"t4p","state":"live","turn":0}` : le champ d'id est `address` |
| 1a | entrée de `hc ls --json` | clés `address, agent, cwd, name, parent, state, turn, where` ; `labels` absent (le script lit `null`) ; `parent` = le terminal lanceur |
| 1a | `hc get --json` | clés `address, argv, cols, created_ms, cwd, die_with_parent, exit_code, finished_ms, foreground, identity, keep, labels, name, notify, parent, pid, reason, reported, rm, rows, screen, signal, state, status, status_ms, template, title, turn` ; `labels` présent (verdict OK) ; `foreground` = un objet `{argv, cwd, name, pid}` (le script de mesure l'aplatissait en `.pid` : `41564`, `ps` : `sh` ; forme réelle relevée à la validation de M2) |
| 1a | `hc wait` | code **0**, 6 s (la commande dure 8 s et avait démarré environ 2 s avant) : attend la fin, mais ne rend **pas** le code 3 de la commande |
| 1a | après la fin, sans `--keep` | `state: "finished"` ; `hc read` rend encore `essai-start|essai-end|` |
| 1b | `--bg --keep` | code 0 ; `state: "finished"` ; `hc wait` code 0 |
| 1c | `hc run` sans `--bg` | bloque jusqu'à la fin (3 s, code 0) ; sortie `{…,"output":"essai-c","state":"live",…,"wait":{"ended":true,"exit_code":5,"reason":"exit","signal":null,"terminal":"t4s",…}}` : le code de sortie 5 est dans `wait.exit_code` |
| 4 | sonde `essai-armadai` (`place:"none"`) ; `herdr-app check` 0, `mod.open` 0 | pour `essai-run-d` : `in_agents:false`, `parent:"t4p"`, `program:{key:"program",agent:false,shell:false}`, `labels:{"armadai.flow":"essai-f2","armadai.job":"essai-d","armadai.step":"essai-s2","where":"armadai / 1"}` |
| 4 | `readTextFile` | `inside_link`, `outside_link` et `outside_direct` : tous `read:9`. `outside_direct` est un fichier sous `$TMPDIR`, hors du home et hors du mod |
| 5 | lien `essai-armadai-lien` dans `mods/` | `herdr-app check` 0, `mod.open` 0, la sonde a écrit `.probe.json` à travers le lien, mêmes lectures |
| 3 | `foreground` et `~/.claude/sessions/<pid>.json` | 2 terminaux sur 4 ont un fichier (`t3q` pid 15104, `t4n` pid 14489) |
| 6 | `~/.config/herdr-app`, profondeur 2, hors `essai-*` | **10 lignes changées** (verdict DIFFÉRENT). Les noms et les dates ne sont pas dans le résumé |
| fin | contrôle final | aucun terminal `essai-run-*`, liste de `mods/` identique, les deux chemins disparus |

**Non mesuré** (absent du résumé) : la valeur de `exit_code` dans `hc get` de `essai-run-a` (la clé existe ; seule la valeur 5 de 1c est vue, dans `wait.exit_code`) ; ce que rend `hc wait --json` ; si l'entrée finie disparaît de `hc ls` sans `--all` ; l'effet d'un `hc wait` plus long que son `--timeout` de 180 s (l'aide dit « Seconds before it checks in, leaving it running ») ; les noms des 10 fichiers écrits ; la concordance de `sessionId` et `cwd` du fichier de session avec le terminal (le résumé ne montre que le pid).

### 8.2 Conséquences

**Section 6, ligne par ligne**

| Ligne | Décision qui tombe | Reste ouvert |
|---|---|---|
| 6.1 agent ou commande | Tombée : `in_agents:false` et `parent` présent pour une commande `hc run` ; `program.agent` est faux aussi, les deux signaux concordent. Règle de `agents.js` : « `parent` présent et absent de `agents()` ». | Un agent lancé par `hc run claude` (parent présent, mais dans `agents()`) n'a pas été sondé : la règle l'exclut par `agents()`, à confirmer à l'essai de M1. |
| 6.2 terminal et session | Tombée : option **a** (pid de `foreground` → `sessions/<pid>.json`) ; 2 terminaux sur 2 de ceux qui ont un fichier. Pas de `fs/promises.readdir`. | Concordance `sessionId`/`cwd` non vue. Déduit : pour une commande lancée par un agent, `foreground` est le `sh` de la commande (vu pour `essai-run-a`), pas `claude` : l'appariement ne vaut que pour les terminaux agents. Que les deux terminaux appariés soient bien des sessions `claude` est déduit (le résumé ne le dit pas). |
| 6.3 étiquettes | Tombée : **`labels` est présent dans `terminals()`**, donc le badge et `jobName` se lisent sans appel `hc get` ; le repli « `get` toutes les 3 s » n'est pas nécessaire. | Les labels portent aussi `where` (posé par l'app) : le mod ne lit que les clés `armadai.*`. |
| 6.4 consigne | `--bg` reste : sans lui `hc run` bloque (1c). `--keep` n'entre pas : le terminal fini reste lisible sans lui (1a), et `--keep` veut dire autre chose (récupérer un terminal perdu, `hc run --help`). « follow it with `hc wait` » : **à corriger**, voir ci-dessous. | Texte de Q1 : renvoyé à Dimitri. |

**Consigne Q1 (texte validé touché ; Dimitri a retenu cette phrase le 2026-12-07, « Phrase corrigée (Recommandé) »).** `hc wait` rend 0 pour toute commande finie ; le code de sortie n'est que dans `hc get --json` (`exit_code`). Texte corrigé, le plus court, qui ne change que la deuxième phrase :

> Then wait for it with `hc wait <id>` (it returns 0 whatever the command's exit code), read its last lines with `hc read <id> --lines 50` and its exit code with `hc get <id> --json` (field `exit_code`), where `<id>` is the terminal id that `hc run --json` printed (field `address`).

*(Résolue par la seconde mesure et la décision « Nouvelle phrase (Recommandé) » : voir 8.3 et Q1. Le texte proposé ici est remplacé.)* Question ouverte pour Dimitri : `hc wait` rend la main au bout de 180 s par défaut (d'après `hc wait --help`), alors qu'une suite de tests peut durer plus. Options : (1) le texte ci-dessus, sans rien de plus ; (2) y ajouter « and repeat it while `hc get <id> --json` shows `state` `live` » ; (3) mesurer d'abord ce que rend `hc wait --timeout 5` sur un `sleep 20`, dans la seconde passe ci-dessous. Recommandation : (1) maintenant, car la consigne dit « more than a minute » et l'échéance n'est pas mesurée ; (3) pendant la seconde passe, puis (2) si `hc wait` rend la main avant la fin.

**Étiquettes et wiki (`docs/wiki/herdr.md`).** Mesuré : `hc ls --json` ne porte pas `labels` ; `hc get --json` et `terminals()` oui. Effet sur le cœur du mod : il lit les labels dans `terminals()`, sans `hc get`. Effet sur le wiki : la phrase « `hc ls --json` does not carry them » (section Flow label) est **confirmée**. Elle ne portait aucune version ; les autres mesures de la page portent 0.1.16 et 0.1.18. A1.3 l'a complétée sans en changer le sens. Le texte écrit dans `docs/wiki/herdr.md` (section Flow label) est : « Read the labels with `hc get <terminal> --json` (field `labels`); `hc ls --json` does not carry them (measured with herdr-app 0.1.20 and hc 0.1.23: `hc get --json` has `labels`, `hc ls --json` does not). »

**`readTextFile` hors du dossier du mod.** Mesuré : il lit un fichier de `$TMPDIR`, hors home ; la limite « read in home » d'AGENTS.md vise `fs/promises`. Déduit : aucune borne de l'app ne l'empêche de lire un fichier lisible de moins de 1 MiB (limite du `herdr.d.ts`, non mesurée). Effet sur la règle (b) : elle reste tenable (lecture seule, aucune écriture), mais la sûreté tient au **test de contenu**, pas à l'app : il doit refuser tout appel à `readTextFile` dont le chemin ne vient pas des sources prévues. Effet sur le README : sa section « ce que le mod lit hors de son dossier » liste exactement `<ancêtre du cwd d'un agent>/.armadai/project.yaml` (couche ArmadAI seulement), `~/.claude/sessions/<pid>.json` (pid, sessionId, cwd) et le transcript d'une session (M2). Déduit, à vérifier en M2 : la limite de 1 MiB de `readTextFile` est inférieure aux « 4 MiB du transcript » de Q4 ; M2.1 lit la fin du transcript par `exec("tail", …)` (déjà permis) ou ramène la limite.

**Ce que l'app écrit d'elle-même.** Mesuré seulement : 10 lignes changées hors `essai-*`. Déduit : rien sur la cause (la liste contient aussi tout fichier que l'app réécrit toujours, comme l'état de la fenêtre, sans lien avec l'essai). Une seconde mesure courte est utile : sans elle, Q5 ne sait pas si l'ouverture d'un mod `place:"none"` fait écrire l'app (un layout, des réglages) à un endroit que `trash` de `mods/essai-<nom>/` ne nettoie pas, ce qui sortirait l'essai de l'exception du 2026-12-07. Forme proposée : le bloc 6 seul, sans terminaux, avec `--keep-dir`, en deux temps. (A) témoin : liste nom + date de `~/.config/herdr-app` (profondeur 2), attente de 30 s, nouvelle liste. (B) création du seul dossier `essai-armadai`, `herdr-app check`, `mod.open`, attente de 30 s, nouvelle liste, retrait. On rapporte les noms qui bougent en B et pas en A. Aucun contenu lu. En passant, la même passe peut mesurer `hc wait --timeout 5` sur un `sleep 20` (option 3 ci-dessus).

### 8.3 Résultats de la seconde mesure (2026-12-07, herdr-app 0.1.20, hc 0.1.23)

Source : la copie de sortie de la seconde mesure, gardée hors dépôt (`essai2-sortie.txt`, `listes/`, sorties brutes de C), relue fichier par fichier le 2026-12-07. Tout ce qui suit est **mesuré**, sauf mention « déduit ».

**A, témoin (30 s, rien créé).** `A0.txt` et `A1.txt` (408 lignes chacun, `~/.config/herdr-app`, profondeur 3) sont identiques (`diff` vide) : aucun nom ni date n'a bougé.

**B, `essai-armadai` seul (`place:"none"`).** `herdr-app check` code 0, `mod.open` code 0 (`{"ok": true}`). Entre `B0.txt` et `B1.txt` (prise avant la mise à la corbeille), le `diff` donne :
- la date de `mods/` passe de `10:09:09` à `10:19:03` (le dossier du mod est créé à `10:19:03`) ;
- cinq entrées nouvelles, toutes sous `mods/essai-armadai/` : le dossier, `main.js`, `mod.json`, et **`gpui-kit.d.ts` et `jsconfig.json`**, que l'app a écrits elle-même dans le dossier du mod (`jsconfig.json` et `.d.ts` : les fichiers que AGENTS.md dit écrits par l'app, extrait 2.2) ;
- rien d'autre dans `~/.config/herdr-app`.
Le `DIFFÉRENT` du script en B est une fausse alerte : le seul nom hors du dossier du mod est `mods/` lui-même, dont la date change quand on y crée une entrée. La lecture du coordinateur parle de « création puis mise à la corbeille » : la liste B1 précède le retrait, la date vient donc de la création seule (la corbeille n'est pas dans la liste).

**Ce que cela ne dit pas** (déduit) : la première mesure avait vu 10 lignes changées hors `essai-*`, avec des terminaux, deux mods, un lien et des overlays. Le témoin A et le mod B seul n'en reproduisent aucune : la cause de ces 10 lignes reste **inconnue** (ni le mod seul, ni l'attente seule). Hypothèses non testées : l'activité des terminaux, le lien symbolique, ou une écriture rare que 30 s ne voit pas.

**C, `hc wait` sur `sleep 20; exit 3` (terminal `t4v`).**

| Appel | Code | Durée | Sortie |
|---|---|---|---|
| `hc wait --timeout 5 <id>` (la commande tourne) | 0 | 5 s | `{"children":[],"ended":false,"exit_code":null,"reason":"timeout","signal":null,"status":null,"terminal":"t4v","turn":0}` |
| `hc get --json` juste après | | | `state:"live"`, `exit_code:null` |
| `hc wait --json --timeout 40 <id>` jusqu'à la fin | 0 | 15 s | `ended:true`, `exit_code:3`, `reason:"exit"` |
| `hc get --json` après la fin | | | `state:"finished"`, `exit_code:3`, `reason:"exited"` |
| `hc wait --json <id>` sur le terminal fini | 0 | 0 s | `ended:true`, `exit_code:3` |

Verdicts du script : `exit_code` de `hc get` égal à 3 OK ; `hc wait --timeout 5` rend 0 avant la fin OK ; plus de `essai-wait` OK ; `mods/essai-armadai` disparu OK.

**Conséquences**
- **Consigne Q1.** Décidée par Dimitri (« Nouvelle phrase (Recommandé) ») : `hc wait --json <id>`, répété tant que `ended` est `false`, `exit_code` pris dans cette sortie ; `hc read` pour les dernières lignes. Elle remplace la première retouche (§8.2). Mesuré : à l'échéance, `hc wait` rend 0 avec `ended:false`. Le délai de trois minutes de la consigne vient de l'aide (`hc wait --help`, 180 s par défaut), pas d'une mesure à 180 s : seule l'échéance de 5 s est vue. Texte dans la section 9, Q1.
- **Q5, essai en overlay.** Elle reste dans l'exception du 2026-12-07 : aucune écriture mesurée hors de `mods/essai-armadai/`, sauf la date de `mods/`. Les deux fichiers que l'app y ajoute (`gpui-kit.d.ts`, `jsconfig.json`) partent avec le dossier, retiré par `trash` sur son chemin exact. Le dock réel d'un mod `place:"right"` n'a pas été mesuré (la copie d'essai est en `place:"none"`) : il se voit à l'installation de Dimitri, comme Q5 l'a décidé.
- **Mod installé** (déduit) : l'app écrira aussi `jsconfig.json` et `gpui-kit.d.ts` dans `~/.config/herdr-app/mods/armadai/`. Ces deux fichiers ne sont pas dans le dépôt ; le README du mod le dit, et le test de contenu porte sur le dossier `mods/armadai` du dépôt.

### 8.4 Résultats de M4.1 (2026-12-08, herdr-app 0.1.20)

Sources :
- les deux passes de la sonde `trial.sh` de M4.1 jouées par Dimitri le 2026-12-08, résumées par lead au journal du lot (10:06 et 10:21) et dans son brief à l'architecte ; la sonde et les captures (`shots/`) sont gardées hors dépôt ;
- les captures `05-E-a.png`, `05-E-c.png`, `06-F.png` et `07-F2.png`, relues par l'architecte le 2026-12-08 ;
- les réponses de Dimitri aux questions de la sonde, citées telles quelles.

La première passe s'est arrêtée pendant la mesure de CPU : Herdr a été quitté par erreur et a redémarré (journal, 10:06). La partie CPU a été rejouée en entier par `trial.sh --cpu-only`, avec une garde qui refuse une passe si le pid de Herdr change. **Mesuré** = vu dans une capture, une réponse de Dimitri ou une sortie du script. **Déduit** = dit comme tel.

| # | Mesure | Résultat | Ce que cela décide |
|---|---|---|---|
| 1 (A) | `image()` d'un SVG multicolore | couleurs gardées ; avec une seule dimension posée (`.w(128)`, `.h(24)`), l'autre suit le rapport du `viewBox` ; un dessin 2:1 dans une boîte 4:3 est réduit avec des bandes vides (letterbox), ni étiré ni rogné ; les boîtes grises collent à leur image | `image()` pour toutes les images du thème ; `.w()` et `.h()` au rapport du `viewBox` (M4.2b, M4.3) |
| 2 (B) | `svg()` du même fichier | une seule teinte ; `text_color("#ff0000")` le rend tout rouge | `svg()` n'est pas pour les navires ni pour aucune image en couleurs |
| 3 (C) | `light/a.svg` et `dark/a.svg` | les deux affichés, de couleurs différentes ; `herdr-app check` rend 0 avec les deux sous-dossiers | la règle d'entrées de M4.2a telle qu'écrite |
| 4 (D) | fondu : `b.svg` sur `a.svg`, `.loop("opacity", {from: 0, to: 1, period: 1600})` | le fondu change d'une capture à l'autre, il est fluide en direct, aucun éclair à l'ouverture de l'overlay | le fondu à deux images superposées ; aucun retour à Dimitri pour un scintillement |
| 5 (E) | tangage, 2 px | réponse de Dimitri : « E1 no move; E2 moves up/down, no shift; E3 moves up/down, no shift; E4 moves up/down, no shift » | voir ci-dessous |
| 6 (F) | mode | voir ci-dessous | `settings()?.dark` |
| 7 | `svglint` 4.2.1 | évaluation du constructeur, selon le brief de lead (entrée de journal antérieure aux 15 relues, non revue par l'architecte) : 81 paquets de plus au lock ; il ne sait pas dire « attribut permis mais facultatif » ; il faudrait de toute façon environ 45 lignes de code maison | Q15 : vérificateur maison |
| 8 | CPU | tableau ci-dessous | Q16 : borne de 15 % |
| 9 | Herdr réduit | 10 lignes animées : 13,2 % visible, 0,5 % réduit ; 10 lignes fixes réduites : 0,5 % | « stop when not shown » vérifié pour une fenêtre réduite |

**E, tangage.** Ce que la sonde dessinait : E1, une image libre dans la ligne avec `.loop("top")` ; E2, une boîte `relative()` qui contient l'image, `.loop("top")` sur l'image ; E3, la même boîte, image en `absolute()`, `.loop("top")` ; E4, comme E3 avec `.loop("left")`.
- Mesuré : E1 ne bouge pas. Dans une boîte relative (E2, E3), l'image bouge et ses voisines restent en place.
- **E4 n'est pas clair** : Dimitri l'a vu bouger « up/down », alors qu'il est animé par `left`. Sur les captures `05-E-a` et `05-E-c`, le bateau de E4 est décalé d'environ 3 px vers la droite (bord gauche à 605 px puis 608 px en coordonnées d'écran affichées), les autres ne le sont pas. Déduit : `.loop("left")` déplace bien l'image à l'horizontale, et le « up/down » est une erreur de lecture. Les vagues de M4.3 en dépendent : l'essai de M4 (point 4) le vérifie.

Mise en page d'un navire qui en découle (M4.3) :

```mermaid
flowchart LR
  ROW["ligne de la flotte (h_flex)"] -->|"enfant à taille fixe"| BOX["boîte du navire : div().relative().flex_none().w().h(), 2 px de marge"]
  BOX -->|"absolute, top 0, left 0"| I1["image : light|dark/ship-*-1.svg"]
  BOX -->|"absolute, .loop opacity 0..1"| I2["image : ship-*-2.svg (fondu)"]
  BOX -.->|".loop top (tangage) ou .loop left (vagues)"| MOVE["déplacement dans la boîte : les voisines ne bougent pas"]
  ROW -->|"à côté"| TXT["mot d'état, temps, programme (labels.js)"]
```

Ce qu'il faut regarder : le mouvement vit dans une boîte relative de taille fixe, jamais sur une image libre de la ligne ; c'est la forme E3 (et D pour le fondu), la même que celle des lignes de la mesure de CPU.

**F, mode.** Lu sur les captures `06-F.png` (avant) et `07-F2.png` (après le passage de macOS en sombre) :

| Valeur | Avant | Après |
|---|---|---|
| `settings().dark` | `false` | `true` |
| `settings().appearance` | `(undefined)` | `(undefined)` |
| `settings().theme` | `"paper"` (une chaîne) | `"ink"` |
| `themes()`, `light` du thème courant | `true` | `false` |
| image choisie par `settings().dark` (F1) | `light/` | `dark/` |
| image choisie par `themes()` (F2) | `light/` | `dark/` |
| nombre de `render` depuis l'ouverture | 1 | 1 |

Réponses de Dimitri : QF1, « F1 choosen by settings.dark(), F2 choser by themes() light flag » ; QF2 (valeurs et images ont suivi le changement de macOS), « y » ; QF3, « 1 ».
- Mesuré : `settings().dark` suit l'apparence de macOS, et `themes()` dit la même chose. Le mod lit donc `settings()?.dark === true`, sans repli.
- **Non mesuré** : le re-rendu d'une vue restée ouverte pendant le changement. La sonde rouvrait l'overlay à chaque capture ; le compte de `render` vaut 1 dans les deux captures, c'est-à-dire une vue neuve. Le critère 16 (« sans recharger ») se joue donc à l'essai de M4, point 6, panneau ouvert.

**CPU** (2 passes de 10 s par cas, stables entre elles ; moyenne du temps CPU du processus Herdr divisé par le temps écoulé, en % d'un cœur ; décision « Version courte (Recommandé) », journal 09:33) :

| Cas | 1 ligne | 5 lignes | 10 lignes |
|---|---|---|---|
| images fixes | 0,9 % | 0,7 % | 0,9 % |
| natif (fondu + tangage par ligne) | 11,9 % | 12,4 % | 13,6 % |
| minuterie de 500 ms qui échange les images (sonde seulement) | 1,7 % | 2,0 % | 1,9 % |

- Témoin, une overlay avec un titre seul : 0,7 %.
- Mesure 9 : voir le tableau principal.
- Déduit : le coût de l'animation native est **par image dessinée, pas par ligne** (11,9 % pour 1 ligne, 13,6 % pour 10). Tant qu'une animation tourne, Herdr redessine à sa cadence ; une animation de plus ajoute peu, en ajouter une première coûte tout.
- Le natif coûte environ six fois la minuterie de 500 ms. Dimitri garde le natif (Q16).
- La première passe avait vu 13,8 % pour 10 lignes animées visibles (journal, 10:06) : même ordre de grandeur.

**Écart avec un texte validé.** La spec écrit au critère 18 « ne consomme pas notablement plus que sans animation » et, en anti-objectif, « l'habillage ne doit pas alourdir le panneau au point de coûter plus qu'une liste ». La mesure dit le contraire (13,6 % contre 0,9 %), et Dimitri a choisi en connaissance de cause une borne de 15 %. Le plan suit la décision (§0, §9 Q16). La spec est à aligner par `analyst`, sur demande de lead.

---

## 9. Décisions (Dimitri, 2026-12-07)

Les onze questions du plan ont reçu leur réponse ; les mots de Dimitri sont consignés au journal du lot. Chaque décision ci-dessous reprend ses mots, puis ce qui est retenu. S'y ajoute une règle propre au lot, la dernière de la liste.

**Q1. Texte de la consigne compilée par `link`** (bloc ArmadAI de `CLAUDE.md`, sous `herdr` actif). Décision : « Tel quel (Recommandé) », **retouchée deux fois le 2026-12-07 après les mesures de A1.1** :
- après la première mesure, « Phrase corrigée (Recommandé) » : `hc wait` rend 0 quel que soit le code de sortie ;
- après la seconde mesure (§8.3), « Nouvelle phrase (Recommandé) » : la deuxième phrase de la consigne devient celle ci-dessous (`hc wait --json`, répété tant que `ended` est `false`, `exit_code` pris dans sa sortie). Elle remplace la première retouche.

Le texte ci-dessous est celui qui entre dans le golden (A1.3).

Texte retenu, placé après le paragraphe `### Sessions`, en fin de bloc :

> `### Long commands (Herdr)`
>
> If `HC_TERMINAL_ID` is set in your environment (a Herdr terminal), run a command you expect to take more than a minute (a test suite, a build, a benchmark) with `hc run --json --bg --label armadai.job=<short name> -- <command>` instead of the Bash tool, so that its output shows live in a terminal of its own. Then wait for it with `hc wait --json <id>`, again while its `ended` is `false` (it gives up after three minutes and still returns 0), take the command's exit code from its `exit_code`, and read its last lines with `hc read <id> --lines 50`, where `<id>` is the terminal id that `hc run --json` printed (field `address`). Otherwise, run it with the Bash tool.

**Q2. Lignes de rapport de `link`.** Décision : « Claude + autres cibles (Recommandé) ». Lignes retenues, sur le modèle du session link :
- `claude: herdr long commands: approximated (instructions in CLAUDE.md: hc run in a Herdr terminal, else Bash; Claude Code decides whether to follow)` ;
- pour `opencode`, `codex` et `copilot` : `herdr long commands: not-compiled (Claude Code only)` ;
- sans coordinateur : `herdr long commands: not-compiled (no coordinator: no CLAUDE.md to write the instructions into)`.

**Q3. Entrée CHANGELOG d'armadai** (`Unreleased / Changed`). Décision : « Telle quelle (Recommandé) ». Texte retenu :

> - With `herdr` on, the block that `link --target claude` writes in `CLAUDE.md` asks the model to start a command it expects to last more than a minute with `hc run`, labelled `armadai.job=<name>`, so that its output shows in a terminal of its own instead of a silent Bash call. `armadai flow status --json` and the labels `armadai.flow`, `armadai.step` and `armadai.job` are now a contract (`contracts/herdr-armadai/contract.json`) kept stable for the Herdr mod `herdr-armadai`. Run `armadai link` to update `CLAUDE.md`.

Le lot n'a pas d'issue : l'entrée se termine par le numéro de PR, `(#NNN)`, que lead ajoute à l'ouverture.

**Fenêtre d'un terminal.** Décision : « Ajouter les lignes » (critère 3 de la spec) : la fenêtre montre le terminal vivant et ses dernières lignes de `hc read`. Phrase du README [texte validé], « Ajouter cette phrase (Recommandé) » : « While a terminal's window is open, it also runs `hc read <terminal> --lines 40` every 3 seconds for that terminal (an agent or a command), to show its last lines under it, only while the Herdr window is visible, and stops when you close the window. »

**Q4. Langue et libellés du mod**, et section du wiki. Décision : « Anglais, tels quels (Recommandé) ». Libellés retenus :
  - Sections : `Agents`, `Long commands`, `Metrics`, `Flows`.
  - États : `working`, `blocked`, `done`, `idle` (ceux de Herdr) ; `running`, `finished (exit <n>)`, `finished`.
  - Valeurs absentes : `—`, `ambiguous session`, `no session found in ~/.claude`, `unknown format (Claude Code <version>)`.
  - Limite : `last 4 MiB of the transcript; totals are not complete`.
  - Fenêtre : titre `<agent or command name>, <state>` et bouton `Close`.
  - Badge : `<flow>/<step>`.
  - Flows : `<flow> #<lot>: <status>`, puis une ligne par étape, `<sign> <step> (<agent>) <state>`, puis une ligne par boucle, `<from> -> <to> x<times>` (exemple : `write -> check x2`) : **[texte validé]**, 2026-12-07 (M3.2). Sans lot, `#<lot>` est omis ; sans état, `<state>` aussi (`armadai-lines.js`).
  - Place de la section Flows : **après Metrics** (**[texte validé]**, 2026-12-07, M3.2).
  - Schéma : `armadai flow status: unknown schema <schema>`.

Durées et temps par état (M1.3, `labels.js`) : **[texte validé]**. Décision de Dimitri, 2026-12-07 : « Telle quelle (Recommandé) ».
- Une durée s'écrit `42s`, `3m 05s` ou `1h 02m` (`formatDuration`), et `—` quand elle est inconnue.
- Le temps par état s'écrit `working 3m 05s · idle 40s` (`stateTimes`), dans l'ordre `working`, `blocked`, `done`, `idle`, avec seulement les états qui ont du temps, et `—` quand aucun n'en a.

README du mod (M1.3), sections Install et « What it reads and runs » : **[texte validé]**, « Tel quel (Recommandé) ». Le texte validé est consigné hors dépôt (journal, 12:51), avec deux retouches validées depuis.
- Phrase de limite. Décision : « Ajouter (Recommandé) ».

  > This test reads the source text: it guards against an accidental drift, not against a hostile change, and it cannot see values computed while the mod runs. Read the code before installing a version you did not review.

- Phrase corrigée. Décision : « Corriger (Recommandé) ». Elle remplace « Nothing is polled for these. » :

  > It rereads them every 3 seconds, in memory, without starting any program.

La phrase du README « starts no program other than `hc`, with the verbs `ls`, `get` and `read` only » devient exacte avec le correctif `ae3df32`, qui ferme `exec` en M1. C'était l'écart (1) de la revue de M1.

**Lignes de tokens dans Metrics (M2.2, `claudeLines`)** : **[texte validé]**. Décision de Dimitri, 2026-12-07 : « Tels quels (Recommandé) ». Toute valeur absente s'affiche `—`.
> `<model> · context <n> · cost $<n.nn>`
>
> `input <n> · output <n> · cache read <n> · cache created <n>`

Les autres lignes de M2.2 reprennent des libellés déjà validés plus haut dans cette même section Q4 : `—`, `no session found in ~/.claude`, `unknown format (Claude Code <version>)` et la ligne de limite. Le libellé `ambiguous session` n'est plus utilisé : l'option a de 6.2 n'a pas de cas ambigu.

**Textes du README pour M2** : **[texte validé]**. Décision de Dimitri, 2026-12-07 : « Tels quels (Recommandé) ». La phrase sur la version a été retouchée, décision « Nommer la version (Recommandé) ».
- Puce ajoutée à « What it reads and runs » :
  > For an agent that runs Claude Code, it reads `~/.claude/sessions/<pid>.json` for the pid in the foreground of the agent's terminal (to get the session id and folder), then runs `tail -c 4194304` on that session's transcript in `~/.claude/projects/`. It keeps only numbers (token counts, cost), the model name and the Claude Code version; the text of the conversation is not kept or shown. The format of transcripts is not documented by Anthropic and changes between Claude Code versions: a key it does not find shows as the absent value.
- Phrase ajoutée à la fin de cette puce. Décision de Dimitri, 2026-12-07 : « Ajouter (Recommandé) » :
  > Only sessions under `~/.claude` are found: a Claude Code started with another `CLAUDE_CONFIG_DIR` shows as `no session found in ~/.claude`.
- Phrase modifiée :
  > It writes no file, uses no network, and starts no program other than `hc`, with the verbs `ls`, `get` and `read` only, and `tail -c 4194304` on a transcript.

**Essai de M2.** Décision de Dimitri, 2026-12-07 : « Tes agents réels (Recommandé) ».
- Dimitri regarde dans le panneau un de ses agents Claude Code réels.
- Le mod n'en lit que des nombres (tokens, coût), le nom du modèle et la version de Claude Code.
- Le script ne lit ni ne copie rien.
- Le cas sans session se vérifie avec un `CLAUDE_CONFIG_DIR` jetable.

Liste de ce que l'essai observe : fin de M2.2.

Section du wiki d'armadai, « The Herdr mod », retenue telle quelle :

> The Herdr.app mod `herdr-armadai` (separate repository, MIT) shows each agent's live screen, the long commands started with `hc run`, Herdr metrics and Claude Code token counts; for an agent whose project uses ArmadAI, it also shows the live flows and the flow and step of the agent. It reads `armadai flow status --json` and the labels listed in `contracts/herdr-armadai/contract.json`, which ArmadAI keeps stable. ArmadAI never installs it: copy `mods/armadai` of that repository into `~/.config/herdr-app/mods/`.

Second paragraphe de « The Herdr mod » : **[texte validé]**. Décision de Dimitri, 2026-12-07 : « Le garder (Recommandé) » ; texte consigné au journal (« Record of validated wiki text »).

> The contract is versioned (`armadai.herdr-contract/1`): keys are added, never renamed, retyped or removed. A test (`crates/armadai/tests/herdr_contract.rs`) checks every key and its type against the output of `armadai flow status --json` on an invented project, and the example document `contracts/herdr-armadai/flow-status.example.json` is that output. The interface of Herdr it relies on was measured with herdr-app 0.1.20 and hc 0.1.23.

Sous-section « Long commands » de « What `link` writes » (A1.3) : **[texte validé]**. Décision de Dimitri, 2026-12-07 : « La raccourcir (Recommandé) ».

> With `herdr` on, the `CLAUDE.md` block of `link --target claude` also asks the model to start a command it expects to take more than a minute with `hc run`, so that its output shows live in a Herdr terminal, then to wait for it with `hc wait --json` until `ended` is `true` (`hc wait` gives up after three minutes, per `hc wait --help`, and still returns 0, as measured with herdr-app 0.1.20 and hc 0.1.23). Without `herdr`, nothing changes, and `link` never calls `hc`.

Mention de version dans la section « Flow label » : écrite par A1.3 sans changement de sens ; texte cité en §8.2.

**Q5. Essai et dock du mod.** Décision : « Copie d'essai en overlay (Recommandé) ».

Au premier passage, Herdr « docks one copy per `mod.json` into the shown layout » (extrait 2.2). Ce qui est retenu :
- Le mod livré garde `place: "right"`.
- La copie d'essai, `mods/trial-armadai/`, a son `mod.json` réécrit en `place: "none"` par `trial.sh`, et s'ouvre en overlay par `herdr-app do mod.open --name trial-armadai`. Les noms suivent la règle « Passer en anglais » du 2026-12-07 ; les mesures d'A1.1 ont été jouées avec `essai-armadai`, avant cette règle.
- Le dock réel se voit à l'installation de Dimitri, hors essai.
- La mesure A1.1, point 6, dit si l'app écrit quand même ; si oui, cela revient à Dimitri.

**Q6. Qui construit le JS de herdr-armadai.** Décision : « adapter + cli (Recommandé) ».
- `adapter-specialist` : les données et les formats tiers (`host.js`, modules purs, test de contenu, contrat).
- `cli-specialist` : la vue, les libellés, le README, l'outillage et le `.gitignore`.
- Les règles de mesure d'`armadai-rules` s'appliquent telles quelles : mutation de `node --test`, faux `hc` et faux `armadai` injectés.

**Q7 et Q8. Linter et hook.** Décision : « Biome + hook neuf (Recommandé) ».
- Linter : `@biomejs/biome`, épinglé exact. C'est un paquet nouveau, validé.
- Hook : `.githooks/commit-msg` écrit de zéro, avec la même règle (une expression régulière), sans `cz` et sans rien copier d'armadai.

**Q9. Titulaire de la licence MIT de herdr-armadai.** Décision : « Identifiant GitHub ». La ligne de `LICENSE` est `Copyright (c) 2026 Dr0drigues`.

**Q10. Emplacement et provenance du contrat dans armadai.** Décision : « contracts/herdr-armadai/ (Recommandé) ».
- `contracts/herdr-armadai/contract.json` et `contracts/herdr-armadai/flow-status.example.json` sont à la racine du dépôt.
- Le test les lit à l'exécution, jamais par `include_str!`.
- La provenance et la licence des deux fichiers sont dans `contract.json`, clé `files`. L'exemple reste un document de `flow status` inchangé.

**Q11. CHANGELOG et version de herdr-armadai.** Décision : « Added, tag à la fin (Recommandé) ».
- Section `Added`.
- Un seul tag, `v0.1.0`, posé par lead **après la fusion de M4** (corrigé le 2026-12-07 : Dimitri, « Après, avant la 0.1.0 » ; c'était « à la fusion de M3 »).

Entrées retenues sous `Unreleased`. La ligne Metrics a été complétée en M2.2, décision de Dimitri du 2026-12-07 « Compléter (Recommandé) », **[texte validé]** :

> ### Added
> - Agents: each agent's state, time in that state and program; a click opens its live screen in a window.
> - Long commands: terminals started with `hc run` by an agent, with their command, state, duration and last lines.
> - Metrics: time per state while the mod runs; for Claude Code agents, model, input, output, cache read and cache created tokens, the context of the last turn and the cost when the transcript has it, read from the end of the transcript, with `no session found in ~/.claude` or `unknown format (Claude Code <version>)` when it cannot read them.
> - ArmadAI layer: the Flows section lists the runs, steps and loops of each project root (refreshed every 3 seconds and when its state folder changes), each agent shows its flow/step badge, and a long command shows its armadai.job name instead of its command line.
> - The contract with armadai (`contract/contract.json` and an example of `flow status --json`) is copied from armadai's `master` at commit ea3be15, after 1.0.0-rc.16, because no armadai release contains it yet; a weekly check compares it with the latest release once one does.

Les deux dernières lignes sont celles de M3, **[texte validé]** le 2026-12-07, recopiées du `CHANGELOG.md` de herdr-armadai à `90c8173` ; elles remplacent la ligne de couche proposée au départ (« ArmadAI layer, for agents whose project has … »).

**Règle du lot : passe `.gitignore` avant commit et push.** Dimitri, 2026-12-07 : « avant de commit/push, on fera une passe sur .gitignore ».
- Côté herdr-armadai, aucun commit avant que Dimitri ait relu le `.gitignore` de §5.0, que lead lui soumet.
- Côté armadai, aucun push de `feat/herdr-mod` avant la tâche A1.4 et sa relecture par Dimitri.

Le test `gitignore.test.js` de M1.1 empêche ensuite qu'un ajout au `.gitignore` masque un fichier du mod ou du contrat.

**Q12. M4 : décisions de Dimitri (2026-12-07), et textes à valider.** Décisions, reprises du brief de lead (le journal n'a pas été relu par l'architecte) :
- Dessins : un constructeur dessine, Dimitri valide chaque image à l'essai.
- Originalité : « 100% original (je suis très à cheval sur la propriété intellectuelle) ». Le dessinateur part de zéro et ne s'appuie jamais sur des images existantes, l'œuvre d'un artiste, le mod de référence ni une franchise.
- Animation : native d'abord (`.loop` d'opacité pour un fondu à deux images, `.loop` `left`/`top` pour le tangage, `.spin`). Une minuterie ne vient qu'après la mesure de son coût en M4.1 et une nouvelle décision.
- Textes, tous thématisés, **[texte validé]** : `Fleet`, `at anchor`, `under sail`, `flag up`, `needs you`, `in port`, `Chart`, `Cannons`, `fuse lit`, `fuse out`, `Hold`, `context`, `loot`.
- Contenu d'un SVG : liste fermée (formes, `path`, `g`, `defs`, dégradés, `viewBox`, `fill`, `stroke`, `opacity`) ; tout le reste refusé (`<text>`, `<style>` avec `url(`, `@import`, `<use>` vers un autre fichier, `data:`, `on*`, `<!DOCTYPE>`, métadonnées d'éditeur, chemins de machine) ; 8 KiO au plus. Détail en M4.2a.
- XML bien formé : `svglint` (npm 4.2.1, MIT) évalué en M4.1 contre la liste fermée, en devDependency ; repli, un petit vérificateur strict dans le test, avec mutations. Voir Q15.
- Liste des noms interdits : proposée en M4.2a, validée par Dimitri à la relecture du plan (Q14).
- SVG rangés dans `light/` et `dark/` ; la règle d'entrées du régime (b) admet exactement ces deux sous-dossiers de `.svg` (M4.2a).
- Niveaux de gris : à l'œil, à l'essai, sans capture.
- Mouvement réduit : pas de réglage en 0.1.0, le README dit la limite ; un réglage après 0.1.0.
- Borne de CPU du critère 18 : fixée après la mesure de M4.1 (Q16).
- Tag `v0.1.0` après la fusion de M4 (Q11 corrigée).

Textes nouveaux, **à valider** avant M4.3 (règle du 2026-10-27) :
- a. `commandState` d'une commande finie avec code : `fuse out (exit <n>)`. C'est `fuse out` validé, suivi de la forme `(exit <n>)` déjà validée en Q4.
- b. README, section « Look » :
  > The images are drawn from scratch for this mod and are under its MIT license; none is copied from, traced from or based on another mod, an artist's work or a franchise.
  >
  > The ships move with Herdr's native animations, which stop when the panel is not shown. They cannot be turned off in this version: no reduced-motion setting that a mod can read was found in Herdr's documentation, and the mod has no settings. Each ship keeps its state word and a still first image that tells its state apart.
- c. CHANGELOG, une ligne ajoutée à `Added` :
  > - Pirate look: each agent is a ship drawn after its state (`at anchor`, `under sail`, `flag up`, `in port`), a long command is a cannon whose fuse is lit or out, the context and the cost show as a gauge and loot, and the flows as a chart; light and dark images follow Herdr's appearance and move with its native animations.
- d. Les quatre lignes `Added` existantes commencent par le nom de leur section ; proposition : `Fleet (agents):`, `Cannons (long commands):`, `Hold (metrics):`, et pour la couche `the Chart section (flows) lists …` à la place de `the Flows section lists …`. Le reste de chaque ligne est inchangé. Cette forme adapte le d validé, parce que la ligne de couche a changé après la réponse de Dimitri : revalidée par Dimitri le 2026-12-08, « Telles quelles (Recommandé) » [texte validé].

Recommandation : les quatre tels quels.

**Réponses de Dimitri (2026-12-07) aux questions Q12 à Q15 et Q17.**
- Q12 : « Tels quels » : les textes a à d sont validés [texte validé].
- Q13 : « Anneau + nombre » (option a).
- Q14 : liste des noms interdits « Telle quelle ».
- Q15 : « Selon la mesure » : le petit vérificateur maison, sauf si M4.1 montre que svglint couvre toute la liste fermée ; dans ce cas, Dimitri tranche avec le nombre exact de paquets.
- Q17 : « Mots pirates » (option a).

**Q13. La jauge du contexte.** La spec dessine une « jauge ronde », et dit aussi « pas de pourcentage de remplissage du contexte » (la taille de fenêtre de chaque modèle n'est pas dans les transcripts).

| Option | Ce qu'on voit | Coût |
|---|---|---|
| a. **anneau décoratif**, le nombre au centre ou à côté (`context 182340`) | une jauge qui ne se remplit pas | aucun ; aucun chiffre inventé |
| b. remplissage sur une échelle fixe (par exemple 200 000 tokens) | une jauge qui monte | invente une fraction fausse pour tout modèle d'une autre taille ; contredit le non-objectif |
| c. remplissage selon une table de tailles par modèle | une jauge juste pour les modèles connus | une table à tenir à jour dans le mod ; contredit le non-objectif ; hors périmètre |

Recommandation : **a**. Le dessin reste celui de la maquette, mais il ne prétend pas mesurer ce que le mod ne connaît pas.

**Q14. Liste des noms interdits** (critère 19). La liste est en M4.2a, point 5 : le mod de référence et son auteur, son monde, et seize noms de franchises pirates connues ; les mots communs du thème (`pirate`, `ship`, `treasure`, `jolly roger`) restent permis. Options : a. telle quelle ; b. ajouter ou retirer des noms. Recommandation : **a**, complétée par Dimitri s'il pense à une œuvre de plus.

**Q15. Vérifier les SVG : `svglint` ou un vérificateur strict.** Dimitri a proposé `svglint` ; le plan garde les deux et M4.1 (point 7) mesure. Les deux formes :

```mermaid
flowchart LR
  subgraph A["a. svglint (devDependency)"]
    S1["light/*.svg, dark/*.svg"] --> L1["svglint 4.2.1 : règles elm, attr, custom"]
    L1 --> P1["cheerio, htmlparser2, fast-xml-parser et leurs dépendances"]
    L1 -->|"refus"| T1["node --test : la CI échoue"]
  end
  subgraph B["b. vérificateur strict (test/svg.test.js)"]
    S2["light/*.svg, dark/*.svg"] --> L2["~80 lignes : balises et espaces seulement, pile d'ouverture, liste fermée"]
    L2 -->|"refus"| T2["node --test : la CI échoue"]
  end
```

| Option | Paquets nouveaux au lock | Coût |
|---|---|---|
| a. `svglint` | plusieurs dizaines (nombre exact mesuré en M4.1) | outil maintenu, mais pensé pour des SVG riches : la liste fermée se traduit en règles de sélecteurs ; un analyseur HTML tolérant peut accepter un XML que Herdr refuserait ; chaque montée de version touche la CI |
| b. vérificateur strict | 0 | environ 80 lignes, testées par les mutations de M4.2a ; possible parce que la liste fermée n'admet aucun texte : un fichier n'est qu'une suite de balises, que l'on vérifie entièrement |

Recommandation : **b**, sauf si M4.1 montre que `svglint` exprime toute la liste fermée et refuse les balises croisées, pour un nombre de paquets que Dimitri accepte. Dans les deux cas, les mutations de M4.2a sont les mêmes.

**Réponse de Dimitri à Q15, après M4.1 (2026-12-08)** : « Vérificateur maison ». `svglint` n'exprimait pas toute la liste fermée et ajoutait 81 paquets (§8.4, point 7).

**Q16. Borne de CPU du critère 18.** Posée après M4.1, sur sa mesure (§8.4). Décision de Dimitri, 2026-12-08 : « Fluide, limite 15 % (Recommandé) ».
- L'animation native est gardée.
- Borne : 15 % d'un cœur au plus pour le processus Herdr, avec 10 agents, panneau visible ; près de zéro quand Herdr est caché.
- Le réglage de mouvement réduit reste pour après 0.1.0.
- La spec est à aligner (§8.4, « Écart avec un texte validé »).

**Q18 (2026-12-08, tranchée). Le « près de zéro » de Herdr caché, en chiffre.** L'essai de M4 a besoin d'un seuil pour rendre `OK` ou `DIFFERENT`. Mesuré à M4.1 : 0,5 % réduit, animé ou fixe ; témoin visible 0,7 %.

| Option | Ce que dit l'essai | Coût |
|---|---|---|
| a. au plus 1 % d'un cœur, Herdr réduit | `OK` ou `DIFFERENT` | un chiffre de plus dans le critère 18 ; deux fois la mesure, assez large pour le bruit |
| b. pas de chiffre : `OBSERVED:` du coût animé réduit à côté du coût fixe réduit | Dimitri juge à la lecture | rien à fixer ; l'essai ne tranche pas seul |

Recommandation : **a**.

Décision de Dimitri, 2026-12-08 : « 1 % au plus (Recommandé) ». Herdr réduit, l'animation coûte au plus 1 % d'un cœur au processus Herdr ; l'essai de M4 rend `OK` ou `DIFFERENT` seul (point 8).

**Q17. Le temps par état dans Hold.** Aujourd'hui `stateTimes` écrit `working 3m 05s · idle 40s` (texte validé en Q4).

| Option | Exemple | Coût |
|---|---|---|
| a. mots thématisés | `under sail 3m 05s · at anchor 40s` | un seul mot par état dans tout le panneau ; ligne plus longue |
| b. mots de Herdr | `working 3m 05s · idle 40s` | inchangé ; deux vocabulaires dans le même panneau |

Recommandation : **a**, pour qu'un état ait un seul nom à l'écran ; les mots sont déjà validés.

**Q19 (2026-12-08, tranchée). Les titres des images.** Décision de Dimitri, 2026-12-08 : « 2e image distinguée » (option b). La seconde image de chaque état porte `<titre de l'état>, second frame` ; les 16 titres, les mêmes en `light/` et en `dark/`, sont dans la table de M4.2b, **[texte validé]**. Le plus long, `Ship with flag up, needs you, second frame`, fait 42 caractères : lead a porté la borne du titre de 40 à 48 sous mandat (M4.2a, « Titre » ; cas 48 accepté, 49 refusé). La proposition d'origine suit. Contexte : `mise exec -- npx biome ci .` refuse les 32 images (`lint/a11y/noSvgWithoutTitle` : le préréglage recommandé veut un `<title>` dans chaque SVG). Décision de Dimitri, 2026-12-08 : « Autoriser un titre » (options écartées : couper la règle pour les images ; sortir les dossiers de Biome). La forme du titre est en M4.2a, point 2, « Titre ». Un titre est un texte que voit un lecteur d'écran (et quiconque ouvre le fichier) : son texte passe par Dimitri (règle du 2026-10-27, Q12).

Proposition, en anglais, sur les mots d'état validés (Q12), dans la forme de M4.2a (lettres, espaces, `, `, `-` ; 40 caractères au plus à la proposition, 48 depuis la décision) ; **le même titre en `light/` et en `dark/`** (c'est la même image, seul le fond change) :

| Fichier(s) | Titre |
|---|---|
| `ship-anchor-1.svg`, `ship-anchor-2.svg` | `Ship at anchor` |
| `ship-sail-1.svg`, `ship-sail-2.svg` | `Ship under sail` |
| `ship-flag-1.svg`, `ship-flag-2.svg` | `Ship with flag up, needs you` |
| `ship-port-1.svg`, `ship-port-2.svg` | `Ship in port` |
| `waves.svg` | `Waves` |
| `cannon.svg` | `Cannon` |
| `spark.svg` | `Fuse lit` |
| `gauge.svg` | `Context gauge` |
| `chest.svg` (proposé sous le nom `loot.svg`, renommé le 2026-12-08, voir M4.2b) | `Loot` |
| `chart.svg` | `Chart` |
| `chart-mark.svg` | `Mark on the chart` |
| `port.svg` | `Port` |

Aucun ne contient un nom interdit ni un mot que les règles du dossier refusent (`run`, `hc`, `exec`, `self`, `timer`, `armadai`…).

| Option | Ce qu'on obtient | Coût |
|---|---|---|
| a. **les 12 titres ci-dessus**, la seconde image d'un état portant le titre de la première | un nom par état, le même qu'à l'écran | aucun ; deux fichiers d'un état ont le même titre, ce qui est juste : le fondu les superpose en une seule image |
| b. les mêmes, la seconde image distinguée (`Ship at anchor, second frame`) | 16 titres distincts | 4 textes de plus à valider ; rien de visible n'en profite, le panneau n'affiche pas les titres (`image()`) |
| c. des titres qui décrivent le dessin (`Ship with furled sails, anchor down`) | une description pour qui ne voit pas l'image | un second vocabulaire à côté des mots d'état ; textes plus longs, proches de la borne de 40 |

Recommandation : **a**. Les titres ne sont lus que hors du panneau ; reprendre les mots déjà validés évite un second vocabulaire.

Le README ne change pas pour les titres (M4.3, `README.md`).

**Mise à jour du 2026-12-08 (M4.4c)** : `port.svg` est retiré, et sa ligne `Port` avec lui ; la table compte 15 titres. Aucun titre validé ne change.

**Q20 (2026-12-08, répondue : a, « Seulement ceux actifs »). Quels navires s'animent.** Après l'essai de M4 : 19,6 % animé pour une borne de 15 %, dont 12,1 points d'animation et 7,5 % de part fixe (M4.4, « Lecture des mesures »). Dimitri : réduire l'animation pour tenir 15 %, borne inchangée. M4.1 a mesuré que le coût natif est par image redessinée, presque pas par ligne : tant qu'un `.loop` tourne, Herdr redessine.

| Option | Ce qu'on voit | Coût |
|---|---|---|
| a. **`working` : fondu, tangage, vagues ; `blocked` : fondu ; `idle` et `done` : image fixe** | ce qui travaille bouge, ce qui attend clignote, le reste est calme | sans agent `working` ni `blocked`, aucune animation et la part fixe seule ; avec des agents `working`, gain incertain (déduit), mesuré par la variante « fondu seul » |
| b. tangage retiré partout, le reste inchangé | tous les navires fondent, aucun ne tangue | gain probablement faible tant qu'un fondu tourne (déduit de M4.1) |
| c. aucune réduction d'animation maintenant, seulement la part fixe (M4.4d) | inchangé | si la part fixe revient vers 1 %, l'animé revient vers 13-14 % (M4.1 : 13,6 %) ; marge étroite |

Recommandation : **a**, avec M4.4d dans tous les cas. Les deux leviers s'ajoutent : (a) coupe l'animation quand rien ne travaille, M4.4d ramène la part fixe. L'essai de M4.4 mesure ce que chacun rapporte ; s'il reste au-dessus de 15 %, retour à Dimitri avec ces chiffres.
