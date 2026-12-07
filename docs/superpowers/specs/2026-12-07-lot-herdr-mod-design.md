# Lot herdr-mod : un mod Herdr.app général, avec une couche ArmadAI qui se détecte

## 1. Intention

L'intégration Herdr actuelle se limite à deux commandes (`armadai herdr watch`, `open-team`) et à une étiquette posée par le recorder (`docs/wiki/herdr.md`). Le 2026-12-07, Dimitri dit : « Je ne suis pas satisfait de la partie plugin et de notre intégration actuelle. J'aimerai quelque chose de plus dynamique et user friendly. » Son besoin de départ : un agent de mesure de perf lançait un `vitest run` d'environ 18 minutes et il ne voyait aucune sortie (« j'ai l'impression que rien ne se passe »). Il veut « un `view agent screen` par exemple ».

Décisions de Dimitri, 2026-12-07 (journal du lot) :
- « Mod écrit à la main » (pas généré par `armadai link`) ; contenu « Flows en direct, Écran d'un agent, Commandes longues, Métriques » ; « Tout de suite ».
- Recadrage : « Créer un mod qui ne concerne pas directement armadai ; rajouter des éléments qui seront liés à armadai et qui n'apparaissent que si on utilise armadai », puis « oui c'est ça, un seul mod qui détecte armadai ».
- Où : « Dépôt à part tout de suite » : `Dr0drigues/herdr-armadai` (public), mod nommé `armadai`.
- Exception d'écriture : « Oui, essai-<nom> seul (Recommandé) ». Commandes longues : « hc run visible (Recommandé) ». Métriques : « Plus les transcripts ». Règle « extension d'outil tiers » : « Reformuler (Recommandé) » (`framer`). Détection : « Par agent (Recommandé) ».
- Contrat entre les deux dépôts : « Source côté armadai (Recommandé) ». CI du mod : « GitHub Actions (Recommandé) ». Licence : « MIT » pour `herdr-armadai` ; armadai reste sous PolyForm Noncommercial.

