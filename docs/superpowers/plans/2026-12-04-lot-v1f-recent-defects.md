# Plan du lot v1-f : les neuf défauts récents

Spec : `docs/superpowers/specs/2026-12-03-lot-v1f-recent-defects-design.md` (commit 3f8d64d). Cadre : rendu par `framer` le 2026-12-04, avec les réponses de Dimitri du même jour. Branche de travail `fix/v1f-recent-defects`, trois PR rebasées sur `master` avant ouverture (la CI ne tourne que vers `master`).

Base des mesures : la tête du worktree au 2026-12-04 (`9705f50` + la spec). Toutes les lignes citées ont été lues dans le code (par moi ou par l'agent `Explore`, lecture seule). Rien n'a été exécuté : chaque « mesure à faire » ci-dessous est la première étape de sa tâche.

## 0. Décisions déjà prises (rappel, source : cadre)

- #599 : ignorer un manifeste suivi par git, ajouter `link-manifest.yaml` au `.gitignore`, une ligne d'avertissement sur stderr (ni ligne du rapport, ni code).
- #596 : hors du lot (l'issue reste ouverte).
- #603 : URL sur le tag de la version du binaire, sur `master` pour un build de développement ; dans une frontmatter Markdown seulement si la doc de yaml-language-server l'accepte (elle ne l'accepte pas, voir section 2).
- #591 : le prochain `pack sync` réécrit l'URL d'un cache existant, sans reclone.
- Règles (a) CHANGELOG pour tout changement visible et (b) « une valeur inerte se vérifie contre tous ses lecteurs » : enregistrées dans `armadai-rules` le 2026-12-04.
- Plan relu par Dimitri le 2026-12-04 : les neuf questions sont tranchées (section « Décisions » en fin de plan) ; les textes de la section 6 sont validés ; les tâches T2, T12 et T13 sont fixées en conséquence.
- État au 2026-12-04, tête `7040269` de `fix/v1f-recent-defects` : PR 1 construite (T1 : `85b2590`, `ced568f`, `f882a7e`, `a66c36b` ; T2 : `f887c04`, `735ae59`, `67606f6` ; T3 : `c08579f`, `7017096`, `d3a32f2`, `7040269`), relue par `guardian` tâche par tâche, puis rejetée par `reviewer` parce que le plan ne décrivait plus le code ; le plan est remis à jour sur le code (T1, section 3.1, diagramme 4.1, section 6) et sur les décisions 10 à 12. PR 2 (T4 à T11) et PR 3 (T12, T13) non commencées.

## 1. Contraintes globales (toutes les tâches)

- Barrière par PR, code retour lu : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`. `CARGO_TARGET_DIR` privé au worktree.
- `crates/armadai` est binaire seul : `--bin armadai` ou `--test <nom>`, jamais `--lib`.
- Chaque test ajouté ou changé : mutation nommée dans la tâche, rouge vu, restauration par `touch` (jamais `cp -p`), rejouée par `guardian`. Après une mutation, `cargo build` avant tout essai au binaire.
- Tests d'environnement sous `IsolatedConfigDir` / `env_lock()` (non réentrant), 5 passes pour tout test qui touche l'environnement ou la concurrence.
- Pas de réseau : une source git est un dépôt local (`file://`), injecté comme dans `pack/cache.rs` (tests) ; Herdr est un faux `herdr-app` (`tests/herdr_cli.rs:33-50`).
- `{source}` jamais brut : `redact_url` puis `printable` ; `--` devant tout argument de `git` venu de l'utilisateur.
- Assertions par lignes entières ; pour un échappement, présence de la forme `\u{1b}` / `\u{202e}` ET absence de l'octet brut.
- `armadai-model` reste pur (aucune dépendance nouvelle ; la tâche T6 y déplace du code std seul).
- Aucun paquet nouveau au lock.
- Textes nouveaux : ceux de la section 6, mot pour mot (validés le 2026-12-04, section « Décisions »). Les golden se mettent à jour ensuite, relus ligne à ligne.
- CHANGELOG `Unreleased` : chaque tâche à effet visible ajoute son entrée (texte en section 6), sous `Security`, `Changed` ou `Fixed`.
- Commits : Conventional Commits, un type par sujet, en anglais, sans `Co-Authored-By`. Pas de commit par `lead` pendant qu'un spécialiste construit dans le worktree.

## 2. Extraits de la documentation officielle

Lus le 2026-12-04 par l'agent `general-purpose` (`gh api`, contenu brut). Les agents suivants s'y tiennent et ne relisent la page que pour un passage absent ici.

### 2.1 yaml-language-server / vscode-yaml (#603)

Source : https://github.com/redhat-developer/yaml-language-server/blob/main/README.md (même texte dans https://github.com/redhat-developer/vscode-yaml/blob/main/README.md).

> Schemas can be associated with YAML files using a modeline, an inline `$schema` property, or the `yaml.schemas` setting.

> ### Using a modeline
> Specify a schema for a YAML file by adding a modeline comment at the top of the file:
> ```yaml
> # yaml-language-server: $schema=<schema-url-or-path>
> ```

> Relative paths in modelines are resolved from the YAML file's location, not the workspace root.

Placement (lecture du code, pas une phrase de la doc) : `src/languageservice/services/modelineUtil.ts` cherche la modeline parmi les commentaires d'en-tête de chaque document YAML (`doc.documentHeaderComments.find(...)`, motif `/^#\s+(?:yaml-language-server\s*:|\$schema:)/`). En tête de fichier : conforme.

Frontmatter Markdown : aucune prise en charge. Aucun des deux README ne mentionne frontmatter ni Markdown. Issue vscode-yaml #207 « Support YAML front matter in Markdown files », ouverte depuis 2019 ; mainteneur gorkem, 2020-10-17 (https://github.com/redhat-developer/vscode-yaml/issues/207#issuecomment-711053212) :

> I think this should be implemented on the markdown extension to [request forward ](https://code.visualstudio.com/api/language-extensions/embedded-languages#request-forwarding)front-matter language requests to vscode-yaml.

datho7561, 2026-03-19 (https://github.com/redhat-developer/vscode-yaml/issues/207#issuecomment-4092056742) :

> @ocmrz I think in an ideal world, the Markdown/Jekyll/Hugo/whatever extension would make calls to this extension instead of us implementing this.

yaml-language-server #710, gorkem (https://github.com/redhat-developer/yaml-language-server/issues/710#issuecomment-1126954668) :

> In this case, [yaml is embedded](https://code.visualstudio.com/api/language-extensions/embedded-languages) to markdown. It is best that the language server/service handling the markdown should forward the requests to yaml-language-server.

Conséquence, par la réponse Q1 de Dimitri (« Selon la doc ») : aucune ligne dans les fichiers Markdown (agents, skills, commandes). Les fichiers YAML que `new` crée (`flows/*.yaml`, `automations/*.yaml`) reçoivent la ligne de leur schéma (décision 5).

URL distante : le paramètre est `<schema-url-or-path>` ; le README n'a pas de phrase sur `https` ou `raw.githubusercontent.com` en particulier. Le wiki (`docs/wiki/getting-started.md:168`) utilise déjà une URL `raw.githubusercontent.com`.

### 2.2 Herdr.app, `pane.split` et `HC_TERMINAL_ID` (#604)

Source : https://github.com/herdrdev/herdr-app/blob/HEAD/docs/commands.md (HEAD 5878172, 2026-12-03).

> Actions use the current selection unless you give an explicit target.

> ## `pane.split`
> Split a pane (default: the focused one) "right" or "down" with a new terminal, or with a mod (`mod`, its `props`) beside it.

Arguments : `direction` (requis), `pane`, `argv`, `mod`, `props`.

Source : https://github.com/herdrdev/herdr-app/blob/HEAD/src/SKILL.md

> `herdr-app do pane.split --direction right --pane p12`

> Use IDs from `ls` rather than guessing or acting on the wrong focused pane.

> Your terminal address is `$HC_TERMINAL_ID`; it is not a pane ID.

Source : https://github.com/herdrdev/herdr-core/blob/HEAD/crates/herdr-core/src/SKILL.md

> `$HC_TERMINAL_ID` is your address. Terminals you start are your children.

Conséquence : sans `--pane`, `pane.split` coupe le panneau focalisé (ce que #604 a mesuré) ; `HC_TERMINAL_ID` n'est pas un id de panneau, il faut le traduire par `herdr-app ls`, comme `open_team` le fait déjà (`cli/herdr.rs:235-247`).

Non vérifié : le comportement de `herdr-app` n'a pas été rejoué localement ; l'essai réel (validator) le mesure.

## 3. Ce que le plan a vérifié de ce que la spec laissait ouvert

### 3.1 #599 : les lecteurs du manifeste (règle (b))

Un seul lecteur du fichier : `fn read` (`linker/manifest.rs`). Ce que le code de la PR 1 (tête `7040269`) contrôle, lecture du code :

```mermaid
flowchart LR
  F[".armadai/link-manifest.yaml"] -->|read| LT["lookup_target"]
  TG["tracked_by_git (git -C canonicalize(.armadai) ls-files --error-unmatch)"] -->|vrai : Lookup::Fallback| LT
  TG -->|vrai : Ok sans écrire| W1["write_target / append_entries / remove_target"]
  TG -->|vrai : Err| EW["ensure_writable"]
  EW --> WIP["write_installed_pack"]
  EW -->|avant la première écriture| INIT["cli/init.rs init_project_from_pack"]
  EW -->|avant la première écriture| UPD["pack/copy.rs update_in"]
  LT -->|previous, remove_stale| LINK["cli/link.rs prepare"]
  LT -->|entrées, created_dirs, patched| UNLINK["cli/unlink.rs execute"]
  LT -->|previous_digests, created_dirs| WF["manifest::write_files"]
  TG -->|vrai : une ligne stderr| WARN["warn_if_tracked (link, unlink)"]
  classDef guard fill:#fde2e2,stroke:#b00
  class TG guard
```

Le contrôle « suivi par git » se place dans `lookup_target` et dans les quatre écrivains, pas dans `read`.
- `lookup_target` porte toutes les décisions de `link` et `unlink` qui suppriment ou écrasent : `remove_stale`, `unlink_from_manifest`, et `write_files` (un `previous_digests` forgé ferait écraser un fichier de l'utilisateur, `left_in_place`). L'ignorer là couvre la décision de Dimitri.
- `read` ne change pas : placer le contrôle dans `read` ferait repartir `write_installed_pack` d'un manifeste vide et effacerait la section `packs:` (le seul registre d'un pack installé par copie). Le reste du sujet : suite hors lot, suivie à part (décision 6).
- Un manifeste suivi n'est jamais écrit (décision de Dimitri, 2026-12-04, « link n'écrit plus ») : il reste identique à HEAD, le `git rm` conseillé réussit, et aucune cible forgée n'est recopiée dans un fichier que le retrait du suivi rendrait digne de confiance. Les quatre écrivains (tous dans `manifest.rs`, règle (b)) : `write_target` (`link`), `append_entries` (`link --agents`), `remove_target` (`unlink`) rendent `Ok` sans écrire ; `write_installed_pack` (appelée par `record_origin` d'`init --pack` et par `update_in`, `pack update` d'un pack copié ; `pack add` ne l'appelle pas) appelle `ensure_writable`, qui rend l'erreur « the link manifest is tracked by git and is not written » (section 6), pour qu'un pack ne perde pas son origine sans bruit.
- Pour que ce refus n'arrive pas après des écritures, `init_project_from_pack` (`cli/init.rs`, première instruction, avant `ensure_no_project`) et `copy::update_in` (`pack/copy.rs`, après le retour « à jour », avant `refuse_invalid` et `Undo::new`) appellent `ensure_writable` avant leur première écriture (ce que l'utilisateur en lit : décision 10).
- `tracked_by_git` pose la question à git sur l'emplacement réel du manifeste : `git -C <canonicalize(root/.armadai)> ls-files --error-unmatch -- link-manifest.yaml`. Un `.armadai` lien vers un dossier du même dépôt ou d'un autre dépôt est donc suivi si ce dépôt-là le suit ; un lien qui ne mène nulle part, git absent ou hors dépôt rendent faux.
- Tant qu'il est suivi, `link` ne retire plus ses fichiers périmés et `unlink` passe par la garde par contenu (#342), qui le dit déjà.

### 3.2 #591 : où le secret se trouve

- `starters_registry::GitFetcher::fetch` (`starters_registry/mod.rs:54-109`) : `git clone -- <url>` pose l'URL brute en `remote.origin.url` ; `fetch` (57) et `complete_clone` (138-145) réutilisent `origin`.
- `skills_registry/sync.rs` n'est pas touché : il clone `https://github.com/{owner}/{repo}.git` reconstruit à partir de `owner`/`repo` (ligne 80), tous deux limités à `[A-Za-z0-9._-]` par `check_source` (53-74). Aucun secret ne peut y entrer. La spec (4.1) le citait à tort.
- Hors `.git/config`, à mesurer en étape 1 de T2 : `git clone` écrit `clone: from <url>` dans les reflogs (`.git/logs/`), et `git fetch` écrit l'URL dans `.git/FETCH_HEAD`. Git retire les identifiants (`user:pass@`) de ces textes mais pas, à ma connaissance, la requête ni le fragment. Le critère 2 de la spec ne regarde que `.git/config` ; le plan le durcit : aucun fichier du cache ne contient le jeton.

### 3.3 #600 : la divergence `starters/` / `packs/`

Explication par lecture (à confirmer par le test de T3) : pour une source git, `pack sync` ne construit aucun instantané. `sync_source_with` (`pack/cache.rs:317-331`) ne fige les instantanés que pour une source archive ; l'instantané git (`ensure_snapshot_in`, 179-191 : `git archive <commit>:<path>` puis `extract_archive`) n'est construit qu'à la demande (`pack add`, `pack update`, `link`). Le fichier piégé n'apparaît donc pas dans `registry/packs/` après un `pack sync` parce qu'il n'y a pas encore d'instantané du tout. S'il était dans le dossier du pack, il y entrerait plus tard par `git archive`, qui passe par `extract_archive`.

Point de la spec à corriger : `archive_entry_is_safe` (`starters_registry/mod.rs:184-202`) ne refuse ni caractère de contrôle ni saut de ligne ; il refuse seulement `/` en tête, `..`, `\` et un préfixe de lecteur. L'issue dit qu'une archive au nom piégé est refusée ; le code lu ne montre pas où. Étape 1 de T3 : rejouer l'archive et nommer la fonction qui refuse (ou constater qu'aucune ne refuse).

### 3.4 #601 : quatre copies, pas trois

`.min(12)` : `pack/status.rs:141` (`pub fn id12`), `pack/effective.rs:73` (privée), `cli/link.rs:906` (dans `locked_reason`, absente de la spec), et l'oracle de test `tests/pack_cmd.rs:155-157` (`&c[..12]`, sur des commits hexadécimaux). Même classe ailleurs : `cli/skills.rs:253` `format!("{}...", &desc[..47])` coupe une description de skill à 47 octets (panique possible sur un caractère multi-octet ; à reproduire en étape 1 de T4).

### 3.5 #594 : les sites restants

Relevé `Explore` du 2026-12-04 : `pack/copy.rs`, `cli/models.rs`, `pack/vars.rs` n'appellent jamais `printable` ; `cli/skills.rs` une fois (277). La liste site par site est dans T6, T7 et T8. Les avertissements de `migrate` pour un pack hérité ne sont pas relevés ligne à ligne : étape 1 de T6.

### 3.6 #583 : les lecteurs de `files_names` et `uses_vars` (règle (b))

- `files_names` est lu par `pack/effective.rs:420` (projet simple : aucun nom, pas de rendu) et `:543` (les noms trouvés sont résolus puis rendus ; ceux sans valeur deviennent `missing_vars`).
- `missing_vars` produit la ligne « set by none of … : replaced by an empty value » (`cli/link.rs:952`).
- `uses_vars` = `rendered || vars.yaml existe` (`effective.rs:597`) et seul déclencheur de `report_unrendered` (`link.rs:949`).

Conséquence : ajouter les noms des frontmatters à `files_names`, comme l'issue le suggère, ferait dire « replaced by an empty value » pour une variable qu'aucun rendu ne remplace (elle reste littérale). Le plan ne touche ni `files_names` ni `uses_vars` : il étend `unrendered` aux parties non rendues des fichiers rendus. Un projet dont la seule variable est dans une frontmatter et qui n'a pas de `vars.yaml` n'est pas « un projet à variables » au sens de #547 et ne reçoit pas de ligne, comme aujourd'hui pour un flow.

### 3.7 #603 : les écrivains de `project.yaml`

Création : `cli/init.rs:226` (`init`), `cli/native_pack.rs:209` et `:452` (`DEFAULT_PROJECT`, `init --pack`), `cli/new_wizard.rs:186, 211` (menu guidé), `migrate/write.rs:169` via `armadai_model::write_project` (`write.rs:116-135`). Réécriture : `pack/copy.rs:402-426` (`merged`, writer canonique, perd les commentaires) ; `pack/mod.rs:641` (`write_project_yaml`, réécriture textuelle de `pack add`, garde les commentaires). Version : `crates/armadai/Cargo.toml` = `1.0.0-rc.16` ; `armadai-model` = `0.1.0` : la version vient du crate binaire. Tags : `v1.0.0-rc.1` … `v1.0.0-rc.16` ; `release.yml` part d'un tag `v*.*.*`. Schémas : `schemas/v1/{agent,automation,command,flow,project,skill,template}.schema.json`.

## 4. Choix d'architecture (les miens)

### 4.1 #591 : comment donner la vraie URL à `fetch` sans l'écrire

| Option | Principe | Coût |
|---|---|---|
| A (recommandée) | `remote.origin.url` = `redact_url(url)` ; chaque `fetch` du cache reçoit `url.<vraie URL>.insteadOf=<URL masquée>` par l'environnement (`GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0`, `GIT_CONFIG_VALUE_0`). | Diff petit, sémantique de `fetch` inchangée (refspecs d'`origin`, `FETCH_HEAD`, `--prune-tags`). Le secret sort de `.git/config` et de l'argv de `git` lui-même (suite hors lot, suivie à part). Exige git ≥ 2.31 (accepté, décision 7). |
| B | `fetch -- <vraie URL> <refspecs>` explicites, `origin` masqué. | Pas de version minimale, mais il faut reconstruire les refspecs et le choix de `FETCH_HEAD` (`reset --hard FETCH_HEAD` prend sa première ligne) : risque de régression de `fetch` sur un cache existant (anti-objectif de la spec). |
| C | `-c url.….insteadOf=…` en argument. | Rejeté : la clé `-c` est coupée au premier `=`, et une URL à requête (`?token=x`) en contient un. |

```mermaid
sequenceDiagram
  participant S as pack sync (sync_source_with)
  participant G as GitFetcher::fetch
  participant Git as git
  participant C as cache registry/starters/<clé>
  alt cache absent
    G->>Git: clone --depth 1 --no-checkout -q -- <URL masquée> <tmp>  [env insteadOf: masquée -> vraie]
    Note over G,Git: origin vaut l'URL masquée dès le clone, aucun set-url
    G->>Git: -C tmp ls-tree -r -z --name-only HEAD (check_tree, T3)
    G->>Git: -C tmp reset --hard -q HEAD puis renommage tmp -> C (origine vide : ni contrôle ni reset)
  else cache présent
    G->>Git: -C C remote set-url -- origin <URL masquée> (mask_remote : réécrit un cache ancien)
    G->>Git: -C C fetch --force -q  [env insteadOf: masquée -> vraie]
    G->>Git: -C C ls-tree -r -z --name-only FETCH_HEAD (check_tree, T3)
    G->>Git: -C C reset --hard -q FETCH_HEAD
  end
  G->>C: scrub_cache : supprime .git/FETCH_HEAD et .git/logs/ (succès ou erreur)
  S->>Git: complete_clone: -C C fetch --unshallow/--prune --prune-tags [env insteadOf], puis scrub_cache
```

### 4.2 #594 : où vit `printable`

`Diagnostic::render` est dans `armadai-model`, qui ne dépend d'aucun crate du workspace ; `printable` est dans `armadai-core`, qui dépend d'`armadai-model` (`crates/armadai-core/Cargo.toml:13`). Choix : déplacer `unsafe_for_terminal`, `escape_where`, `printable`, `printable_text` (std seul) dans `armadai-model` (module `text`), `armadai_core::starter` les réexporte (`pub use armadai_model::text::{printable, printable_text};`) : les 95 appelants ne changent pas. Rejeté : échapper chez chaque appelant de `render` (un site oublié est la classe de défaut récurrente) ou copier la fonction.

### 4.3 #601 : une seule coupe

`pack::status::id12` reste la seule fonction, coupée sur 12 caractères (`char_indices().nth(12)`), et retire `sha256:` ou `sha256-` (sur-ensemble de la copie d'`effective.rs`, qui ne retirait que `sha256-`, et de `locked_reason`). L'oracle `tests/pack_cmd.rs:155` reste (crate binaire seul, le test ne peut pas appeler la fonction) mais n'est appliqué qu'à des commits hexadécimaux. Le contrôle du critère 4 : `rg -n 'min\(12\)|\[\.\.12\]' crates/armadai/src` ne rend aucune ligne.

### 4.4 #603 : où vit la ligne

- `crates/armadai/src/schema_line.rs` (nouveau) : `pub(crate) fn schema_ref(release: Option<&str>, version: &str) -> String` (pur, testé) et `pub(crate) fn project_line() -> String` = `# yaml-language-server: $schema=https://raw.githubusercontent.com/Dr0drigues/armadai/<ref>/schemas/v1/project.schema.json\n`.
- `armadai-model` reste sans version : `write_project` prend l'en-tête en paramètre (`header: &str`, vide pour aucun).
- Le writer canonique (`render_manifest`) ne change pas ; `merged` (`pack/copy.rs`) garde la ligne d'en-tête existante du fichier et la compare hors de cette ligne pour son drapeau `lossy`.

## 5. Les tâches

Ordre et dépendances :

```mermaid
flowchart LR
  subgraph PR1 [PR 1 sécurité]
    T1["T1 adapter #599"]
    T2["T2 schema #591"] --> T3["T3 schema #600"]
  end
  subgraph PR2 [PR 2 défauts]
    T4["T4 cli #601"] --> T7["T7 adapter #594 + #601 link"]
    T5["T5 adapter #595"]
    T6["T6 schema #594 model, migrate"] --> T7
    T6 --> T8["T8 cli #594"]
    T9["T9 schema #583 model"] --> T10["T10 adapter #583 link"]
    T11["T11 cli #604"]
  end
  subgraph PR3 [PR 3]
    T12["T12 cli #603"] --> T13["T13 schema #603 migrate"]
  end
  PR1 --> PR2 --> PR3
```

T1, T2, T5, T9, T11 sont indépendantes entre elles ; deux tâches d'un même fichier ne tournent pas en parallèle dans le worktree (T5, T7 et T10 touchent `cli/link.rs` : en série).

---

### PR 1 : sécurité

#### T1 (adapter-specialist) : un manifeste suivi par git est ignoré par link et unlink (#599)

Critères de la spec : 1, 2 (#599).

Fichiers : `crates/armadai/src/linker/manifest.rs`, `crates/armadai/src/cli/link.rs` (`execute`), `crates/armadai/src/cli/unlink.rs` (`execute`), `crates/armadai/src/cli/init.rs` (`init_project_from_pack`), `crates/armadai/src/pack/copy.rs` (`update_in`), `crates/armadai/tests/link_manifest.rs`, `crates/armadai/tests/init_pack.rs`, `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/link.md` (section du manifeste), `docs/wiki/getting-started.md:152` (commentaire du `.gitignore`), `CHANGELOG.md`.

Interfaces (ce que fait le code de la PR 1, section 3.1) :
- `pub fn tracked_by_git(root: &Path) -> bool` : `git -C <std::fs::canonicalize(root/.armadai)> ls-files --error-unmatch -- link-manifest.yaml`, sorties ignorées, stdin fermé ; vrai seulement sur code 0 ; `GIT_DIR`, `GIT_WORK_TREE` et `GIT_INDEX_FILE` sont retirés de l'environnement de l'enfant (via `tracked_by_git_in(root, extra_env)`, que le test `tracked_by_git_ignores_git_dir_of_the_environment` appelle sans toucher l'environnement du processus ; mutation : retirer les `env_remove` → rouge). La question est posée sur l'emplacement réel du manifeste : derrière un `.armadai` lien, c'est le dépôt où mène le lien qui répond (vrai s'il suit le manifeste, même hors du dépôt du projet). `.armadai` lien qui ne mène nulle part (échec de `canonicalize`), git absent, hors dépôt : faux.
- `lookup_target` rend `Lookup::Fallback` quand `tracked_by_git(root)`. `read` et `installed_packs` ne changent pas.
- `write_target`, `append_entries`, `remove_target` : quand `tracked_by_git(root)`, rendent `Ok(())` sans écrire (le manifeste reste tel que HEAD l'a).
- `pub fn ensure_writable(root: &Path) -> std::io::Result<()>` : `Err(io::Error::other("the link manifest is tracked by git and is not written"))` quand `tracked_by_git(root)`, `Ok` sinon. `write_installed_pack` l'appelle en premier (une erreur, pas un saut silencieux : l'origine du pack serait perdue sans bruit).
- Appels anticipés de `ensure_writable`, avant la première écriture, pour que le refus ne laisse rien derrière lui : `init_project_from_pack` (`cli/init.rs`, première instruction, contexte « cannot record the origin of the pack in .armadai/link-manifest.yaml ») et `copy::update_in` (`pack/copy.rs`, après le retour « à jour », avant `refuse_invalid` et `Undo::new`, contexte « cannot record the pack in .armadai/link-manifest.yaml »). `pack add` n'écrit pas le manifeste et n'est pas concerné.
- `pub fn warn_if_tracked(root: &Path)` : imprime une fois la ligne Q1 sur stderr (style `warn`), appelée au début de `link::execute` et de `unlink::execute` (après `find_project`).
- `ensure_gitignore` : la liste ajoutée à un `.gitignore` existant devient `["link-manifest.yaml", "state/", "vars.local.yaml"]` ; un `.gitignore` créé reçoit `link-manifest.yaml\n.migrated/\nstate/\nvars.local.yaml\n`.

Étapes :
- [x] Mesure : dans un dépôt de test, `git add -f .armadai/link-manifest.yaml`, vérifier que `ls-files --error-unmatch` rend 0 ; non suivi : 1 ; hors dépôt : 128.
- [x] Écrire les tests (rouges), puis le code.
- [x] Mettre à jour la doc et le CHANGELOG.
- [x] Reprise après le rejet de `reviewer` (adapter-specialist, `43c6d4a` et `82a9d42`) : CHANGELOG et `link.md` portent la clause de la décision 10, la phrase du wiki sur la section `packs:` est reformulée (décision 12) ; textes exacts en section 6.

Tests (dans `tests/link_manifest.rs`, sous `git init` local) :
- `a_tracked_manifest_is_ignored_by_unlink` : manifeste forgé suivi qui nomme un fichier hors de ce que link a écrit, avec un digest qui correspond ; `unlink` ne le supprime pas, stderr contient la ligne Q1 entière, et la ligne « No link manifest found for target 'claude' » ; code retour égal au cas sans manifeste. Mutation : `lookup_target` sans le contrôle → le fichier est supprimé (rouge).
- `a_tracked_manifest_is_ignored_by_link` : manifeste suivi qui déclare un fichier périmé à digest exact ; `link` ne le retire pas et ne l'annonce pas `removed: no longer produced`. Mutation : idem.
- `a_tracked_manifest_does_not_let_link_overwrite_a_user_file` : `previous_digests` forgé au digest d'un fichier de l'utilisateur ; `link` le laisse en place. Mutation : `write_files` lit le manifeste sans `lookup_target` contrôlé.
- `an_untracked_manifest_is_still_used` : même projet, manifeste non suivi (dans un dépôt git) : comportement d'avant, aucune ligne Q1. Mutation : `tracked_by_git` rend toujours vrai.
- `the_tracked_warning_is_printed_once` : deux cibles, une seule ligne Q1 (compte exact). Mutation : appel dans la boucle des cibles.
- `gitignore_gets_the_manifest_line_once` : `.armadai/.gitignore` existant sans la ligne ; après deux `link`, exactement une ligne `link-manifest.yaml`. Mutation : retirer l'entrée du tableau (rouge), ou retirer le filtre `any` (deux lignes, rouge).
- Le test existant qui lit un manifeste de la version précédente reste vert (format inchangé).

Tests ajoutés après les revues de `guardian` (dans le code à `7040269`) :
- `no_writer_touches_a_tracked_manifest` (unitaire, `manifest.rs`) : manifeste `git add -f` ; ses octets sont inchangés après `write_target`, `append_entries`, `write_installed_pack` (qui rend `Err`) et `remove_target`. Mutation : retirer le contrôle d'un écrivain (rouge par écrivain).
- `link_leaves_a_tracked_manifest_as_head_has_it_and_git_rm_works` (`tests/link_manifest.rs`) : manifeste forgé commité avec une cible `opencode` ; `link --target claude` avertit et laisse le fichier identique à HEAD ; `git rm` réussit ensuite, et `unlink --target opencode` garde le fichier de l'utilisateur. Mutation : `write_target` écrit malgré le suivi.
- Derrière un `.armadai` lien (`tests/link_manifest.rs`) : `a_manifest_tracked_behind_an_armadai_link_inside_the_repo_is_ignored` (lien vers `team/` du même dépôt, `team/link-manifest.yaml` suivi), `a_manifest_tracked_behind_an_armadai_link_out_of_the_repo_is_ignored` (lien vers un dossier voisin, dépôt à lui qui suit le manifeste), `a_tracked_armadai_link_and_a_tracked_manifest_behind_it_are_ignored` (lien et manifeste suivis) : `unlink` garde le fichier et avertit ; `an_untracked_manifest_behind_an_armadai_link_is_still_used` : `unlink` supprime le fichier, sans avertissement. Mutation : interroger `git -C <root>` sur `.armadai/link-manifest.yaml` au lieu de l'emplacement canonique (rouge sur les cas derrière un lien).
- `init_pack_refuses_before_writing_when_the_manifest_is_tracked` (`tests/init_pack.rs`) : avec et sans `--force`, `init --pack --no-link` échoue avec « cannot record the origin of the pack in .armadai/link-manifest.yaml », n'imprime pas « Created .armadai/ » et laisse l'arborescence `.armadai` inchangée. Mutation : retirer l'appel anticipé de `ensure_writable` dans `init_project_from_pack`.
- `update_of_a_copied_pack_refuses_before_writing_when_the_manifest_is_tracked` (`tests/pack_cmd.rs`) : `pack update` d'un pack copié échoue avec « the link manifest is tracked by git and is not written », sans « could not put the record », arborescence inchangée. Mutation : retirer l'appel anticipé de `ensure_writable` dans `update_in`.

Commits : `fix(link): ignore a link manifest tracked by git (#599)`, `fix(link): ask git about the real place of the manifest, advise git rm (#599)`, `fix(link): never write a link manifest that git tracks (#599)`, `fix(packs): refuse before the first write when the link manifest is tracked (#599)`.

#### T2 (schema-specialist) : le cache git ne garde plus le secret de l'URL (#591)

Critère : 2 (#591), durci : aucun fichier du cache ne contient le jeton.

Fichiers : `crates/armadai/src/starters_registry/mod.rs` (`GitFetcher::fetch`, `complete_clone`, nouvelle aide), `crates/armadai/src/pack/cache.rs` (tests), `docs/wiki/starter-packs.md` (exigence git ≥ 2.31, texte section 6), `CHANGELOG.md` (entrée #591 avec sa phrase sur git ≥ 2.31, section 6).

Décision 7 (Dimitri, 2026-12-04, « Accepter, documenter (Recommandé) ») : option A de la section 4.1, git ≥ 2.31 exigé pour `pack sync` d'une source git, dit dans le CHANGELOG et dans `starter-packs.md`.

Interfaces (ce que fait le code, après la revue de `guardian`) :
- `fn rewrite_env(url: &str) -> Vec<(&'static str, String)>` : `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=url.<url>.insteadOf`, `GIT_CONFIG_VALUE_0=<redact_url(url)>` ; vide quand l'URL n'a rien à masquer.
- `fn git_with_url(args: &[&str], url: &str) -> anyhow::Result<String>` : comme `git_output`, avec cet environnement ; erreurs passées par `masked`.
- `fn mask_remote(dir: &str, url: &str)` : `git -C <dir> remote set-url -- origin <redact_url(url)>` (sans effet quand l'URL n'a rien à masquer). Appelée seulement sur un cache présent, pour réécrire un cache ancien.
- Clone : `git_with_url(clone --depth 1 --no-checkout -q -- <URL masquée> <dossier temporaire>, url)` (`--no-checkout` et le dossier temporaire viennent de T3) : l'URL masquée est donnée à `clone`, la vraie par l'environnement ; `origin` est masqué dès la création, sans `set-url` après le clone. Pas de `-c core.logAllRefUpdates=false` : aucun test ne le distingue du nettoyage ci-dessous.
- Cache présent : `mask_remote`, puis `fetch` et `complete_clone` par `git_with_url`.
- `fn scrub_cache(dest: &Path)` : supprime `.git/FETCH_HEAD` et `.git/logs/` (un cache ancien porte `clone: from <url>`). `GitFetcher::fetch` (enveloppe de `fetch_git`) et `complete_clone` l'appellent sur tous les chemins de sortie, succès ou erreur.

Étapes :
- [x] Mesure 1 : fabriquer une source locale portant un jeton factice reconnaissable (`v1f-fake-token`) dans la requête et dans le fragment, en nommant le dossier du dépôt avec ces caractères (`file:///…/repo.git?token=v1f-fake-token`) ; vérifier que git l'accepte comme chemin. Pour les identifiants (`file://user:v1f-fake-token@/…`), mesurer si git les accepte ; sinon, couvrir ce cas par un test unitaire des arguments et de l'environnement passés à git.
- [x] Mesure 2 : sur `master`, après `pack sync` de cette source, `rg -l v1f-fake-token <cache>` : noter chaque fichier (`.git/config`, `.git/FETCH_HEAD`, `.git/logs/*`, `.git/packed-refs` …). Le correctif couvre chaque fichier trouvé ; un fichier non prévu ici se signale à `lead` avant d'être traité.
- [x] Mesure 3 : `git --version` de la CI (`ubuntu-latest`) et local ≥ 2.31.
- [x] Tests rouges, code, CHANGELOG, `starter-packs.md`.

Tests :
- `a_synced_cache_holds_no_secret_of_its_url` (`pack/cache.rs`) : pour chaque forme mesurée, après `sync_source_in`, aucun fichier sous le cache ne contient `v1f-fake-token` (parcours de tous les fichiers, pas seulement `.git/config`), puis un second `sync_source_in` réussit et voit un commit nouveau de l'origine. Mutations : retirer `mask_remote` ou donner l'URL brute au clone (rouge par `.git/config`) ; retirer l'environnement `insteadOf` (le second sync échoue, rouge) ; retirer la suppression de `FETCH_HEAD` (rouge si la mesure 2 l'a trouvé).
- `an_old_cache_gets_its_url_rewritten` : cache cloné à l'ancienne (`git clone` brut dans la fixture), puis `sync_source_in` : `.git/config` sans jeton, fetch réussi. Mutation : `mask_remote` seulement à la création.
- `a_sync_that_fails_after_its_fetch_leaves_no_secret_either` : un `.git/index.lock` fait échouer `reset --hard` après le fetch ; aucun fichier ne contient le jeton. Mutation : nettoyer seulement en cas de succès.
- `the_history_warning_names_the_source_masked` : ligne entière de `history_rewritten_warning` pour une URL à identifiants, requête et fragment. Mutation : ne masquer que la requête.
- `a_failed_fetch_does_not_show_the_secret` : origine supprimée après le premier sync ; l'erreur ne contient pas le jeton et contient sa forme masquée. Mutation : `git_with_url` sans `masked`.
- Les tests existants de `pack/cache.rs` et `starters_registry` restent verts (`sync_refreshes_a_cache_that_already_holds_the_pack`, `a_shallow_clone_gets_its_history`).
- Nom du dossier de cache comparé sans casse (règle du 2026-12-02) quand un test le reconstruit.

Commit : `fix(packs): keep the source URL secret out of the cache clone (#591)`.

#### T3 (schema-specialist) : une source git passe le contrôle des noms d'entrée (#600)

Critère : 3. Après T2 (même fonction).

Fichiers : `crates/armadai/src/starters_registry/mod.rs`, `crates/armadai/src/pack/cache.rs` (tests), `CHANGELOG.md`.

Interfaces :
- `fn entry_name_is_safe(name: &str) -> bool` = `archive_entry_is_safe(name) && !name.chars().any(char::is_control)` ; `extract_archive` l'utilise aussi (même refus pour les deux formes).
- `fn check_tree(dir: &str, rev: &str, url: &str) -> anyhow::Result<()>` : `git -C <dir> ls-tree -r -z --name-only <rev>` ; le premier nom refusé donne le message Q4.
- Nouveau clone : `--no-checkout` dans un dossier temporaire voisin (`private_tempdir`), `check_tree(HEAD)`, puis `reset --hard -q HEAD` et renommage vers `dest` ; refus : le dossier temporaire disparaît, `dest` n'existe pas. Une origine vide n'a pas de HEAD (`has_commit` faux) : ni contrôle ni `reset`, le clone vide est renommé tel quel.
- Un nom qui n'est pas de l'UTF-8 valide est refusé (décision de Dimitri, « Refuser ») par `check_tree` et, pour une archive zip, par `list_archive_entries`, avec le même message ; le nom affiché passe par `printable` sur sa forme lossy. Mesuré : `tar -t` n'échappe l'octet en `\377` qu'avec `LC_ALL=C` ; en locale UTF-8 il l'imprime brut, sans antislash, et l'ancien repli lossy laissait passer (seul `tar -x` échouait ensuite, sur APFS). C'est `list_archive_entries` qui refuse désormais, pour le tar comme pour le zip. Tests sans système de fichiers (APFS refuse ces noms) : `git mktree -z` pour la source git, zip et tar écrits à la main pour les archives (les tests tar et zip tournent sous la locale héritée et sous `LC_ALL=C`, sous le verrou d'environnement). Mesuré sur le zip : sous `C` et `POSIX`, `unzip -Z1` imprime `?` à la place de l'octet (le nom passe alors la garde) ; sous `C.UTF-8`, `en_US.UTF-8` et la locale héritée il imprime l'octet brut. Le code force donc `LC_ALL=C.UTF-8` sur l'enfant `unzip -Z1`. Incertain : Linux (la CI tourne sur `ubuntu-latest`) n'a pas été mesuré ; si `C.UTF-8` manque, un nom reste imprimé `?`, sûr à extraire (jamais une sortie du dossier). Le CHANGELOG ne dit que ce que les tests couvrent (texte en section 6, décision 11) ; suite hors lot, suivie à part.
- Cache présent : `check_tree(FETCH_HEAD)` avant `reset --hard` ; refus : rien n'est mis à jour.

Étapes :
- [x] Mesure (section 3.3) : rejouer une archive puis une source git dont un fichier se nomme `a\nb.md`, sur la base, et noter qui refuse. Si l'archive passe aussi, le dire dans le rapport : le critère 3 « comme la même arborescence en archive » devient « l'archive et la source git refusent toutes deux », par `entry_name_is_safe`.
- [x] Mesure : confirmer par un test que `pack sync` d'une source git ne crée aucun instantané sous `registry/packs/` (section 3.3) ; l'écrire en commentaire du test.
- [x] Tests rouges, code, CHANGELOG.

Tests :
- `a_git_source_with_a_control_character_in_a_name_is_refused` : nouveau cache ; l'erreur est la ligne Q4 entière (nom échappé `a\u{a}b.md`), `registry/starters/` n'a pas de dossier pour la source. Mutation : retirer `check_tree` (rouge) ; garder `check_tree` mais cloner directement dans `dest` (rouge : le dossier existe).
- `a_fetch_bringing_a_bad_name_leaves_the_cache_as_it_was` : premier sync propre, puis l'origine ajoute le fichier ; second sync refusé, le HEAD du cache reste l'ancien commit. Mutation : `check_tree` après le `reset`.
- `an_archive_with_a_control_character_in_a_name_is_refused` : si la mesure a montré que l'archive passait. Mutation : `extract_archive` revient à `archive_entry_is_safe`.
- `entry_name_is_safe_refuses_each_form` : table exacte (`..`, `/abs`, `a\\b`, `C:/x`, `a\nb`, `a\u{1b}b` refusés ; `a/b.md`, `é.md` acceptés). Mutation : retirer `is_control`.
- `git_sync_builds_no_snapshot` : explication de la divergence (3.3). Mutation : n/a (test d'explication : il échoue si un jour `sync` construit l'instantané git, ce qui obligerait à revoir l'explication) ; le dire dans le rapport.

Commit : `fix(packs): check the entry names of a git pack source (#600)`.

---

### PR 2 : défauts

#### T4 (cli-specialist) : couper un identifiant sur une frontière de caractère (#601)

Critère : 4 (partie `pack/`), complété par T7.

Fichiers : `crates/armadai/src/pack/status.rs`, `crates/armadai/src/pack/effective.rs`, `crates/armadai/src/cli/skills.rs:253`, `crates/armadai/tests/pack_cmd.rs`, `CHANGELOG.md`.

Interfaces : `pub fn id12(id: &str) -> &str` (status.rs) coupe à 12 caractères ; `effective.rs` supprime sa copie et appelle `super::status::id12`. `skills.rs:253` : coupe à 47 caractères (`char_indices().nth(47)`), même forme.

Étapes :
- [ ] Mesure : reproduire la panique au binaire (`pack status` sur un `pack.lock` dont `resolved.commit` vaut `"abcdefghijk\u{e9}x"`, le `é` à cheval sur l'octet 12) et sur `skills search` (description de 48+ octets avec un multi-octet à l'octet 47). Noter la sortie.
- [ ] Tests rouges, code, CHANGELOG.

Tests :
- `id12_cuts_on_a_character_boundary` (unitaire, `status.rs`) : `id12("abcdefghijk\u{e9}x") == "abcdefghijk\u{e9}"`, `id12("sha256-0123…")` et `id12("sha256:0123…")` rendent 12 caractères hex. Mutation : remettre `&id[..id.len().min(12)]` (panique, rouge).
- `pack_status_survives_a_multibyte_lock_value` (`tests/pack_cmd.rs`) : code retour 0 ou 1, jamais 101, et la ligne exacte affichée. Mutation : idem.
- `pack_sync_survives_a_multibyte_lock_value` : même chose pour `pack sync` (avertissement de tag). Mutation : idem.
- `skills_search_truncates_on_a_character_boundary` : ligne exacte. Mutation : remettre `&desc[..47]`.

Commit : `fix(packs): cut ids on a character boundary (#601)`.

#### T5 (adapter-specialist) : la vraie cause d'un fichier périmé laissé en place (#595)

Critère : 5.

Fichiers : `crates/armadai/src/cli/link.rs` (`remove_stale`, 524-575), `crates/armadai/src/cli/unlink.rs` (`trust_failure_reason` passe `pub(crate)`), `crates/armadai/tests/pack_link.rs`, `docs/wiki/link.md` si la raison y est citée, `CHANGELOG.md`.

Interface : `remove_stale` distingue, dans cet ordre : `manifest::diagnose_trust_failure(root, trust_root, &e.path)` rend une cause → texte Q2a ; pas de digest → Q2b ; digest différent → texte actuel « edited since link wrote it » ; `remove_file` échoue → Q2c. La branche `dry_run` donne les mêmes causes.

Tests (`tests/pack_link.rs`) :
- `a_stale_entry_outside_its_root_says_so` : manifeste dont l'entrée périmée sort de sa racine (`../outside.md`) ; la ligne du rapport est Q2a entière, aucune ligne ne contient « edited since link wrote it ». Mutation : rendre `edited` pour tous les cas (rouge).
- `a_stale_entry_behind_a_symlink_says_so` : cause `FilesystemDiverged`. Mutation : inverser les deux raisons.
- `a_stale_entry_without_digest_says_so` (Q2b). Mutation : fusionner avec `edited`.
- `a_stale_file_that_cannot_be_removed_says_so` (Q2c ; dossier parent en lecture seule, `#[cfg(unix)]`). Mutation : idem.
- `a_dropped_output_is_removed` (existant, ligne 390) reste vert : le fichier modifié dit toujours « edited ».

Commit : `fix(link): say why a stale file is left in place (#595)`.

#### T6 (schema-specialist) : échapper les diagnostics et les avertissements de migrate (#594, partie modèle)

Critère : 6 (`validate`).

Fichiers : `crates/armadai-model/src/text.rs` (nouveau), `crates/armadai-model/src/lib.rs`, `crates/armadai-model/src/diag.rs`, `crates/armadai-core/src/starter.rs` (déplacement + réexport), `crates/armadai/src/migrate/*` (sites relevés), `crates/armadai/tests/` (validate).

Interfaces : `armadai_model::text::{printable, printable_text}` (corps actuels de `starter.rs:179-214`, tests déplacés avec) ; `armadai_core::starter` les réexporte. `Diagnostic::render` : `printable` sur `file.display()`, `printable_text` sur `message` et `hint`.

Étapes :
- [ ] Déplacement pur d'abord (commit `refactor`), barrière verte, aucune sortie changée.
- [ ] Relever les avertissements de `migrate` et de `init --pack` (pack hérité) qui citent une valeur d'un pack ; liste site par site dans le rapport ; `printable` sur chacun.
- [ ] Tests rouges, code.

Tests :
- `render_escapes_the_file_the_message_and_the_hint` (unitaire, `diag.rs`) : fichier `a\u{202e}b.md`, message et hint avec `\u{1b}` : ligne exacte attendue avec `\u{202e}` et `\u{1b}`. Mutation : retirer chaque `printable` un à un (trois rouges).
- `validate_does_not_print_raw_control_characters` (intégration) : un agent `agents/a\u{202e}b.md` invalide ; stdout+stderr sans U+202E brut et avec `\u{202e}`. Mutation : retirer l'échappement du fichier.
- Un test par site de `migrate` relevé. Mutation : retirer le `printable` du site.

Commits : `refactor(model): move printable into armadai-model`, puis `fix(model): escape control characters in diagnostics (#594)`.

#### T7 (adapter-specialist) : le rapport de link cite la version du lock échappée (#594, #601)

Critères : 6 (`link`), 4 (dernière copie). Après T4 et T6.

Fichiers : `crates/armadai/src/cli/link.rs` (`locked_reason`, 898-908), `crates/armadai/tests/pack_link.rs`.

Interface : `format!("{} ({}), from the cache", printable(&r.version), crate::pack::status::id12(&r.id()))`.

Tests :
- `the_link_report_escapes_the_locked_version` : `pack.lock` dont la version porte ESC et U+202E ; la ligne `pack <nom>` du rapport, entière, avec `\u{1b}` et `\u{202e}`. Mutation : retirer `printable` (rouge).
- `the_link_report_survives_a_multibyte_lock_id` : id avec `é` à l'octet 12 ; pas de panique, ligne exacte. Mutation : remettre la coupe à l'octet.
- Contrôle final du critère 4 : `rg -n 'min\(12\)|\[\.\.12\]' crates/armadai/src` vide (sortie collée dans le rapport).

Commit : `fix(link): escape the locked version in the report (#594)`.

#### T8 (cli-specialist) : échapper les valeurs de source hors du chemin de sync (#594, partie commandes)

Critère : 6 (`skills show`, `skills info`, `models sync`, `pack update` d'un pack copié). Après T6.

Sites (relevé `Explore`, 2026-12-04) :
- `pack/copy.rs` : 96, 106-109, 125-130 (`name`, `src`), 213 (`at.display()`), 264 et 391 (`name`, `shown`, `was`), 319, 327-328, 347-359 (`shown_rel`), 375, 405, 417, 421 (erreurs YAML qui citent le texte).
- `cli/models.rs` : 79 (`pid`, `mid`), 116 (erreur du catalogue), 130-131, 421-426 (`f.agent`, `f.current`, `f.replacement`), 445, 539-542 (`entry.path`, `entry.last_seen`).
- `cli/skills.rs` : 110-115, 133, 135, 139, 143, 147, 155, 163, 171, 179 (contenu), 258-263, 316-318 (`available`), 330, 342-345, 355-358, 380-387, 408 (contenu), 414-417, 520-529.
- `pack/vars.rs` : 17, 23, 25 (`file`, `key`, `e`).
Les sites qui ne citent qu'une valeur validée (`repo_slug`, limité à `[A-Za-z0-9._-]` par `check_source`) ou une constante sont laissés, et listés comme tels dans le rapport.

Règle : `printable` sur une valeur d'une ligne, `printable_text` sur un texte multiligne (contenu d'une skill, erreur d'outil) ; masquer d'abord une URL (`redact_url`).

Tests (un par commande du critère, plus un par groupe de sites) :
- `skills_show_escapes_the_skill` / `skills_info_escapes_the_entry` : nom, description, source, chemin, tags porteurs de ESC et U+202E ; lignes exactes. Mutation : retirer chaque `printable` (un rouge par champ).
- `models_sync_escapes_provider_and_model_ids` (catalogue local, pas de réseau : `file://` ou faux serveur déjà en place dans les tests de `models`). Mutation : idem.
- `pack_update_of_a_copied_pack_escapes_names_and_paths` : pack copié dont un fichier et la version portent ESC. Mutation : idem.
- `vars_file_errors_escape_the_key`. Mutation : idem.
- Mettre à jour la liste « Not covered yet » du CHANGELOG (section 6).

Commit : `fix(cli): escape source values outside the sync path (#594)`.

#### T9 (schema-specialist) : `unrendered` voit les parties non rendues d'un fichier rendu (#583, partie modèle)

Critère : 7 (modèle).

Fichiers : `crates/armadai-model/src/pack_vars.rs`.

Interface : `pub fn unrendered(path: &Path, text: &str) -> BTreeSet<String>` :
- hors de la portée : `names(text)` (inchangé) ;
- `Scope::Body` : les noms des valeurs (et clés) de la frontmatter, lue en YAML ; frontmatter illisible : `names(yaml)` brut ;
- `Scope::Agent` : idem, sans l'entrée `vars` quand `instance(text)` est `Some` ;
- `Scope::Manifest` : `value_names` de chaque clé de premier niveau sauf `native` ; illisible : vide (le chargeur le signale).
`files_names`, `render_files` et `uses_vars` ne changent pas (section 3.6).

Tests (unitaires) :
- `unrendered_names_a_variable_in_an_agent_frontmatter` : `description: "{{var.a}}"` → `{a}`. Mutation : rendre vide pour `Scope::Agent` (comportement actuel).
- `unrendered_skips_the_vars_of_an_instance` : `from:` + `vars: { x: "{{var.b}}" }` + `description: "{{var.a}}"` → `{a}` exactement. Mutation : ne pas retirer `vars`.
- `unrendered_names_a_variable_outside_native_in_project_yaml` : `name: "{{var.p}}"`, `native: { claude: { k: "{{var.n}}" } }` → `{p}`. Mutation : inclure `native`.
- `unrendered_ignores_the_body_of_a_rendered_file` : corps avec `{{var.c}}` → vide. Mutation : `names(text)` entier.
- Le test existant `unrendered_is_empty_inside_the_scope` change d'attendu : le rapport explique ligne par ligne pourquoi.

Commit : `fix(model): see variables left in the unrendered parts of a rendered file (#583)`.

#### T10 (adapter-specialist) : link signale ces variables (#583, partie rapport)

Critère : 7. Après T9 et T7 (même fichier).

Fichiers : `crates/armadai/src/cli/link.rs` (`report_unrendered`, 976-1033), `crates/armadai/tests/pack_link.rs`, `docs/wiki/link.md:59`, `CHANGELOG.md`.

Interface : `report_unrendered` ajoute à `files` `project.yaml`, `agents/*.md`, `templates/*.md`, `commands/*.md` lus sous `view.sources/.armadai` (les `SKILL.md` y sont déjà par les artefacts). Raison de la ligne : texte actuel pour un fichier hors de la portée ; Q3a pour une frontmatter ; Q3b pour `project.yaml`. Statut `approximated` (inchangé), aucune clé `--json` nouvelle.

Tests (`tests/pack_link.rs`) :
- `a_variable_in_an_agent_frontmatter_is_reported` : projet avec `vars.yaml`, `description: "{{var.a}}"` ; ligne exacte Q3a pour `file agents/x.md`. Mutation : ne pas ajouter `agents/` (rouge).
- Un test par forme : template, commande, `SKILL.md`, `project.yaml` (Q3b). Mutation : retirer chaque source de la liste (un rouge chacune).
- `a_project_without_variables_gets_no_line` (existant, 1113) : ajouter une frontmatter `{{var.a}}` sans `vars.yaml` ni variable rendue : toujours aucune ligne. Mutation : appeler `report_unrendered` sans `uses_vars`.
- Les tests `S9_TAIL` existants (1060-1224) restent verts.

Commit : `fix(link): report pack variables left in frontmatters and project.yaml (#583)`.

#### T11 (cli-specialist) : `herdr watch` coupe le panneau de son terminal (#604)

Critère : 8.

Fichiers : `crates/armadai/src/cli/herdr.rs`, `crates/armadai/tests/herdr_cli.rs`, `docs/wiki/herdr.md:49-50`, `CHANGELOG.md`.

Interfaces : `fn pane_of(app: &Path, terminal: &str) -> anyhow::Result<String>` extrait de `open_team` (235-247 : `herdr-app ls`, recherche du terminal, champ `pane`, sinon `herdr-app ls failed: unexpected output`) ; `open_team` l'appelle ; `Watch` appelle `pane_of(&ready.herdr_app, &terminal_id())` puis `pane.split --direction right --pane <pane> --argv <argv>`. `guard()` garantit déjà `terminal_id()` ; le passer dans `Ready` plutôt que relire l'environnement.

Tests (`tests/herdr_cli.rs`, faux `herdr-app` qui rend un `ls` JSON où le terminal `t2` est dans le panneau `p7`, et un autre panneau `p1` ailleurs) :
- `watch_opens_one_pane` (existant) : les appels attendus deviennent exactement `[ls]` puis `[do pane.split --direction right --pane p7 --argv <json>]`. Mutation : retirer `--pane` (rouge) ; prendre le premier panneau du listing (rend `p1`, rouge).
- `watch_reports_a_terminal_missing_from_ls` : `ls` sans `t2` ; `herdr-app ls failed: unexpected output`, code 1, aucun `pane.split`. Mutation : repli sans `--pane`.
- Les tests `open_team` restent verts (même `pane_of`).
- Essai réel : bloc dédié dans `essai.sh` du validator (Herdr.app de Dimitri, éléments `essai-*`).

Commit : `fix(herdr): split the pane of the terminal watch runs in (#604)`.

---

### PR 3 : ligne de schéma (#603)

#### T12 (cli-specialist) : init, init --pack, le menu guidé et pack update écrivent ou gardent la ligne

Critères : 9 (init, réécriture), 10 (fichiers YAML de `new`, wiki).

Décisions 5 et 8 (Dimitri, 2026-12-04) : « Oui (Recommandé) », les `flows/*.yaml` et `automations/*.yaml` créés par `new` reçoivent la ligne de leur schéma ; « Variable de release (Recommandé) », `release.yml` construit avec `ARMADAI_RELEASE=1`, lue par `option_env!("ARMADAI_RELEASE")`.

Fichiers : `crates/armadai/src/schema_line.rs` (nouveau), `crates/armadai/src/main.rs` (`mod`), `cli/init.rs:226`, `cli/native_pack.rs:21, 209, 452`, `cli/new_wizard.rs:186, 211` (et ses écritures de flows et d'automations, `new_wizard.rs:337, 350, 363, 607` à relire : chaque site qui écrit un `flows/*.yaml` ou un `automations/*.yaml` reçoit la ligne), `cli/new.rs` (`create_flow` :447-452, automation :317 : le contenu écrit est précédé de `schema_line("flow")` ou `schema_line("automation")`), `pack/copy.rs` (`merged`), `.github/workflows/release.yml` (`env: ARMADAI_RELEASE: "1"` sur l'étape `cargo build --release` de chaque cible), `docs/wiki/getting-started.md:160-169`, `CHANGELOG.md`.

Interfaces (section 4.4) :
- `pub(crate) fn schema_ref(release: Option<&str>, version: &str) -> String` : `Some(_)` → `v{version}`, `None` → `master` ; appelée avec `option_env!("ARMADAI_RELEASE")` et `env!("CARGO_PKG_VERSION")` ;
- `pub(crate) fn schema_line(file: &str) -> String` (`file` = `project`, `flow`, `automation`) et `project_line()`.
- `merged` : si le texte sur disque commence par une ligne `# yaml-language-server:`, elle est remise en tête du texte réécrit, et la comparaison `lossy` se fait sans elle.

Étapes :
- [ ] Mesure : `git show v1.0.0-rc.16:schemas/v1/project.schema.json` existe (git local) ; `flow` et `automation` aussi.
- [ ] Mesure : un flow et une automation créés par `new` avec la ligne passent `validate` (le chargeur YAML ignore le commentaire) et un `link` ne la recopie nulle part où elle gênerait.
- [ ] Tests rouges, code, `release.yml`, wiki, CHANGELOG.

Tests :
- `schema_ref_is_the_tag_of_a_release_and_master_otherwise` (unitaire) : `("1.0.0-rc.16", Some)` → `v1.0.0-rc.16` ; `None` → `master`. Mutation : inverser.
- `init_writes_the_schema_line` : `.armadai/project.yaml` vaut exactement `<ligne>\nschema_version: 1\n`. Mutation : retirer le préfixe.
- `init_pack_writes_the_schema_line` et `the_guided_menu_writes_the_schema_line`. Mutation : idem par site.
- `pack_update_keeps_the_schema_line` : pack copié, fusion qui ajoute une clé ; la ligne reste la première, et l'avertissement « rewritten in canonical form » n'apparaît pas pour un fichier qui n'avait que cette ligne en plus de la forme canonique. Mutations : ne pas remettre la ligne ; comparer `lossy` avec la ligne (avertissement à tort).
- `pack_add_keeps_the_schema_line` (réécriture textuelle). Mutation : n/a si déjà vert sur la base ; le dire et garder le test comme garde de non-régression.
- `the_project_with_its_schema_line_still_validates` : `validate` à 0 diagnostic.
- `new_flow_writes_the_flow_schema_line`, `new_automation_writes_the_automation_schema_line` : première ligne exacte (`…/schemas/v1/flow.schema.json`, `…/automation.schema.json`), puis `validate` à 0 diagnostic. Mutations : retirer le préfixe (rouge) ; écrire la ligne du schéma `project` (rouge, la ligne n'est plus égale).
- Un test par site d'écriture de flow ou d'automation du menu guidé. Mutation : retirer le préfixe du site.
- `release.yml` : relu dans le diff (pas de test cargo possible) ; l'essai réel du validator vérifie qu'un binaire construit avec `ARMADAI_RELEASE=1` écrit le tag et qu'un `cargo build` sans la variable écrit `master`.

Commit : `feat(init): write the yaml-language-server schema line (#603)`.

#### T13 (schema-specialist) : migrate écrit la ligne

Critère : 9 (migrate). Après T12 (elle fournit `schema_line`, `project_line` et `schema_ref` avec `ARMADAI_RELEASE`).

Portée : `project.yaml` seul. La décision 5 vise les fichiers de `new` ; les flows et automations que `migrate` écrit par `write_project` ne reçoivent pas la ligne dans v1-f (à signaler dans le rapport de T13 comme suite possible, sans l'ajouter).

Fichiers : `crates/armadai-model/src/write.rs` (`write_project` prend `header: &str`), `crates/armadai/src/migrate/write.rs:169`, ses tests, les golden de `migrate`.

Tests :
- `migrate_writes_the_schema_line` : première ligne de `project.yaml` égale à `project_line()`. Mutation : passer `""`.
- `write_project_without_header_is_unchanged` (unitaire modèle). Mutation : en-tête par défaut non vide.
- Golden de `migrate` mis à jour, relus ligne à ligne.

Commit : `feat(migrate): write the yaml-language-server schema line (#603)`.

## 6. Textes visibles (validés par Dimitri le 2026-12-04, section « Décisions »)

Deux ajouts suivent des décisions 5 et 7 et n'étaient pas dans les textes que la décision 9 a validés : la phrase sur git ≥ 2.31 de l'entrée #591 et la mention des flows et automations dans l'entrée #603. Ils sont marqués « ajout » ci-dessous ; `lead` les montre à Dimitri avec la PR concernée.

Les textes de sortie sont en anglais comme le reste de la sortie d'ArmadAI.

Q1 (#599, stderr, une fois par commande) :
```
warning: .armadai/link-manifest.yaml is tracked by git: link and unlink ignore it, as if absent (it may have come with a clone); run `git rm .armadai/link-manifest.yaml` to stop tracking it
```

Erreur de `ensure_writable` (#599, `init --pack` et `pack update` d'un pack copié, manifeste suivi ; validée par Dimitri le 2026-12-04) :
```
the link manifest is tracked by git and is not written
```
précédée du contexte `cannot record the origin of the pack in .armadai/link-manifest.yaml` (`init --pack`) ou `cannot record the pack in .armadai/link-manifest.yaml` (`pack update`).

Wiki `docs/wiki/link.md`, section du manifeste (validé « Tel quel » par Dimitri, plus la phrase de la décision 10 ; la phrase sur la lecture de la section `packs:` d'un manifeste suivi est retirée, décision 12) :
> A manifest that git tracks (it may have come with a clone) is not trusted at all: `link` and `unlink` ignore it, as if it were absent, never write it, and say so on stderr; run `git rm .armadai/link-manifest.yaml` to stop tracking it. `link` adds `link-manifest.yaml` to an existing `.armadai/.gitignore` that lacks it. While it is tracked, `init --pack` and `pack update` of a pack installed by copy refuse before writing anything.

Q2 (#595, raison de la ligne `stale <chemin>: approximated (…)`) :
- a. `stale file left in place: its manifest entry resolves outside its trusted root; <raison>`, où `<raison>` est le texte de `trust_failure_reason` déjà affiché par `unlink` : `the manifest may be corrupt or forged`, ou `the manifest's own text does not put it there — something on the filesystem does, most likely a symlink along the path; inspect the target directory before retrying`.
- b. `stale file left in place: no digest was recorded, its content cannot be verified`
- c. `stale file left in place: cannot remove it: <erreur du système>`
- inchangé : `stale file left in place: edited since link wrote it`.

Q3 (#583, raison de la ligne `file <chemin>: approximated (…)`) :
- a. frontmatter : `{{var.a}} left as is: in a frontmatter only the vars of a template instance are rendered; write \{{ for a literal`
- b. `project.yaml` : `{{var.a}} left as is: in project.yaml only the native key is rendered; write \{{ for a literal`
- inchangé pour les autres fichiers : `… left as is: only the native key of project.yaml, agents, templates, commands and SKILL.md are rendered; write \{{ for a literal`.

Q4 (#600, erreur de `pack sync`, `pack add`, `init --pack`) :
```
refusing source <URL masquée>: unsafe entry path '<nom échappé>' in its git tree
```
Le message d'une archive reste `refusing to extract archive <label>: unsafe entry path '<nom>' (zip-slip guard)`.

#594 : aucun texte nouveau ; les valeurs apparaissent sous la forme `\u{1b}`.

#604 : aucun message nouveau ; wiki `herdr.md` :
> **`armadai herdr watch`** opens `armadai flow status --watch` in a new pane to the right of the pane of the terminal you run it in (its `HC_TERMINAL_ID`, looked up with `herdr-app ls`), and prints `opened flow status --watch in a new Herdr pane`. The size is not adjustable (`pane.split` takes no size argument): the pane takes half of that pane.

#603 : la ligne
```
# yaml-language-server: $schema=https://raw.githubusercontent.com/Dr0drigues/armadai/v1.0.0-rc.16/schemas/v1/project.schema.json
```
et le wiki `getting-started.md`, section IDE Support, à la place de « add this comment as the first line » :
> `armadai init` and `armadai migrate` write this comment as the first line of `.armadai/project.yaml`, with the schemas of your armadai version (`master` for a development build); `pack update` keeps it. For a project created before, add it by hand:

Entrées CHANGELOG (`Unreleased`) :
- Security, #599 : `` `armadai link` and `armadai unlink` no longer trust a `.armadai/link-manifest.yaml` tracked by git, such as one that came with a clone: they ignore it, as when there is no manifest, and say so on stderr; `link` now adds `link-manifest.yaml` to an existing `.armadai/.gitignore`; while it is tracked, `init --pack` and `pack update` of a pack installed by copy refuse before writing anything (#599). `` (clause après le point-virgule : décision 10)
- Security, #591 : `` The cache of a git pack or starter source no longer keeps a secret of its URL (credentials, query or fragment) in its `.git` folder: the remote is recorded masked, and the next `pack sync` rewrites the URL of a cache cloned by an earlier version (#591). `` Ajout (décision 7) à la fin de la même entrée : `` A git pack source now needs git 2.31 or later. ``
- `docs/wiki/starter-packs.md`, ajout (décision 7), là où la page décrit les sources git : `` A git source needs git 2.31 or later: `pack sync` gives git the URL of the source through its environment, and keeps only the masked URL in the cache's `.git/config`. ``
- Security, #600 : `` `pack sync`, `pack add` and `init --pack` refuse a git source holding a file whose name has a control character or could leave the cache, as for an archive; nothing of it is checked out or updated. An archive source holding a file whose name is not valid UTF-8, or a tar one holding a file whose name has a control character, is now refused too, and so is a git source (#600). `` (dernière phrase : décision 11)
- Security, #594 : l'entrée existante perd sa phrase « Not covered yet: … (#502, #594) » au profit de : `` The same now goes for `pack pin` and `pack unpin`, the summary lines of `pack update` and `pack add`, `pack update` of a pack installed by copy, the diagnostics printed by `validate` and `link`, the conformance report of `link`, `skills show`, `skills info`, `skills search`, `models sync`, the pack variables file, the legacy-pack warnings of `init --pack` and `migrate`, and the I/O errors that name a file of a pack (#502, #594). `` (la liste finale suit ce que T6 à T8 couvrent réellement).
- Fixed, #601 : `` `pack status`, `pack sync`, `pack update` and `link` no longer panic on a `.armadai/pack.lock` value with a multi-byte character near its 12th byte, and `skills search` on a skill description with one near its 47th byte (#601). ``
- Fixed, #595 : `` When `link` leaves a stale file in place, its report gives the real cause (entry outside its trusted root, no digest recorded, removal failed) instead of always "edited since link wrote it" (#595). ``
- Fixed, #583 : `` `link` reports a pack variable left literal in the frontmatter of an agent, a template, a command or a `SKILL.md`, and in `.armadai/project.yaml` outside its `native` key, in a project that uses variables (#583). ``
- Fixed, #604 : `` `armadai herdr watch` opens its pane beside the terminal it runs in, not beside the pane that has the focus in Herdr.app (#604). ``
- Changed, #603 : `` `armadai init` and `armadai migrate` write `# yaml-language-server: $schema=…` at the top of `.armadai/project.yaml`, pointing at the schema of the binary's version (`master` for a development build), and `pack update` keeps it (#603). `` Ajout (décision 5), avant `(#603)` : `` ; `armadai new flow` and `armadai new automation` write the line of their own schema at the top of the file they create ``

## 7. Risques

- T2 : la mesure peut trouver le jeton dans d'autres fichiers de `.git` que prévu ; la tâche s'arrête et le signale avant d'élargir.
- T2 : git < 2.31 ignore `GIT_CONFIG_COUNT` ; le `fetch` d'un cache masqué échoue alors (message masqué). Accepté et documenté (décision 7).
- T3 : `--no-checkout` + `checkout` peut changer le comportement d'`init --pack` (clone `--depth 1`) ; le test d'`init --pack` existant doit rester vert.
- T6 : le déplacement de `printable` touche `frozen/armadai-audit` s'il l'importe d'`armadai_core::starter` ; le réexport le garde compilable, à vérifier (`cd frozen/armadai-audit && cargo check --all-targets && cargo test`).
- T10 : un pack réel peut porter des `{{var.x}}` dans ses frontmatters : nouvelles lignes `approximated` sur des projets existants (voulu par #583).
- T12 : un build de release sans `ARMADAI_RELEASE` écrirait `master` : `release.yml` se relit dans le diff, et l'essai réel du validator le vérifie sur un binaire construit avec la variable. Un `cargo install` depuis crates.io (#260) écrira `master` tant que la publication ne pose pas la variable (accepté, décision 8).

## Décisions (Dimitri, 2026-12-04)

Réponses de Dimitri aux neuf questions du plan, transmises par `lead` et consignées au journal du lot. Ses mots entre guillemets.

1. #599, texte de l'avertissement : « Tel quel (Recommandé) ». Texte Q1 de la section 6 adopté (T1).
2. #595, les trois causes nouvelles : « Tels quels (Recommandé) ». Textes Q2 a, b, c adoptés ; « edited since link wrote it » gardé pour un fichier réellement modifié (T5).
3. #583, les deux textes : « Tels quels (Recommandé) ». Textes Q3 a, b adoptés ; texte actuel gardé pour les autres fichiers (T10).
4. #600, texte du refus : « Texte proposé (Recommandé) ». `refusing source <URL masquée>: unsafe entry path '<nom échappé>' in its git tree` ; le message de l'archive ne change pas (T3).
5. #603, fichiers YAML de `new` : « Oui (Recommandé) ». Les `flows/*.yaml` et `automations/*.yaml` créés par `new` (et par le menu guidé) reçoivent la ligne de leur schéma (T12). `migrate` n'écrit la ligne que dans `project.yaml` (T13).
6. #599, suite du manifeste suivi : « Issue à part (Recommandé) ». Suite hors lot, suivie à part.
7. #591, version de git : « Accepter, documenter (Recommandé) ». Option A de la section 4.1, git ≥ 2.31, dit dans le CHANGELOG et dans `docs/wiki/starter-packs.md` (T2, textes en section 6).
8. #603, build de développement : « Variable de release (Recommandé) ». `release.yml` construit avec `ARMADAI_RELEASE=1`, lue par `option_env!` : tag `v<version>` si présente, `master` sinon (T12).
9. CHANGELOG : « Telles quelles (Recommandé) ». Les neuf entrées de la section 6 sont adoptées ; la liste de #594 suit ce que T6 à T8 couvrent réellement. Les deux ajouts issus des décisions 5 et 7 (marqués « ajout » en section 6) sont à montrer à Dimitri avec la PR concernée.

Après le rejet de la PR 1 par `reviewer` (même jour) :

10. #599, refus des écrivains de la section `packs:` : l'entrée du CHANGELOG gagne `; while it is tracked, `init --pack` and `pack update` of a pack installed by copy refuse before writing anything`, et le wiki `link.md` dit la même chose (texte en section 6). Le texte d'erreur « the link manifest is tracked by git and is not written » et le paragraphe du wiki sont validés « Tel quel ».
11. #600, dernière phrase de l'entrée du CHANGELOG : `An archive source holding a file whose name is not valid UTF-8, or a tar one holding a file whose name has a control character, is now refused too, and so is a git source (#600).`
12. « Reformuler (Recommandé) » : jusqu'à la release, aucun texte du dépôt ne décrit les suites encore ouvertes de ce lot ; le plan et la spec n'en gardent qu'une mention neutre (« suite hors lot, suivie à part »).
