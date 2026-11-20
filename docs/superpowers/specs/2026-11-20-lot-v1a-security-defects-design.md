# Lot v1-a : sécurité et défauts récents avant la clôture de la v1

## 1. Intention

Dimitri a fait entrer dans la v1 toutes les issues ouvertes (2026-11-20 : « Fais le point 2 avant de finaliser la v1 », périmètre coché en entier), découpées en cinq lots ; celui-ci porte sur les deux alertes RustSec et sept défauts connus de longue date ou relevés aux lots #539 et 14. Aucun ne casse une commande courante, mais cinq touchent la sécurité (lien symbolique suivi, jeton affiché, option git injectable, alerte `rustix`), un laisse le CI d'audit rouge (`chrono`), deux font échouer ou agir au mauvais endroit (#540, #542, #573). La clôture de #260 attend que l'audit soit vert et que ces défauts soient fermés ou tranchés.

Décisions de Dimitri, 2026-11-20 (réponses aux questions de la première version de cette spec) : `chrono` remplacé par `jiff` (« jiff (Recommandé) ») ; lien symbolique refusé s'il sort du dossier `.armadai` résolu (« Refuser si ça sort (Recommandé) ») ; `{{var.…}}` hors portée signalé dans un projet à variables (« Signaler si variables (Recommandé) ») ; les quatre durcissements proposés sont dans le lot (« Tous les quatre (Recommandé) ») : garde `Edit` sur l'état de `grant` hors git après vérification dans la doc de Claude Code, caractères de `owner`/`repo`, source masquée dans les avertissements de `sync_all`, message clair pour un commit verrouillé perdu. Dimitri a donc aussi validé `jiff` comme paquet nouveau au lock (règle de `armadai-rules`).

Chaque défaut a été relu dans le code de `fix/v1a-security-defects` (HEAD `4fc0989`, rc.15). Une mesure corrige parfois l'issue ; c'est signalé. Rien n'a été exécuté : les faits ci-dessous sont des lectures de code, sauf mention. Le journal du lot 14 n'était pas lisible ici ; le contexte de #573 vient de la spec `2026-11-16-lot-14-retex-rc13-design.md` (D3, `git_dir_checked`).

## 2. Objectifs, non-objectifs, anti-objectifs

