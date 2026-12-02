# Plan du lot v1-b : défauts anciens

Spec : `docs/superpowers/specs/2026-12-02-lot-v1b-old-defects-design.md` (B1 à B6, 10 critères). Cadre : réponse de `framer` du 2026-12-02. Worktree `<worktree>` (`fix/v1b-old-defects`, master `24599f9` + spec `e158145`).

Les faits de ce plan ont été relevés par deux agents `Explore` en lecture seule le 2026-12-02. Chaque fait est marqué **lu** (code ou doc lus), **mesuré** (sortie de commande vue) ou **déduit**. Ce qui reste à mesurer est une étape de mesure **en tête de la tâche** : le constructeur l'exécute avant d'écrire du code et rapporte la sortie.

## 0. Contraintes globales

### 0.1 Décisions de Dimitri (2026-12-02, mot pour mot)

- #479 : « Abandon assumé (Recommandé) » : pas de changement de modèle ; un test fige le refus de `registries:` par `validate` ; l'issue est fermée en citant le CHANGELOG et la doc.
- #492 : « Clé longue si majuscule (Recommandé) » : clé courte seulement pour une URL simple toute en minuscules ; l'ancien dossier reste ; une ligne dans les notes de version.
- #501 : « Décoder l'échappement (Recommandé) » : décoder l'échappement de tar avant la garde ; la garde ne change pas.
- B3 : « config.yaml.lock (Recommandé) » : un fichier voisin, jamais supprimé, verrouillé par `file_lock.rs`.
- B6 : « Garder \n et \t (Recommandé) » : `printable_text` laisse passer `\n` et `\t`, et échappe `\r`, `\e` et le reste.
- Règle outil tiers : « Intégrations seulement (Recommandé) » : `tar` et `unzip` tournent pour de vrai sur une archive locale ; `curl` et `git` distant sont simulés.
- Règles de test : un test de concurrence est répété 5 fois et muté en retirant le verrou ; un nom de dossier de cache est comparé sans égard à la casse.
- Mandat : fusion sur CI verte après revue et validation. L'essai réel passe par un script (`essai.sh`) que prépare `validator` (§ 4).

### 0.2 Règles applicables (armadai-rules)

- Barrière complète, code retour lu, sans tube : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`. `CARGO_TARGET_DIR=<worktree>/target`.
- `armadai-core` change en T3 et T4 : `cd frozen/armadai-audit && cargo check --all-targets && cargo test`. **Lu** : `frozen/armadai-audit` n'appelle ni `cache_key` ni `printable`, mais il dépend du crate : le contrôle reste obligatoire.
- Aucune dépendance et aucun paquet nouveau : `Cargo.lock` reste inchangé (critère 10). `libc` est déjà déclaré dans `crates/armadai` (unix).
- Aucun `unsafe` nouveau : B3 appelle `file_lock::lock_exclusive`, qui porte le seul `unsafe` du verrou.
- Chaque test ajouté ou changé est muté : la mutation est nommée dans la tâche, le rouge est vu, la restauration se fait avec `touch`, et `cargo build` précède tout essai au binaire. Fixtures à valeurs distinctes ; les assertions comparent des lignes entières, jamais un `contains` qu'autre chose satisferait.
- `--bin armadai` ou `--test <nom>`, toujours `--no-fail-fast` ; `env_lock()` n'est pas réentrant.
- Aucun test réseau : faux `curl` (`fake_curl`, `starters_registry/mod.rs:849` ; `archive_path`, `tests/pack_cmd.rs:1180` ; `Env::with_config`, `tests/init_pack_sources.rs:26`) et faux `git` sur `PATH`. `tar` et `unzip` sont les vrais.
- Aucun texte visible nouveau. Seule la forme d'échappement `\u{…}` apparaît là où un caractère de contrôle ou de présentation bidirectionnelle passait brut. Les messages réutilisés sont cités dans chaque tâche.
- Conventional Commits, un seul type par sujet, en anglais, sans `Co-Authored-By`. Le constructeur commite sa tâche ; `lead` ouvre les PR.
- Shell : `/usr/bin/grep`, `/bin/ls`, rien en arrière-plan, jamais `git stash`, copies jetables par `scratch.sh new|rm`. Essais au binaire avec `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés.

### 0.3 Faits relevés pour le plan

**B1 (`resolve_real`, `linker/manifest.rs:383`).**
- **Lu** : `unlink` prend `root = compile::find_project(cwd)` sans le canonicaliser (`cli/unlink.rs:15`).
- **Lu** : il supprime le chemin **résolu** (`unlink.rs:239` `resolve_real(root, &entry.path)`, `:275` `remove_file`), et seulement si le condensat `sha256:` du manifeste égale le contenu lu à ce chemin (`unlink.rs:268-306`, `check_digest`).
- **Lu** : `link` fait la même chose pour un fichier périmé (`cli/link.rs:540-544`).
- **Déduit** : avec `.claude/link` qui pointe hors du projet et l'entrée forgée `.claude/x/../link/f` (`x` absent), le repli lexical rend `<root>/.claude/link/f`. Si `root` est déjà canonique, ce chemin passe `is_trusted`, et `remove_file` traverse `link` : le fichier `f` hors du projet serait supprimé à condition que le manifeste porte son condensat.
- **Déduit (suite)** : ce serait plus qu'un libellé, d'où la mesure en tête de T1. Sous macOS, un `/var/…` non canonique fait échouer `starts_with`, ce qui cache le défaut ; la mesure se fait donc depuis une racine canonique.
- **Déduit** : l'algorithme de la spec ne ferme pas ce cas. La spec dit « une fois la première composante absente rencontrée, la suite se traite lexicalement ». Avec `x/../link/f`, le `..` vide la pile et `link/f` serait ajouté sans suivre `link` : le critère 2 resterait rouge. La conception du § 2, T1, **reprend la résolution réelle dès que la pile des absents est vide**.
- **Lu** : le test `resolve_real_normalizes_a_parent_escape_through_a_missing_intermediate` (`manifest.rs:2076`) attend `root.join("b")`, avec `root` = `tempdir()` non canonique sous macOS (`/var/folders/…`). La nouvelle fonction canonicalise le préfixe existant (la racine) et rend `/private/var/…/b` : sous macOS l'attente doit devenir `canonicalize(root).join("b")`. Sous Linux (CI) les deux valeurs sont égales, et le sens du test ne change pas.
- **Lu** : textes de refus de `unlink` réutilisés (`unlink.rs:221-223`, `354-356`, `366-367`, `464-498`) :
  - `refused: manifest entry '{}' for target '{}' resolves outside its trusted root — ignoring it; {reason}`
  - `refused: recorded directory '{}' for target '{}' {names|resolves onto} the target's own root — ignoring it; {reason}`
  - raison `ManifestEscapesRoot` : `the manifest may be corrupt or forged`
  - raison `FilesystemDiverged` : `the manifest's own text does not put it there — something on the filesystem does, most likely a symlink along the path; inspect the target directory before retrying`

