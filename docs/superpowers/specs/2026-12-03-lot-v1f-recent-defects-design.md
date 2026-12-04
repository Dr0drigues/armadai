# Lot v1-f : les neuf défauts ouverts pendant v1-a à v1-d

## 1. Intention

Pendant les lots v1-a à v1-d, dix défauts ont été mesurés et laissés en issue : #583, #591, #594, #595, #596, #599, #600, #601, #603, #604. Le 2026-12-03 (18:10), Dimitri a répondu « Défauts d'abord (Recommandé) » : le lot v1-f les traite avant le cadrage de v1-e, sous le mandat du 2026-12-02 (fusion en squash sur CI verte après revue et essai ; les textes visibles, les releases et les choix de design restent à Dimitri). Le lot a été mis en pause puis repris le 2026-12-04. Mesure sur `9705f50` (lecture du code, rien exécuté) : les dix défauts existent encore, #594 en partie seulement.

Réponses de Dimitri (2026-12-04) : #599 « Ignorer + .gitignore (Recommandé) » ; #596 « Hors v1-f » (le lot garde donc neuf issues, #596 reste ouverte) ; #603 « Tag de la version (Recommandé) ».

## 2. Objectifs, non-objectifs, anti-objectifs

Objectifs :
1. Sécurité : #599 (manifeste venu du dépôt), #591 (jeton dans `.git/config`), #600 (noms d'entrées des sources git).
2. Défauts : #601 (panique possible), #595 (mauvaise cause affichée), #594 (échappement hors du chemin de sync), #583 (variable laissée littérale), #604 (`herdr watch`).
3. #603 : ligne de schéma `yaml-language-server` dans les fichiers créés.
Non-objectifs : #596 (Windows, hors v1-f sur décision de Dimitri, reste ouverte) ; #607 (post-v1) ; le cadrage de v1-e ; tout changement de format du manifeste (reste `version: 1`) ; `frozen/armadai-audit`.

Anti-objectifs : une PR qui mélange sécurité et portabilité ; un correctif de #591 qui casse `fetch` sur un cache existant ; un message nouveau non validé par Dimitri ; un test jamais vu rouge.

## 3. Contraintes