Le lot livre donc **un seul mod Herdr**, utile à quiconque a des agents dans Herdr, avec une **couche ArmadAI** visible seulement pour un agent dont le projet utilise ArmadAI. Le mod vit dans le dépôt `herdr-armadai` ; le dépôt armadai porte ce qu'ArmadAI doit exposer (consigne, étiquettes, contrat). Références : brutal-metrics (métriques et transcripts), herdr-corgi (écran d'un agent bloqué), herdr-office-layout (fiche d'agent) ; reconnaissance du 2026-12-07, hors dépôt.

## 2. Objectifs, non-objectifs, anti-objectifs

Objectifs
1. **Cœur général** (aucune connaissance d'ArmadAI) : écran vivant d'un agent ; commandes longues et leur sortie en direct ; métriques par agent et par commande (ce que Herdr fournit, plus les tokens, le cache et le contexte lus dans les transcripts de Claude Code).
2. **Couche ArmadAI**, dans le même mod : flows en direct (`armadai flow status --json`), flow et étape de chaque agent (étiquettes `armadai.flow` / `armadai.step`), visible seulement pour un agent dont le projet utilise ArmadAI.
3. Sous `herdr` actif, `link` compile une consigne : les commandes longues se lancent par `hc run` dans un terminal visible.
4. ArmadAI garde stable, et teste, ce que la couche lit (4.5) ; le test traverse les deux dépôts.

Non-objectifs
- Le mod ne pilote pas les agents : ni `hc send`, `keys`, `kill`, `rm`, ni `hc run`.
- Pas de mod pour le TUI `herdr`, pas de layout complet à la manière de brutal-metrics ou office.
- Tokens et contexte des agents Codex et OpenCode : seul Claude Code est lu en v1.
- Pas de pourcentage de remplissage du contexte (la taille de fenêtre par modèle n'est pas dans les transcripts).
- ArmadAI n'exécute toujours rien.

Anti-objectifs
- `link` n'écrit jamais dans `~/.config/herdr-app` et n'appelle jamais `hc` ni `herdr-app`.
- Aucun élément ArmadAI visible, aucun appel à `armadai`, pour un agent hors d'un projet ArmadAI.
- Le cœur ne dépend d'aucun nom, fichier ou format d'ArmadAI.
- Le mod ne garde ni n'affiche aucun texte de conversation : des nombres et un nom de modèle seulement.

## 3. Contraintes

- Règle durable (2026-12-03) : `~/.config/herdr-app` et `~/.local/share/herdr-core` ne sont jamais touchés ; exception décidée le 2026-12-07 : seul `~/.config/herdr-app/mods/trial-armadai/` peut être écrit, par chemin exact, par `trial.sh` (noms en anglais, Dimitri, 2026-12-07, « Passer en anglais (Recommandé) » ; les mesures d'A1.1, jouées avant, ont utilisé `essai-armadai`).
- Règle du 2026-11-19 sur « un plugin ou une extension d'un outil tiers livré par ArmadAI » : à reformuler par `framer` (décidé). Elle visait un plugin sans logique, inerte hors d'un projet ; un mod général visible partout ne l'y tient pas.
- Rien de privé ni de chemin de machine dans les dépôts publics ; sortie machine versionnée (champs ajoutés, rien renommé) ; CHANGELOG `Unreleased` et `docs/wiki/herdr.md` dans armadai pour tout changement visible.
- Licences : `herdr-armadai` est sous MIT, armadai sous PolyForm Noncommercial (décision du 2026-12-07). Conséquences : (1) le mod ne copie aucun code d'armadai ; (2) ce qui passe d'armadai au mod est le contrat (`contract.json`) et un document d'exemple, traités en 4.5 ; (3) le README du mod dit que sa couche ArmadAI appelle le binaire `armadai`, soumis à sa propre licence, que le mod ne redistribue pas.
- Essais réels : dans la Herdr.app de Dimitri, éléments `trial-*`, `trial.sh` + `TRIAL.md` en anglais, sorties `OK` / `DIFFERENT` / `OBSERVED:`, fermeture par id exact ; résumé à Dimitri en français.

Faits mesurés (lecture du 2026-12-07 de `~/.config/herdr-app/AGENTS.md` et `herdr.d.ts`, herdr-app 0.1.20, hc 0.1.23 ; lignes 940-1059 de AGENTS.md non lues) :
- Un mod est `~/.config/herdr-app/mods/<nom>/` avec `mod.json` (`place`: `right|left|top|bottom|none`, `size`, `title`, `focusable`, `palette`, `overlay`) et `main.js` : classe qui étend `View`, `init(props, cx)`, `render(cx)`, minuteries `cx.timer.every(ms, …)`.
- Verbatim : « Mods are trusted code: commands and network access (including `fetch`) are unrestricted. » Aucun numéro d'API, aucune permission ; l'API suit la version de l'app (« the type files here are the truth »). Avant d'ajouter un mod tiers, AGENTS.md demande de prévenir s'il lit des fichiers hors de son dossier : le README du mod le dira (transcripts).
- `exec(cmd, args, {cwd, on, timeout})` (30 s par défaut, 600 s au plus, 8 MiO de sortie), `hc(args)`, `readTextFile` (1 MiO, `null` si absent), `watchFolder` (un dossier), `terminalRows`. `hc read <t> --lines N` donne le texte d'un terminal.
- Sans polling : `agents()` (`working|blocked|done|idle`, `since`, `program`), `terminals()` (= `hc ls --json` : `labels`, `parent`, `argv`), `panes()` (`cwd`, `branch`), `focused()`.
- Un terminal vivant s'affiche par un bloc `{ terminal: "tN" }` dans une overlay `kind: "window"`.
- « Never call a mod done without a passing check » : `herdr-app check <dossier>`. Pas de hooks déclaratifs. Herdr « docks one copy per `mod.json` into the shown layout » au premier passage, sauf `place: "none"`.
- Le recorder ne capte que les délégations, pas les appels Bash. Il pose `hc label <terminal> armadai.flow=<flow> armadai.step=<step>` sous `herdr` actif dans un terminal Herdr ; le wiki dit que `hc ls --json` ne porte pas les étiquettes (0.1.18) alors que AGENTS.md du jour dit que `terminals()` les porte : **à remesurer**.
- `armadai flow status --json` (`flow_status/json.rs:9`, `armadai.flow-status/1`) : `session {id, started_at, last_event_at}` ou `null` ; `runs[] {flow, lot, status, steps[] {step, agent, mark, sign, state, note, ref}, loops[], transitions[] {at, from, to, state}}`. Sans session : `runs: []`, code 0 ; hors projet : erreur, code 1.
- Transcripts de Claude Code (mesure du 2026-12-07, Claude Code 2.1.337, sans contenu de conversation lu) : `CLAUDE_CONFIG_DIR` non défini, dossier `~/.claude`. Un transcript est `<config>/projects/<cwd, chaque / et chaque . remplacés par ->/<sessionId>.jsonl` (le `_` n'a pas été vérifié ; le nom ne se décode pas, les tirets du cwd se confondent avec les séparateurs). `<config>/sessions/<pid>.json` donne `pid`, `sessionId`, `cwd`, `startedAt`, `updatedAt`, `status` (`busy`/`shell`), `version`. Une ligne `assistant` porte `timestamp` (ISO, UTC, ms), `sessionId`, `cwd`, `message.model`, `message.usage.{input_tokens, output_tokens, cache_read_input_tokens, cache_creation_input_tokens}` ; 4 lignes `cost-state` portent `modelUsage` et `totalCostUSD`. Taille : le plus gros transcript de la machine fait 176 444 369 octets, 75 500 lignes, la plus grosse ligne 1 295 606 octets : au-delà de la limite de `readTextFile` (1 MiO), il faut lire la fin par `exec`. Non vérifié : sessions reprises (`--resume`) ou compactées, dont le `sessionId` peut changer.

## 4. Conception

### 4.1 Cœur général
- **Agents** : liste de `agents()` avec statut, durée dans le statut (`since`), programme ; un clic ouvre l'**écran vivant** : fenêtre `openOverlay({kind:"window"})` avec une barre et un bloc `{terminal}`, plus les dernières lignes de `hc read <t> --lines 40`.
- **Commandes longues** : les terminaux avec un `parent` qui ne sont pas des agents (lancés par `hc run`) : commande (`argv`), état, durée, dernières lignes en direct, un clic ouvre le terminal. Distinction agent / commande par l'absence dans `agents()` : **non mesurée**.
- **Métriques Herdr** : par agent, temps dans l'état courant (`now - since`) et cumul par état tant que le mod tourne (pas d'historique avant son démarrage) ; par commande, durée (début par `hc get --json` `created_ms`, fin à l'observation de l'état terminé).
- Le mod n'appelle que : `hc ls|get|read`, `terminal.peek|agent.focus`, `openOverlay`, et pour les transcripts `tail` (4.2). Aucun `fetch`, aucune écriture de fichier.

### 4.2 Métriques des transcripts (Claude Code)
- **Quel transcript** : par agent Claude Code, par le pid de premier plan seulement (plan §6.2, option a, après la mesure d'A1.1 : `foreground` existe dans `hc get <t> --json`).
  - Le mod lit `foreground` dans `hc get <t> --json`, puis le seul fichier `<config>/sessions/<pid>.json` de ce pid, sans liste de dossier.
  - Il retient la session si le `pid` du fichier égale ce pid et si `sessionId` et `cwd` sont valides.
  - Sinon, aucune métrique pour cet agent (« absent »). Il n'y a **aucun repli par `cwd`**, donc aucun cas ambigu, et jamais un choix au hasard.
  - Le chemin du transcript se reconstruit par la règle de la section 3.
- **Dossier de config** : `~/.claude` par défaut ; `CLAUDE_CONFIG_DIR` n'est pas visible du mod (l'environnement d'une session est le sien, pas celui du mod). Une session lancée avec un autre dossier n'est pas trouvée : ses métriques sont absentes, dit en clair. Un réglage du mod pour un dossier de plus peut s'ajouter plus tard.
- **Lecture** : `exec("tail", ["-c", "4194304", <transcript>])` (4 MiO, sous la limite de sortie de 8 MiO). Chaque ligne est lue dans un `try/catch` : la première ligne partielle, comme toute ligne qui n'est pas du JSON, est ignorée, sans exception. Le fichier n'est jamais lu en entier. Montré : le modèle, les quatre compteurs de la dernière ligne `assistant` (entrée, sortie, cache lu, cache créé), la somme entrée + cache lu + cache créé comme taille de contexte du dernier tour ; `totalCostUSD` de la dernière ligne `cost-state` si elle est dans la fenêtre lue, sinon « — ». Les cumuls sur toute la session ne sont donc pas garantis : limite assumée, dite dans la vue.
- **Limites** : format non documenté par Anthropic et propre à Claude Code ; il a changé entre versions (la mesure du jour compte 21 types de lignes) ; lecture hors du dossier du mod et hors du projet ; transcripts très gros.
- **Robustesse quand le format change** : chaque clé est optionnelle ; une clé absente ou d'un autre type donne « — » pour cette valeur, sans exception ; si aucune ligne `assistant` avec `usage` n'est trouvée dans la fenêtre, la vue dit « format non reconnu (Claude Code <version>) » avec la `version` lue dans la ligne, au lieu d'inventer un chiffre ; le lecteur est un module pur (`transcript.js`) avec des fixtures de lignes synthétiques (clés réelles, valeurs inventées, aucun texte), y compris une variante où une clé est renommée ; la liste des versions de Claude Code essayées est dans le README du mod.

### 4.3 Couche ArmadAI : détection
- **Pour quel terminal** : chaque agent, pas seulement le pane actif. Le projet d'un agent est cherché depuis le `cwd` de son pane en remontant (12 niveaux au plus, ou le dossier home) jusqu'à un `.armadai/project.yaml` lisible (`readTextFile`). Cache par `cwd`, relu quand le `cwd` change et à l'ouverture de la vue. `.armadai` lien vers un autre dossier (worktrees) : non mesuré.
- **Binaire** : `exec("armadai", ["--version"])` une fois, résultat gardé. Absent, la couche reste invisible, sans message.
- **Visible seulement si** les deux conditions tiennent pour l'agent. Sinon aucun badge, aucune section, aucun appel.
- **Un appel par racine de projet** et par cycle, avec `cwd` = la racine, jamais ailleurs.

### 4.4 Couche ArmadAI : contenu
- **Flows en direct** : par racine, `armadai flow status --json` sur minuterie (3 s proposé, arrêtée fenêtre cachée) plus `watchFolder(<racine>/.armadai/state/claude)` ; runs, étapes, états, boucles. Un `schema` inconnu donne un message, pas un affichage inventé.
- **Badge par agent** : `armadai.flow` / `armadai.step` lus dans `labels`, sans appel à `armadai` ; il suppose `herdr` actif et un terminal Herdr.
- **Consigne des commandes longues** (côté armadai) : sous `herdr` actif, `link` ajoute au bloc Claude un paragraphe : pour une commande qu'on prévoit de plus d'une minute, la lancer par `hc run --json --label armadai.job=<nom> -- <commande>`, puis suivre par `hc wait` / `hc read`, au lieu de `Bash` direct. Le cœur affiche le terminal ; la couche remplace l'argv par `<nom>` quand l'étiquette est là. Le modèle décide de la suivre (comme pour `hc send`). Texte du paragraphe et de la ligne de rapport validés par Dimitri au plan. `hc run` (code retour, terminal gardé après la fin, `hc wait`) **non mesuré** : première tâche de PR A1.

### 4.5 Contrat entre les deux dépôts (décidé : source côté armadai)
Ce qu'ArmadAI garde stable : `armadai flow status --json` (schéma `armadai.flow-status/1`, champs ajoutés seulement ; code 0 avec `runs: []` sans session, code 1 hors projet) ; les étiquettes `armadai.flow`, `armadai.step`, `armadai.job` ; le marqueur `.armadai/project.yaml` ; le binaire `armadai` dans le `PATH`.

Mécanisme : un fichier **`contract.json` dont la source est armadai** (qui produit la sortie), avec une copie datée dans `herdr-armadai`.
- Contenu : `schema` (`armadai.flow-status/1`), les clés lues avec leur type, les trois étiquettes, le marqueur de projet, le code de sortie hors projet.
- **Côté armadai** (test Rust, `crates/armadai/tests`) : la sortie de `json::document` sur un run d'essai contient chaque clé de `contract.json` avec son type, et les constantes d'étiquettes de `herdr.rs` égalent celles du contrat ; renommer une clé dans `json.rs` ou une étiquette dans `herdr.rs` le fait rougir.
- **Côté herdr-armadai** (`node --test`) : le mod ne lit que des clés listées dans sa copie (les modules importent leurs noms depuis elle) ; un test parse `fixtures/flow-status.json`, un document réel produit par `armadai flow status --json` copié avec la version d'armadai en en-tête, et refuse une clé lue hors du contrat.
- **Synchronisation** : à chaque release d'armadai qui touche au contrat, une copie explicite (`contract.json` + fixture) dans herdr-armadai, avec la version d'armadai en en-tête ; un job de CI de herdr-armadai, manuel et hebdomadaire, compare sa copie à celle du tag d'armadai le plus récent et échoue si elle diffère. Aucun test d'armadai n'accède au réseau.

**Licence de ce qui traverse (PolyForm vers MIT)** : proposition simple.
- `contract.json` ne contient que des faits d'interface : noms de clés, types, noms d'étiquettes, code de sortie, aucun code ni texte rédigé d'armadai. Il porte en tête une mention de provenance (`"provenance": "armadai <version>"`) et une mention explicite de sa licence (`"license": "MIT"`, déclarée dans le fichier d'armadai lui-même), de sorte que la copie dans le dépôt MIT est elle-même sous MIT, sans conflit avec le reste d'armadai.
- Le document d'exemple (`fixtures/flow-status.json`) n'est pas copié d'un projet réel : il est produit par `armadai flow status --json` sur un projet d'essai inventé pour l'occasion (noms de flow et d'étapes génériques), sans contenu protégeable au-delà du format ; même mention de provenance.
- Aucune autre copie : le mod ne reprend ni code, ni texte de la doc d'armadai.
Reste un fait à confirmer par Dimitri : qu'il détient les droits sur ces deux fichiers (créés de zéro dans ce lot, aucun autre contributeur) ; question 1.

### 4.6 Découpage en PR (deux dépôts)
Dépôt **armadai** (branche `feat/herdr-mod`) :
- **A1** : mesure par script de `hc run` et des étiquettes dans `terminals()` ; consigne de `link` (golden ; `herdr` absent, diff nul ; `link` n'appelle ni `hc` ni `herdr-app`) ; constante `armadai.job` ; `contract.json` et son test ; doc `docs/wiki/herdr.md` (le mod, où le trouver, versions de Herdr) ; CHANGELOG. Résout déjà « rien ne se passe » : le terminal est visible.

Dépôt **herdr-armadai** (PR de son propre flux) :
- **M1, cœur** : structure du dépôt, vues Agents (écran vivant), Commandes longues, Métriques Herdr ; `node --test` des modules purs ; README d'installation ; aucun appel à `armadai`.
- **M2, transcripts** : `transcript.js`, vue des tokens/cache/contexte, fixtures, README (ce qui est lu hors du dossier).
- **M3, couche ArmadAI** : détection, Flows, badges, copie de `contract.json` et fixture, tests de contrat.

Ordre : A1, M1, M2, M3 (M3 a besoin du contrat de A1 ; M1 répond au besoin de départ).

### 4.7 Tests
- armadai : golden de `link`, test de contrat (4.5), mutations nommées dans les critères.
- herdr-armadai : `node --test` (détection, parsing de `flow status`, lecteur de transcripts avec la variante à clé renommée), test de contenu du dossier du mod : pas de `fetch`, `writeTextFile`, `sh -c`, `hc` limité à `ls|get|read`, `exec` limité à `hc`, `armadai flow status --json`, `armadai --version`, `tail -c` ; le cœur ne contient pas la chaîne `armadai` (les fichiers de la couche sont à part). CI du dépôt : GitHub Actions (décidé) avec `node --test`, le test de contenu et le job de comparaison du contrat ; elle n'a pas Herdr, donc `herdr-app check` reste local.
- `herdr-app check <dossier>` : en local par le validator (la CI n'a pas Herdr).

## 5. Critères d'acceptation

1. `herdr-app check` sur le mod installé sous `~/.config/herdr-app/mods/trial-armadai/` rend 0 (version de l'app notée) ; la liste de `~/.config/herdr-app/mods/` ne diffère de celle d'avant que par ce dossier, retiré par chemin exact après l'essai ; `~/.local/share/herdr-core` inchangé.
2. Sans `armadai` dans le `PATH`, ou pour des agents hors de tout projet ArmadAI, le mod affiche son cœur et aucun élément ArmadAI (ni badge, ni Flows) ; un faux `armadai` dans le `PATH` n'enregistre aucun appel pour ces agents.
3. Un clic sur un agent d'un projet sans ArmadAI ouvre une fenêtre qui contient son terminal vivant et ses dernières lignes de `hc read`.
4. Un terminal lancé par `hc run -- sh -c 'sleep 30; echo fini'` apparaît dans Commandes longues « en cours » avec sa sortie visible pendant l'exécution, puis « terminé » 10 s au plus après la fin, avec une durée entre 30 s et 40 s.
5. Pour un agent, la vue Métriques donne le temps dans l'état courant égal à `now - since` à 2 s près.
6. Pour un agent Claude Code d'une session d'essai, la vue donne le modèle et les quatre compteurs de la dernière ligne `assistant` de son transcript (les quatre compteurs sont couverts par les tests unitaires ; Dimitri compare à l'œil, sur un de ses agents réels, le modèle, et le contexte ou le coût s'il les voit dans Claude Code ; le script ne lit aucun transcript : décision « Tes agents réels (Recommandé) », 2026-12-07) ; session non trouvée par son pid, transcript absent ou illisible, ou format inconnu : « — » ou « format non reconnu », le reste du mod continue, aucun texte de conversation affiché.
7. Avec deux agents, l'un dans un projet ArmadAI et l'autre non, seul le premier a la couche ArmadAI ; le faux `armadai` n'est appelé qu'avec `flow status --json`, `cwd` = la racine de ce projet, une fois par cycle.
8. Dans un projet ArmadAI avec une session enregistrée, la vue Flows liste runs, étapes et états tels que `armadai flow status --json` les rend et change en 10 s au plus à une délégation marquée ; le badge d'un agent montre `<flow>/<étape>` d'après ses étiquettes et suit un `hc label` en 10 s au plus.
9. `armadai link`, `herdr` actif : `CLAUDE.md` contient la consigne des commandes longues (golden) ; `herdr` absent : `CLAUDE.md` et rapport inchangés ; dans les deux cas `link` n'appelle ni `hc` ni `herdr-app` (faux exécutables, aucun appel).
10. Contrat : le test d'armadai rougit quand on renomme une clé du contrat dans `json.rs` (ou une étiquette dans `herdr.rs`) ; le test de herdr-armadai rougit quand le mod lit une clé hors de sa copie du contrat ; les deux passent sinon.

## 6. Risques

- **API de mod non versionnée** : pas de numéro d'API, `.d.ts` réécrits à chaque démarrage ; le mod peut casser à une mise à jour. Parade : `herdr-app check` à chaque essai, version de l'app notée dans le README et `TRIAL.md`, `schema` lu avant d'afficher.
- **Version de Herdr** : le wiki cite 0.1.16 / 0.1.18, la lecture du jour 0.1.20 (hc 0.1.23) ; lignes 940-1059 non lues.
- **Format des transcripts** : non documenté, déjà large (21 types de lignes), propre à Claude Code ; parade 4.2 (clés optionnelles, « format non reconnu », fixtures). Un renommage de `usage` dans une version de Claude Code vide la vue, il ne la casse pas.
- **Appariement terminal / session** : `foreground` de `hc get` et pid de `sessions/*.json` non mesurés ; sessions reprises ou compactées ; sans appariement sûr, pas de chiffre.
- **Vie privée** : le mod lit des fichiers qui contiennent des conversations ; il n'en extrait que des nombres et le nom du modèle, et le test de contenu interdit tout envoi (`fetch`) et toute écriture ; dit dans le README.
- **Mod général non isolé** : « trusted code », visible dans tous les projets, d'où la lecture seule et les tests de contenu.
- **Licences mêlées** : un `contract.json` ou une fixture copiés d'armadai (PolyForm Noncommercial) dans un dépôt MIT sans mention claire laisseraient un doute aux utilisateurs du mod ; parade 4.5 (faits d'interface, mention de provenance et de licence, exemple inventé) ; aucun code copié.
- **Dérive de contrat entre deux dépôts** : une sortie d'armadai change et le mod reste sur l'ancienne copie ; parade : test d'armadai + job de comparaison à chaque tag + schéma lu à l'exécution.
- **Essai et nom du mod** : le mod s'appelle `armadai`, la copie d'essai `trial-armadai` ; un nom écrit en dur dans `mod.json` (`palette` → `mod.open {name:"armadai"}`) ou dans un layout ouvrirait le vrai mod : pas de `palette` en v1. `props()` ne donne pas le nom du mod (sonde du 2026-12-07 : `{"overlay":"mod-trial-x"}`). Le nom est donc écrit une seule fois, `MOD_NAME` dans `armadai-name.js`, et `trial.sh` réécrit cette ligne dans la copie d'essai. Décision de Dimitri : « Sonde puis réécriture (Recommandé) ». La barre de titre se reconnaît par `props()?.role`.
- **Minuteries** : elles tournent fenêtre cachée ; un `exec` par projet et un `tail` par agent toutes les 3 s coûtent ; `window()?.visible`, `watchFolder`, lecture des transcripts espacée (10 s proposé).
- **Consigne non suivie** : le modèle peut lancer la commande longue par Bash direct (la prose n'est pas toujours suivie, mesure antérieure) ; visible à l'essai avec un vrai agent, sans garde.
- **Métriques sans historique** : cumuls Herdr perdus au rechargement du mod ; cumuls de session absents des transcripts (fenêtre de 4 MiO).

## Essais réels

Un `trial.sh` + `TRIAL.md` par PR, en anglais (sorties `OK` / `DIFFERENT` / `OBSERVED:`), dans la Herdr.app de Dimitri, éléments `trial-*`, espace jetable fermé par id, liste des éléments créés donnée avant. Seul `~/.config/herdr-app/mods/trial-armadai/` est écrit, par chemin exact, copié depuis le clone `herdr-armadai` et retiré par `trash` à la fin ; listes de `mods/` avant et après comparées. A1 : `hc run` et étiquettes mesurés. M1 : agent d'essai dans un dossier sans ArmadAI, commande de 30 s. M2 : Dimitri regarde un de ses agents Claude Code réels dans le panneau ; le script ne lit ni ne copie aucun transcript ni fichier de session, et la comparaison se fait à l'œil avec Claude Code (décision « Tes agents réels (Recommandé) », 2026-12-07). Le cas sans session se joue avec une session `claude` lancée avec un `CLAUDE_CONFIG_DIR` jetable dans sa commande (vrai `HOME`), qui doit afficher `no session found in ~/.claude`. Liste des observations : plan, fin de M2.2. M3 : projet d'essai avec `herdr: true` et session enregistrée, faux `armadai` journalisé, deux agents.

## Questions ouvertes

- Mesures de A1 : sémantique de `hc run` ; distinction agent / commande par `agents()` ; `labels` dans `terminals()` ; `foreground` dans `hc get --json`.
- `readTextFile` sur un `.armadai` lien (worktree) ; `_` dans le nom de dossier des transcripts ; sessions reprises ; le mod suit-il un symlink dans `mods/` ; mise en page des vues (maquette au plan).
- Texte de la consigne et de la ligne de rapport : validés par Dimitri au plan.

## Décisions de Dimitri (2026-12-07)

Toutes consignées au journal du lot `herdr-mod`. Dernière : contrat et fixture sous deux licences, « Faits d'interface, MIT (Recommandé) » : `contract.json` limité à des faits d'interface, avec mention de provenance et `"license": "MIT"` ; fixture produite sur un projet d'essai inventé ; Dimitri détient les droits sur ces deux fichiers, créés dans ce lot.