**B3 (config).**
- **Lu** : `config_file_path()` = `config_dir().join("config.yaml")`, où `config_dir` vient de `ARMADAI_CONFIG_DIR`, sinon de `XDG_CONFIG_HOME/armadai`, sinon de `~/.config/armadai` (`armadai-core/src/config.rs:19-63`).
- **Lu** : `save_starters_dirs` suit un éventuel lien (`link_target`), puis écrit par `write_atomic`. `write_atomic` crée le dossier parent et un fichier temporaire voisin ; son erreur est `cannot write next to {path}` (`compile/patch.rs:99-131`).
- **Lu** : le test `a_read_only_directory_is_refused_untouched` (`tests/starters_dir_edit.rs:174`) passe le dossier en 0555 et attend `contains("cannot write next to")`.
- **Lu** : `an_absent_file_is_created` (`:104`) démarre sans le dossier `cfg`.
- **Lu** : aucun test ne liste le dossier de config.
- **Lu** : `file_lock.rs` offre `lock_exclusive(&File)` (flock, reprise sur EINTR, non-op hors Unix). Sa doc de module dit « The only `unsafe` of the journal feature ».

**B4 (`cache_key`, `armadai-core/src/registries.rs:213-260`).**
- **Lu** : `is_plain_url` accepte les majuscules dans le chemin (`is_ascii_alphanumeric`).
- **Lu** : `cache_key_of_a_plain_url_is_unchanged` (`:587`) fige `https___github.com_Dr0drigues_armadai-starters-7d70fef7` ; cette URL a une majuscule et change de clé.
- **Lu** : `cache_key_keeps_forged_collisions_apart_by_construction` (`:438`) garde `-<8 hex>` pour `https://github.com/github/awesome-copilot.git` et `https://example.com/a-b/c.tar.gz`, toutes deux en minuscules, et attend déjà la clé longue pour `HTTPS://example.com/a`.
- **Lu** : la clé n'est écrite dans **aucun document**. Les sources sont :
  - `pack.lock` (`pack/lock.rs:14-30`) porte la source, pas la clé ;
  - `pack-referents.yaml` (`pack/referents.rs:11-16`) porte le projet ;
  - le manifeste (`InstalledPack.source`) porte l'URL ou le dossier.

  La clé ne nomme que des dossiers : le cache, `versions.yaml` sous `packs/<clé>/` et les dossiers de transit `.armadai-staging-<clé>+<rand>`, que `sweep_orphans` relit par `split_once('+')` (`~` y reste sans effet). **Conséquence** : aucun document de rc.15 à relire. Seul l'ancien dossier reste sur disque, sans être relu.
- **Lu** : la doc ne décrit pas la forme de `<clé>`. Le CHANGELOG #544 (section `## Unreleased`, Security) donne le modèle de la ligne de renommage.

**B5 (tar).**
- **Lu** : `list_archive_entries` (`starters_registry/mod.rs:207-281`) lit chaque ligne de `tar -tzf` par `String::from_utf8_lossy`, sans décodage.
- **Lu** : aucun test ne construit d'archive à entrée dangereuse par nom. Les noms `../escape` et `a\\..\\b` sont testés en chaîne sur `archive_entry_is_safe` (`mod.rs:682-718`) ; les archives réelles sont faites par le vrai `tar` (`tar_gz`, `mod.rs:1221`).
- **Mesuré** : sur le poste, `tar` est `bsdtar 3.5.3 - libarchive 3.7.4` et `gtar` est `tar (GNU tar) 1.35` (`/opt/homebrew/bin/gtar`). La mesure des deux tars se fait donc en local, sans passer par la CI.