- Barrière complète par PR (fmt, clippy `-D warnings`, `cargo test --no-fail-fast`, builds `armadai-core` et `armadai-model`) ; mutation de chaque test ajouté, rejouée par un tiers ; tests d'environnement sous `IsolatedConfigDir`, `env_lock()` non réentrant, 5 passes minimum.
- Règles `armadai-rules` qui pèsent : URL toujours masquées (`redact_url`/`mask_url_secrets`), `--` devant git, manifeste en `version: 1` (champs optionnels seulement), pas de réseau réel en test (faux registre local), un outil tiers (herdr) se simule par un faux exécutable, essai par script `essai.sh`, essai Herdr dans la Herdr.app de Dimitri avec éléments `essai-*`.
- Tout texte nouveau visible (#595, #599, #594, #583, #603) est validé par Dimitri mot pour mot, au plan.
- Un CHANGELOG pour tout changement visible ; issues fermées à la fusion ; un worktree par PR, supprimé après fusion.

## 4. Conception

### 4.1 Mesure de chaque issue (base `9705f50`, lecture seule)

| # | Classe | État | Preuve |
|---|---|---|---|
| 599 | sécurité | présent | `crates/armadai/src/linker/manifest.rs:678-685` (`read` sans contrôle d'origine) ; `ensure_gitignore` 692-736 n'ajoute que `state/` et `vars.local.yaml` à un `.gitignore` existant (ligne 706) ; aucun `ls-files` ; `cli/unlink.rs:213-239` : un manifeste livré est cru tant que ses chemins restent sous la racine de confiance (le correctif #367). |
| 591 | sécurité | présent | `starters_registry/mod.rs:97-106` et `skills_registry/sync.rs:114` : `git clone -- url dest` pose l'URL brute en `remote.origin.url` ; aucun `set-url` ; `fetch` aux lignes 57 et 138 de `mod.rs` réutilise ce remote. |
| 600 | sécurité (priorité faible) | présent | `archive_entry_is_safe` (`starters_registry/mod.rs:184`) et la garde d'`extract_archive` (356-374) ne couvrent que les archives ; le clone git (97-106) n'a aucun contrôle. Divergence `starters/` / `packs/` non expliquée : `pack/cache.rs`, `ensure_snapshot_in` (~132) et `copy_tree` (~228) non lus jusqu'au bout. |
| 601 | défaut | présent | `pack/status.rs:141` et `pack/effective.rs:73` : `&id[..id.len().min(12)]` (octets) ; copie de test `tests/pack_cmd.rs:155` ; appelants `status.rs` 146, 147, 258, `pack/mod.rs` 444, 474, 817, `cli/pack.rs` 644, 770-778, `effective.rs:279`. Origine 54db202 (#539). |
| 595 | défaut | présent | `cli/link.rs:564-569` : une seule branche `else` pour l'entrée refusée et pour le digest modifié, texte « stale file left in place: edited since link wrote it » ; figé par `tests/pack_link.rs:390`. `cli/unlink.rs:214-224` distingue déjà la cause (`diagnose_trust_failure`). |
| 594 | défaut | partiel | Couverts : `pack/effective.rs`, `pack/lock.rs` (`pinned_refusal`), `cli/pack.rs`. Restent bruts : `pack/copy.rs` (0 `printable`), `cli/models.rs` (0), `cli/skills.rs` 137, 381, 383. Non vérifiés site par site : `locked_reason` (`cli/link.rs`), `Diagnostic::render`, `pack/vars.rs`, avertissements de `migrate`, erreurs d'E/S nommant un fichier de pack (liste des commentaires de l'issue). |
| 583 | défaut | présent | `armadai-model/src/pack_vars.rs:277-282` : `unrendered` vide dès que `scope(path)` est Some ; `files_names` (285-310) ne compte que corps, `vars:` et `native` ; `cli/link.rs:1012-1030` `report_unrendered` ignore agents, templates, commandes et `project.yaml`. |
| 604 | défaut | présent | `cli/herdr.rs:133-135` : `pane.split` sans `--pane` ; `open_team` (235-262) le passe déjà ; `herdr.rs:13-14` `terminal_id()` lit `HC_TERMINAL_ID` ; wiki `docs/wiki/herdr.md:49` « to the right of the active pane ». |
| 603 | portabilité d'éditeur | présent | aucune écriture de `yaml-language-server` dans `crates/` ; `cli/init.rs:226` écrit `schema_version: 1\n` seul ; `migrate/` idem ; étape manuelle `docs/wiki/getting-started.md:168`. |
| 596 | portabilité, HORS LOT (décision du 2026-12-04, mesure gardée pour mémoire) | présent | `ci.yml` : tous les jobs sur `ubuntu-latest`, `release.yml:66-68` publie un binaire `windows-latest` ; ~66 fichiers à code Unix-only (sources et tests), ~15 à 25 à toucher ; faux `git`/`hc`/`herdr-app` en script `sh` dans plusieurs tests ; sonde de l'issue : `--bin armadai` et `tests/pack_cmd.rs` ne compilent pas, 5 échecs `link_manifest`, 4 `starters_dir_edit`, `pack_link` attend des `/`. Cause de non-compilation non établie : il faut un run Windows. |

Aucune issue n'est caduque : aucune fermeture sans correctif n'est proposée, sauf #594 qui se réduit aux sites restants.

### 4.2 Ce que le lot change

- `armadai` (`linker/`, `cli/unlink.rs`, `cli/link.rs`) : #599, #595.
- `armadai` (`starters_registry/`, `skills_registry/`, `pack/`) : #591, #600, #601, #594.
- `armadai-model` (`pack_vars.rs`) et `cli/link.rs` : #583.
- `cli/herdr.rs` : #604. `cli/init.rs`, `migrate/`, `cli/new*.rs`, writer canonique : #603.

Pistes (hypothèses, à mesurer au plan) :
- #591 : après le clone, `git remote set-url origin <URL masquée>` et `fetch` avec l'URL explicite ; un cache existant se nettoie au prochain `sync`.
- #600 : même contrôle de noms que les archives sur l'arbre cloné ; expliquer l'écart `packs/`.
- #601 : couper sur une frontière de caractère, une seule fonction partagée (supprimer les trois copies).
- #594 : un `printable` par site avec un test chacun.
- #604 : `--pane` retrouvé comme dans `open_team` ; wiki mis à jour.

Documentation officielle à lire avant le plan (par l'agent general-purpose ; la citation s'écrit une fois dans le plan) :
- #603 : ce que `yaml-language-server` accepte (ligne `# yaml-language-server: $schema=` dans un YAML ; dans un frontmatter Markdown ; URL `master` ou tag du binaire).
- #604 : `pane.split --pane` de Herdr et le comportement du panneau focalisé.

### 4.3 Découpage en PR (proposé)

- PR1 sécurité : #599, #591, #600.
- PR2 défauts : #601, #595, #594, #583, #604.
- PR3 #603 (touche des fichiers créés, formats, doc).

PR empilées avec `rebase --onto master` après chaque squash.

## 5. Critères d'acceptation

1. #599 : dans un dépôt dont `.armadai/link-manifest.yaml` est suivi par git, `link` et `unlink` ignorent ce manifeste (comportement d'un projet sans manifeste : `unlink` ne supprime rien sur sa foi), le signalent, et le code retour reste celui du cas sans manifeste ; le texte du signalement est validé au plan.
2. #599 : après `link`, un `.armadai/.gitignore` déjà existant contient la ligne `link-manifest.yaml` (une seule fois, même après un second `link`) ; un manifeste non suivi par git reste utilisé comme avant.
2. #591 : après `pack sync` d'une source dont l'URL porte un jeton en identifiants, requête ou fragment, `grep` du jeton dans `registry/starters/<clé>/.git/config` ne rend aucune ligne, et un second `pack sync` réussit.
3. #600 : une source git contenant un fichier au nom à caractère de contrôle est refusée par `pack sync` avec un message qui nomme l'entrée échappée, comme la même arborescence en archive ; rien n'est copié dans `registry/starters/`.
4. #601 : `pack status` et `pack sync` sur un `pack.lock` dont l'identifiant porte un caractère multi-octet à la frontière du 12e octet rendent une erreur ou un affichage, code retour sans panique ; une seule fonction de coupe subsiste (`grep` des copies sans ligne).
5. #595 : `link` sur une entrée de manifeste refusée hors de sa racine n'affiche plus « edited since link wrote it » ; il affiche la vraie cause ; un fichier réellement modifié affiche toujours « edited ».
6. #594 : `armadai skills show` / `skills info`, `models sync`, `pack update` d'un pack copié, `link` (`locked_reason`) et `validate` n'impriment aucun ESC ni U+202E bruts pour une valeur venue d'une source ; un test par site.
7. #583 : `link` sur un projet à variables signale une `{{var.x}}` restée dans le frontmatter d'un agent, d'un template, d'une commande, d'un `SKILL.md` ou dans `project.yaml` hors `native`, et ne signale rien pour un projet sans variables.
8. #604 : `herdr watch` lancé depuis un terminal d'un espace sans focus ouvre le panneau dans l'espace de ce terminal (essai réel Herdr.app, éléments `essai-*`) ; le wiki ne dit plus « active pane ».
9. #603 : `armadai init` et `armadai migrate` écrivent en tête de `.armadai/project.yaml` la ligne `# yaml-language-server: $schema=<URL>`, dont l'URL pointe sur le tag de la version du binaire ; une réécriture par le writer canonique la garde.
10. #603 : `armadai new agent|flow|automation|skill` écrit la ligne là où l'extension YAML l'accepte (frontmatter Markdown : voir questions ouvertes) ; le wiki `getting-started.md` ne la décrit plus comme étape manuelle.
11. Barrière complète sur chaque PR.

## 6. Risques

- #603 : un tag de version qui n'existe pas encore (build de développement) donne une URL morte ; à traiter au plan.
- #591 : `set-url` après clone casse `fetch` si l'URL masquée est utilisée ; test par `fetch` après masquage.
- #599 : ignorer un manifeste suivi peut laisser des fichiers générés à la main sans `unlink` ; comportement choisi par Dimitri.
- #594 : une liste de sites par commentaires d'issue : un site oublié (classe de défaut récurrente) ; un `grep` des `{...}` de messages en revue.
- #604 et #603 dépendent de documentation externe non encore lue.

## Questions ouvertes

- #603 : la ligne va-t-elle dans le frontmatter Markdown des fichiers de `new` ? À trancher au plan après lecture de la doc de yaml-language-server ; même moment pour le tag inexistant d'un build de développement.
- Textes de #595, #599, #583, #594 : à valider au plan.
- Pourquoi le fichier à nom piégé n'apparaît pas dans `registry/packs/` (#600) : à expliquer au plan.
