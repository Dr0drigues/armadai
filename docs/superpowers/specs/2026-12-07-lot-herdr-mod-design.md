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

**Changement de périmètre, 2026-12-07 (après M2) : étape M4, « pirate theme ».** Vu le panneau de M1 et M2, Dimitri dit : « j'aurais préféré qu'on pousse vers un truc plus joli, voire animé ». Sa référence est le mod public `herdr-middle-earth` (https://github.com/joaovitorwoliveira/herdr-middle-earth, licence MIT) : chaque agent est un sprite en pixels animé, avec un état par état d'agent, fait de 2 ou 3 images SVG échangées sur une minuterie ; cartes avec modèle et barre de contexte, mode clair et sombre, toasts, barre d'état. On reprend la **technique**, jamais ses personnages, son art, ses noms ni son monde. Parmi trois pistes maquettées, Dimitri a choisi « cockpit », habillée « en lien avec les pirates » : « Ça me va oui ! » (maquette, planche « Piste pirate : la flotte » : https://claude.ai/artifact/Y2T8kZZUkCQRHe2HHWP9UV). Il veut « une déclinaison light/dark à prévoir ». Ordre décidé : « Après, avant la 0.1.0 » : M3 (couche ArmadAI) se construit d'abord avec l'apparence actuelle ; M4 habille ensuite tout le panneau ; **le tag `v0.1.0` se pose après M4, et non plus après M3**. Étapes déjà faites touchées : aucune (M1 et M2 fusionnées, M3 en cours). Le plan (M3.2 et Q11, qui disent « tag à la fusion de M3 ») est à corriger par `architect`.

**Changement de périmètre, 2026-12-08 (après la mesure M4.1, Herdr 0.1.20) : coût de l'animation.** L'animation native coûte 11,9 à 13,6 % d'un cœur panneau visible (1, 5 ou 10 lignes), contre 0,9 % pour des images fixes, et 0,5 % Herdr réduit : le coût vient de la présence d'une animation, pas du nombre de lignes. Dimitri, en connaissant ces chiffres : Q16 « Fluide, limite 15 % (Recommandé) » (animation native gardée, bornée à 15 % d'un cœur panneau visible ; réglage de mouvement réduit après 0.1.0) ; Q18 « 1 % au plus (Recommandé) » (Herdr réduit, 1 % d'un cœur au plus, vérifié seul par l'essai). Sections touchées : anti-objectifs de M4 (§2), risques de M4, critère 18, essais réels, questions ouvertes. Étapes déjà faites touchées : le plan est déjà aligné (§0, §8.4, Q16, Q18) ; aucune tâche faite n'est touchée.

**Changement de périmètre, 2026-12-08 (après l'essai réel de M4) : seulement les navires actifs s'animent.** Dimitri décide (plan Q20, §9, et section M4.4) : « Seulement ceux actifs ». Un navire `working` fond, tangue et a ses vagues ; un navire `blocked` (pavillon haut) fond seulement ; un navire `idle` (à l'ancre) ou `done` (au port) reste immobile ; l'étincelle du canon ne pulse que pendant qu'une commande tourne ; sans rien d'actif, aucune animation ne tourne. Décidé le même jour : plus d'image de port (seulement des vagues derrière un navire qui travaille, voie fixe de 56 px) ; seul le pavillon de `blocked` est rouge, les autres sont dorés ; 15 images par mode au lieu de 16 ; la borne de CPU reste 15 % panneau visible. Sections touchées : tableau de 4.8, mécanisme d'animation, lisibilité, critères 13, 14 et 15, risques de M4 (accessibilité, poids). Étapes déjà faites touchées : le plan est déjà aligné (Q20, M4.4) ; M4.1 à M4.3 déjà faites, dont les images et les vues à reprendre par M4.4. **Ce paragraphe est remplacé en partie par la note M4.5 ci-dessous : fondu, voie de 56 px, pavillons dorés et 15 images n'existent plus.**

**Changement de périmètre, 2026-12-08 (après l'essai réel de M4.4, M4.5) : plus de fondu, plus de fanion, vagues sous la coque.** L'essai de M4.4 (104 OK, 5 écarts) a mesuré 18,4 % d'un cœur panneau visible animé, contre la borne de 15 % ; le fondu en coûtait 11,4 points (base 6,1, transcripts 0,6, tangage et vagues 0,3). Décisions de Dimitri : (1) le navire `blocked` (« needs you ») a une voile pendante rouge avec un « ! » blanc, toujours en gris aussi, de forme différente du navire à l'ancre ; (2) aucun fanion sur aucun navire, seule l'image `ship-flag` porte un rouge fort ; (3) les vagues sont dessinées sous la coque, dans la boîte du navire, sans voie réservée, et chaque navire commence au même bord gauche que l'icône du canon ; elles n'apparaissent que pour `working`, par `.loop("left")` ; (4) aucun fondu : `working` tangue et a ses vagues, `blocked`, `idle` et `done` sont immobiles, l'étincelle du canon pulse toujours ; (5) une ligne de flotte se nomme par le nom du pane, puis le nom de l'onglet, puis le titre du terminal (ignoré s'il égale l'id du terminal), puis l'id ; un onglet nommé d'après son programme passe après le titre ; (6) une image par état, `ship-<anchor|sail|flag|port>.svg`, soit 11 images par mode. Sections touchées : tableau de 4.8, images, `frames.js`, mécanisme d'animation, lisibilité, critères 13, 15 et 17, risques de M4, questions ouvertes. Étapes déjà faites touchées : le plan est aligné (M4.5) ; M4.1 à M4.4 faites, leurs images et vues reprises par M4.5.

## 2. Objectifs, non-objectifs, anti-objectifs

Objectifs
1. **Cœur général** (aucune connaissance d'ArmadAI) : écran vivant d'un agent ; commandes longues et leur sortie en direct ; métriques par agent et par commande (ce que Herdr fournit, plus les tokens, le cache et le contexte lus dans les transcripts de Claude Code).
2. **Couche ArmadAI**, dans le même mod : flows en direct (`armadai flow status --json`), flow et étape de chaque agent (étiquettes `armadai.flow` / `armadai.step`), visible seulement pour un agent dont le projet utilise ArmadAI.
3. Sous `herdr` actif, `link` compile une consigne : les commandes longues se lancent par `hc run` dans un terminal visible.
4. ArmadAI garde stable, et teste, ce que la couche lit (4.5) ; le test traverse les deux dépôts.
5. **M4, thème pirate** : le panneau entier prend l'apparence « cockpit pirate » validée sur maquette (4.8) : chaque agent est un navire dont l'image suit son état, le flow est une carte au trésor, le contexte une jauge ronde, le coût le butin, une commande longue un canon à mèche qui brûle ; versions claire et sombre ; images SVG animées.
6. L'habillage ne retire aucune information du panneau de M1 à M3 (même contenu, mêmes données) et ne change ni ce que le mod lit, ni ce qu'il lance.
7. L'état d'un agent reste lisible sans la couleur seule ni le mouvement seul (mot d'état toujours écrit, forme de navire distincte par état).

Non-objectifs
- Le mod ne pilote pas les agents : ni `hc send`, `keys`, `kill`, `rm`, ni `hc run`.
- Pas de mod pour le TUI `herdr`, pas de layout complet à la manière de brutal-metrics ou office.
- Tokens et contexte des agents Codex et OpenCode : seul Claude Code est lu en v1.
- Pas de pourcentage de remplissage du contexte (la taille de fenêtre par modèle n'est pas dans les transcripts).
- ArmadAI n'exécute toujours rien.
- M4 : pas de toasts ni de barre d'état dans cette étape (présents dans le mod de référence, absents de la maquette validée) ; pas de son ; pas de réglage utilisateur ni de fichier de réglages (le mod n'écrit rien) ; pas d'autre thème que le pirate et son clair/sombre ; un navire par état quel que soit le programme de l'agent (pas de sprite propre à Codex ou OpenCode).

Anti-objectifs
- `link` n'écrit jamais dans `~/.config/herdr-app` et n'appelle jamais `hc` ni `herdr-app`.
- Aucun élément ArmadAI visible, aucun appel à `armadai`, pour un agent hors d'un projet ArmadAI.
- Le cœur ne dépend d'aucun nom, fichier ou format d'ArmadAI.
- Le mod ne garde ni n'affiche aucun texte de conversation : des nombres et un nom de modèle seulement.
- M4 : aucun élément repris d'un autre mod (dessin, image, nom, texte, palette recopiée) ni d'une franchise pirate connue (personnages, navires, noms, logos, citations). Les images sont dessinées de zéro pour ce mod ; le README le dit.
- M4 : l'habillage ne doit rien coûter fenêtre cachée (animation native, arrêtée par Herdr : 1 % d'un cœur au plus, Q18) et son coût panneau visible reste borné à 15 % d'un cœur avec 10 agents (Q16, « Fluide, limite 15 % (Recommandé) » ; une animation native coûte plus qu'une liste, c'est accepté) ; il ne doit pas non plus cacher une donnée de M1 à M3 derrière un dessin.

## 3. Contraintes

- Règle durable (2026-12-03) : `~/.config/herdr-app` et `~/.local/share/herdr-core` ne sont jamais touchés ; exception décidée le 2026-12-07 : seul `~/.config/herdr-app/mods/trial-armadai/` peut être écrit, par chemin exact, par `trial.sh` (noms en anglais, Dimitri, 2026-12-07, « Passer en anglais (Recommandé) » ; les mesures d'A1.1, jouées avant, ont utilisé `essai-armadai`).
- Règle du 2026-11-19 sur « un plugin ou une extension d'un outil tiers livré par ArmadAI » : à reformuler par `framer` (décidé). Elle visait un plugin sans logique, inerte hors d'un projet ; un mod général visible partout ne l'y tient pas.
- Rien de privé ni de chemin de machine dans les dépôts publics ; sortie machine versionnée (champs ajoutés, rien renommé) ; CHANGELOG `Unreleased` et `docs/wiki/herdr.md` dans armadai pour tout changement visible.
- Licences : `herdr-armadai` est sous MIT, armadai sous PolyForm Noncommercial (décision du 2026-12-07). Conséquences : (1) le mod ne copie aucun code d'armadai ; (2) ce qui passe d'armadai au mod est le contrat (`contract.json`) et un document d'exemple, traités en 4.5 ; (3) le README du mod dit que sa couche ArmadAI appelle le binaire `armadai`, soumis à sa propre licence, que le mod ne redistribue pas.
- Essais réels : dans la Herdr.app de Dimitri, éléments `trial-*`, `trial.sh` + `TRIAL.md` en anglais, sorties `OK` / `DIFFERENT` / `OBSERVED:`, fermeture par id exact ; résumé à Dimitri en français.

Contraintes de M4 (thème pirate) :
- **Régime (b) d'`armadai-rules` inchangé** : le test de contenu du dossier du mod s'applique tel quel (entrées simples `.js`, `.json`, `.svg` seulement, aucun `fetch`, aucune écriture, aucun `sh -c`, `hc` et `exec` aux listes fermées) ; aucun réseau, aucune écriture, aucun nouvel appel de programme.
- **Images SVG en fichiers dans le dossier du mod**, jamais construites ni écrites à l'exécution ; un SVG ne contient ni script, ni référence externe, ni image incorporée (vérifié par test).
- **Animation native, sans minuterie** (décision de Dimitri, 2026-12-07, « Natif d'abord (Recommandé) ») : `.loop`, `.spin`, `.transition` de Herdr, qui tournent sans script et « stop when not shown » (AGENTS.md l. 1293-1301), donc arrêtées fenêtre cachée par Herdr lui-même. Pas de `cx.timer.every` pour l'animation (Herdr : « Animate natively, never with a timer », relevé par `lead` dans AGENTS.md). Les minuteries de données de M1 à M3 restent, avec leurs gardes.
- **Clair et sombre** : suivent le mode de Herdr, sans réglage du mod ni rechargement, par `theme()` (couleurs nommées identiques en clair et en sombre) et, pour les images en couleurs d'origine, par un jeu de fichiers par mode (mécanisme exact à mesurer en M4.1).
- **Cœur et couche** : la règle « la chaîne `armadai` n'apparaît pas dans le cœur » reste : le navire d'agent, la jauge, le butin et le canon vivent dans le cœur ; la carte au trésor (flows) et le badge vivent dans les fichiers `armadai-*`.
- **Images** : dessinées pour ce mod, sous la licence MIT du dépôt `herdr-armadai` ; aucun fichier copié d'ailleurs.
- **Textes visibles** : en anglais, dans `labels.js` seulement, validés par Dimitri (liste proposée en 4.8).

Faits mesurés de M4 (lecture du 2026-12-07 de `~/.config/herdr-app/AGENTS.md`, `herdr.d.ts` et `gpui-kit.d.ts` par un agent d'exploration, recherche par mots-clés : un passage sans ces mots a pu échapper ; lignes citées de ces trois fichiers) :
- Une image d'un mod se référence depuis `~/.config/herdr-app` : `image("mods/<nom>/logo.svg")` (couleurs d'origine, ne se teinte pas) ou `svg("mods/<nom>/icon.svg")` (**teintée par la couleur du texte**, donc un glyphe d'une couleur ; `text_color(...)` la colore) (AGENTS.md l. 1152-1156 ; gpui-kit l. 20322-20338). Le chemin ne dépend pas du fichier JS. L'extension `.svg` dans le dossier du mod est documentée (AGENTS.md l. 1120).
- Animation : AGENTS.md l. 1293-1301 dit « **Animate natively, never with a timer.** Every redraw of a mod redraws the whole window, so `cx.timer.every(90, () => cx.notify())` for a spinner costs real battery », et propose `.frames([...strings], ms)` (texte seulement), `svg(arc).spin(ms)` (rotation continue, `ms` au moins 100), `.loop("opacity"|"width"|"height"|"left"|"top", {from, to, period})` (minimum 100 ms, environ 30 images par seconde, seulement quand l'élément est dessiné) et `.transition(...)`. Aucune méthode `rotate`, `scale` ni `transform` n'a été trouvée.
- `theme()` rend `Record<string, string>` : couleurs nommées (`background`, `surface`, `accent`, `working`, `blocked`, `done`, `idle`, …), « Light and dark themes name the same colors, so a mod that uses them follows both » (herdr.d.ts l. 370-375). Il ne dit pas si le mode est clair ou sombre ; `settings()` avec un champ `dark` est cité (AGENTS.md l. 1405-1411) : à mesurer.
- Aucune limite de taille, de poids ni de nombre de fichiers SVG trouvée. Ce que `text_color` fait à un SVG multicolore : non trouvé. Si un SVG « manquant ou invalide au premier chargement » est rechargé à la sauvegarde : AGENTS.md l. 1155.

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

- **M4, thème pirate** (décidé le 2026-12-07, après M3) : voir 4.8.

Ordre : A1, M1, M2, M3, M4 (M3 a besoin du contrat de A1 ; M1 répond au besoin de départ ; M4 habille ce que M1 à M3 affichent). **Le tag `v0.1.0` de `herdr-armadai` se pose à la fusion de M4**, pas de M3 (Dimitri : « Après, avant la 0.1.0 »).

### 4.8 M4 : thème pirate

Maquette validée : planche « Piste pirate : la flotte ». Ce que le panneau montre, et ce qu'il dessine :

| Donnée du panneau | Dessin |
|---|---|
| agent `idle` | navire **à l'ancre**, immobile (aucun fanion) |
| agent `working` | navire **sous voiles** : tangage, vagues sous la coque (dans la boîte du navire, sans voie réservée) qui défilent par `.loop("left")` ; aucun fondu |
| agent `blocked` | navire **pavillon haut** : voile pendante rouge avec un `!` blanc (seule image au rouge fort), immobile ; en gris, sa forme le distingue encore |
| agent `done` | navire **au port** (`ship-port.svg`, une image par état), immobile, trésor |
| flow et étape courante (couche ArmadAI) | **carte au trésor** en haut, une ✕ sur l'étape courante |
| contexte du dernier tour | **jauge ronde** |
| coût | **butin** |
| commande longue | **canon à mèche** dont l'étincelle pulse tant qu'elle tourne, mèche éteinte et immobile quand elle est finie |

- **Qui dessine** : décidé par Dimitri, « Un agent, je valide (Recommandé) » : un constructeur dessine les SVG, Dimitri valide chaque image à l'essai.
- **Images** : une image par état d'agent, `ship-<anchor|sail|flag|port>.svg` (11 images par mode avec le canon, l'étincelle, la jauge, le butin, les vagues et la carte), aucun fanion, dessinées de zéro, en versions claire et sombre si elles sont en couleurs d'origine (`image()`), un seul jeu si ce sont des glyphes teintés (`svg()`). Emplacement (le dossier du mod est plat depuis M1) : sous-dossier ou préfixe de nom, tranché en M4.1 d'après ce que le test d'entrées et Herdr admettent.
- **Module pur `frames.js`** (cœur) : choisit, pour un état et un mode, l'image du navire (`shipImage`) et les mouvements de l'état (`MOTION`) ; testé sous `node --test`. Les noms de fichiers viennent d'une table du module, et un test vérifie que chaque nom cité existe dans le dossier. Il ne lit aucune horloge : le temps passe dans l'animation native, pas dans le module.
- **Mécanisme d'animation** : décidé par Dimitri le 2026-12-07, « Natif d'abord (Recommandé) » : animations natives de Herdr par défaut, sans minuterie. Depuis M4.5 (2026-12-08), il n'y a plus de fondu entre images (il coûtait 11,4 des 18,4 % mesurés) : une image par état, tangage par `.loop("top")`, vagues par `.loop("left")`, étincelle du canon par `.loop("opacity")`. Seul `working` s'anime (tangage et vagues ; `blocked`, `idle` et `done` : aucune animation) et l'étincelle ne pulse que pendant une commande ; sans agent `working` ni commande, aucune animation ne tourne. Une minuterie qui échange les images (technique de la référence) n'entre que si l'essai montre le natif trop pauvre, et seulement après mesure de son coût (M4.1 le mesure d'avance, sans l'adopter) ; ce serait alors une nouvelle décision de Dimitri.
- **Mode** : voir les contraintes ; `render` est relancé quand le thème change (« theme » figure dans les données vives, AGENTS.md l. 1264-1267).
- **Lisibilité sans couleur ni mouvement** : chaque navire garde son mot d'état (`labels.js`) ; la silhouette de chaque état diffère des autres (ancre, voiles, voile pendante rouge, navire au repos de `done`) ; l'image de chaque état, fixe, suffit à les distinguer.
- **Nom d'une ligne de flotte** : nom du pane, puis nom de l'onglet, puis titre du terminal (ignoré s'il égale l'id du terminal), puis l'id ; un onglet nommé d'après son programme passe après le titre.
- **Découpage de M4** (M4.3 ne s'ouvre qu'après la fusion de M3) :
  - **M4.1, mesure** (`adapter-specialist`) : ce que gpui-kit rend d'un `.svg` et d'un `image()` du dossier du mod (référence, taille, scintillement), le mode clair ou sombre, le coût en CPU de chaque mécanisme d'animation avec 1, 5 et 10 agents ; consigné au plan. Si l'image ne s'affiche pas, ou scintille, la suite revient à Dimitri avant tout dessin.
  - **M4.2, images** : dessin des SVG (qui les dessine : question ouverte) et leur test.
  - **M4.3, vues** (`cli-specialist`) : `frames.js`, habillage des sections, carte au trésor, clair et sombre, README (dit « dessiné de zéro »).
- **Textes visibles** (anglais) : **[texte validé]**, Dimitri, 2026-12-07, « Tout thématiser (Recommandé) », liste telle quelle :

| Où | Proposition |
|---|---|
| état `idle` | `at anchor` |
| état `working` | `under sail` |
| état `blocked` | `flag up` ; ligne d'alerte `needs you` |
| état `done` | `in port` |
| commande en cours / finie | `fuse lit` / `fuse out` (durée et code de sortie inchangés) |
| sections | `Fleet` (Agents), `Chart` (Flows), `Cannons` (Long commands), `Hold` (Metrics) |
| contexte, coût | `context`, `loot` (montant `$<n.nn>`) |
| valeur absente | `—` (inchangé) |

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

Critères de M4 (thème pirate ; la liste 1 à 10 reste celle de A1 à M3, qui doit rester verte après M4). **[essai]** = ne se vérifie qu'à l'essai réel de Dimitri.

11. `herdr-app check` rend 0 sur la copie d'essai habillée, et la liste de `mods/` ne diffère que par `trial-armadai/` (comme le critère 1).
12. Le test de contenu du dossier du mod passe, et rougit pour : un `.svg` contenant `<script`, une référence `http`, `<image` ou `<foreignObject` ; un fichier d'un autre type (`.png`) ; un `fetch` ajouté. Chaque `.svg` est du XML bien formé.
13. Test unitaire de `frames.js` : pour chacun des quatre états et chacun des deux modes, les fichiers choisis existent dans le dossier, et chaque état donne une seule image (`ship-<anchor|sail|flag|port>.svg`) et les quatre images sont différentes deux à deux ; chaque mode compte 11 images. Mutation : renommer un fichier, ou rendre deux fois la même image.
14. Le panneau montre, pour chaque agent, un navire dont la forme correspond à son état (ancre, voiles, voile pendante rouge, navire au repos de `done`), tous au même bord gauche que l'icône du canon, et le mot d'état de `labels.js` à côté, et toute information de M1 à M3 reste présente (temps dans l'état, modèle, contexte, coût, commande, durée, flow). **[essai]**
15. Animation native, seulement pour les actifs : à l'essai, avec un agent dans chacun des quatre états et une commande longue en cours, un agent `working` tangue et a ses vagues sous la coque (aucun fondu) ; un agent `blocked` est immobile (ni tangage, ni vagues) ; des agents `idle` et `done` sont immobiles ; l'étincelle du canon pulse seulement pendant la commande et s'arrête avec elle ; avec tous les agents `idle` ou `done` et aucune commande, rien ne bouge ; sans que le panneau ralentisse ; fenêtre de Herdr réduite, les lectures de données déjà gardées (3 s, 10 s) s'arrêtent comme avant, et l'animation reprend au retour. Côté test : le dossier du mod ne contient aucun `cx.timer.every` hors des deux minuteries de données déjà permises (mutation : en ajouter un dans `frames.js` ou une vue d'animation fait rougir le test de contenu) ; `frames.js` n'importe ni horloge ni `herdr`. **[essai]** pour le mouvement.
16. Clair et sombre : changer le mode de Herdr change les images et les couleurs du panneau sans le recharger, et aucun état n'est illisible dans l'un des deux modes. **[essai]**. Côté test : le choix de jeu d'images de `frames.js` rend deux jeux différents pour les deux modes.
17. Sans la couleur ni le mouvement : image fixe (l'image de chaque état) et niveaux de gris, un agent `blocked` se distingue encore d'un agent `idle` par la forme et par le mot. **[essai]** (Dimitri regarde une capture en niveaux de gris que le script produit : ou à l'œil si la capture n'est pas faisable ; question ouverte à l'essai).
18. Coût : avec 10 agents, le processus Herdr consomme au plus 15 % d'un cœur panneau visible, et au plus 1 % d'un cœur Herdr réduit, mesuré comme au plan (§8.4 : pourcentage d'un cœur pour le processus Herdr, relevé par `OBSERVED:`, comparé sur 5 passes). Bornes décidées par Dimitri le 2026-12-08, en connaissant la mesure M4.1 (Herdr 0.1.20 : 13,6 % visible pour 10 lignes, 0,5 % réduit) : Q16, « Fluide, limite 15 % (Recommandé) » ; Q18, « 1 % au plus (Recommandé) ». Le script d'essai vérifie seul la borne de 1 % Herdr réduit (`OK` / `DIFFERENT`) ; la borne de 15 % panneau visible se relève de même par le script. **[essai]**
19. Originalité : un test refuse dans le dossier du mod et le README une liste de noms interdits (le mod de référence, son monde, et des franchises pirates connues : liste fixée au plan) ; le README dit « dessiné de zéro » ; Dimitri valide les dessins un à un à l'essai. **[essai]** pour le jugement ; le test ne prouve pas l'originalité, il attrape un nom copié.
20. Les textes visibles sont exactement ceux de la liste **[texte validé]** de 4.8 (`at anchor`, `under sail`, `flag up`, `needs you`, `in port`, `fuse lit`, `fuse out`, `Fleet`, `Chart`, `Cannons`, `Hold`, `context`, `loot`), comparés en entier par un test de `labels.js` (valeurs distinctes deux à deux), et ne se trouvent que dans `labels.js` (le test de contenu refuse un libellé en dur dans `main.js`, comme pour M1).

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

Risques de M4 :
- **Ce que gpui-kit sait vraiment afficher** : la documentation dit que `svg()` est un masque d'une couleur (teinté par le texte) et que `image()` garde les couleurs mais ne se teinte pas ; ce que `text_color` fait à un SVG multicolore n'est pas documenté ; aucune limite de taille trouvée ; rotation, échelle, transformation absentes (seul `.spin`). Un sprite en couleurs oblige à `image()` et donc à deux jeux de fichiers (clair, sombre). Parade : M4.1 mesure avant tout dessin ; si l'image ne s'affiche pas ou scintille, retour à Dimitri.
- **Coût de l'animation** : Herdr écrit que chaque redessin d'un mod redessine toute la fenêtre et que `cx.timer.every(90, …)` « costs real battery » ; échanger des images par minuterie est exactement ce cas. Parade : animation native (`.loop`, `.spin`) si elle suffit, sinon une seule minuterie lente, arrêtée fenêtre cachée ; mesure à 1, 5 et 10 agents.
- **Scintillement** : l'échange d'image par minuterie peut clignoter au chargement d'un fichier ; à voir à l'essai, et à mesurer en M4.1 (images déjà chargées ou non).
- **Charge avec beaucoup d'agents** : mesure M4.1 (Herdr 0.1.20, un cœur = 100 %) : le coût vient de la présence d'une animation, pas du nombre de lignes (11,9 % pour 1 ligne, 12,4 % pour 5, 13,6 % pour 10 ; images fixes 0,9 %) ; Herdr réduit, 0,5 % animé ou non. Parade : bornes du critère 18 (15 % visible, 1 % réduit), mesurées à l'essai ; critère 15 pour l'arrêt fenêtre réduite.
- **Accessibilité** : l'état ne doit pas reposer sur la couleur seule (la voile rouge de `blocked`, seule image au rouge fort) ni sur le mouvement seul (`blocked` est immobile) ; parade : mot d'état écrit, silhouettes distinctes, image fixe lisible ; Herdr ne documente pas de préférence « mouvement réduit » (non trouvée) : pas de réglage en 0.1.0, le README dit la limite ; un réglage de mouvement réduit viendra après 0.1.0 (Q16, Dimitri, 2026-12-08).
- **Lisibilité clair et sombre** : un dessin lisible dans un mode peut ne plus l'être dans l'autre ; vérifié par Dimitri à l'essai.
- **Dessin et originalité** : celui qui dessine (constructeur ou autre) peut reproduire sans le savoir un style existant ; parade : critère 19 et validation de Dimitri ; le dessin de zéro est dit dans le README.
- **Poids du dépôt et du dossier** : 11 images par mode (une par état de navire, plus de seconde image depuis M4.5, 2026-12-08), en deux modes, jauge, canon et carte compris ; chaque fichier reste petit ; le test d'entrées refuse tout autre type.
- **Calendrier** : M4 retarde le tag `v0.1.0` après M3 ; M3.2 (vues Flows) sera ensuite redessinée par M4.3, donc le travail visuel de M3 est en partie jeté : assumé par Dimitri (« M3 d'abord avec le look actuel »).

## Essais réels

Un `trial.sh` + `TRIAL.md` par PR, en anglais (sorties `OK` / `DIFFERENT` / `OBSERVED:`), dans la Herdr.app de Dimitri, éléments `trial-*`, espace jetable fermé par id, liste des éléments créés donnée avant. Seul `~/.config/herdr-app/mods/trial-armadai/` est écrit, par chemin exact, copié depuis le clone `herdr-armadai` et retiré par `trash` à la fin ; listes de `mods/` avant et après comparées. A1 : `hc run` et étiquettes mesurés. M1 : agent d'essai dans un dossier sans ArmadAI, commande de 30 s. M2 : Dimitri regarde un de ses agents Claude Code réels dans le panneau ; le script ne lit ni ne copie aucun transcript ni fichier de session, et la comparaison se fait à l'œil avec Claude Code (décision « Tes agents réels (Recommandé) », 2026-12-07). Le cas sans session se joue avec une session `claude` lancée avec un `CLAUDE_CONFIG_DIR` jetable dans sa commande (vrai `HOME`), qui doit afficher `no session found in ~/.claude`. Liste des observations : plan, fin de M2.2. M3 : projet d'essai avec `herdr: true` et session enregistrée, faux `armadai` journalisé, deux agents. M4 : même copie d'essai ; Dimitri regarde 4 agents (un par état) dans les deux modes de Herdr, juge les dessins un à un, relève le CPU (`OBSERVED:`) et le compare aux bornes du critère 18 (15 % visible, 1 % réduit : le script réduit la fenêtre et vérifie seul la seconde) ; le script ne lit aucun contenu de conversation.

## Questions ouvertes

- Mesures de A1 : sémantique de `hc run` ; distinction agent / commande par `agents()` ; `labels` dans `terminals()` ; `foreground` dans `hc get --json`.
- `readTextFile` sur un `.armadai` lien (worktree) ; `_` dans le nom de dossier des transcripts ; sessions reprises ; le mod suit-il un symlink dans `mods/` ; mise en page des vues (maquette au plan).
- Texte de la consigne et de la ligne de rapport : validés par Dimitri au plan.
- M4, décidé le 2026-12-07 : qui dessine (« Un agent, je valide (Recommandé) ») ; animation (« Natif d'abord (Recommandé) », 2 images par état) ; textes visibles (« Tout thématiser (Recommandé) », liste de 4.8). Reste ouvert : si l'essai juge le natif (tangage et vagues, sans fondu depuis M4.5) trop pauvre (alors minuterie, coût mesuré, nouvelle décision) ; image fixe en niveaux de gris du critère 17 (comment la produire) ; emplacement des SVG (dossier ou préfixe) ; mesure de ce que gpui-kit rend d'un `image()` et d'un `svg()` (M4.1) ; comment lire le mode clair ou sombre. Tranché le 2026-12-08 : bornes de CPU du critère 18 (Q16 : 15 % visible ; Q18 : 1 % réduit) ; réglage de mouvement réduit (aucun dans Herdr) : pas en 0.1.0, après (Q16).

## Décisions de Dimitri (2026-12-07)

Toutes consignées au journal du lot `herdr-mod`. Dernière : contrat et fixture sous deux licences, « Faits d'interface, MIT (Recommandé) » : `contract.json` limité à des faits d'interface, avec mention de provenance et `"license": "MIT"` ; fixture produite sur un projet d'essai inventé ; Dimitri détient les droits sur ces deux fichiers, créés dans ce lot.