**B6 (messages).**
- **Lu** : `main` rend `anyhow::Result<()>` (`main.rs:19-38`) ; Rust imprime donc `Error: {:?}` sans échappement. Toute erreur d'une commande passe par ce point unique.
- **Lu** : `tests/models_wiki.rs:144` compare la stderr entière, `Error: models sync failed, … (exit status: 6): curl: (6) first; second\n`, qui ne contient aucun caractère à échapper.
- **Lu** : `init_pack_sources.rs:365-393` (`note_escapes_control_characters`) attend déjà `\u{1b}` et `\u{7}`.
- **Lu** : les tests qui citent `  warn: failed to sync starter source` comparent un préfixe (`pack_cmd.rs:315`, `1170`, `2471`) ; ceux de `skills_sync.rs:94`, `104` comparent la ligne entière. Aucun de ces textes ne contient de caractère à échapper.
- **Lu** : sites relevés, avec leur source. Le § 2, T6 en tire la liste traitée :
  - `sync_warning` (`mod.rs:617`) masque sans échapper ;
  - `download_to` (`mod.rs:558-602`) reprend la stderr de `curl` brute, sans masque ;
  - `list_archive_entries` reprend la stderr de `tar`/`unzip` brute ;
  - le refus zip-slip (`mod.rs:303-307`) cite `{unsafe_entry}` brut ;
  - `reject_escaping_links` cite `'{link}'` brut ;
  - `git_failure` (`mod.rs:154`) masque sans échapper ;
  - `skills_registry/sync.rs:97-101`, `119-123`, `138-142` masquent sans échapper, et `:126` (`Cloned {url}`) écrit l'URL sur stdout ;
  - `cli/pack.rs` : les `warn` des lignes 295, 327, 433, 613, 669, 718, 733, 748, 755, 763 citent une valeur lue d'un lock, d'un index distant ou d'une stderr ;
  - `pack/cache.rs` : 45 et 230 (erreur serde qui cite le contenu distant), 291 (nom de pack distant invalide, cité **parce qu'**invalide) ;
  - `cli/init.rs` : 273 et 296 (`agent '{name}'`, `skill '{name}'` lus du `pack.yaml` du pack) ; 388-391 (`sync_warning`) ; 488 déjà sûre (`find_pack` passe la source par `printable(redact_url)`, et `pack_name` est l'argument que l'utilisateur a tapé).

**B2.**
- **Lu** : `Manifest` est en `deny_unknown_fields` (`armadai-model/src/types.rs:93`) ; une clé inconnue donne `invalid-yaml` (`load.rs:295-327`, `strip_positions`).
- **Déduit (non exécuté)** : le texte est `project.yaml:<l>:<c>: error[invalid-yaml]: unknown field `registries`, expected one of schema_version, name, pack, standards, targets, outputs, coordinator, policy, native, ui, sessions, herdr`.
- **Lu** : aucun test ne couvre une clé inconnue à la racine de `project.yaml`.
- **Lu** : la doc `project-format.md:659-698` dit déjà que le nouveau format n'a pas de `registries:` et décrit `registries.yaml`.

## 1. Structure : deux PR

```mermaid
flowchart LR
  subgraph PR1["PR 1 : fix/v1b-old-defects (chemins et cache)"]
    T1["T1 adapter : B1 resolve_real"]
    T2["T2 cli : B3 config.yaml.lock"]
    T3["T3 schema : B4 cache_key"]
  end
  subgraph PR2["PR 2 : fix/v1b-archives-messages (part de master après fusion de PR 1)"]
    T4["T4 schema : B6 printable, printable_text"]
    T5["T5 cli : B5 décodage de tar"]
    T6["T6 cli : B6 erreurs et sync"]
    T7["T7 cli : B6 avertissements de pack et init"]
    T8["T8 schema : B2 test validate + doc"]
  end
  T4 -->|"printable_text"| T6
  T4 -->|"printable_text"| T7
  T5 -->|"decode_tar_name, archive à nom échappé"| T6
```

Les flèches portent la dépendance : une fonction dont la tâche suivante a besoin. Les tâches sans flèche entre elles sont indépendantes, et l'ordre des numéros est l'ordre conseillé. Le plan est commité sur `fix/v1b-old-defects` (PR 1).

**Choix : point de départ de la PR 2.**

| Option | Coût | Gain |
|---|---|---|
| A. `fix/v1b-archives-messages` part de `master` après la fusion de PR 1 | PR 2 attend la fusion de PR 1 | Aucune dépendance de code entre les deux PR : PR 2 ne touche ni `manifest.rs`, ni `cli/config.rs`, ni `registries.rs`. Les seuls fichiers communs sont `CHANGELOG.md` et `docs/wiki/starter-packs.md`, à des lignes différentes. Sans rebase. |
| B. Empilée sur `fix/v1b-old-defects` | Après le squash de PR 1, `git rebase --onto master <tête PR 1>` | Permet de commencer T4 pendant la revue de PR 1, mais rien n'en a besoin. |

**Recommandation : A.** Contrairement à v1-a, où T13 et T14 avaient besoin du code de PR 1, rien ici ne justifie l'empilement. `lead` la prend sous mandat (ni texte ni conception).

## 2. PR 1 : tâches

### T1 (adapter-specialist) — B1 : `resolve_real` suit un `..` après une composante absente (#367)

Fichiers :
- `crates/armadai/src/linker/manifest.rs` (`resolve_real` et ses tests) ;
- le fichier de tests d'intégration de `unlink` qui forge déjà des manifestes (à trouver par `/usr/bin/grep -ln created_dirs crates/armadai/tests`) ;
- `CHANGELOG.md`.

**Étape de mesure (avant tout code) : gravité.**
- [ ] Écrire d'abord le test d'intégration du critère 2 (ci-dessous) sur le code de `master` et le lancer.
- [ ] Rapporter la sortie entière de `unlink`, son code de retour, et si `<outside>/f` existe encore.
- [ ] Rejouer la même chose depuis la racine non canonique, pour dire si l'alias cache le défaut.
- [ ] Faire de même avec `link` (suppression d'un fichier périmé, `cli/link.rs:540-544`) si un cas se forge simplement ; sinon le dire.

La gravité mesurée décide la section du CHANGELOG : `### Security` si un fichier hors du projet est supprimé, `### Fixed` sinon.

**Conception.** Diagramme de la nouvelle résolution :

```mermaid
stateDiagram-v2
  [*] --> Reel: racine canonique de joined
  Reel --> Reel: Normal(n), real/n existe -> real = canonicalize(real/n)
  Reel --> Reel: ParentDir -> real = real.parent()
  Reel --> Absent: Normal(n), real/n n'existe pas -> pending = [n]
  Absent --> Absent: Normal(n) -> pending.push(n)
  Absent --> Absent: ParentDir, pending a plus d'un élément -> pending.pop()
  Absent --> Reel: ParentDir, pending a un élément -> pending vidé
  Reel --> Lexical: canonicalize échoue (droits)
  Lexical --> [*]: resolve(project_root, field)
  Reel --> [*]: real
  Absent --> [*]: real + pending
```

- [ ] Signature inchangée : `pub fn resolve_real(project_root: &Path, field: &Path) -> PathBuf`.
- [ ] Les composantes de `joined` sont parcourues une à une, avec `real: PathBuf` (canonique) et `pending: Vec<OsString>` (la queue absente) :
  - `Prefix`/`RootDir` : `real` = cette racine ;
  - `CurDir` : sautée ;
  - `ParentDir` : si `pending` n'est pas vide, `pending.pop()` (une composante absente n'est pas un lien) ; sinon `real = real.parent()` (sur un chemin canonique, c'est le parent physique, comme le noyau) ;
  - `Normal(n)` : si `pending` n'est pas vide, `pending.push(n)`. Sinon, si `real.join(n).exists()`, `real = canonicalize(real.join(n))` ; un échec de cette canonicalisation (droits) déclenche le repli `resolve(project_root, field)`, comme le dit la doc actuelle. Si le chemin n'existe pas (absent, lien pendant, `ENOTDIR`), `pending.push(n)`.
- [ ] Un `joined` relatif (`project_root` relatif) rend `resolve(project_root, field)`, comme le repli actuel.
- [ ] Mettre à jour la doc de la fonction : la reprise de la résolution réelle quand `pending` se vide, et la raison (#367).
- [ ] Compatibilité (spec § 3). Sans `..` après une composante absente, le résultat est celui d'aujourd'hui :
  - préfixe existant canonicalisé, puis queue ajoutée ;
  - `link/..` dans le préfixe existant résolu physiquement, comme `canonicalize` le faisait.

  Les tests existants de `resolve_real`, `is_trusted`, `root_confirmed`, `decide_created_dir` et de `unlink` restent verts, sans retouche, sauf celui de la ligne 2076 ci-dessous.

Tests :
- `resolve_real_normalizes_a_parent_escape_through_a_missing_intermediate` (`manifest.rs:2076`) : l'attente devient `std::fs::canonicalize(root).unwrap().join("b")` (§ 0.3, macOS). Mutation : retirer le `pending.pop()` du `ParentDir` → rouge.
- `resolve_real_follows_a_link_reached_after_a_missing_component_is_cancelled` (unitaire, `#[cfg(unix)]`) : `root/link` → `<tmp>/outside` ; `resolve_real(root, "x/../link/f")` == `canonicalize(outside).join("f")` (égalité). Mutations :
  - l'algorithme de la spec (lexical sans reprise après la première absence) → rouge ;
  - l'ancienne fonction → rouge.
- Critère 2, intégration `unlink_refuses_an_entry_that_reaches_a_link_through_a_cancelled_missing_component` (`#[cfg(unix)]`) :
  - le projet est dans un `tempdir` canonicalisé, et `unlink` y est lancé (`current_dir` canonique) ;
  - `.claude/link` → dossier hors du projet qui contient `f` (contenu `outside-content`) ;
  - le manifeste est écrit par un vrai `link`, puis on y ajoute une entrée `Created`, `path: .claude/x/../link/f`, digest `sha256:` de `outside-content` ;
  - attendu : la ligne de refus exacte (`resolves outside its trusted root`, raison `FilesystemDiverged`, ligne entière comparée), `f` toujours présent avec son contenu, et le code de sortie d'un refus (la ligne de bilan `… were refused`).

  Mutation : l'ancien `resolve_real` → rouge si la mesure a montré la suppression. Sinon le test reste un test de libellé, et la mutation se rapporte telle quelle.
- Critère 1, intégration `unlink_names_the_root_for_a_created_dir_spelled_through_an_alias_and_a_cancelled_component` (`#[cfg(unix)]`) :
  - alias = un lien `<tmp>/alias` → racine canonique du projet, fait à la main, pour que le test morde aussi sous Linux ;
  - `created_dirs: ["<tmp>/alias/x/../.claude"]`, `x` absent ;
  - attendu : la ligne exacte `refused: recorded directory '<tmp>/alias/x/../.claude' for target 'claude' names the target's own root — ignoring it; the manifest may be corrupt or forged`, rien de supprimé.

  Mutation : l'ancien `resolve_real` → rouge (la ligne devient celle de `resolves outside … something on the filesystem does`).
- [ ] CHANGELOG, section `## Unreleased` (`### Security` ou `### Fixed` selon la mesure) : une ligne qui dit le cas (un manifeste forgé à `..` après un dossier absent) et l'effet mesuré (#367).
- Commit : `fix(unlink): resolve a parent component after a missing one against the real filesystem (#367)`.

### T2 (cli-specialist) — B3 : `config.yaml.lock` (#489)

Fichiers :
- `crates/armadai/src/cli/config.rs` ;
- `crates/armadai/src/file_lock.rs` (la doc du module seulement) ;
- `crates/armadai/tests/starters_dir_edit.rs` ;
- `CHANGELOG.md`.

- [ ] Dans `cli/config.rs` :
  ```rust
  /// Serialises the read-modify-write of config.yaml (#489): a sibling file, never the
  /// config itself (it is replaced by rename), never deleted. Held until dropped.
  fn lock_config() -> anyhow::Result<std::fs::File>
  ```
  - Le fichier est `app_config::config_dir().join("config.yaml.lock")`, à côté du **chemin nominal** `config_file_path()`. Il n'est jamais placé à côté de la cible d'un lien `config.yaml` : un `config.yaml` lié vers un dépôt de dotfiles n'y laisse pas de fichier, et deux appels voient le même verrou parce qu'ils lisent le même `config_dir()`.
  - `std::fs::create_dir_all(config_dir)`, nécessaire pour `an_absent_file_is_created` ; puis `OpenOptions::new().read(true).write(true).create(true).truncate(false)` avec `O_NOFOLLOW` sous Unix (`std::os::unix::fs::OpenOptionsExt::custom_flags(libc::O_NOFOLLOW)`), pour qu'un lien posé à sa place ne soit pas suivi.
  - Toute erreur de création ou d'ouverture prend le contexte **existant** `cannot write next to {config_file_path}`, le même que `write_atomic`. Aucun texte nouveau, et `a_read_only_directory_is_refused_untouched` garde son attente.
  - Puis `crate::file_lock::lock_exclusive(&file)` sous le même contexte.
- [ ] `starters_dir_add` et `starters_dir_remove` : `let _lock = lock_config()?;` **avant** `try_load_user_config()`, gardé jusqu'à la fin de la fonction (après `save_starters_dirs`). Le verrou est pris aussi dans les cas sans écriture (doublon, absent), parce que la lecture doit être sous le verrou. Les contrôles de `save_starters_dirs` (lien, propriétaire, `nlink`) sont inchangés.
- [ ] `starters-dir list` ne verrouille pas : l'écriture par renommage est atomique.
- [ ] `file_lock.rs` : la doc du module nomme ses deux appelants (journal et config), sans changer le code.
- [ ] Hors Unix : même non-op que `file_lock.rs`, déjà marqué `shortcut:`.

Tests (`starters_dir_edit.rs`, `#[cfg(unix)]`) :
- `concurrent_adds_keep_every_directory` : 5 tours, chacun dans un `tempdir` neuf avec `setup(CONFIG)`.
  - Chaque tour lance 10 `armadai config starters-dir add /opt/conc-<i>` par `spawn()` (même environnement que `run`), puis les attend tous.
  - Attendu : tous réussissent, et l'ensemble trié des lignes `- /opt/conc-*` de `cfg/config.yaml` égale exactement les 10 attendues. Les autres octets de `CONFIG` sont gardés, comparés comme dans `add_and_remove_keep_every_other_byte`.
  - Mutation : retirer l'appel à `lock_config()` dans `starters_dir_add` → rouge. Le constructeur lance le test muté 5 fois et rapporte combien de passes rougissent ; si une passe reste verte, passer à 20 processus et le rapporter.
- `concurrent_removes_leave_none` : la config de départ porte 10 dossiers ; 10 `remove` simultanés, 5 tours. Attendu : le contenu final égale octet pour octet celui qu'écrit un `remove` séquentiel des 10 (mesuré par le test lui-même dans un `tempdir` témoin). Mutation : retirer le verrou de `starters_dir_remove` → rouge.
- Verrou non suivi : `cfg/config.yaml.lock` est un lien vers `<tmp>/elsewhere` (absent). `add` échoue et sa stderr contient la ligne `cannot write next to <cfg>/config.yaml` ; `<tmp>/elsewhere` n'existe pas, et `config.yaml` est inchangé. Mutation : retirer `O_NOFOLLOW` → rouge (`elsewhere` est créé).
- Les tests existants du fichier restent verts, sans retouche.
- [ ] Le constructeur lance le fichier `--test starters_dir_edit` 5 fois de suite et rapporte les 5 sorties.
- [ ] CHANGELOG `### Fixed` : deux `config starters-dir add|remove` simultanés ne perdent plus d'ajout ; un fichier `config.yaml.lock` apparaît dans le dossier de config et n'est jamais supprimé (#489).
- Commit : `fix(config): lock config.yaml while starters-dir edits it (#489)`.

### T3 (schema-specialist) — B4 : clé longue pour une URL qui a une majuscule (#492)

Fichiers : `crates/armadai-core/src/registries.rs`, `docs/wiki/starter-packs.md`, `CHANGELOG.md`.

**Étape de mesure (avant tout code).**
- [ ] Sur le code inchangé, lire la clé de `https://github.com/github/awesome-copilot.git`, par un test temporaire qui l'imprime, retiré ensuite. Elle sert de valeur figée ci-dessous.
- [ ] `/usr/bin/grep -rn 7d70fef7 .` (hors `target/`) : rapporter chaque site de l'ancienne clé de `Dr0drigues` (tests, docs, fixtures).

- [ ] `is_plain_url` : dans `rest`, `c.is_ascii_lowercase() || c.is_ascii_digit()` remplace `c.is_ascii_alphanumeric()`, dans le `all` comme dans les `starts_with` et `ends_with`. La doc de la fonction dit pourquoi : sur APFS ou NTFS, deux préfixes qui ne diffèrent que par la casse nomment le même dossier (#492). `cache_key` ne change pas.

Tests (`registries.rs`) :
- `cache_key_of_a_plain_url_is_unchanged` : l'URL devient `https://github.com/github/awesome-copilot.git`, avec la valeur mesurée ci-dessus (égalité). Ce test garde le sens « une URL en minuscules garde son dossier ». Mutation : changer le format court (`{prefix}-{hash:08x}` → `{prefix}~{hash:08x}`) → rouge.
- `cache_key_of_a_url_with_an_uppercase_letter_is_long` : `cache_key("https://github.com/Dr0drigues/armadai-starters")` égale la valeur mesurée après le changement (`https___github.com_Dr0drigues_armadai-starters~<32 hex>`, SHA-256 stable). Mutation : revenir à `is_ascii_alphanumeric` → rouge.
- `cache_keys_differ_beyond_case` : paires (`https://example.com/Org/Repo`, `https://example.com/org/repo`) et (`https://github.com/A/b`, `https://github.com/a/b`) ; `cache_key(a).to_lowercase() != cache_key(b).to_lowercase()` (règle de comparaison sans égard à la casse). Mutation : revenir à `is_ascii_alphanumeric` → rouge (les deux clés courtes ne diffèrent que par la casse).
- `cache_key_keeps_forged_collisions_apart_by_construction` reste vert, sans retouche.
- [ ] Les tests d'intégration appellent `cache_key()` et suivent d'eux-mêmes. Les sites de `7d70fef7` relevés plus haut sont mis à jour.
- [ ] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- [ ] Doc `starter-packs.md` (paragraphe du cache, l.100-104) : une phrase. Le dossier d'une source garde un nom lisible ; une URL qui contient une majuscule prend un nom suivi d'un condensat long, pour que deux sources qui ne diffèrent que par la casse ne partagent jamais un dossier sur un disque insensible à la casse.
- [ ] CHANGELOG `### Changed`, sur le modèle de la ligne #544. Une source dont l'URL contient une majuscule (dont la source par défaut `github.com/Dr0drigues/armadai-starters`) change de dossier de cache et se resynchronise une fois. L'ancien dossier n'est ni supprimé ni relu ; il reste sous `registry/starters/` ou `registry/packs/` du dossier de config, à supprimer à la main (#492).
- Commit : `fix(core): give a source url with an uppercase letter the long cache key (#492)`.

## 3. PR 2 : tâches (`fix/v1b-archives-messages`, depuis `master` après fusion de PR 1)

### T4 (schema-specialist) — B6 : `printable` et `printable_text`

Fichiers : `crates/armadai-core/src/starter.rs`.

- [ ] Fonction privée `fn unsafe_for_terminal(c: char) -> bool`. Elle rend vrai pour `c.is_control()` et pour `'\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}'`. La liste est écrite à la main (`std` n'a pas la catégorie Cf) ; une ligne de commentaire le dit.
- [ ] `pub fn printable(text: &str) -> String` : échappe ce que `unsafe_for_terminal` désigne, sous la forme inchangée `escape_unicode` (`\u{202e}`).
- [ ] `pub fn printable_text(text: &str) -> String` : comme `printable`, mais `\n` et `\t` passent. La doc dit que c'est pour la sortie multi-ligne d'un outil, et qu'un `\r` reste échappé parce qu'il peut effacer une ligne.

Tests (`starter.rs`) :
- `printable_escapes_every_bidi_and_invisible_point` : boucle sur **chaque** point de la liste (U+200B à 200F, 2028, 2029, 202A à 202E, 2066 à 2069, FEFF). Pour chacun, `printable(&format!("a{c}b"))` égale `format!("a{}b", c.escape_unicode())`. La boucle est construite à partir des bornes écrites dans le test, pas de la fonction.

  Mutation : retirer une plage (par exemple `2066..=2069`) → rouge. Le constructeur mute chaque plage, une à la fois, et rapporte les 5 rouges.
- `printable_keeps_the_neighbours` : U+200A, U+2027, U+2030, U+206A, `é`, `→` passent tels quels (égalité). Mutation : élargir une plage (`2027..=2029`) → rouge.
- `printable_text_keeps_newline_and_tab_only` : `printable_text("l1\nl2\tx\r\u{1b}[31m\u{7}\u{202e}")` == `"l1\nl2\tx\\u{d}\\u{1b}[31m\\u{7}\\u{202e}"` (égalité). Mutations :
  - laisser passer `\r` → rouge ;
  - échapper `\n` → rouge.
- `printable_text_is_idempotent` : `printable_text(printable_text(s)) == printable_text(s)` pour la chaîne ci-dessus, parce que le masquage puis l'échappement peuvent s'appliquer deux fois (§ T6). Mutation : échapper aussi `\` → rouge.
- Le test existant `note_escapes_control_characters` (`init_pack_sources.rs:365`) reste vert.
- [ ] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- Commit : `fix(core): escape bidi and invisible characters in printable text (#502)`.

### T5 (cli-specialist) — B5 : décoder l'échappement de `tar` (#501)

Fichiers : `crates/armadai/src/starters_registry/mod.rs`, `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`, `CHANGELOG.md`, et ce plan (§ 5, consignation de la mesure).

**Étape de mesure (avant tout code) : échappement de bsdtar et de GNU tar.**
- [ ] Dans une copie jetable (`scratch.sh new tarq`), créer `src/` avec des fichiers dont les noms sont :
  - `é.md` (octets `\303\251`) ;
  - `a\b.md` (un vrai `\`) ;
  - `a\101.md` (un vrai `\` suivi de chiffres) ;
  - `t<TAB>x.md` ;
  - `c<ESC>[31m.md` ;
  - `n<LF>x.md` ;
  - `r<CR>x.md`.

  Utiliser `printf` pour les octets.
- [ ] Construire `bsd.tgz` par `tar -czf` et `gnu.tgz` par `gtar -czf`. Les lister avec **les deux** outils dans **les deux** locales (`LC_ALL=C`, `LC_ALL=en_US.UTF-8`) : `LC_ALL=$loc $outil -tzf $archive | od -c`. Cela fait 8 sorties.
- [ ] Rapporter les 8 sorties. Les consigner dans le § 5 de ce plan, dans un commit à part `docs(plan): record how bsdtar and GNU tar escape listed names (#501)`. Questions auxquelles la mesure répond :
  1. chaque outil double-t-il un `\` littéral ?
  2. sous quelle forme imprime-t-il un octet ≥ 0x80, un octet de contrôle, `\n`, `\t`, `\r` ?
  3. un nom à `\n` tient-il sur une ligne ?
- [ ] Supprimer la copie (`scratch.sh rm`).

**Conception** (la garde `archive_entry_is_safe` ne change pas).
- [ ] `fn decode_tar_name(line: &[u8]) -> Option<String>` : parcours des octets. Un `\` suivi de :
  - 3 chiffres octaux dont la valeur est un octet que tar échappe (< 0x20, 0x7F ou ≥ 0x80) → cet octet ;
  - `\` → `\` ;
  - `n`, `t`, `r`, `a`, `b`, `f`, `v` → le caractère ;
  - **toute autre suite**, dont `\101` (un `A` imprimable, que tar n'échappe jamais) → le `\` est gardé tel quel.

  Le résultat est lu en UTF-8 ; s'il n'est pas valide, la fonction rend `None`.

  Raison du « gardé tel quel » : la fonction ne transforme jamais en nom sûr un nom qui contenait un vrai `\`, que l'outil le double ou non. Un `\` resté dans le nom est refusé par la garde inchangée.

  La forme exacte des suites reconnues s'ajuste à la mesure. Si un outil imprime une forme non prévue ici, le constructeur s'arrête et la rapporte avant d'écrire.
- [ ] `list_archive_entries`, branche `tar` seulement (la branche `unzip -Z1` ne change pas) : chaque ligne devient `decode_tar_name(&line).unwrap_or_else(|| String::from_utf8_lossy(&line).into_owned())`. Un nom non décodable garde sa forme brute, qui contient le `\` de l'échappement : il reste refusé, comme aujourd'hui. Les limites (nombre, longueur) s'appliquent aux lignes brutes, comme aujourd'hui.
- [ ] Si la mesure montre qu'un outil coupe un nom à `\n` sur deux lignes, rien ne change pour ce cas : le refus ou l'acceptation d'aujourd'hui est rapporté, sans nouveau traitement.

Tests :
- Unitaire `decode_tar_name_decodes_what_tar_escapes` (`mod archive_tests`). Égalités :
  - `\303\251.md` → `é.md` ;
  - `a\\b` → `a\b` ;
  - `t\tx` → `t<TAB>x` ;
  - `c\033[31m` → `c<ESC>[31m` ;
  - `a\101.md` → `a\101.md` ;
  - `x\` (final) → `x\` ;
  - `\377` → `None`.

  Mutations :
  - décoder tout `\ooo` → rouge sur `a\101.md` ;
  - ne rien décoder → rouge.
- Unitaire `extract_archive_accepts_a_unicode_name_listed_in_the_c_locale` (`#[cfg(unix)]`) : `tar_gz` (`mod.rs:1221`) avec `é.md`, archive construite **et** listée sous `LC_ALL=C`. Le test pose la locale par `env_lock()` et `std::env::set_var`, ou fait passer la locale à `tool()` : le constructeur choisit et le rapporte. Attendu : extraction réussie, `dest/é.md` existe avec son contenu. Mutation : retirer l'appel à `decode_tar_name` → rouge.
- Intégration, critère 5, `pack_sync_accepts_an_archive_with_a_unicode_name_in_the_c_locale` (`pack_cmd.rs`, `#[cfg(unix)]`) :
  - `archive_of` reçoit un fichier `é.md` dans le dossier du pack ;
  - l'archive est construite avec `LC_ALL=C` ;
  - `pack sync` est lancé avec `LC_ALL=C` et le faux `curl` d'`archive_path` ;
  - attendu : code 0, et `é.md` présent dans le dossier extrait du cache (chemin rapporté par le constructeur).

  Mutation : retirer `decode_tar_name` → rouge.
- Intégration, critère 5, `pack_sync_refuses_an_archive_with_a_backslash_name` : même archive avec, en plus, un fichier nommé `..\x`. Attendu : la synchronisation échoue avec la ligne existante `refusing to extract archive <label>: unsafe entry path '..\x' (zip-slip guard)` (ligne entière, dans l'avertissement de `sync_warning`), et rien n'est extrait. Mutation : `decode_tar_name` qui retire tout `\` → rouge.
- [ ] Le constructeur lance ces tests deux fois sous macOS : une fois avec `tar` = bsdtar, une fois avec `PATH` préfixé d'un dossier jetable où `tar` est un lien vers `gtar`. Il rapporte les deux résultats, et la mutation rouge dans **au moins** le cas GNU (celui de la CI). Si bsdtar n'échappe pas en locale C, il le dit : le test ne mord alors que sous GNU, ce qui est le cas de la CI.
- [ ] Doc `starter-packs.md` (contrôles d'archive, l.872-875) : les noms listés par `tar` sont décodés de son échappement avant les contrôles, si bien qu'un nom non ASCII est accepté quelle que soit la locale ; un `\` réel reste refusé.
- [ ] CHANGELOG `### Fixed` (#501).
- Commit : `fix(pack): decode tar's escaping of listed names before the zip-slip guard (#501)`.

### T6 (cli-specialist) — B6 : erreurs et messages de synchronisation (#502)

Dépend de T4 (et de T5 pour le test d'archive). Fichiers :
- `crates/armadai/src/main.rs` (si la question Q1 rend l'option B, recommandée) ;
- `crates/armadai/src/starters_registry/mod.rs` ;
- `crates/armadai/src/skills_registry/sync.rs` ;
- `crates/armadai/tests/pack_cmd.rs`, `crates/armadai/tests/skills_sync.rs`, `crates/armadai/tests/init_pack_sources.rs`, `crates/armadai/tests/models_wiki.rs` ;
- `CHANGELOG.md`.

Règle d'ordre : **masquer d'abord, échapper ensuite**. `printable_text` ne touche pas un `\`, donc un texte déjà échappé l'est une seule fois (test d'idempotence de T4).

**Choix de conception (Q1 pour Dimitri) : où échapper les erreurs.**

Option A, aux sources (ce qu'écrit la spec) :
```mermaid
flowchart LR
  curl["stderr de curl"] -->|"mask + printable_text"| dl["download_to"]
  tar["stderr de tar"] -->|"printable_text"| la["list_archive_entries"]
  ent["nom d'entrée"] -->|"printable"| zs["refus zip-slip"]
  git["stderr de git"] -->|"printable_text"| gf["git_failure"]
  lk["lock, index, versions.yaml"] -->|"printable_text, site par site"| autres["pack/lock.rs, pack/cache.rs, ..."]
  dl --> main["main : Error: {:?}"]
  la --> main
  zs --> main
  gf --> main
  autres --> main
```

Option B, au point unique de sortie des erreurs, plus le masquage à la source :
```mermaid
flowchart LR
  curl["stderr de curl"] -->|"mask_url_secrets"| dl["download_to"]
  tar["stderr de tar"] --> la["list_archive_entries"]
  ent["nom d'entrée"] --> zs["refus zip-slip"]
  git["stderr de git"] --> gf["git_failure"]
  dl --> main["main : Error: + printable_text"]
  la --> main
  zs --> main
  gf --> main
  w["eprintln warn: e"] -->|"printable_text"| term["terminal"]
  main --> term
```

| Option | Coût | Ce qu'on gagne |
|---|---|---|
| A. Échapper chaque erreur à sa source | Une dizaine de sites dans 5 fichiers (`starters_registry`, `pack/lock.rs`, `pack/cache.rs`, `pack/copy.rs`, `pack/effective.rs`), chacun à tester. Un site oublié laisse la classe ouverte (risque nommé par la spec). | Les erreurs hors de la synchronisation ne changent pas. |
| B. Échapper dans `main`, au seul endroit où une erreur atteint le terminal ; les avertissements (`eprintln!`) restent à traiter un par un | `main` rend `ExitCode` et imprime `Error: {}` avec `printable_text(&format!("{e:?}"))`, la forme exacte que Rust imprime aujourd'hui (`Error: {:?}`), code 1 inchangé. Toutes les commandes en profitent : une erreur qui portait un `\e` brut le montre désormais en `\u{1b}`. | La classe est fermée pour les erreurs, de toutes les commandes, sans liste à tenir. Le texte ne change pas (`\n` gardé, donc `Caused by:` intact ; `models_wiki.rs:144` reste égal). |

**Recommandation : B.** C'est la règle « supprimer la primitive tentante » appliquée au point de sortie. La spec craignait qu'un site oublié laisse la classe ouverte, et B lui enlève son objet pour les erreurs. Avant d'écrire, le constructeur vérifie qu'aucune erreur ne porte volontairement un style ANSI : `/usr/bin/grep -rn 'bail!\|anyhow!\|context(' crates/armadai/src | /usr/bin/grep -n '{w}\|anstyle\|\\x1b\|\\u{1b}'` ne doit rien rendre. Il rapporte la sortie ; si une erreur en porte, il s'arrête et le rapporte. La suite de la tâche est écrite pour B ; avec A, le constructeur remplace l'étape `main` par la liste de sources du diagramme A et ajoute un test par site.

Étapes (B) :
- [ ] `main.rs` : `fn main() -> std::process::ExitCode`. En cas d'erreur, `eprintln!("Error: {}", armadai_core::starter::printable_text(&format!("{e:?}")))` puis `ExitCode::FAILURE` (= 1, ce que donne aujourd'hui `Termination` pour `Err`).
- [ ] `download_to` : la stderr de `curl` passe par `mask_url_secrets(stderr.trim(), url)` (critère 7 sur tous les chemins, dont `models sync` et `update`). `shown` est déjà `redact_url`.
- [ ] `sync_warning` : rend `printable_text(&mask_url_secrets(&line, url))`. En profitent `sync_starters`, `pack/mod.rs:140` et `714`, `cli/pack.rs:352`, `cli/init.rs:390`.
- [ ] `starters_registry/mod.rs:84-87` (avertissement d'historique réécrit) : `printable(&redact_url(url))`.
- [ ] `skills_registry/sync.rs:97-101` : la ligne `warn: failed to sync …` entière passe par `printable_text`, après le masquage existant. `:126` (`Cloned {}`) : `printable(&redact_url(url))`.
- [ ] Inventaire des `println!` du chemin de synchronisation qui citent une URL, un nom venu d'une source ou une stderr :
  ```
  /usr/bin/grep -n 'println!' crates/armadai/src/starters_registry/*.rs crates/armadai/src/skills_registry/*.rs crates/armadai/src/pack/mod.rs crates/armadai/src/pack/cache.rs
  ```
  Rapporter chaque ligne avec son verdict (sûre à la source, ou passée par `printable`).
- [ ] Vérifier que le `--` devant les arguments de `git` (`sync.rs:112`) est toujours là.

Tests :
- `download_to_masks_and_escapes_curl_stderr` (unitaire, `mod archive_tests`) :
  - `fake_curl` dont le corps écrit sur stderr `curl: (22) https://h/a.tar.gz?sig=SECRETSECRET` puis, sur une deuxième ligne, `second\r\e[31m\a`, et sort en 22 ;
  - l'erreur de `download_to`, passée par `printable_text` comme le fera `main`, égale la chaîne entière attendue (`?***`, `\n` gardé, `\u{d}\u{1b}[31m\u{7}`).

  Mutation : retirer le masque de `download_to` → rouge (`SECRETSECRET`).
- Critères 6 et 7, `pack sync` : `sync_escapes_and_masks_a_failing_archive_source` (`pack_cmd.rs`, `#[cfg(unix)]`) :
  - source archive `https://example.com/a\u{1b}[31m\u{202e}b.tar.gz?sig=SECRETSECRET` dans `registries.yaml` ;
  - faux `curl` qui sort en 22 et écrit sur stderr une ligne avec `\e[31m`, `\a`, `\r`, U+202E et l'URL entière.
  - Attendu :
    - les octets de la stderr ne contiennent ni `0x1b`, ni `0x07`, ni `\r`, ni la suite UTF-8 de U+202E, ni `SECRETSECRET` ;
    - ils contiennent `\u{1b}` et `\u{202e}` ;
    - la ligne `  warn: failed to sync starter source …` est comparée entière.

  Mutations :
  - `sync_warning` sans `printable_text` → rouge ;
  - `printable` sans la plage `202A..=202E` → rouge.
- Critère 6, `pack add` : `add_escapes_a_failing_source` (`pack_cmd.rs`) : même source, via `pack add`. L'erreur arrive à `main` par `sync_or_stop` ; attendu : mêmes absences d'octets, et la ligne `Error: …` comparée entière. Mutation : retirer `printable_text` de `sync_warning` **et** de `main` → rouge ; retirer seulement celle de `main` → vert, ce qui est attendu puisque `sync_warning` échappe déjà. Le constructeur rapporte les deux.
- Critère 6, `init --pack` : `init_pack_escapes_a_failing_source_warning` (`init_pack_sources.rs`, sur le modèle de `note_escapes_control_characters`) : une source utilisateur qui échoue avec la même URL. Attendu : la ligne d'avertissement entière, sans octet interdit. Mutation : `sync_warning` sans `printable_text` → rouge.
- Critères 6 et 8, `skills sync` : `sync_escapes_git_stderr_and_keeps_its_lines` (`skills_sync.rs`) :
  - faux `git` sur `PATH` qui sort en 128 et écrit `fatal: one\e[31m\u{202e}` puis `hint: two` sur deux lignes ;
  - attendu : la sortie contient les deux lignes, la deuxième égale à `hint: two`, et `\u{1b}[31m\u{202e}` sur la première, sans octet interdit.

  Mutations :
  - retirer `printable_text` de `sync_all` → rouge ;
  - remplacer `printable_text` par `printable` → rouge (le `\n` devient `\u{a}`, critère 8).
- Erreur à `main` (B) : `models_sync_escapes_curl_stderr` (`models_wiki.rs`, faux `curl` existant) : stderr `curl: (6) a\e[31mb`. Attendu : la stderr entière égale `Error: models sync failed, … curl: (6) a\u{1b}[31mb\n`, au format de `:144`. Mutation : revenir à `fn main() -> anyhow::Result<()>` → rouge. `models_wiki.rs:144` reste vert.
- Nom d'entrée d'archive (dépend de T5) : `pack_sync_escapes_an_unsafe_entry_name` (`pack_cmd.rs`) : archive avec un fichier nommé `..\<ESC>[31m.md` construite sous `LC_ALL=C`. Attendu : refus zip-slip, et la ligne entière montre `'..\\u{1b}[31m.md'`. Le `\` réel reste un `\`, l'ESC devient `\u{1b}`. Mutation : retirer `printable_text` de `sync_warning` → rouge.
- [ ] CHANGELOG `### Security` : les URL, noms d'entrée et sorties d'outils cités dans les erreurs et les avertissements de synchronisation n'envoient plus de caractère de contrôle ni de présentation bidirectionnelle au terminal (forme `\u{…}`) ; la stderr de `curl` est masquée (#502).
- Commit : `fix(cli): escape control and bidi characters in errors and sync warnings (#502)`.

### T7 (cli-specialist) — B6 : avertissements de `pack` et `init` (#502)

Dépend de T4. Fichiers : `crates/armadai/src/cli/pack.rs`, `crates/armadai/src/pack/cache.rs`, `crates/armadai/src/cli/init.rs`, `crates/armadai/tests/pack_cmd.rs`.

Liste vérifiée des sites (lu le 2026-12-02 ; numéros de `24599f9`, à retrouver par leur texte) :

| Site | Ce qu'il cite | Traitement |
|---|---|---|
| `cli/pack.rs:295` `warn: {err}` | `real_url` : source de `project.yaml` ou du lock, déjà masquée | `printable_text` |
| `cli/pack.rs:327` | `source::recorded`, `e.name` (lock) | `printable_text` sur la ligne |
| `cli/pack.rs:433` | erreur de `mask_*_secrets` (serde peut citer une valeur du lock) | `printable_text` |
| `cli/pack.rs:613` | `lock::read` (serde cite une valeur du fichier) | `printable_text` |
| `cli/pack.rs:669`, `718` | `keep_commit` : commit du manifeste ou du lock, ou stderr de `git` | `printable_text` |
| `cli/pack.rs:733` | `ensure_snapshot_in` : nom, version, stderr de `tar`, nom d'entrée, lien | `printable_text` |
| `cli/pack.rs:748`, `755`, `763` | tag et nom du lock, `tag_moved` | `printable_text` |
| `pack/cache.rs:45`, `230` | erreur serde sur un index ou un `versions.yaml` venus de la source | `printable_text` |
| `pack/cache.rs:291` | nom de pack invalide venu de la source | `printable` sur `{name}` |
| `cli/init.rs:273`, `296` | `agent '{name}'`, `skill '{name}'` du `pack.yaml` | `printable` sur `{name}` et `src.display()` |
| `cli/init.rs:488` | déjà `printable(redact_url)` à la source ; `pack_name` = argument tapé | inchangé |

- [ ] Chaque ligne du tableau. Le texte du message ne change pas : seule la valeur interpolée, ou la ligne entière, passe par la fonction. Le constructeur relit chaque site, confirme ou corrige le tableau, et ajoute tout `eprintln!`/`println!` de ces trois fichiers qui cite une valeur venue d'une source, d'un lock ou d'un outil et qui manque au tableau.

Tests :
- `sync_escapes_an_invalid_pack_name_from_the_index` (`pack_cmd.rs`) : un index d'archive (`armadai-packs.yaml`) qui déclare un pack nommé `bad\u{1b}[31m`. Attendu : la ligne `  warn: pack bad\u{1b}[31m has an invalid name or version id: bad\u{1b}[31m` entière, sans octet `0x1b`. Mutation : retirer `printable` à `pack/cache.rs:291` → rouge.
- `sync_escapes_an_unknown_source_from_the_lock` (`pack_cmd.rs`) : lock écrit à la main dont la `source` contient `\u{202e}`, absente de `registries.yaml` (site 295). Attendu : la ligne `warn:` entière, `\u{202e}` visible, sans l'octet. Mutation : retirer `printable_text` au site 295 → rouge.
- Les autres sites sont relus par `guardian` contre le tableau. Ce plan ne demande pas de test par site : le déclenchement de chaque erreur (commit invalide, serde) coûterait une fixture par site, pour une ligne d'appel identique. Le constructeur rapporte cette limite.
- Commit : `fix(pack): escape values read from sources and locks in pack and init warnings (#502)`.

### T8 (schema-specialist) — B2 : `validate` refuse `registries:` (#479)

Fichiers : `crates/armadai/tests/validate_new_format.rs`, `docs/wiki/project-format.md`, `CHANGELOG.md`.

**Étape de mesure.**
- [ ] Lancer `armadai validate` (binaire reconstruit, `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés) sur un projet minimal dont `project.yaml` porte `registries:\n  starters:\n    - https://example.com/s.git`.
- [ ] Rapporter la stderr et le code de sortie exacts. La forme déduite au § 0.3 se confirme ou se corrige ici.

- Test `validate_refuses_a_registries_key_in_project_yaml` (`validate_new_format.rs`) : code de sortie non nul, et la ligne de diagnostic mesurée comparée **entière** (`project.yaml:<l>:<c>: error[invalid-yaml]: unknown field `registries`, …`). Mutation : ajouter à `Manifest` un champ `#[serde(default)] registries: Option<serde_json::Value>` → rouge. Retirer la mutation et vérifier `git diff --stat crates/armadai-model` vide.
- [ ] `project-format.md` (après la l.664) : une phrase. `validate` refuse une clé `registries:` dans `project.yaml` (`invalid-yaml`, clé inconnue) ; les registres se déclarent dans le `registries.yaml` de l'utilisateur, décrit plus bas.
- [ ] CHANGELOG `### Changed` : les registres de projet ne sont pas repris dans le nouveau format (abandon assumé) ; `migrate` les rapporte et dit quoi coller dans `registries.yaml` ; `validate` refuse la clé (#479).
- Après la fusion, `lead` ferme #479 en citant cette ligne du CHANGELOG et `project-format.md`.
- Commit : `test(validate): pin the refusal of a registries key in project.yaml (#479)`. La doc et le CHANGELOG vont dans un commit `docs: say where project registries go now (#479)`, un seul type par sujet.

## 4. Essai réel (préparé par `validator`, script `essai.sh`)

Un seul script par PR. Il isole `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` dans une copie jetable, joue chaque bloc, compare la sortie attendue et imprime un résumé à coller.
- PR 1 :
  - (B3) 10 `armadai config starters-dir add /opt/essai-<i>` lancés ensemble, puis `armadai config starters-dir list` : 10 lignes ; 10 `remove` ensemble : 0 ligne. Les deux, 5 fois.
  - (B4) `armadai pack add` (ou `init --pack`) d'une source archive locale servie par un faux `curl`, dont l'URL a une majuscule : le dossier de cache a le suffixe `~<32 hex>`.
  - (B1) Le manifeste forgé du critère 2 : `armadai unlink` refuse, et le fichier extérieur est présent.
- PR 2 :
  - (B5) un projet dont la source archive (faux `curl`) contient `é.md` ; `LC_ALL=C armadai pack sync` réussit et le fichier est dans le cache.
  - (B6) la source à `\e[31m` et U+202E : la sortie passée par `od -c` ne montre ni `033` ni `342 200 256`.

## 5. Mesures consignées en cours de lot

(À remplir par T5 : les 8 listages de l'étape de mesure, avec la commande, l'outil et la locale.)

## Questions pour Dimitri

1. **Q1, B6 : où échapper les erreurs.** Bloque T6. Diagrammes au § 3, T6.
   - A. À chaque source (ce qu'écrit la spec) : une dizaine de sites dans 5 fichiers, un test par site. Un site oublié laisse la classe ouverte.
   - B. Dans `main`, au point unique où une erreur atteint le terminal (`Error: {e:?}` passé par `printable_text`). Le texte et le code de sortie ne changent pas. Toutes les commandes en profitent : une erreur qui portait un caractère de contrôle brut le montre désormais en `\u{…}`. Les avertissements restent traités un par un (T6, T7).
   - **Recommandation : B.** Elle ferme la classe pour les erreurs sans liste à tenir ; le seul effet visible, sur toutes les commandes, est la forme d'échappement déjà admise par la spec.