Objectifs :
1. A1 (#561). Sortir `rustix` de la plage touchée par RUSTSEC-2026-0486.
2. A2 (#576). Lever RUSTSEC-2026-0543 en remplaçant `chrono` par `jiff`, sans changer le comportement visible.
3. A3 (#573). Appliquer partout la règle « le `.git` le plus proche décide seul », et garder l'état de `grant` d'un projet hors git (après vérification dans la doc de Claude Code).
4. A4 (#540). Garder une référence locale par commit verrouillé dans le clone du cache, et dire clairement quand un commit verrouillé est déjà perdu.
5. A5 (#541). Ne plus copier dans les fichiers compilés le contenu d'un lien symbolique qui sort du dossier `.armadai` résolu.
6. A6 (#542). Qu'un cache de source git se répare seul quand l'origine réécrit son historique.
7. A7 (#543). Mettre `--` avant l'URL dans `skills_registry`, refuser une source qui commence par `-` ou dont `owner`/`repo` sort de l'alphabet admis, et masquer la source dans les avertissements de `sync_all`.
8. A8 (#544). Masquer le `#fragment` d'une URL de source comme la requête.
9. A9 (#547). Trancher et traiter le `{{var.…}}` laissé littéral hors de la portée rendue.

Non-objectifs : réparer un commit déjà perdu par un `git gc` antérieur au correctif (A4) ; auditer `frozen/` (hors CI, hors workspace) ; étendre ce que `link` lit ; toute évolution de format de `project.yaml`, du manifeste ou du lock.

Anti-objectifs : aucun accès réseau ajouté à `link` ; aucun `allow` rendu par un hook sur un doute ; aucun jeton, chemin de machine ou identifiant dans les fixtures et la doc (dépôt public) ; aucun changement de comportement pour un projet qui n'utilise pas la clé ou le cas concerné.

## 3. Contraintes

- Règles de `armadai-rules` qui pèsent : barrière complète (fmt, clippy, test, `cargo build -p armadai-core`, `-p armadai-model`) ; tout paquet nouveau au lock passe par Dimitri (A2) ; aucun test réseau, fausse commande `git` sur `PATH` comme `fake_git` de `tests/pack_cmd.rs:334` (A7, A4, A6) ; chaque test se mute ; un document écrit par la version précédente se relit (état de `grant`, A2) ; un hook ne rend jamais `allow` sur un doute (A3) ; code de diagnostic en kebab-case ajouté à la table de `docs/wiki/project-format.md` si un code naît ; le texte d'une ligne nouvelle de sortie est proposé au plan et validé par Dimitri ; essais au binaire avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés ; un seul `unsafe` par module, commenté (aucun n'est attendu ici).
- `frozen/armadai-audit` : son `Cargo.lock` contient aussi `rustix 1.1.4` (ligne 604), mais l'audit CI ne le lit pas ; si `chrono` ou `rustix` changent dans le workspace, vérifier qu'il compile encore (`cd frozen/armadai-audit && cargo check --all-targets && cargo test`).

## 4. Conception

### A1. `rustix` (RUSTSEC-2026-0486, #561)

Mesure. Le titre de l'issue parle de `xattr`, mais le paquet est `rustix` : `xattr` n'est dans aucun `Cargo.lock`. `Cargo.lock:820` : `rustix 1.1.4`, seule version (pas de 0.38). Son seul dépendant est `tempfile 3.27.0` (`Cargo.lock:1035`) ; `cargo tree -i rustix@1.1.4 --locked --offline` (mesuré) remonte à `armadai` par `tempfile` directement et par `dialoguer`, et à `armadai-core` et `armadai-model` en dev-dependency. C'est donc un chemin transitif, par `tempfile`, sans crate du dépôt qui l'appelle directement. Le dépôt n'appelle aucune fonction `xattr` de `rustix` (aucune mention de `rustix` dans un `Cargo.toml`) ; l'alerte porte sur la version, pas sur un usage. Le correctif signalé par l'avis est la version 1.1.6.

Possible : monter `rustix` à 1.1.6 ou plus dans le lock (`cargo update -p rustix`), sans paquet nouveau ; à mesurer au plan que la contrainte de `tempfile 3.27.0` l'accepte. Pas de choix produit. Idem pour `frozen/armadai-audit/Cargo.lock`, au plan, par cohérence (non requis par le CI).

### A2. `chrono` (RUSTSEC-2026-0543, #576)

Mesure. L'avis dit : non maintenu, toutes versions, remplaçants conseillés `jiff` ou `time`. `chrono 0.4.45` est déclaré une seule fois, `crates/armadai/Cargo.toml:42` (`features = ["serde"]`) ; seul `armadai` le liste dans `Cargo.lock:108`. Chemin direct. `armadai-core` ne l'utilise pas (`project_registry.rs:94` a son propre `chrono_now`). `time` et `jiff` ne sont pas au lock : l'un ou l'autre est un paquet nouveau. `.github/workflows/audit.yml` n'a aucune liste `ignore:`.

Usages, par fonction :
- `cli/grant.rs` : fin d'un niveau à une heure locale `HH:MM` (`next_local`, `chrono::Local`, `LocalResult`, bascule d'heure d'été testée aux lignes ~1063-1085 et un fuseau factice `Paris` ~900-949), durées, `DateTime<Utc>`.
- `claude_adapter/grant_hook.rs` : `since` et `expires_at` (`DateTime<Utc>`) lus et écrits dans l'état de `grant`, `from_timestamp`, `Utc::now`.
- `cli/journal.rs:54-57` : date locale d'une entrée (`Local.timestamp_opt`).
- `cli/models.rs:138`, `flow_status/render.rs:144`, `flow_status/json.rs:88` : un instant Unix mis en forme UTC.
- `linker/manifest.rs:767` : `linked_at` en RFC 3339 à la seconde, suffixe `Z`.
- Tests d'intégration : `tests/journal.rs`, `tests/grant_cli.rs`, `tests/link_new_cli.rs`.

Décision (Dimitri, 2026-11-20 : « jiff (Recommandé) ») : remplacer `chrono` par `jiff` dans `crates/armadai` et le retirer de `Cargo.toml` et du lock. `jiff` est un paquet nouveau au lock, validé par cette décision ; ses dépendances propres au lock sont à lister au plan. Écartés : `time` (décalage local d'un processus multi-thread sous Unix soumis à une réserve de sûreté, non mesurée), formats écrits à la main (impossible pour l'heure locale et l'heure d'été de `grant` et `journal` sans dépendance), exception d'audit (la dépendance resterait non maintenue). À mesurer au plan, avant d'écrire : la forme RFC 3339 qu'écrit `jiff` pour `since`/`expires_at` (fractions, suffixe `Z`) et que `jiff` relit celle de `chrono`, le fuseau local d'un processus sans `TZ`, la plus petite liste de fonctionnalités de `jiff` qui suffit (sans `serde` si les dates restent écrites en texte), et que `frozen/armadai-audit` compile encore. Le faux fuseau `Paris` des tests de `grant` (`cli/grant.rs:~900-949`, écrit parce que `chrono-tz` n'est pas au lock) se remplace par un fuseau nommé de `jiff` si la base de fuseaux du système le permet dans un test, sinon par un décalage fixe : le plan le tranche.

Contrat à tenir : l'état de `grant` écrit par la version précédente se relit (format de date identique, test qui lit un fichier d'état écrit avant) ; `linked_at` garde la forme `2026-11-20T08:00:00Z` ; les heures de `flow status`, `journal show` et `models` s'affichent comme avant.

### A3. Le `.git` le plus proche décide seul (#573)

Mesure. `worktree::git_dir_checked` (`worktree.rs:56`) suit la règle : le premier ancêtre qui a un `.git` de n'importe quel type (`symlink_metadata().is_ok()`) décide, sinon `Err`. Ses appelants : `pack/lock.rs:149` (pin), `claude_adapter/grant_hook.rs:263` (état de `grant`, repris par `cli/grant.rs:408` et `cli/unlink.rs:39`). Les chemins suivants testent `is_dir`, `is_file` ou `exists()`, qui valent faux pour un lien cassé, et continuent donc de monter :
- `worktree::git_dir_of` (`worktree.rs:38`, `is_dir`/`is_file`), seul appelé par `main_checkout_of` (`worktree.rs:76`), lui-même appelé par `journal::state_dir` (`journal.rs:54`) et `policy_gate::resolve_project` (`policy_gate.rs:73`) ;
- `journal.rs:57` (`ancestors().find(|d| d.join(".git").exists())`) ;
- `compile::find_project` (`compile/mod.rs:404`, `.git.exists()`), 17 appelants (`link`, `unlink`, `list`, `graph`, `grant`, `journal`, `pack`, `new`, `flow`…) ;
- `policy_gate::find_root` (`policy_gate.rs:47`) et `legacy_root` (`policy_gate.rs:62`) ;
- `armadai-core/src/project.rs:203` (`find_project_config_from`), même test `.git.exists()` d'après la lecture de l'exploration, non relu ici.
Cas qui n'est pas dans la liste de l'issue : un `.git` fichier dont le `gitdir:` mène à un dossier absent. `git_dir_of` rend alors `Some(chemin absent)` et `main_checkout_of` en déduit le checkout principal par le texte du chemin : le journal s'y écrit.

Comportement attendu. Le `.git` le plus proche, de n'importe quel type (dossier, fichier valide, fichier vide ou sans `gitdir:`, lien cassé, `gitdir:` vers un dossier absent), arrête la montée : un projet ne se trouve qu'à cet endroit ou en dessous, jamais au-dessus. Par chemin :
- `find_project` (et `find_project_config_from`) : s'arrêtent à ce `.git` ; sans `.armadai` à ce niveau ou en dessous, « no ArmadAI project found », code non nul. Une commande n'agit jamais sur le projet d'un parent.
- Gate (`find_root`, `legacy_root`, `resolve_project`) : sur `.git` cassé, aucun avis (pas de projet jugé, rien sur la sortie standard), jamais `allow`.
- Journal : `journal add` et `journal show` refusent, avec le message de `pin_path` pour le fond (le `.git` nommé, `git worktree repair`) ; rien n'est écrit dans le checkout principal.
- Un seul décideur : les chemins ci-dessus passent par `git_dir_checked` (ou par une fonction de même règle), `git_dir_of` disparaît s'il n'a plus d'appelant (règle : supprimer la primitive tentante).

Garde de l'état de `grant` hors git. `GRANT_GUARD_RULES` (`compile/claude_settings.rs:150`) : `Bash(armadai grant *)`, `Edit(/.armadai/state/grants.yaml)`, `Edit(//**/armadai/grants.yaml)`. L'état d'un projet hors git est `<projet>/.armadai/state/grants.yaml` (`LEGACY_STATE_FILE`) : la deuxième règle ne le couvre que si le projet est la racine de la session. Une règle `Edit(//**/.armadai/state/grants.yaml)` le couvrirait, mais l'effet de `Edit(...)` sur ce chemin n'est pas mesuré (comme le notait la spec du lot 14).

Décision (Dimitri, 2026-11-20 : « Tous les quatre (Recommandé) ») : ajouter cette règle aux gardes de `grant`, après vérification dans la documentation officielle de Claude Code que `Edit(//**/.armadai/state/grants.yaml)` s'applique à ce chemin (extrait exact consigné dans le plan, règle de `armadai-rules`). Si la documentation ne le confirme pas, le plan le dit à Dimitri avant d'écrire. Comme pour les trois règles actuelles, `link` ne l'ajoute que sous `policy.grants` ; le texte du rapport (`compile/claude.rs:184-185` et `:856`) et les tests de `claude_settings.rs:1151-1225` suivent ; `unlink` retire la règle qu'il a ajoutée.

Crates : `armadai` (`worktree.rs`, `journal.rs`, `compile/mod.rs`, `claude_adapter/policy_gate.rs`, `compile/claude_settings.rs` pour la garde), `armadai-core` (`project.rs`), doc `policy-gate.md` et `link.md`.

### A4. Commit verrouillé dont le tag a disparu (#540)

Mesure. Le clone du cache est `registry/starters/<cache_key(url)>` (`pack/cache.rs:135`). `pack sync` récupère avec `fetch --force --prune --prune-tags` (`starters_registry/mod.rs:100`), puis `cli/pack.rs::check_lock` (l. 384) lit le lock du checkout (le pin s'il y en a un) et, par entrée, `check_entry` (l. 407) : `ensure_snapshot_in` (reconstruit le snapshot par `git archive <commit>:<chemin>`, `cache.rs:140`) puis `lock::tag_moved`, qui rend `Gone` et l'avertissement « tag … no longer exists, .armadai/pack.lock keeps … » (`cli/pack.rs:459`). Aucune référence ne retient le commit : après la suppression du tag, seul un `git gc` du clone l'emporte. L'issue est exacte.

Comportement attendu. À chaque `pack sync`, pour chaque entrée du lock du checkout dont le commit est dans le clone, `refs/armadai/locked/<commit>` existe (créée si absente, sans toucher aux autres références). Un `fetch --prune --prune-tags` ne la supprime pas. Les références ne sont jamais supprimées par ce lot (elles sont légères). Le commit d'une entrée d'archive (digest, pas de commit) n'est pas concerné. Le clone n'est jamais modifié autrement.

Durcissement décidé (Dimitri, 2026-11-20 : « Tous les quatre (Recommandé) »). Quand le commit d'une entrée du lock n'est plus dans le clone (emporté par un `git gc` d'avant le correctif) et que son snapshot manque, `pack sync` ne laisse plus l'erreur brute de `git archive` : un message nomme le pack, la version et le commit (12 caractères) et dit de lancer `armadai pack update`. L'avertissement garde sa forme d'avertissement (compté comme un échec de la synchronisation, comme aujourd'hui) ; le texte exact est proposé par le plan et validé par Dimitri. Ce message ne répare rien : un commit perdu reste perdu.

À vérifier au plan : l'issue cite aussi un projet « installé par copie » ; le commit d'une installation par copie est dans l'enregistrement du manifeste (`InstalledPack`), pas dans `pack.lock` que lit `check_lock` ; si le cas copie n'est pas couvert par `check_entry`, le plan le dit. Limite connue : sous un pin, seul le lock du pin est protégé, pas celui de `.armadai/pack.lock`.

Crate : `armadai` (`cli/pack.rs` ou `pack/lock.rs`), doc `starter-packs.md`.

### A5. Lien symbolique suivi par `link` (#541)

Mesure. Pour un projet sans `pack:`, sans `standards:` ni variable à rendre, `effective::build` rend `in_place` (`pack/effective.rs:370-377`, `364-366`) : le chargeur lit les fichiers en place par `read_to_string` (`armadai-model/src/load.rs:274`), qui suit les liens. Le commentaire du code dit que c'est voulu (« a link is no reason to refuse it »). Avec un pack ou une variable, `native_pack::read_listed(base, true)` refuse tout lien sur un chemin listé (`cli/native_pack.rs:112-113`, « is a symbolic link, refused »). Les dossiers de skills et `native/<cible>` sont déjà protégés par `compile::read_tree_skipping` (lien sortant refusé, « points outside »). Reste : `agents/`, `templates/`, `commands/`, `flows/`, `automations/`, `project.yaml` et `SKILL.md` d'un projet simple. L'issue est exacte pour `agents/x.md`.

Un détail pèse sur la règle : `.armadai` lui-même peut être un lien (worktrees qui partagent un `.armadai` ; `journal.rs:108` canonise `.armadai`). Une règle « hors du projet » le casserait ; la règle doit se mesurer à partir du dossier `.armadai` résolu.

Comportement attendu (décidé par Dimitri, 2026-11-20 : « Refuser si ça sort (Recommandé) »). `link` refuse, avec une erreur qui nomme le fichier, un fichier source lié dont la cible, résolue, sort du dossier `.armadai` résolu ; rien n'est écrit. Les liens restant dans `.armadai` sont lus. Le comportement avec pack ou variables (refus de tout lien) ne change pas. Seul `link` est concerné : `validate`, `list` et `inspect` lisent sans rien copier.

Crates : `armadai` (`pack/effective.rs`, `cli/native_pack.rs`, `cli/link.rs`), doc `link.md` et `project-format.md`.

### A6. Historique réécrit à l'origine (#542)

Mesure. `GitFetcher::fetch` (`starters_registry/mod.rs:53-56`) : si le clone existe, `pull --ff-only -q`. Après une réécriture à l'origine, `pull --ff-only` échoue à chaque exécution ; `sync_source_with` (`pack/cache.rs:255`) propage l'erreur avant `complete_clone`, qui, lui, utilise `fetch --force` et ne planterait pas. Le chemin des starters (`sync_starters`, `fetch_starter_source`) passe par le même `GitFetcher`. L'issue est exacte.

Comportement attendu. Quand l'origine n'est plus en avance rapide, le clone du cache se remet sur l'origine (récupération puis alignement dur du clone seul, ou nouveau clone) avec un avertissement qui nomme la source (masquée) ; la synchronisation réussit. Le cache ne contient rien à garder. Une panne réseau ou un échec d'un autre type reste une erreur (ne pas confondre réécriture et panne). Un jeton dans l'URL reste masqué dans l'avertissement.

Crate : `armadai` (`starters_registry/mod.rs`), doc `starter-packs.md`.

### A7. `--` avant l'URL dans `skills_registry` (#543)

Mesure. `skills_registry/sync.rs:81-84` : `git clone --depth 1 <url> <dest>` sans `--` ; les sources de packs ont `--` (`starters_registry/mod.rs:67`). Mais l'URL est toujours reconstruite à `https://github.com/{owner}/{repo}.git` (`sync.rs:52`) : elle commence par `https://`, donc l'injection d'option décrite par l'issue n'est pas atteignable par cette voie. Une source tapée `--upload-pack=x/y` donne un owner `--upload-pack=x`, qui reste à l'intérieur de l'URL ; une source sans `/` est déjà refusée (« Invalid source »). L'issue demande `--` et le refus d'une source commençant par `-` : défense en profondeur, à faire quand même.

Comportement attendu. `git clone` reçoit `--` avant l'URL. Une source (telle que saisie) qui commence par `-` est refusée avant tout lancement de `git`, avec un message qui la nomme. Un test journalise l'argv d'un faux `git` sur `PATH`.

Durcissements décidés (Dimitri, 2026-11-20 : « Tous les quatre (Recommandé) »), hors du texte de l'issue :
- Caractères de `owner` et `repo`. Constaté à la lecture, non exécuté : `parse_source("../x")` rend `("..", "x")` et `repo_dir` donne `repos/../x`, un dossier hors de `repos/`. `owner` et `repo` doivent être faits de lettres, chiffres, `.`, `_` et `-` seulement, ne pas commencer par `-`, et n'être ni `.` ni `..` ; sinon la source est refusée avant tout lancement de `git`, avec un message qui la nomme.
- Masquage. `sync_all` affiche la source et l'erreur sans masquage (`sync.rs:70`, `eprintln!` de `{source}`), de même que les messages de `clone` et `pull` (`sync.rs:88`, `103`, `91`). Les lignes de ce module passent par `redact_url` et `mask_url_secrets`, comme `sync_warning` des starters.

Crate : `armadai` (`skills_registry/sync.rs`).

### A8. Jeton dans le `#fragment` (#544)

Mesure. `redact_url` (`armadai-core/src/registries.rs:131`) masque `user:pass@` et la requête (`?***`), pas le fragment : `https://example.com/packs.tar.gz#TOKEN` reste intact. Conséquences lues : `sync_warning` (`starters_registry/mod.rs:581`) l'affiche (`mask_url_secrets`, l. 154, ne traite pas non plus le fragment) ; `cache_key` (l. 201) retire la requête du préfixe lisible mais pas le fragment : `_TOKEN` finit dans le nom du dossier ; `pack/source.rs::carries_secret` (l. 15) ne voit pas le fragment, donc `recorded` écrirait le jeton en clair dans `.armadai/pack.lock` et dans l'enregistrement des projets référents, deux endroits que l'issue ne cite pas.

Comportement attendu. Un fragment non vide est masqué comme la requête : `redact_url(".../packs.tar.gz#TOKEN")` rend `.../packs.tar.gz#***`. `mask_url_secrets` le masque dans un message, `cache_key` ne le met pas dans le nom du dossier, et `carries_secret` le compte comme un secret (donc `recorded` écrit la forme masquée). Un URL sans fragment garde son masque et sa clé d'avant (test existant de `cache_key` d'une URL simple, `registries.rs:534`). `real_url_in` retrouve l'entrée par `redact_url` (déjà le cas) ; deux entrées qui ne diffèrent que par le fragment sont ambiguës, message existant.

Crates : `armadai-core` (`registries.rs`), `armadai` (`pack/source.rs`).

### A9. Variable de pack laissée littérale hors de la portée (#547)

Mesure. `armadai-model/src/pack_vars.rs::scope` (l. 160) ne rend que `project.yaml` (bloc `native`), `agents/*.md`, `templates/*.md`, `commands/*.md` et `skills/<s>/SKILL.md`. Hors portée : le reste d'un dossier de skill (`scripts/`, fichiers annexes), `flows/`, `automations/`, les autres champs de frontmatter et `native/<cible>/*` (lu directement, `cli/link.rs:436`, sans passer par la vue effective). `link` copie ces fichiers tels quels (`compile/claude.rs:81-93`) ; aucun diagnostic n'existe pour un `{{var.x}}` qui y reste. La règle des littéraux voulus existe déjà : `\{{` n'est pas une variable et reste tel quel, antislash compris (`pack_vars.rs:31-36`). L'issue est exacte.

Comportement attendu (décidé par Dimitri, 2026-11-20 : « Signaler si variables (Recommandé) »). Quand un projet utilise des variables (au moins une `{{var.x}}` rendue, ou `vars.yaml` présent), `link` ajoute au rapport une ligne `approximated`, par fichier compilé hors portée qui contient `{{var.x}}` non échappé, avec la raison et le moyen d'en faire un littéral (`\{{`). Aucune ligne pour un projet sans variables (anti-objectif), ni pour un `\{{var.x}}`, ni pour un fichier non UTF-8. `link` ne change pas son code retour ni le contenu écrit.

Crates : `armadai` (`cli/link.rs`, `compile/`), `armadai-model` (une fonction pure de détection à côté de `pack_vars::names`), doc `link.md` et `starter-packs.md`.

## 5. Critères d'acceptation

1. (A1) `Cargo.lock` ne contient plus `rustix 1.1.4` ; `cargo tree -i rustix --locked` montre 1.1.6 ou plus ; `cargo audit` ne rapporte plus RUSTSEC-2026-0486.
2. (A2) `Cargo.lock` ne contient plus le paquet `chrono` et contient `jiff` ; `cargo audit` ne rapporte plus RUSTSEC-2026-0543 ; un fichier d'état de `grant` écrit par `rc.15` est relu par la nouvelle version (niveau actif, mêmes dates), et `armadai grant <niveau> --until HH:MM` calcule la même fin qu'avant, y compris à travers un changement d'heure ; `linked_at` du manifeste reste de la forme `AAAA-MM-JJTHH:MM:SSZ`.
3. (A3) Dans un sous-dossier dont `.git` est un lien symbolique cassé, sans `.armadai` propre, sous un projet parent, `armadai unlink` et `armadai link` sortent avec un code non nul et « no ArmadAI project found » ; les fichiers du projet parent et son état de `grant` sont inchangés.
4. (A3) Dans le même sous-dossier, la charge `{"tool_name":"Agent",…}` donnée à `armadai __claude-policy-gate` ne produit aucune sortie ; dans un worktree dont le `gitdir:` mène à un dossier absent, `armadai journal add` sort non nul en nommant le `.git`, et aucun fichier n'est créé dans le checkout principal.
5. (A4) Après `pack add`, `pack sync`, suppression du tag à la source, `pack sync`, `git -C <clone> gc --prune=now` et suppression du dossier du snapshot, `armadai pack sync` sort 0 et `armadai link` réussit ; `git -C <clone> for-each-ref refs/armadai/locked` liste le commit.
6. (A5) Dans un projet sans pack ni variable, un `.armadai/agents/x.md` lié à un fichier contenant un marqueur hors du dossier `.armadai` résolu : `armadai link --target claude` sort non nul, l'erreur nomme `x.md` et dit que le lien sort de `.armadai`, `.claude/agents/x.md` n'est pas écrit et le marqueur n'apparaît dans aucun fichier écrit ; même résultat pour un lien dans `templates/`, `commands/`, `flows/` et pour un `SKILL.md` ; avec un lien vers un fichier du même `.armadai`, ou avec `.armadai` lui-même lié vers un dossier partagé, `link` réussit ; un projet avec pack ou variables refuse toujours tout lien (message « is a symbolic link, refused » inchangé).
7. (A6) Une source git locale synchronisée, puis réécrite à l'origine (`commit --amend`, branche forcée) : `armadai pack sync` sort 0 avec un avertissement qui nomme la source, et `git -C <clone> rev-parse HEAD` égale le HEAD de l'origine ; un `pack sync` suivant ne dit plus rien.
8. (A7) Avec un faux `git` sur `PATH` qui journalise son argv, la synchronisation d'une source de skills lance `clone --depth 1 -- https://github.com/<owner>/<repo>.git <dest>` ; une source `--upload-pack=x/y`, une source `../x` et une source dont `owner` ou `repo` contient un caractère hors `[A-Za-z0-9._-]` sont refusées avec un message qui les nomme, le journal du faux `git` reste vide ; l'avertissement d'une synchronisation en échec d'une source `https://github.com/o/r?sig=SECRETSECRET` ne contient pas `SECRETSECRET`.
9. (A8) `redact_url("https://example.com/p.tar.gz#TOKEN")` rend `https://example.com/p.tar.gz#***` ; l'avertissement d'une synchronisation en échec de cette source ne contient pas `TOKEN`, ni le nom du dossier de cache, ni `.armadai/pack.lock` après `pack add`.
10. (A9) Dans un projet à variables (une `{{var.y}}` rendue dans un agent, ou `vars.yaml` présent), un `skills/s/scripts/run.sh` et un `native/claude/x.json` contenant `{{var.x}}` font ajouter à `armadai link` une ligne `approximated` chacun, qui nomme le fichier et la variable et dit d'écrire `\{{` pour un littéral ; le contenu écrit et le code retour sont inchangés ; avec `\{{var.x}}`, avec `{{name}}` (variable d'agent, pas de pack), ou dans un projet sans variables, aucune ligne.
11. La barrière complète passe (fmt, clippy, test, builds `armadai-core` et `armadai-model`) ; `cd frozen/armadai-audit && cargo check --all-targets && cargo test` passe ; `cargo tree --locked` ne liste plus `chrono` ni `iana-time-zone` hérité de lui, et le seul paquet nouveau du lock est `jiff` avec ses dépendances propres (listées au plan et validées par Dimitri).
12. (A3) Sous `policy.grants`, `armadai link --target claude` écrit dans `.claude/settings.json` la règle `Edit(//**/.armadai/state/grants.yaml)` en plus des trois gardes actuelles, la ligne du rapport la nomme, et `armadai unlink` la retire ; sans `policy.grants`, aucune règle n'est écrite.
13. (A4) Avec le commit du lock absent du clone et le snapshot absent, `armadai pack sync` nomme le pack, la version et les 12 premiers caractères du commit, dit de lancer `armadai pack update`, et n'affiche pas `not a valid object name`.

Essai réel avec Dimitri : `armadai link` d'un projet réel à variables (A9), puis `armadai grant` avec une heure `HH:MM` (A2), puis `flow status` et `journal show` (affichage des heures).

## 6. Risques

- Treize critères : c'est au-dessus de la limite. Le lot se coupe naturellement en deux : sécurité et dépendances (A1, A2, A5, A7, A8, A9) et robustesse (A3, A4, A6). À décider au plan si le travail s'avère trop gros.
- A2 est le plus gros : `jiff` est un paquet nouveau au lock (validé par Dimitri, 2026-11-20 ; ses dépendances propres sont à lister au plan), et `grant` combine heure locale, heure d'été et fichier d'état persistant ; une régression se verrait à l'essai réel. Mutations : changer le fuseau, ou la bascule d'heure, doit casser le test.
- A3 touche 17 appelants de `find_project` : un projet situé sous un `.git` cassé légitime (dépôt en cours de réparation) cessera de se trouver depuis un sous-dossier sans `.armadai` propre. C'est voulu ; à annoncer dans les notes de version.
- A4 : un commit déjà emporté par un `gc` ne revient pas ; le message clair le dit sans le réparer. Les références s'accumulent, une par commit verrouillé.
- A5 : un projet qui compte sur un lien sortant (agents partagés entre dépôts) sera refusé à la prochaine `link` ; à annoncer dans les notes de version.
- A8 : l'URL à fragment change de nom de dossier de cache : une nouvelle synchronisation, l'ancien dossier reste ; l'enregistrement du lock d'un projet existant garde l'URL en clair jusqu'au prochain `pack update`.
- A9 : faux positifs sur les fichiers qui documentent la syntaxe ; l'échappement `\{{` est le remède, dit dans la ligne.
- Un test qui mêle un faux `git` sur `PATH` et l'environnement partagé prend `env_lock()` ; ne jamais en prendre deux gardes sur un fil.

## Questions ouvertes

Aucune question n'est ouverte pour Dimitri : les sept choix sont tranchés (2026-11-20, voir l'intention). Reste à mesurer par le plan, avant d'écrire :
- la documentation officielle de Claude Code sur `Edit(//**/.armadai/state/grants.yaml)` (A3) : si elle ne confirme pas, le plan le dit à Dimitri avant de continuer ;
- la forme RFC 3339 écrite et relue par `jiff`, le fuseau local sans `TZ`, les fonctionnalités minimales de `jiff` et ses dépendances propres au lock (A2) ;
- que `tempfile 3.27.0` accepte `rustix` 1.1.6 ou plus (A1) ;
- si l'installation par copie est couverte par `check_entry` (A4) ;
- le texte exact des lignes nouvelles de sortie (message de A4, refus de A5 et de A7, ligne de A9, règle de A3), proposé par le plan et validé par Dimitri.
