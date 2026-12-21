# Plan du lot v1-b : défauts anciens

Spec : `docs/superpowers/specs/2026-12-02-lot-v1b-old-defects-design.md` (B1 à B6, 10 critères). Cadre : réponse de `framer` du 2026-12-02. Worktree `<worktree>` (`fix/v1b-old-defects`, master `24599f9` + spec `e158145`).

Les faits de ce plan ont été relevés par des agents `Explore` en lecture seule le 2026-12-02. Chaque fait est marqué **lu** (code ou doc lus), **mesuré** (sortie de commande vue) ou **déduit**. Ce qui reste à mesurer est une étape de mesure **en tête de la tâche** : le constructeur l'exécute avant d'écrire du code et rapporte la sortie.

## 0. Contraintes globales

### 0.1 Décisions de Dimitri (2026-12-02, mot pour mot)

- #479 : « Abandon assumé (Recommandé) » : pas de changement de modèle ; un test fige le refus de `registries:` par `validate` ; l'issue est fermée en citant le CHANGELOG et la doc.
- #492 : « Clé longue si majuscule (Recommandé) » : clé courte seulement pour une URL simple toute en minuscules ; l'ancien dossier reste ; une ligne dans les notes de version.
- #501 : « Décoder l'échappement (Recommandé) » : décoder l'échappement de tar avant la garde ; la garde ne change pas.
- B3 : « config.yaml.lock (Recommandé) » : un fichier voisin, jamais supprimé, verrouillé par `file_lock.rs`.
- B6 : « Garder \n et \t (Recommandé) » : `printable_text` laisse passer `\n` et `\t`, et échappe `\r`, `\e` et le reste.
- B6, où échapper les erreurs (Q1 du plan) : « À chaque source ». C'est l'option A du plan (la recommandation était B, au point de sortie `main`) : chaque message échappe la valeur qu'il cite, là où il la cite ; `main` (`Error: {e:?}`) ne change pas. T6 et T7 sont écrites pour A ; l'option B est écartée (§ 3, règles communes à T6 et T7).
- Règle outil tiers : « Intégrations seulement (Recommandé) » : `tar` et `unzip` tournent pour de vrai sur une archive locale ; `curl` et `git` distant sont simulés.
- Règles de test : un test de concurrence est répété 5 fois et muté en retirant le verrou ; un nom de dossier de cache est comparé sans égard à la casse.
- Mandat : fusion sur CI verte après revue et validation. L'essai réel passe par un script (`essai.sh`) que prépare `validator` (§ 4).
- Décision de `lead` sous mandat (journal, 2026-12-02) : la PR 2 `fix/v1b-archives-messages` part de `master` après la fusion de la PR 1 (option A du § 1).
- Q2 du plan, B6 hors du chemin de synchronisation : « Issue de suite (Recommandé) ». Les messages de `link`, `pack update`, `pack pin` et `models sync` relevés à la fin de T7 vont à l'issue #594, hors de ce lot.

- Après la revue de branche de la PR 1 (2026-12-02) : ligne `### Security` de #367, « Dire « dépôt cloné » (Recommandé) » ; impact de #492 à la mise à jour, « Relire l'ancien dossier (Recommandé) » (T3b) ; URL à fragment, « Étendre le repli (Recommandé) », en mesurant d'abord (T3c) ; « ok pour la rc.16 après la PR 1 ».
- 2026-12-03, après l'approbation de T4 (suggestion de `guardian`) : U+00AD, U+061C, U+180E et U+2060–U+2064 entrent dans la liste qu'échappent `printable` et `printable_text`. Réponse : « Les ajouter (Recommandé) » (T4b).

Ordre des réponses au journal (2026-12-02) : spec Q1 #479, Q2 #492, Q3 #501 (16:30) ; règle outil tiers, règles de test, cadre Q1 B3 verrou et Q2 B6 sortie des outils (16:32) ; plan Q1 B6 « À chaque source » (16:50) ; plan Q2 B6 « Issue de suite » (17:04).

### 0.2 Règles applicables (armadai-rules)

- Barrière complète, code retour lu, sans tube : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`. `CARGO_TARGET_DIR=<worktree>/target`.
- `armadai-core` change en T3 et T4 : `cd frozen/armadai-audit && cargo check --all-targets && cargo test`. **Lu** : `frozen/armadai-audit` n'appelle ni `cache_key` ni `printable`, mais il dépend du crate : le contrôle reste obligatoire.
- Aucune dépendance et aucun paquet nouveau : `Cargo.lock` reste inchangé (critère 10). `libc` est déjà déclaré dans `crates/armadai` (unix).
- Aucun `unsafe` nouveau : B3 appelle `file_lock::lock_exclusive`, qui porte le seul `unsafe` du verrou.
- Chaque test ajouté ou changé est muté : la mutation est nommée dans la tâche, le rouge est vu, la restauration se fait avec `touch`, et `cargo build` précède tout essai au binaire. Fixtures à valeurs distinctes ; les assertions comparent des lignes entières, jamais un `contains` qu'autre chose satisferait.
- `--bin armadai` ou `--test <nom>`, toujours `--no-fail-fast` ; `env_lock()` n'est pas réentrant.
- Aucun test réseau : faux `curl` (`fake_curl`, `starters_registry/mod.rs:851` ; `archive_path`, `tests/pack_cmd.rs:1180` ; `Env::with_config`, `tests/init_pack_sources.rs:26`) et faux `git` sur `PATH` (`fake_git`, `tests/pack_cmd.rs:336` et `tests/skills_sync.rs:13`). `tar` et `unzip` sont les vrais.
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
- **Lu** (avant T3) : `cache_key_of_a_plain_url_is_unchanged` (`:587`) figeait `https___github.com_Dr0drigues_armadai-starters-7d70fef7` ; cette URL a une majuscule et change de clé. Ce n'est qu'une donnée de test : **il n'y a pas de source de starters par défaut** (relevé `Explore` du 2026-12-02 : `effective_starter_sources`, `starters_registry/mod.rs:28`, ne prend que les sources de l'utilisateur et du projet ; les seules sources par défaut codées en dur sont celles des skills, `skills_registry/sync.rs:10-15`).
- **Lu** : `cache_key_keeps_forged_collisions_apart_by_construction` (`:438`) garde `-<8 hex>` pour `https://github.com/github/awesome-copilot.git` et `https://example.com/a-b/c.tar.gz`, toutes deux en minuscules, et attend déjà la clé longue pour `HTTPS://example.com/a`.
- **Lu** : la clé n'est écrite dans **aucun document**. Les sources sont :
  - `pack.lock` (`pack/lock.rs:14-30`) porte la source, pas la clé ;
  - `pack-referents.yaml` (`pack/referents.rs:11-16`) porte le projet ;
  - le manifeste (`InstalledPack.source`) porte l'URL ou le dossier.

  La clé ne nomme que des dossiers : le cache, `versions.yaml` sous `packs/<clé>/` et les dossiers de transit `.armadai-staging-<clé>+<rand>`, que `sweep_orphans` relit par `split_once('+')` (`~` y reste sans effet). **Conséquence** : aucun document de rc.15 à relire. Seul l'ancien dossier reste sur disque ; depuis T3b et T3c, il est relu (jamais écrit) jusqu'au prochain `pack sync`.
- **Lu** : la doc ne décrit pas la forme de `<clé>`. Le CHANGELOG #544 (section `## Unreleased`, Security) donne le modèle de la ligne de renommage.

**B5 (tar).**
- **Lu** : `list_archive_entries` (`starters_registry/mod.rs:207-281`) lit chaque ligne de `tar -tzf` par `String::from_utf8_lossy`, sans décodage.
- **Lu** : aucun test ne construit d'archive à entrée dangereuse par nom. Les noms `../escape` et `a\\..\\b` sont testés en chaîne sur `archive_entry_is_safe` (`mod.rs:682-718`) ; les archives réelles sont faites par le vrai `tar` (`tar_gz`, `mod.rs:1221`).
- **Mesuré** : sur le poste, `tar` est `bsdtar 3.5.3 - libarchive 3.7.4` et `gtar` est `tar (GNU tar) 1.35` (`/opt/homebrew/bin/gtar`). La mesure des deux tars se fait donc en local, sans passer par la CI.

**B6 (messages).**
- **Lu** : `main` rend `anyhow::Result<()>` (`main.rs:19-38`) ; Rust imprime donc `Error: {:?}` sans échappement. Par décision de Dimitri (« À chaque source »), `main` ne change pas : chaque erreur doit y arriver déjà échappée.
- **Lu** : `redact_url` (`registries.rs:132`) et `mask_url_secrets` (`:157`) masquent sans échapper ; `printable` (`starter.rs:179`) n'échappe que `is_control()`.
- **Lu** : `tests/models_wiki.rs:144` compare la stderr entière, `Error: models sync failed, … (exit status: 6): curl: (6) first; second\n`, qui ne contient aucun caractère à échapper ; `cli/models.rs:128-131` remplace `\n` par `; ` dans la cause.
- **Lu** : `init_pack_sources.rs:355-393` (`note_escapes_control_characters`) attend déjà `\u{1b}` et `\u{7}`.
- **Lu** : les tests qui citent `  warn: failed to sync starter source` comparent un préfixe (`pack_cmd.rs:315`, `1170`, `2471`) ; ceux de `skills_sync.rs:94`, `104` comparent la ligne entière. Aucun de ces textes ne contient de caractère à échapper.
- **Lu** : `sync_or_stop` est dans `pack/mod.rs:136-141` ; son erreur est la ligne de `sync_warning` et remonte à `main` par `?` (`pack/mod.rs:400`, `708`, `pack/copy.rs:123`). C'est ainsi que `pack add` sort une erreur de synchronisation.
- **Lu** : la liste des sites de T6 et T7 (§ 3) vient d'un relevé `Explore` du 2026-12-02 (tous les appelants de `download_to`, `extract_archive`, `reject_escaping_links`, `git_output`, `git_failure`, `sync_warning`, `sync_repo`, `check_source`, et chaque message de `pack/` qui cite une valeur venue d'une source, d'un index, d'un `versions.yaml`, d'un lock ou d'un outil), relu ensuite site par site dans le code.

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
    T3ba["T3b-a schema : clé de rc.15"]
    T3bb["T3b-b cli : repli de lecture, reprise par pack sync"]
    T3c["T3c : repli étendu aux URL à fragment, chemin lu / montré"]
  end
  T3 --> T3ba
  T3ba -->|"cache_key_before_492"| T3bb
  T3bb -->|"store_path_to_read"| T3c
  subgraph PR2["PR 2 : fix/v1b-archives-messages (part de master après fusion de PR 1)"]
    T4["T4 schema : B6 printable, printable_text"]
    T4b["T4b schema : liste étendue (décision du 2026-12-03)"]
    T5["T5 cli : B5 décodage de tar"]
    T6["T6 cli : B6 sources de la synchronisation"]
    T7["T7 cli : B6 sources de pack et init"]
    T8["T8 schema : B2 test validate + doc"]
  end
  T4 -->|"unsafe_for_terminal"| T4b
  T4 -->|"printable, printable_text"| T6
  T4 -->|"printable, printable_text"| T7
  T5 -->|"decode_tar_name (test du site 7)"| T6
```

Les flèches portent la dépendance : une fonction dont la tâche suivante a besoin. Les tâches sans flèche entre elles sont indépendantes, et l'ordre des numéros est l'ordre conseillé. Le plan est commité sur `fix/v1b-old-defects` (PR 1).

**Choix : point de départ de la PR 2.**

| Option | Coût | Gain |
|---|---|---|
| A. `fix/v1b-archives-messages` part de `master` après la fusion de PR 1 | PR 2 attend la fusion de PR 1 | Aucune dépendance de code entre les deux PR : PR 2 ne touche ni `manifest.rs`, ni `cli/config.rs`, ni `registries.rs`. Les seuls fichiers communs sont `CHANGELOG.md` et `docs/wiki/starter-packs.md`, à des lignes différentes. Sans rebase. |
| B. Empilée sur `fix/v1b-old-defects` | Après le squash de PR 1, `git rebase --onto master <tête PR 1>` | Permet de commencer T4 pendant la revue de PR 1, mais rien n'en a besoin. |

**Décision : A**, prise par `lead` sous mandat (journal, 2026-12-02). Contrairement à v1-a, où T13 et T14 avaient besoin du code de PR 1, rien ici ne justifie l'empilement.

## 2. PR 1 : tâches

**État (2026-12-03, tête `c849861`).**
- T1 approuvée par `guardian` (`358d424`), T2 approuvée (`f7b2a90`), T3 approuvée (`1b4b445`).
- Revue de la branche par `reviewer` à `2463b7d` : `rejected-task` sur T3 (avec une source à majuscule, toute commande qui lit le projet sortait en code 1 et le gate refusait toute délégation sous `policy.delegation: strict`, jusqu'au premier `pack sync` ; plus deux lignes de rejet, `CHANGELOG.md:18` et un commentaire de `registries.rs`). Dimitri a tranché le 2026-12-02 (« Relire l'ancien dossier », « Dire « dépôt cloné » »), puis « Étendre le repli (Recommandé) » aux URL à fragment.
- T3b-a approuvée (`937d09a`). T3b-b approuvée (`c5604ce`, après le rejet de `32966d5`). T3c approuvée (`af90020`), après les rejets de `6f5fb0a` (jeton du fragment dans deux messages, identifiants non testés) et de `c849861` (sites `shown_in` de la couche standards sans test) ; correctifs `4192a30`, `947acbe`, `c849861`, `af90020`. Suite : nouvelle revue de la branche de la PR 1.
- **Suite** : approbation de T3c, nouvelle revue de la branche par `reviewer`, validation par `validator` (dont la sonde Windows de T1), essai par script (`essai.sh`, § 4), fusion de la PR 1, puis release `1.0.0-rc.16` (Dimitri, 2026-12-02 : « ok pour la rc.16 après la PR 1 ») et l'issue de durcissement (manifeste de link commité, non gardé).
- T1, T2, T3, T3b-a et T3b-b ne sont pas à refaire.

### T1 (adapter-specialist) — B1 : `resolve_real` suit un `..` après une composante absente (#367)

**Livré** (`08641dc` + `358d424`, approuvée par `guardian` à `358d424`).
- **Gravité mesurée : faille réelle.** Sur `master`, `link` (suppression d'un fichier périmé) **et** `unlink` supprimaient un fichier hors du projet à partir d'une entrée de manifeste forgée (`.claude/x/../link/f`, `x` absent, `link` vers un dossier extérieur), code de sortie 0. `guardian` a mesuré 21 variantes ; toutes sont refusées après le correctif. D'où la ligne `### Security` du CHANGELOG (`CHANGELOG.md:13`) : elle nomme `link` et `unlink` et dit la classe du cas, sans recette (exigence du premier rejet de `guardian`).
- `resolve_real` : `crates/armadai/src/linker/manifest.rs:386` ; boucle sur les composantes l.401-422 ; `real.extend(pending)` l.425. `Prefix`/`RootDir` font `real.push(component.as_os_str())` (l.404), pas une affectation : sous Windows, `C:\p` donne un `Prefix` puis un `RootDir`, et l'affectation perdait le préfixe (régression relevée par `guardian`, corrigée à `358d424`).
- **Non mesuré, à faire à la validation : Windows.** Le `push` est corrigé par raisonnement ; la CI (ubuntu) ne peut pas le tester, alors que la release livre un binaire Windows. `validator` lance une sonde Windows, comme pour v1-a : racine `C:\…`, racine verbatim `\\?\…`, entrées de manifeste écrites avec `/`.
- Tests : `resolve_real_normalizes_a_parent_escape_through_a_missing_intermediate` (`manifest.rs:2091`), `resolve_real_follows_a_link_reached_after_a_missing_component_is_cancelled` (`manifest.rs:2108`) ; intégration, `crates/armadai/tests/link_manifest.rs` : `unlink_refuses_an_entry_that_reaches_a_link_through_a_cancelled_missing_component` (l.1064), `link_does_not_remove_a_stale_entry_that_reaches_a_link_through_a_cancelled_missing_component` (l.1119, ajouté à `358d424` pour le côté `link`, mutation rouge vue par `guardian`), `unlink_names_the_root_for_a_created_dir_spelled_through_an_alias_and_a_cancelled_component` (l.1173).
- Hors lot : le message `stale file left in place: edited since link wrote it`, trompeur pour une entrée refusée de cette façon, va à l'issue #595.

Fichiers :
- `crates/armadai/src/linker/manifest.rs` (`resolve_real` et ses tests) ;
- `crates/armadai/tests/link_manifest.rs` ;
- `CHANGELOG.md`.

**Étape de mesure (avant tout code) : gravité.**
- [x] Écrire d'abord le test d'intégration du critère 2 (ci-dessous) sur le code de `master` et le lancer.
- [x] Rapporter la sortie entière de `unlink`, son code de retour, et si `<outside>/f` existe encore.
- [x] Rejouer la même chose depuis la racine non canonique, pour dire si l'alias cache le défaut.
- [x] Faire de même avec `link` (suppression d'un fichier périmé, `cli/link.rs:540-544`) : `link` supprimait lui aussi le fichier extérieur.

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

- [x] Signature inchangée : `pub fn resolve_real(project_root: &Path, field: &Path) -> PathBuf`.
- [x] Les composantes de `joined` sont parcourues une à une, avec `real: PathBuf` (canonique) et `pending: Vec<OsString>` (la queue absente) :
  - `Prefix`/`RootDir` : `real.push(component.as_os_str())` (un `push`, pas une affectation : sous Windows, `C:\p` est un `Prefix` puis un `RootDir`) ;
  - `CurDir` : sautée ;
  - `ParentDir` : si `pending` n'est pas vide, `pending.pop()` (une composante absente n'est pas un lien) ; sinon `real = real.parent()` (sur un chemin canonique, c'est le parent physique, comme le noyau) ;
  - `Normal(n)` : si `pending` n'est pas vide, `pending.push(n)`. Sinon, si `real.join(n).exists()`, `real = canonicalize(real.join(n))` ; un échec de cette canonicalisation (droits) déclenche le repli `resolve(project_root, field)`, comme le dit la doc actuelle. Si le chemin n'existe pas (absent, lien pendant, `ENOTDIR`), `pending.push(n)`.
- [x] Un `joined` relatif (`project_root` relatif) rend `resolve(project_root, field)`, comme le repli actuel.
- [x] Mettre à jour la doc de la fonction : la reprise de la résolution réelle quand `pending` se vide, et la raison (#367).
- [x] Compatibilité (spec § 3). Sans `..` après une composante absente, le résultat est celui d'aujourd'hui :
  - préfixe existant canonicalisé, puis queue ajoutée ;
  - `link/..` dans le préfixe existant résolu physiquement, comme `canonicalize` le faisait.

  Les tests existants de `resolve_real`, `is_trusted`, `root_confirmed`, `decide_created_dir` et de `unlink` restent verts, sans retouche, sauf celui de la ligne 2091 ci-dessous (2076 avant T1).

Tests :
- `resolve_real_normalizes_a_parent_escape_through_a_missing_intermediate` (`manifest.rs:2091`) : l'attente devient `std::fs::canonicalize(root).unwrap().join("b")` (§ 0.3, macOS). Mutation : retirer le `pending.pop()` du `ParentDir` → rouge.
- `resolve_real_follows_a_link_reached_after_a_missing_component_is_cancelled` (unitaire, `#[cfg(unix)]`, `manifest.rs:2108`) : `root/link` → `<tmp>/outside` ; `resolve_real(root, "x/../link/f")` == `canonicalize(outside).join("f")` (égalité). Mutations :
  - l'algorithme de la spec (lexical sans reprise après la première absence) → rouge ;
  - l'ancienne fonction → rouge.
- Critère 2, intégration `unlink_refuses_an_entry_that_reaches_a_link_through_a_cancelled_missing_component` (`#[cfg(unix)]`, `link_manifest.rs:1064`) :
  - le projet est dans un `tempdir` canonicalisé, et `unlink` y est lancé (`current_dir` canonique) ;
  - `.claude/link` → dossier hors du projet qui contient `f` (contenu `outside-content`) ;
  - le manifeste est écrit par un vrai `link`, puis on y ajoute une entrée `Created`, `path: .claude/x/../link/f`, digest `sha256:` de `outside-content` ;
  - attendu : la ligne de refus exacte (`resolves outside its trusted root`, raison `FilesystemDiverged`, ligne entière comparée), `f` toujours présent avec son contenu, et le code de sortie d'un refus (la ligne de bilan `… were refused`).

  Mutation : l'ancien `resolve_real` → rouge (la mesure a montré la suppression).
- Côté `link`, ajouté à la première revue : `link_does_not_remove_a_stale_entry_that_reaches_a_link_through_a_cancelled_missing_component` (`#[cfg(unix)]`, `link_manifest.rs:1119`). La même entrée forgée, vue par `link` comme un fichier périmé : le fichier extérieur reste. Mutation : l'ancien `resolve_real` → rouge.
- Critère 1, intégration `unlink_names_the_root_for_a_created_dir_spelled_through_an_alias_and_a_cancelled_component` (`#[cfg(unix)]`, `link_manifest.rs:1173`) :
  - alias = un lien `<tmp>/alias` → racine canonique du projet, fait à la main, pour que le test morde aussi sous Linux ;
  - `created_dirs: ["<tmp>/alias/x/../.claude"]`, `x` absent ;
  - attendu : la ligne exacte `refused: recorded directory '<tmp>/alias/x/../.claude' for target 'claude' names the target's own root — ignoring it; the manifest may be corrupt or forged`, rien de supprimé.

  Mutation : l'ancien `resolve_real` → rouge (la ligne devient celle de `resolves outside … something on the filesystem does`).
- [x] CHANGELOG, section `## Unreleased`, `### Security` (la mesure a montré la suppression) : une ligne qui nomme `link` et `unlink`, dit la classe du cas (un manifeste forgé à `..` après un dossier absent, qui traverse ensuite un lien) et l'effet, sans recette (#367).
- Commit : `fix(unlink): resolve a parent component after a missing one against the real filesystem (#367)`.

### T2 (cli-specialist) — B3 : `config.yaml.lock` (#489)

**Livré** (`2f92caa` + `f7b2a90`, approuvée par `guardian` à `f7b2a90`).
- `lock_config` : `crates/armadai/src/cli/config.rs:149` (`O_NOFOLLOW` l.165, ouverture de `config.yaml.lock` l.167, `lock_exclusive` l.168) ; pris par `let _lock = lock_config()?;` dans `starters_dir_add` (l.99) et `starters_dir_remove` (l.123).
- Tests (`crates/armadai/tests/starters_dir_edit.rs`, `#[cfg(unix)]`, lanceur parallèle `run_together` l.295) :
  - `concurrent_adds_keep_every_directory` (l.326) compare **tout le fichier** : chaque ligne `  - /opt/conc-<i>` y figure exactement une fois, et une fois ces lignes retirées le reste égale `CONFIG` octet pour octet (renforcé à `f7b2a90`, à la demande de `guardian`) ;
  - `concurrent_removes_leave_none` (l.349) : fichier entier égal à celui de 10 `remove` séquentiels ;
  - `a_lock_file_that_is_a_link_is_not_followed` (l.377) : la ligne d'erreur `Error: cannot write next to <cfg>/config.yaml` est comparée **en entier**, la cible du lien n'est pas créée, `config.yaml` est inchangé.
- Mutations vues rouges : verrou retiré ; verrou pris après la lecture ; verrou posé sur `config.yaml` lui-même (remplacé par renommage, le verrou ne sert plus) ; `O_NOFOLLOW` retiré ; une ligne perdue.
- CHANGELOG `### Fixed` : `CHANGELOG.md:27`.

Fichiers :
- `crates/armadai/src/cli/config.rs` ;
- `crates/armadai/src/file_lock.rs` (la doc du module seulement) ;
- `crates/armadai/tests/starters_dir_edit.rs` ;
- `CHANGELOG.md`.

- [x] Dans `cli/config.rs` :
  ```rust
  /// Serialises the read-modify-write of config.yaml (#489): a sibling file, never the
  /// config itself (it is replaced by rename), never deleted. Held until dropped.
  fn lock_config() -> anyhow::Result<std::fs::File>
  ```
  - Le fichier est `app_config::config_dir().join("config.yaml.lock")`, à côté du **chemin nominal** `config_file_path()`. Il n'est jamais placé à côté de la cible d'un lien `config.yaml` : un `config.yaml` lié vers un dépôt de dotfiles n'y laisse pas de fichier, et deux appels voient le même verrou parce qu'ils lisent le même `config_dir()`.
  - `std::fs::create_dir_all(config_dir)`, nécessaire pour `an_absent_file_is_created` ; puis `OpenOptions::new().read(true).write(true).create(true).truncate(false)` avec `O_NOFOLLOW` sous Unix (`std::os::unix::fs::OpenOptionsExt::custom_flags(libc::O_NOFOLLOW)`), pour qu'un lien posé à sa place ne soit pas suivi.
  - Toute erreur de création ou d'ouverture prend le contexte **existant** `cannot write next to {config_file_path}`, le même que `write_atomic`. Aucun texte nouveau, et `a_read_only_directory_is_refused_untouched` garde son attente.
  - Puis `crate::file_lock::lock_exclusive(&file)` sous le même contexte.
- [x] `starters_dir_add` et `starters_dir_remove` : `let _lock = lock_config()?;` **avant** `try_load_user_config()`, gardé jusqu'à la fin de la fonction (après `save_starters_dirs`). Le verrou est pris aussi dans les cas sans écriture (doublon, absent), parce que la lecture doit être sous le verrou. Les contrôles de `save_starters_dirs` (lien, propriétaire, `nlink`) sont inchangés.
- [x] `starters-dir list` ne verrouille pas : l'écriture par renommage est atomique.
- [x] `file_lock.rs` : la doc du module nomme ses deux appelants (journal et config), sans changer le code.
- [x] Hors Unix : même non-op que `file_lock.rs`, déjà marqué `shortcut:`.

Tests (`starters_dir_edit.rs`, `#[cfg(unix)]`) :
- `concurrent_adds_keep_every_directory` : 5 tours, chacun dans un `tempdir` neuf avec `setup(CONFIG)`.
  - Chaque tour lance 10 `armadai config starters-dir add /opt/conc-<i>` par `spawn()` (même environnement que `run`), puis les attend tous.
  - Attendu : tous réussissent ; chaque ligne `  - /opt/conc-<i>` figure exactement une fois dans `cfg/config.yaml`, et, ces 10 lignes retirées, le reste égale `CONFIG` octet pour octet (le fichier entier est donc comparé).
  - Mutation : retirer l'appel à `lock_config()` dans `starters_dir_add` → rouge. Le constructeur lance le test muté 5 fois et rapporte combien de passes rougissent ; si une passe reste verte, passer à 20 processus et le rapporter.
- `concurrent_removes_leave_none` : la config de départ porte 10 dossiers ; 10 `remove` simultanés, 5 tours. Attendu : le contenu final égale octet pour octet celui qu'écrit un `remove` séquentiel des 10 (mesuré par le test lui-même dans un `tempdir` témoin). Mutation : retirer le verrou de `starters_dir_remove` → rouge.
- Verrou non suivi, `a_lock_file_that_is_a_link_is_not_followed` : `cfg/config.yaml.lock` est un lien vers `<tmp>/elsewhere` (absent). `add` échoue et sa stderr porte la ligne entière `Error: cannot write next to <cfg>/config.yaml` ; `<tmp>/elsewhere` n'existe pas, et `config.yaml` est inchangé. Mutation : retirer `O_NOFOLLOW` → rouge (`elsewhere` est créé).
- Les tests existants du fichier restent verts, sans retouche.
- [x] Le constructeur lance le fichier `--test starters_dir_edit` 5 fois de suite et rapporte les 5 sorties.
- [x] CHANGELOG `### Fixed` : deux `config starters-dir add|remove` simultanés ne perdent plus d'ajout ; un fichier `config.yaml.lock` apparaît dans le dossier de config et n'est jamais supprimé (#489).
- Commit : `fix(config): lock config.yaml while starters-dir edits it (#489)`.

### T3 (schema-specialist) — B4 : clé longue pour une URL qui a une majuscule (#492)

**Livré** (`b9c3ca7` + `1b4b445`, approuvée par `guardian` à `1b4b445`, après le rejet de `b9c3ca7`). L'arrêt de `link` après la mise à jour, mesuré ici, est levé par T3b et T3c (repli sur l'ancien dossier).
- **Le défaut de #492 est réel, mais par collision forgée**, pas accidentelle : avant le correctif, la paire `https://files.example.com/U/aLIce/StarTERpack.Tar.gz` / `https://files.example.com/U/ALICE/StaRTerpAck.Tar.gz` donnait la même clé `…-831ece12` (condensat de 32 bits), donc un seul dossier sur APFS (mesuré par `guardian`). Le correctif ferme le cas.
- **La mutation prévue pour `cache_keys_differ_beyond_case` était fausse** : revenir à `is_ascii_alphanumeric` ne pouvait pas faire rougir le test, puisque deux clés courtes aux condensats différents diffèrent déjà en minuscules. Ajouts à `1b4b445` : la paire forgée ci-dessus, et une assertion qui exige le suffixe long `~` (`registries.rs:607-627`).
- **Il n'y a pas de « source par défaut » `Dr0drigues`** (§ 0.3, B4) : l'URL `https://github.com/Dr0drigues/armadai-starters` n'est qu'une donnée de test. La spec (B4) et ce plan le disaient à tort ; le CHANGELOG ne le dit plus (rejet de `guardian` sur `b9c3ca7`).
- **Mesuré à T3, puis levé par T3b** : sans repli, après la mise à jour, pour une source dont l'URL a une majuscule, `link` et `list` s'arrêtaient et disaient de lancer `armadai pack sync`. Depuis T3b, rien ne s'arrête : l'ancien dossier est lu jusqu'au prochain `pack sync`. `CHANGELOG.md:18` dit l'état final (T3b-b).
- `is_plain_url` : `registries.rs:249-261`. Tests : `cache_key_of_a_plain_url_is_unchanged` (l.590, `https___github.com_github_awesome-copilot.git-7d3d803f`), `cache_key_of_a_url_with_an_uppercase_letter_is_long` (l.598, `https___github.com_Dr0drigues_armadai-starters~e53a3f000eaf5e4d76ac8a5fe71bac25`), `cache_keys_differ_beyond_case` (l.607). Doc : `starter-packs.md:105-107`.

Fichiers : `crates/armadai-core/src/registries.rs`, `docs/wiki/starter-packs.md`, `CHANGELOG.md`.

**Étape de mesure (avant tout code).**
- [x] Sur le code inchangé, lire la clé de `https://github.com/github/awesome-copilot.git`, par un test temporaire qui l'imprime, retiré ensuite. Elle sert de valeur figée ci-dessous.
- [x] `/usr/bin/grep -rn 7d70fef7 .` (hors `target/`) : rapporter chaque site de l'ancienne clé de l'URL `Dr0drigues` (tests, docs, fixtures). Après T3, il ne reste que ce plan.

- [x] `is_plain_url` : dans `rest`, `c.is_ascii_lowercase() || c.is_ascii_digit()` remplace `c.is_ascii_alphanumeric()`, dans le `all` comme dans les `starts_with` et `ends_with`. La doc de la fonction dit pourquoi : sur APFS ou NTFS, deux préfixes qui ne diffèrent que par la casse nomment le même dossier (#492). `cache_key` ne change pas.

Tests (`registries.rs`) :
- `cache_key_of_a_plain_url_is_unchanged` : l'URL devient `https://github.com/github/awesome-copilot.git`, avec la valeur mesurée ci-dessus (égalité). Ce test garde le sens « une URL en minuscules garde son dossier ». Mutation : changer le format court (`{prefix}-{hash:08x}` → `{prefix}~{hash:08x}`) → rouge.
- `cache_key_of_a_url_with_an_uppercase_letter_is_long` : `cache_key("https://github.com/Dr0drigues/armadai-starters")` égale la valeur mesurée après le changement (`https___github.com_Dr0drigues_armadai-starters~<32 hex>`, SHA-256 stable). Mutation : revenir à `is_ascii_alphanumeric` → rouge.
- `cache_keys_differ_beyond_case` (l.607) : paires (`https://example.com/Org/Repo`, `https://example.com/org/repo`), (`https://github.com/A/b`, `https://github.com/a/b`) et la paire forgée (`…/U/aLIce/StarTERpack.Tar.gz`, `…/U/ALICE/StaRTerpAck.Tar.gz`) ; `cache_key(a).to_lowercase() != cache_key(b).to_lowercase()` (règle de comparaison sans égard à la casse), et au moins une des deux clés porte le suffixe long `~`. Mutation : revenir à `is_ascii_alphanumeric` → rouge par l'assertion `~` (et, pour la paire forgée, par l'égalité en minuscules). La mutation de la première version du plan (sans `~` ni paire forgée) ne pouvait pas rougir : corrigé à `1b4b445`.
- `cache_key_keeps_forged_collisions_apart_by_construction` reste vert, sans retouche.
- [x] Les tests d'intégration appellent `cache_key()` et suivent d'eux-mêmes. Les sites de `7d70fef7` relevés plus haut sont mis à jour.
- [x] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- [x] Doc `starter-packs.md` (paragraphe du cache, l.105-107) : une phrase. Le dossier d'une source garde un nom lisible ; une URL qui contient une majuscule prend un nom suivi d'un condensat long, pour que deux sources qui ne diffèrent que par la casse ne partagent jamais un dossier sur un disque insensible à la casse.
- [x] CHANGELOG `### Changed` (`CHANGELOG.md:18`), sur le modèle de la ligne #544 : une source dont l'URL contient une majuscule change de dossier de cache (#492). Aucune « source par défaut » n'est citée : il n'y en a pas. Le texte de T3 (« `link` s'arrête jusqu'au premier `pack sync` ou `pack update` », « l'ancien dossier n'est ni supprimé ni relu ») est **remplacé** par celui de T3b-b (`c5604ce`) : rien ne s'arrête, l'ancien dossier est lu jusqu'au prochain `pack sync`.
- Commit : `fix(core): give a source url with an uppercase letter the long cache key (#492)`.

### T3b — B4, suite : relire le cache laissé sous la clé de rc.15 (#492)

**Livré** (T3b-a `937d09a`, approuvée ; T3b-b `7a7623c`, `32966d5`, `96415c9`, `c5604ce`, approuvée à `c5604ce` après le rejet de `32966d5`). Lignes actuelles (tête `c849861`) :
- `cache_key_before_492` a été **renommée `cache_key_rc15`** par T3c (`registries.rs:265`), qui l'étend aux URL à fragment ; le texte de conception ci-dessous garde l'ancien nom là où il décrit T3b telle qu'elle a été planifiée. `readable_prefix` (l.230) et `short_key` (l.253) existent ; T3c a ajouté `prefix_of` (l.235), et `cache_key_rc15` calcule l'ancienne clé elle-même (elle n'appelle plus `short_key`).
- `store_path_to_read` : `pack/cache.rs:100-116`. Lecteurs : `effective::snapshot_path_of` (`effective.rs:377-381`), `versions_in` (`cache.rs:258-263`), `check_entry` (`cli/pack.rs:705-709`), et la reprise de `ensure_snapshot_in` (`cache.rs:153-171`).
- Reprise dans `ensure_snapshot_in` : le bras `_ if earlier != dest && earlier.symlink_metadata().is_ok_and(|m| m.is_dir())` (`cache.rs:162`). `symlink_metadata` ne suit pas un lien : un lien posé dans l'ancien dossier à la place d'un snapshot n'est pas copié (durcissement de `96415c9`, demandé par `guardian`). Le reste du bras est celui du plan (`copy_tree`, contrôle `tree_digest` pour une archive, puis `reject_escaping_links`, `make_read_only`, renommage).
- `previous` de `sync_source_with` lu sous la clé courante seule : `versions_at(&current, &current)` (`cache.rs:295-296`).
- Tests ajoutés à la reprise après le rejet de `32966d5` :
  - `check_entry_takes_over_a_lost_commit_held_only_by_the_rc15_cache` (unitaire, `cli/pack.rs:927`) : le commit est perdu du clone, le snapshot n'existe que sous l'ancienne clé ; attendu `failed == 0`, aucun commit déclaré perdu, le snapshot repris sous la clé courante avec son contenu (`A\n`), l'ancien dossier identique à son relevé. Couvre aussi la reprise d'une source **git** ;
  - `a_link_left_in_the_rc15_folder_is_not_copied` (unitaire, `cache.rs:640`) : un lien à la place du snapshot dans l'ancien dossier ; `ensure_snapshot_in` échoue et aucun snapshot n'est créé sous la clé courante.
- **`pack update` seul ne reprend que la version qu'il verrouille** ; seul `pack sync` parcourt toutes les entrées du lock (`check_entry`) et reprend chaque snapshot que l'ancien dossier est seul à garder (mesure demandée par `guardian` au rejet de `32966d5`, confirmée par le code à `c5604ce`). D'où `CHANGELOG.md:7` (« until the first `pack sync` ») et `CHANGELOG.md:18` (« until the next `pack sync` ») : ni l'une ni l'autre ne cite `pack update`. L'ancien dossier ne sert plus qu'une fois que `pack sync` a tourné dans chaque checkout qui en lit un lock (remarque de `guardian` à `c5604ce`).
- **Suggestion de `guardian` non faite** : `#[cfg(unix)]` sur tout le test `a_link_left_in_the_rc15_folder_is_not_copied`. Aujourd'hui seul l'appel à `symlink` porte l'attribut (`cache.rs:660`) ; hors Unix, le test tourne sans lien, `ensure_snapshot_in` échoue sur le commit absent du clone et le test passe sans rien prouver (**déduit**, non exécuté). Sans effet sur la CI (ubuntu) ; à faire au passage, sans tâche propre.

**Origine.** `reviewer` a rejeté la branche à `2463b7d` (`rejected-task` sur T3), puis Dimitri a décidé, le 2026-12-02, mot pour mot :
1. « Relire l'ancien dossier (Recommandé) ». Si le dossier de cache sous la nouvelle clé manque et que celui sous l'ancienne clé courte existe, on le lit en attendant le prochain `pack sync`, pour que rien ne casse à la mise à jour.
2. « Dire « dépôt cloné » (Recommandé) ». La ligne `### Security` de #367 dit que le manifeste forgé peut venir d'un manifeste commité dans un dépôt cloné, toujours sans recette.

Elle remplace, dans T3, la ligne « Mesuré » et la ligne de CHANGELOG qui disaient que `link` s'arrête. Le reste de T3 (la nouvelle clé, ses tests, la doc) ne change pas.

La tâche touche deux domaines. Elle se coupe donc en **T3b-a** (`schema-specialist`, `armadai-core`), puis **T3b-b** (`cli-specialist`, `crates/armadai/src/pack/` et `cli/pack.rs`) : T3b-b appelle la fonction de T3b-a.

**Faits relevés** (`Explore`, 2026-12-02, sur `2463b7d`, puis relus dans le code).
- **Lu** : sous `registry_cache_dir()` (`config_dir()/registry`, `armadai-core/src/config.rs:53`), la clé nomme deux zones.
  - `starters/<clé>/` : clone git, ou archive extraite.
  - `packs/<clé>/` : le magasin, avec `versions.yaml` et les snapshots `<pack>/<id>/`. `id` est le commit, ou `sha256-<hex>` du digest.
- **Lu** : l'erreur vient de `snapshot()` (`pack/effective.rs:262-273`), sur `!dir.is_dir()`. `dir` vient de `snapshot_path_of` (l.286-350), puis de `cache::snapshot_dir_in(registry, &source, &lock.pack, &id)` (l.347). Tous les lecteurs du projet passent par `effective::open*` puis `build` puis `snapshot` : `link`, `unlink`, `list`, `validate`, `graph`, `flow`/`flow status`, `grant`, `herdr`, `skills`, `new`, `__claude-policy-gate` (`policy_gate.rs:129`) et `__claude-grant` (`grant_hook.rs:330`). `pack status` (`pack/status.rs:179`, `227`) et `pack test` (`cli/pack_test.rs:265`) passent par `snapshot_path`/`snapshot_path_of`.
- **Lu** : `cache::versions_in` (`pack/cache.rs:224`) lit `packs/<clé>/versions.yaml`. Il est appelé par :
  - `link`, `list` et `inspect` (la note « version plus récente », `cli/link.rs:1038`, via `status::newer`) ;
  - `pack status` (`status.rs:51`) ;
  - `pack add`, `pack update` et l'update en mode copie (`pack/mod.rs:153`, `720` ; `copy.rs:124`), chacun **après** la synchronisation de la source ;
  - `pack sync` (`cli/pack.rs:723`) ;
  - `init --pack` (`cli/init.rs:396`) ;
  - `sync_source_with` lui-même (`cache.rs:254`, `previous`), qui reporte l'historique d'une source archive dans le nouveau `versions.yaml`.
- **Lu** : les écritures passent toutes par `cache_key(url)`.
  - `sync_source_with` (`cache.rs:247-285`) écrit le clone ou l'archive, puis `versions.yaml` ;
  - `ensure_snapshot_in` (`cache.rs:106-170`) écrit un snapshot, par `git archive` depuis le clone ou par copie vérifiée par digest pour une archive ;
  - `keep_commit` écrit la référence `refs/armadai/locked/…` (`cli/pack.rs:655`, `697`) ;
  - `fetch_starter_source` (`starters_registry/mod.rs:603`) écrit le clone ou l'archive.

  Rien ne déplace ni ne supprime un dossier `<clé>`. `sweep_orphans` ne touche que `.armadai-staging-*` et `armadai-dl-*`.
- **Lu** : rien, dans un dossier de cache, n'enregistre l'URL d'une source archive : ni `versions.yaml`, ni `armadai-packs.yaml`, ni un snapshot. Pour une source git, seul `remote.origin.url` dans `.git/config` l'enregistre, en entier, identifiants compris.
- **Lu** : un snapshot porte le nom de son contenu. Pour git, l'`id` est le commit ; pour une archive, c'est le digest, vérifié par `tree_digest` avant le renommage en place (`cache.rs:151-158`). Le lecteur (`snapshot()`) ne le revérifie pas.
- **Déduit** : `pack sync` passe par `check_entry` (`cli/pack.rs:677-736`), qui assure le snapshot de chaque entrée du lock. Pour une source archive dont la version verrouillée n'est plus la version courante, `ensure_snapshot_in` ne trouve plus le snapshot sous la nouvelle clé. Il copie alors le dossier du pack depuis le **nouveau** clone, et le digest diffère. Résultat : `the cache no longer holds pack …`, et `pack sync` sort en échec. Un repli limité à la lecture ne suffit donc pas : `pack sync` doit reprendre dans le nouveau dossier ce que l'ancien est seul à garder, faute de quoi l'ancien dossier ne pourrait jamais être supprimé.

**Conception.**

```mermaid
flowchart LR
  subgraph core["armadai-core, registries.rs (T3b-a)"]
    ck["cache_key(url) : nouvelle clé"]
    old["cache_key_rc15(url) : Option, clé de rc.15 (T3c ; cache_key_before_492 à T3b-a)"]
  end
  subgraph cache["crates/armadai, pack/cache.rs (T3b-b)"]
    rd["store_path_to_read(registry, url, rel)"]
    ens["ensure_snapshot_in : écrit sous la nouvelle clé"]
    sync["sync_source_with : écrit sous la nouvelle clé"]
  end
  ck --> rd
  old -->|"seulement si le chemin neuf manque"| rd
  rd -->|"pack/id"| snap["snapshot_path_of : link, unlink, list, validate, graph, flow status, gate, grant, pack status, pack test"]
  rd -->|"versions.yaml"| ver["versions_in"]
  rd -->|"pack/id absent sous la nouvelle clé"| ens
  rd -->|"pack/id"| chk["check_entry (pack sync) : commit perdu ?"]
  ck --> sync
  sync -->|"previous : nouvelle clé seule"| ver2["versions.yaml neuf"]
```

Le diagramme se lit ainsi :
- toute lecture du magasin `packs/` passe par une seule fonction, `store_path_to_read`. Elle rend le chemin sous la nouvelle clé s'il existe, sinon le même chemin sous la clé de rc.15 s'il existe, sinon le chemin neuf ;
- toute écriture garde `cache_key`. L'ancien dossier n'est que lu ;
- `ensure_snapshot_in` reprend dans le nouveau dossier un snapshot que seul l'ancien détient, pour qu'après `pack sync` le nouveau dossier se suffise.

#### T3b-a (schema-specialist) — la clé de rc.15, et le commentaire du test

Fichiers : `crates/armadai-core/src/registries.rs`.

- [x] Garder l'ancienne règle sous un nom explicite :
  ```rust
  /// `is_plain_url` as rc.15 and earlier wrote it (uppercase allowed): only for
  /// [`cache_key_before_492`], to find a cache those versions left behind.
  fn is_plain_url_before_492(url: &str) -> bool
  ```
  C'est le corps d'avant T3 : `is_ascii_alphanumeric` dans `rest`, dans le `all` comme dans les `starts_with` et `ends_with`. Le reste ne change pas.
- [x] Extraire de `cache_key` la partie commune, sans changer son résultat :
  ```rust
  /// The readable prefix of [`cache_key`].
  fn readable_prefix(url: &str) -> String
  /// `<prefix>-<8 hex>`: the short form, for a plain URL.
  fn short_key(url: &str) -> String
  ```
  `cache_key` les appelle. Les tests existants de `cache_key` restent verts sans retouche.
- [x] Nouvelle fonction publique (renommée `cache_key_rc15` et réécrite par T3c) :
  ```rust
  /// The cache key rc.15 and earlier gave `url`, when it differs from [`cache_key`]:
  /// a URL with an uppercase letter that the old rule took for plain (#492). `None`
  /// otherwise (the key did not change). For reading a cache those versions left,
  /// never for writing one.
  pub fn cache_key_before_492(url: &str) -> Option<String>
  ```
  Elle rend `Some(short_key(url))` si `is_plain_url_before_492(url) && !is_plain_url(url)`, et `None` sinon. L'ancienne clé est donc **recalculée** par l'ancienne règle. Le haché court (`DefaultHasher`, 32 bits) est celui que `cache_key` donne aujourd'hui à une URL en minuscules : même fonction, même toolchain.
- [x] Correction du rejet, `registries.rs:622-624` (aujourd'hui l.727-730) (test `cache_keys_differ_beyond_case`). Le commentaire devient :
  ```rust
  // The short form's 32-bit hash is all that would tell them apart: at least the key
  // of the URL with an uppercase letter carries the long `~` suffix (both do for the
  // forged pair).
  ```
  L'assertion reste `ka.contains('~') || kb.contains('~')`.

Tests (`registries.rs`) :
- `cache_key_before_492_is_the_short_key_rc15_gave`. Trois égalités exactes (une égalité est plus stricte que la comparaison sans égard à la casse ; la règle de casse vaut pour les tests de différence) :
  - `cache_key_before_492("https://github.com/Dr0drigues/armadai-starters") == Some("https___github.com_Dr0drigues_armadai-starters-7d70fef7".into())`. C'est la valeur que figeait le test d'avant T3 (§ 0.3, B4) : une mesure de rc.15, pas un calcul ;
  - `cache_key_before_492("https://github.com/github/awesome-copilot.git") == None`, une URL en minuscules dont la clé n'a pas changé ;
  - `cache_key_before_492("HTTPS://example.com/a") == None`, longue sous les deux règles (schéma en majuscules).

  Mutations :
  - `is_plain_url` à la place de `is_plain_url_before_492` → rouge (`None` pour la première) ;
  - retirer `&& !is_plain_url(url)` → rouge (`Some` pour la deuxième) ;
  - `short_key` au format `~` → rouge.
- `cache_keys_differ_beyond_case` : le commentaire seul change, rien à muter.
- `cache_key_before_492_is_the_short_key_rc15_gave` est devenu `cache_key_rc15_is_the_key_rc15_gave` à T3c (`registries.rs:659`, voir T3c).
- [x] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- Commit : `fix(core): keep the cache key rc.15 gave a url with an uppercase letter (#492)`.

#### T3b-b (cli-specialist) — lire l'ancien dossier, écrire sous le nouveau

Dépend de T3b-a. Fichiers :
- `crates/armadai/src/pack/cache.rs` ;
- `crates/armadai/src/pack/effective.rs` ;
- `crates/armadai/src/cli/pack.rs` ;
- `crates/armadai/tests/pack_cmd.rs`, `crates/armadai/tests/pack_link.rs` ;
- `CHANGELOG.md`.

- [x] La fonction unique de repli, dans `pack/cache.rs` :
  ```rust
  /// `<registry>/packs/<cache_key(url)>/<rel>` when it exists; else the same path under
  /// the key rc.15 gave `url` ([`cache_key_before_492`]) when that one exists, until the
  /// next `pack sync` fills the current one (#492); else the current path. For reading
  /// only: nothing is ever written, moved or deleted under the old key.
  pub fn store_path_to_read(registry: &Path, url: &str, rel: &Path) -> PathBuf
  ```
  Le repli se décide **chemin par chemin** (`symlink_metadata(...).is_ok()`), pas dossier par dossier. Raison : après le premier `pack sync`, le nouveau dossier existe, mais un snapshot verrouillé d'une version archive plus ancienne n'est encore que dans l'ancien (fait déduit ci-dessus). C'est la décision 1 appliquée à chaque chemin lu.

  Une URL en minuscules n'est pas concernée : `cache_key_before_492` y rend `None`, et la fonction rend le chemin neuf.
- [x] Les lecteurs passent par elle, et seulement eux :
  - `effective::snapshot_path_of` (`effective.rs:347`) : `store_path_to_read(registry, &source, &Path::new(&lock.pack).join(&id))` remplace `snapshot_dir_in`. Cela couvre `snapshot()` (tous les lecteurs du projet, le gate et le hook `grant`), `pack status` et `pack test`.
  - `versions_in` (`cache.rs:224`) lit `store_path_to_read(registry, url, Path::new(VERSIONS_FILE))`. Il en extrait une fonction privée `fn versions_at(path: &Path) -> Option<Versions>`, avec le même avertissement. T3c lui a donné un second argument, `versions_at(read, shown)` (`cache.rs:265`) : l'avertissement nomme le chemin sous la clé courante.
  - `check_entry` (`cli/pack.rs:705`, le test « commit perdu, snapshot présent ? ») : `store_path_to_read` à la place de `snapshot_dir_in`, pour qu'un snapshot gardé seulement par l'ancien dossier ne soit pas déclaré perdu.
- [x] Les écritures restent sous `cache_key`, sans changement :
  - `snapshot_dir_in`, `store_dir_in` ;
  - le clone `registry.join("starters").join(cache_key(..))` (`cache.rs:135`, `253` ; `copy.rs:135` ; `cli/pack.rs:655`, `697`) ;
  - `source_cache_dir` et `find_pack`.

  Le constructeur relit chacun de ces sites et le confirme.
- [x] `sync_source_with` (`cache.rs:254`) lit son `previous` **sous la nouvelle clé seule** : `versions_at(&store_dir_in(registry, url).join(VERSIONS_FILE))`, jamais par le repli. Raison : la collision forgée de #492 (ci-dessous). Si l'ancien dossier est partagé par deux sources, son `versions.yaml` peut être celui de l'autre. Le reporter dans le nouveau `versions.yaml` ferait entrer dans la nouvelle clé des versions que la source ne donne pas. Coût : pour une source archive, le premier `pack sync` après la mise à jour ne liste que la version courante. Une version plus ancienne verrouillée reste lisible et reprise (étape suivante), mais `pack update --version <ancienne>` ne la trouve plus.
- [x] `ensure_snapshot_in` (`cache.rs:106`). Après `if dest.is_dir() { return Ok(dest) }`, et avant de toucher au clone, une étape nouvelle reprend un snapshot que l'ancien dossier détient :
  - `let earlier = store_path_to_read(registry, &source.url, &Path::new(pack).join(&id));`
  - si `earlier != dest && earlier.is_dir()` : `copy_tree(&earlier, &tree)` dans le même dossier de transit. Livré avec `earlier.symlink_metadata().is_ok_and(|m| m.is_dir())` à la place de `is_dir()` (`96415c9`) : un lien de l'ancien dossier n'est pas suivi ;
  - pour une source archive, le même contrôle `tree_digest(&tree) == available.digest` qu'aujourd'hui, avec le même message ;
  - puis `reject_escaping_links`, `make_read_only` et le renommage en place, inchangés.

  On lit l'ancien dossier, on écrit dans le nouveau, rien n'est déplacé. Un snapshot git n'est pas revérifié (il porte le nom de son commit), comme quand `snapshot()` le lit. Ainsi, après `pack sync`, chaque entrée du lock a son snapshot sous la nouvelle clé, et l'ancien dossier peut être supprimé.
- [x] La zone `starters/` n'a **pas** de repli. Les commandes qui la lisent (`init --pack` par `find_pack`, `pin` et `record_origin` ; `pack add`, `pack update` et l'update en mode copie par `locate`) synchronisent la source dans la même exécution, ou en cas d'absence locale (`resolve_pack_dir`). Elles remplissent donc la nouvelle clé avant de la lire, comme pour toute source absente du cache. Seuls `pack/effective.rs` et `pack/status.rs`, qui ne touchent jamais au réseau, ont besoin du repli. Le constructeur confirme, pour `init --pack`, que `find_pack` manqué mène bien à la synchronisation.
- [x] **Collision forgée de #492 : pas de garde de plus.** Deux sources forgées peuvent avoir partagé l'ancien dossier.
  - Les snapshots y portent le nom de leur contenu (commit, ou digest vérifié à l'écriture). Le repli lit donc, pour l'`id` du lock, le contenu que ce lock désigne, exactement comme avant la mise à jour.
  - `versions.yaml` peut être celui de l'autre source. Le repli le lit partout où `versions_in` est appelé : pas seulement pour des notes et des listes (`pack status`, la note « version plus récente »), mais aussi pour `resolve_in` (choix d'une version), les `holders` (`pack/mod.rs`), l'update en mode copie (`copy.rs`) et `init --pack` (`init.rs`) (correction de la version précédente de ce plan, relevée par `guardian` au rejet de `32966d5`). Le risque est **inchangé par rapport à la rc.15**, qui lisait ce même fichier sous cette même clé. Il n'entre jamais dans la nouvelle clé (étape `previous` ci-dessus), et `pack add`, `pack update` et l'update en mode copie synchronisent la source avant de lire `versions_in`, donc lisent le fichier neuf.
  - Une garde par l'URL enregistrée n'est pas possible pour une source archive, où rien n'enregistre l'URL. Pour git, elle obligerait à lire `.git/config`, qui contient les identifiants.

  C'est donc acceptable comme avant la mise à jour, et le repli s'éteint de lui-même au premier `pack sync`.
- [x] Aucun texte visible nouveau : aucun message n'est ajouté ni changé. L'erreur `is not in the local cache` reste, pour un snapshot absent sous les deux clés.

Tests :
- Unitaire `store_path_to_read_falls_back_to_the_rc15_key_only_when_needed` (`pack/cache.rs`). Registre jetable ; `rel = demo/<40 hex>`.
  - URL à majuscule `https://example.com/Org/packs.git` :
    - (a) chemin seulement sous l'ancienne clé → ce chemin-là ;
    - (b) sous les deux → le neuf ;
    - (c) sous aucune → le neuf.
  - URL en minuscules `https://example.com/org/packs.git`, avec un dossier posé à la main sous `cache_key_before_492` de l'URL à majuscule → le neuf de l'URL en minuscules.

  Égalités de chemins, et les noms de clé comparés sans égard à la casse (règle de #492). Mutations :
  - préférence inversée → rouge en (b) ;
  - repli retiré → rouge en (a).
- Intégration `link_and_the_gate_read_a_snapshot_left_under_the_rc15_key` (`pack_link.rs`, sur le modèle de `Env::snapshot`, l.44, et du test du gate vers l.494).
  - Source git à majuscule ; snapshot `demo/<commit>` écrit seulement sous `packs/<cache_key_before_492(url)>/` ; projet sous `policy.delegation: strict`.
  - Avant toute commande, relever l'arbre du registre : la liste triée des chemins avec leurs octets.
  - (1) `armadai link --target claude` : code 0, et un fichier compilé depuis le pack égale son contenu attendu, en entier.
  - (2) `armadai __claude-policy-gate` sur une délégation que le flow autorise : la sortie égale, en entier, celle du cas permis des tests existants. Aucun refus « the project's pack cannot be read ».
  - (3) L'arbre du registre est identique, octet pour octet, et `packs/<cache_key(url)>` n'existe pas : ni `link` ni le gate n'écrivent dans le cache.

  Mutation : `store_path_to_read` qui ne rend que le chemin neuf → rouge en (1), avec la ligne `… is not in the local cache …`, et en (2).
- Intégration `pack_sync_moves_a_project_off_the_rc15_cache` (`pack_cmd.rs`, `#[cfg(unix)]`, faux `curl` d'`archive_of`). C'est le test de bout en bout de la décision.
  - Source archive dont l'URL a une majuscule (par exemple `https://example.com/Packs/demo.tar.gz`, forme confirmée par le constructeur). `pack add` à la version 1.0.0.
  - On simule rc.15 : renommer `packs/<cache_key>` en `packs/<cache_key_before_492>`, et `starters/<cache_key>` en `starters/<cache_key_before_492>`. Relever l'arbre de ces deux anciens dossiers (chemins et octets).
  - La source passe en 1.1.0 (le faux `curl` sert la nouvelle archive), et le lock reste en 1.0.0.
  - (1) `armadai link --target claude` → code 0, par le repli.
  - (2) `armadai pack sync` → code 0, sans ligne `warn:`. Le snapshot 1.0.0 est repris sous la nouvelle clé, et `versions.yaml` neuf existe.
  - (3) Les deux anciens dossiers sont identiques, octet pour octet, à leur relevé : jamais écrits.
  - (4) Renommer les anciens dossiers hors du registre, puis `armadai link --target claude` → code 0 : la nouvelle clé se suffit, et l'ancien dossier pouvait être supprimé.

  Mutations, chacune jouée seule :
  - repli retiré → rouge en (1) ;
  - reprise retirée de `ensure_snapshot_in` → rouge en (2) (`the cache no longer holds pack demo 1.0.0 …`) ;
  - reprise qui écrit `earlier` au lieu de `dest` → rouge en (3) ou en (4) ;
  - `previous` lu par le repli → rouge par une assertion de plus en (2) : `versions.yaml` neuf ne liste que `1.1.0`.

  Ce dernier point fige le choix de la collision. Le constructeur dit, s'il le voit, quelle assertion rougit.
- Les tests existants de `cache.rs`, `pack_link.rs`, `pack_effective.rs`, `pack_signal.rs`, `pack_cmd.rs` et `init_pack_sources.rs` restent verts, sans retouche.
- [x] Corrections de rejet et décision 2, dans `CHANGELOG.md` (anglais) :
  - **ligne 18** (`### Changed`), texte livré à `c5604ce` : « A source whose URL contains an uppercase letter (for example a GitHub owner with an uppercase letter) gets a longer cache folder name, so that two sources that differ only by case never share a folder on a case-insensitive disk. Nothing stops after the update: until the next `pack sync` fetches the source again, the old folder is read, never written. After that, the old folder is no longer used and can be deleted by hand from `registry/starters/` or `registry/packs/` under your ArmadAI config folder (#492). » Le texte proposé d'abord disait « `pack sync` or `pack update` » ; il est faux, `pack update` ne reprend que la version qu'il verrouille (ci-dessus, Livré) ;
  - **ligne 13** (`### Security`, #367), en entier : « `link` and `unlink` could delete a file outside the project when a forged link manifest, for example one committed in a cloned repository, held a path whose `..` follows a missing folder and then crosses a symbolic link; such an entry is now refused and nothing is deleted (#367). »
- Commit : `fix(pack): read a cache left under the rc.15 key until the next pack sync (#492)`. Le CHANGELOG va dans le même commit ; la ligne 13 peut aller dans un commit `docs(changelog): say a forged manifest may come from a cloned repository (#367)`, un seul type par sujet. Livré : `7a7623c` (code et tests), `32966d5` (CHANGELOG 13 et 18), `96415c9` (lien non suivi, test de `check_entry` et reprise git), `c5604ce` (CHANGELOG 7 et 18 : `pack sync` seul).

### T3c (cli-specialist) — B4, suite : le repli couvre aussi les URL à fragment (#492, #544)

**Origine.** À l'approbation de T3b-a, `guardian` a relevé un point **déduit** : v1-a (#544) a changé le préfixe lisible d'une URL à `#fragment` (le fragment ne fait plus partie du nom), donc sa clé longue diffère aussi de celle de rc.15, avec le même arrêt de `link` jusqu'au `pack sync` et le même refus du gate sous `strict`. Dimitri, 2026-12-02 : « Étendre le repli (Recommandé) », en mesurant d'abord.

**Livré** (`6f5fb0a`, rejeté par `guardian` ; correctifs `4192a30`, `947acbe`, `c849861`, puis `af90020` après le rejet de `c849861` ; approuvée à `af90020`). `6f5fb0a` touche à la fois `armadai-core` (`registries.rs`) et `crates/armadai` (`pack/cache.rs`, tests, CHANGELOG), contrairement à la coupe par domaine de T3b ; les correctifs ont été confiés à `cli-specialist`. Elle se relit comme une seule tâche.

Mesure au binaire rc.15 (`pack add` sur une source locale, faux `curl`), avant tout code :
- seules changent de nom, en plus des URL à majuscule, les **archives à fragment sans requête** : rc.15 coupait l'URL montrée au seul `?`, et le fragment restait dans le préfixe ;
- une source **git avec fragment** est impossible en rc.15 : rien à relire ;
- une URL dont le `?` précède le `#` garde sa clé (la requête avalait déjà le fragment), comme une URL à fragment vide.

Conception livrée :

```mermaid
flowchart LR
  url["URL de la source"] --> ck["cache_key : clé courante (préfixe sans ? ni #)"]
  url --> rc["cache_key_rc15 : préfixe coupé au seul ?, identifiants retirés ; None si égale à cache_key"]
  ck -->|"chemin montré"| shown["snapshot_dir_in, store_dir_in"]
  rc -->|"chemin lu, si le courant manque"| read["store_path_to_read"]
  read -->|"lu"| snap["snapshot() : (lu, montré)"]
  shown -->|"montré"| snap
  snap -->|"LockedPack.snapshot = montré"| msgs["messages de link, skills, conflits"]
  snap -->|"erreur citant le lu"| si["shown_in(e, lu, montré)"]
  read --> va["versions_at(lu, montré)"]
  read --> pt["pack test : locked_shown + shown_in"]
```

Le nom du dossier de rc.15 peut contenir le **jeton du fragment** (`…_p.tar.gz_Tok3nSecret99~…`). Le repli le lit, mais **aucun message ne le montre** : chaque chemin lu sous l'ancienne clé a un double montré sous la clé courante, et une erreur qui cite le chemin lu est réécrite pour citer le chemin montré.

- [x] `cache_key_rc15(url) -> Option<String>` (`registries.rs:265-286`) remplace `cache_key_before_492`. Elle recalcule la clé de rc.15 : préfixe pris de `redact_credentials(url)` (identifiants retirés, comme en rc.15) coupé au seul `?`, puis `prefix_of` (`registries.rs:235`) ; forme courte `-<8 hex>` si `is_plain_url_before_492`, sinon `~<32 hex>` du SHA-256 de l'URL entière. Elle rend `None` quand cette clé égale `cache_key(url)`.
- [x] `store_path_to_read` appelle `cache_key_rc15` (`cache.rs:105`) ; rien d'autre ne change dans le repli.
- [x] Chemin lu, chemin montré :
  - `snapshot()` (`effective.rs:265-284`) rend `(lu, montré)` ; le montré est `snapshot_dir_in(registry, url, pack, id)`, sous la clé courante ;
  - `LockedPack.snapshot` reçoit le **montré** (`effective.rs:445-449`, `470-474`) : les messages de conflit, de provenance et de `skills` le citent (`effective.rs:490-577`, `cli/skills.rs:519`, `527`) ;
  - le lu sert aux lectures : `native_pack::files(&read)` et `StarterPack::load(&read)`, dont l'erreur passe par `shown_in(e, &read, &snap)` (`effective.rs:286-293`, appels l.437, 454, 457) ;
  - `snapshot_shown` (`effective.rs:296-306`) donne le montré du pack d'équipe à `pack test` (`cli/pack_test.rs:241`, `locked_shown` l.262-267), qui passe aussi ses erreurs par `shown_in` (l.247-250) ;
  - `versions_at(read, shown)` (`cache.rs:265`) : l'avertissement `… is not readable` nomme le chemin sous la clé courante (`versions_in`, l.258-263).
- [x] Aucun texte visible nouveau : les messages gardent leur texte, seul le chemin cité change pour celui de la clé courante.

Tests (les mutations ci-dessous sont celles qui doivent les faire rougir ; toutes vues rouges par le constructeur et rejouées par `guardian` ; s'y ajoutent les deux mutations de la couche standards, `map_err` retiré de `native_pack::files` et de `StarterPack::load`, rouges sur `a_standards_pack_under_the_rc15_folder_is_refused_without_its_token`) :
- `cache_key_rc15_is_the_key_rc15_gave` (`registries.rs:659`) : sept URL, chacune égale à la clé que le binaire rc.15 a donnée (majuscule dans le chemin, hôte à majuscule `https://Example.com/x`, fragment, majuscule et fragment, fragment-jeton, identifiants et fragment — ajouté à `4192a30` sur le rejet de `6f5fb0a`, fragment suivi de `?`) ; cinq URL rendent `None` (minuscules, requête, requête puis fragment, fragment vide, schéma en majuscules). Mutations : couper aussi au `#` ; garder les identifiants dans le préfixe ; retirer le `None` de l'égalité.
- `link_and_the_gate_read_a_snapshot_left_under_the_rc15_key` (`pack_link.rs:1277`) : boucle sur l'URL à majuscule et l'URL à fragment ; ligne de rapport exacte `claude: pack demo: compiled (1.0.0 (111111111111), from the cache)`, sorties égales à celles de la référence, gate muet et en succès, registre identique octet pour octet, aucun dossier sous la clé courante.
- `no_message_shows_the_fragment_token_of_the_rc15_folder_name` (`pack_link.rs:1377`) : plusieurs commandes de lecture sur un projet dont le dossier rc.15 porte le jeton ; aucune sortie ne contient le jeton, et l'avertissement de `versions.yaml` illisible nomme le chemin sous la clé courante.
- `a_link_in_a_snapshot_under_the_rc15_folder_is_refused_without_its_token` (`pack_link.rs:1417`, `#[cfg(unix)]`) : la ligne entière `Error: the pack holds a symbolic link, refused: <clé courante>/agents/evil.md`, sans jeton.
- `pack_test_names_the_current_key_never_the_rc15_folder` (`pack_link.rs:1446`, `#[cfg(unix)]`, ajouté à `c849861`) : même chose pour `pack test`, ligne `Error: the pack holds a symbolic link, refused: <clé courante>/evil.md`.
- Mutations attendues des quatre tests d'intégration : `cache_key_rc15` qui coupe aussi au `#` (repli raté pour l'URL à fragment) ; `shown_in` qui rend l'erreur telle quelle ; `snapshot()` qui met le lu dans `LockedPack.snapshot` ; `versions_at` qui montre le lu ; `pack test` sans `shown_in`.
- [x] CHANGELOG #544 (`CHANGELOG.md:7`) réécrite : pour une source à fragment, rien ne s'arrête ; jusqu'au premier `pack sync`, `link` lit l'ancien dossier sans l'écrire ; ensuite il ne sert plus ; son nom peut contenir le jeton, donc le supprimer à la main une fois la source synchronisée. Texte livré à `6f5fb0a` :
  « The token in the fragment of a source URL (`#…`) is masked as `#***`, like a query, in the lock, in messages and in the name of the cache folder. For a source with a fragment, the cache folders therefore change name (same hash, no token in the readable part). Nothing stops after the update: until the first `pack sync` fetches the source again, `link` reads the old folder, never writes it; after that the old folder is no longer used. Its name may hold the token, so delete it by hand once the source is synced: it stays in `registry/packs/` and `registry/starters/` under your ArmadAI config folder (`ARMADAI_CONFIG_DIR` when set, else `$XDG_CONFIG_HOME/armadai`, else `~/.config/armadai`) (#544). »
- Commits : `6f5fb0a fix(core): read the rc.15 cache folder of a source URL with a fragment too (#492, #544)`, `4192a30 test(core): pin the credentials part of the rc.15 cache key (#492)`, `947acbe fix(pack): never show the rc.15 folder name, which may hold a fragment token, in a message (#544, #492)`, `c849861 fix(pack): pack test names the snapshot under the current cache key, never the rc.15 folder (#544, #492)`.

Rejet de `6f5fb0a` par `guardian`, mot pour mot du journal : « (1) fallback reads rc.15 dirs whose name holds the fragment token, and two messages print that path (versions_at warn, native_pack symlink refusal) - measured; (2) credentials part of cache_key_rc15 untested ». (1) est traité par `947acbe` et `c849861` (séparation lu / montré, `pack test` compris), (2) par `4192a30`.

## 3. PR 2 : tâches (`fix/v1b-archives-messages`, depuis `master` après fusion de PR 1)

**État (2026-12-03, tête `e5b56c9`).**
- Branche `fix/v1b-archives-messages`, partie de `master` `ed34fe0` (après la fusion de la PR 1, #597, et la release `1.0.0-rc.16`, #598).
- Toutes les tâches sont approuvées par `guardian`, avec leurs têtes :
  - T4 à `5c2cace` ;
  - T4b à `2cd0e17` ;
  - T5 à `aa8a4a4`, après le rejet de `d21c0a8` ;
  - T6 à `6e1b6de`, après le rejet de `d042eba` ;
  - T7 à `e5b56c9`, après les rejets de `1080eec` et de `4879e96` (trois passes) ;
  - T8 à `59c64b5`.
- Aucune tâche n'est à refaire.
- **Suite** : revue de la branche par `reviewer`, validation par `validator`, essai par script (`essai.sh`, § 4), fusion sous mandat.
- Issues de suite :
  - #594, étendue par T6 et T7 : les messages hors du chemin de synchronisation, plus `skills show` et `skills info` ;
  - #600 : les sources git ne passent pas le contrôle des noms (ouverte sous mandat à l'approbation de T5) ;
  - #601 : `status::id12` coupe à 12 octets et paniquerait sur un caractère multi-octet à la frontière (T7).

### T4 (schema-specialist) — B6 : `printable` et `printable_text`

**Livré** (`5c2cace`, approuvée par `guardian` ; 5 mutations rouges). La liste de T4 était celle de la spec. La liste et les tests ci-dessous sont l'état final, après T4b (`2cd0e17`).

Fichiers : `crates/armadai-core/src/starter.rs`.

- [x] Fonction privée `fn unsafe_for_terminal(c: char) -> bool` (`starter.rs:182`). Elle rend vrai pour `c.is_control()` et pour :
  ```
  '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}'
  ```
  U+00AD, U+061C, U+180E et U+2060–U+2064 sont ajoutés par T4b, décision de Dimitri du 2026-12-03 : « Les ajouter (Recommandé) ». La liste est écrite à la main (`std` n'a pas la catégorie Cf) ; une ligne de commentaire le dit.
- [x] `pub fn printable(text: &str) -> String` (`starter.rs:206`) : échappe ce que `unsafe_for_terminal` désigne, sous la forme inchangée `escape_unicode` (`\u{202e}`). `printable` et `printable_text` passent toutes deux par la fonction privée `escape_where(text, keep)` (l.195).
- [x] `pub fn printable_text(text: &str) -> String` (`starter.rs:212`) : comme `printable`, mais `\n` et `\t` passent. La doc dit que c'est pour la sortie multi-ligne d'un outil, et qu'un `\r` reste échappé parce qu'il peut effacer une ligne.

Tests (`starter.rs`) :
- `printable_escapes_every_bidi_and_invisible_point` (l.884) : boucle sur **chaque** point de la liste. Les bornes sont écrites dans le test (table `BIDI`, l.871, 9 plages) : U+00AD, 061C, 180E, 200B à 200F, 2028, 2029, 202A à 202E, 2060 à 2064, 2066 à 2069, FEFF. Pour chacun, `printable(&format!("a{c}b"))` égale `format!("a{}b", c.escape_unicode())`. La boucle est construite à partir de ces bornes, pas de la fonction.

  Mutation : retirer une plage (par exemple `2066..=2069`) → rouge. Le constructeur mute chaque plage, une à la fois : 5 rouges à T4, puis les plages de T4b.
- `printable_keeps_the_neighbours` (l.898) : U+00AC, U+061B, U+180D, U+200A, U+2027, U+2030, U+205F, U+2065, U+206A, `é` et `→` passent tels quels (égalité). Mutation : élargir une plage (`2027..=2029`, ou `205F..=2064`) → rouge.
- `printable_escapes_newline_and_tab` (l.904, ajouté par T4b, suggestion de `guardian` à T4 : le défaut existait avant le lot) : `printable("a\nb") == "a\\u{a}b"` et `printable("a\tb") == "a\\u{9}b"`. Mutation : `printable` qui laisse passer `\n` et `\t` (le `keep` de `printable_text`) → rouge.
- `printable_text_keeps_newline_and_tab_only` : `printable_text("l1\nl2\tx\r\u{1b}[31m\u{7}\u{202e}")` == `"l1\nl2\tx\\u{d}\\u{1b}[31m\\u{7}\\u{202e}"` (égalité). Mutations :
  - laisser passer `\r` → rouge ;
  - échapper `\n` → rouge.
- `printable_text_is_idempotent` : `printable_text(printable_text(s)) == printable_text(s)` pour la chaîne ci-dessus, parce qu'une erreur échappée à sa source peut être relayée par un message qui échappe le sien (§ 3, règles communes à T6 et T7). Mutation : échapper aussi `\` → rouge.
- Le test existant `note_escapes_control_characters` (`init_pack_sources.rs:366`) reste vert.
- [x] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- Commit : `fix(core): escape bidi and invisible characters in printable text (#502)` (`5c2cace`).

#### T4b (schema-specialist) — liste étendue et test de `\n`

**Livré** (`2cd0e17`, approuvée par `guardian`, 4 mutations rouges). C'est une reprise de T4 hors rejet. À l'approbation de T4, `guardian` a fait deux suggestions :
1. Des caractères Cf manquaient à la liste de la spec. Dimitri, 2026-12-03 : « Les ajouter (Recommandé) ».
2. Aucun test ne vérifiait que `printable` échappe `\n`.

- [x] `unsafe_for_terminal` : ajout de U+00AD, U+061C, U+180E et U+2060–U+2064 (liste finale ci-dessus).
- [x] Table `BIDI` du test de boucle et voisins de `printable_keeps_the_neighbours` étendus en conséquence (U+00AC, U+061B, U+180D, U+205F, U+2065).
- [x] Nouveau test `printable_escapes_newline_and_tab`, avec sa mutation (ci-dessus).
- Commit : `fix(core): escape more invisible characters in messages (#502)` (`2cd0e17`).
- `guardian` n'a relevé qu'un écart, entre le plan ou la spec et le code (les listes de T4 et le nouveau test). Il est corrigé ici, ainsi que dans la spec (B6, deux notes).

### T5 (cli-specialist) — B5 : décoder l'échappement de `tar` (#501)

**Livré** : commits `e5efbc1` (mesure, § 5), `006e308` (code et tests), `d21c0a8` (entrée du CHANGELOG déplacée) et `aa8a4a4` (tests). Approuvée par `guardian` à `aa8a4a4`, après le rejet de `d21c0a8`, avec 3 mutations rouges. `guardian` a mesuré la garde sûre sur 14 noms, avec bsdtar et gtar, en locale `C` et UTF-8.

**Écarts du livré par rapport au texte ci-dessous :**
1. **Entrée du CHANGELOG.** `006e308` l'avait mise dans la section de rc.16, déjà publiée. `d21c0a8` l'a déplacée sous un nouveau `## Unreleased`, `### Fixed`.
2. **Tests d'intégration, rejet de `guardian` sur `d21c0a8`.** Les deux tests `pack_sync_*` lançaient en fait `pack add`.
   - `guardian` a mesuré que `pack add` couvre aussi le chemin de `cache.rs`, mais le nom du test et le critère 5 disent `pack sync`.
   - Le refus était vérifié par un `contains`.
   - `aa8a4a4` fait lancer `pack sync` aux deux tests (`pack_cmd.rs:4275` et `:4311`, sous `LC_ALL=C`), et compare la ligne de refus **entière** :
     ```
       warn: failed to sync starter source https://example.com/packs.tar.gz: refusing to extract archive https://example.com/packs.tar.gz: unsafe entry path './..\x' (zip-slip guard)
     ```
     Le code de sortie attendu est 1, et aucun `a.md` n'est extrait sous `registry/starters`. Le nom cité est `'./..\x'`, avec le `./` que `tar` ajoute (et non `'..\x'`).
3. **Octal court.** Après une `\`, `decode_tar_name` exige 3 chiffres octaux (`rest.get(..3)`). Une suite plus courte garde la `\` (tar écrit toujours 3 chiffres). `decode_tar_name_decodes_what_tar_escapes` (`mod.rs:1654`) le fige avec ces cas en plus de la liste ci-dessous :
   - `n\nx` → `n<LF>x` ;
   - `x\9` → `x\9` ;
   - `x\05` → `x\05`.

   Une suite courte en **fin** de nom (`x\1`, `x\12`, suggestion de `guardian`) n'a pas de test. Elle suit le même chemin que `x\05` (**lu**, non exécuté).
4. **Test ajouté** : `extract_archive_does_not_decode_a_zip_listing` (`mod.rs:1701`). `unzip -Z1` imprime les noms bruts, donc la branche zip ne décode rien. Le test attend la ligne `refusing to extract archive lbl: unsafe entry path 'a\tb' (zip-slip guard)`.
5. **Remarque de `guardian`, non traitée dans ce lot.** Un nom `a<LF>b` arrive dans `starters/` mais pas dans le snapshot de `packs/`. Il n'a pas été examiné plus avant.
6. **Hors lot.** Les sources git ne passent pas le contrôle des noms d'entrée. `lead` a ouvert l'issue #600 sous mandat, à l'approbation de T5.

Fichiers : `crates/armadai/src/starters_registry/mod.rs`, `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`, `CHANGELOG.md`, et ce plan (§ 5, consignation de la mesure).

**Étape de mesure (avant tout code) : échappement de bsdtar et de GNU tar.** La mesure faite est consignée au § 5 : locale UTF-8 `fr_FR.UTF-8`, 8 listages concordants.
- [x] Dans une copie jetable (`scratch.sh new tarq`), créer `src/` avec des fichiers dont les noms sont :
  - `é.md` (octets `\303\251`) ;
  - `a\b.md` (un vrai `\`) ;
  - `a\101.md` (un vrai `\` suivi de chiffres) ;
  - `t<TAB>x.md` ;
  - `c<ESC>[31m.md` ;
  - `n<LF>x.md` ;
  - `r<CR>x.md`.

  Utiliser `printf` pour les octets.
- [x] Construire `bsd.tgz` par `tar -czf` et `gnu.tgz` par `gtar -czf`. Les lister avec **les deux** outils dans **les deux** locales (`LC_ALL=C`, `LC_ALL=en_US.UTF-8`) : `LC_ALL=$loc $outil -tzf $archive | od -c`. Cela fait 8 sorties.
- [x] Rapporter les 8 sorties. Les consigner dans le § 5 de ce plan, dans un commit à part `docs(plan): record how bsdtar and GNU tar escape listed names (#501)`. Questions auxquelles la mesure répond :
  1. chaque outil double-t-il un `\` littéral ?
  2. sous quelle forme imprime-t-il un octet ≥ 0x80, un octet de contrôle, `\n`, `\t`, `\r` ?
  3. un nom à `\n` tient-il sur une ligne ?
- [x] Supprimer la copie (`scratch.sh rm`).

**Conception** (la garde `archive_entry_is_safe` ne change pas).
- [x] `fn decode_tar_name(line: &[u8]) -> Option<String>` : parcours des octets. Un `\` suivi de :
  - 3 chiffres octaux dont la valeur est un octet que tar échappe (< 0x20, 0x7F ou ≥ 0x80) → cet octet ;
  - `\` → `\` ;
  - `n`, `t`, `r`, `a`, `b`, `f`, `v` → le caractère ;
  - **toute autre suite**, dont `\101` (un `A` imprimable, que tar n'échappe jamais) → le `\` est gardé tel quel.

  Le résultat est lu en UTF-8 ; s'il n'est pas valide, la fonction rend `None`.

  Raison du « gardé tel quel » : la fonction ne transforme jamais en nom sûr un nom qui contenait un vrai `\`, que l'outil le double ou non. Un `\` resté dans le nom est refusé par la garde inchangée.

  La forme exacte des suites reconnues s'ajuste à la mesure. Si un outil imprime une forme non prévue ici, le constructeur s'arrête et la rapporte avant d'écrire.
- [x] `list_archive_entries`, branche `tar` seulement (la branche `unzip -Z1` ne change pas) : chaque ligne devient `decode_tar_name(&line).unwrap_or_else(|| String::from_utf8_lossy(&line).into_owned())`. Un nom non décodable garde sa forme brute, qui contient le `\` de l'échappement : il reste refusé, comme aujourd'hui. Les limites (nombre, longueur) s'appliquent aux lignes brutes, comme aujourd'hui.
- [x] Si la mesure montre qu'un outil coupe un nom à `\n` sur deux lignes, rien ne change pour ce cas : le refus ou l'acceptation d'aujourd'hui est rapporté, sans nouveau traitement. Sans objet : la mesure du § 5 montre que les deux outils impriment un nom à `\n` sur une seule ligne (`n\nx.md`).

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
- Intégration, critère 5, `pack_sync_refuses_an_archive_with_a_backslash_name` : même archive avec, en plus, un fichier nommé `..\x`. Attendu : la synchronisation échoue avec la ligne existante `refusing to extract archive <label>: unsafe entry path './..\x' (zip-slip guard)` (ligne entière, dans l'avertissement de `sync_warning` ; `tar` liste le nom avec son `./`, `pack sync` sort en code 1), et rien n'est extrait. Mutation : `decode_tar_name` qui retire tout `\` → rouge.
- [x] Le constructeur lance ces tests deux fois sous macOS : une fois avec `tar` = bsdtar, une fois avec `PATH` préfixé d'un dossier jetable où `tar` est un lien vers `gtar`. Il rapporte les deux résultats, et la mutation rouge dans **au moins** le cas GNU (celui de la CI). Si bsdtar n'échappe pas en locale C, il le dit : le test ne mord alors que sous GNU, ce qui est le cas de la CI. Ni le plan ni le journal ne portent le rapport des deux passes. Le journal dit seulement que `guardian` a mesuré la garde avec les deux tars et dans les deux locales, et vu 3 mutations rouges. `validator` le rejoue.
- [x] Doc `starter-packs.md` : les noms listés par `tar` sont décodés de son échappement avant les contrôles, si bien qu'un nom non ASCII est accepté quelle que soit la locale ; un `\` réel reste refusé. Livré sous la forme d'une puce de la liste des contrôles d'extraction (`starter-packs.md:878`).
- [x] CHANGELOG `### Fixed` (#501), sous `## Unreleased` (écart 1).
- Commit : `fix(pack): decode tar's escaping of listed names before the zip-slip guard (#501)` (`006e308`). Les tests sont corrigés par `aa8a4a4`, `test(pack): run pack sync and compare the whole refusal line in the #501 tests`.

### Règles communes à T6 et T7 (B6, « À chaque source »)

Décision de Dimitri, 2026-12-02 : « À chaque source ». Conception retenue :

```mermaid
flowchart LR
  url["URL d'une source"] -->|"printable(redact_url)"| msg["message qui la cite"]
  out["stderr de curl, git, tar"] -->|"mask_url_secrets puis printable_text"| msg
  ent["nom d'entrée, nom de lien"] -->|"printable"| msg
  val["index, versions.yaml, lock, pack.yaml"] -->|"printable ou printable_text"| msg
  msg -->|"bail!, anyhow!"| err["erreur déjà sûre"]
  msg -->|"eprintln!, println!"| term["terminal"]
  err -->|"? jusqu'à main"| main["main : Error: {e:?} inchangé"]
  err -->|"warn: {e} inchangé"| term
  main --> term
```

Chaque valeur venue d'une source, d'un outil, d'un index, d'un `versions.yaml`, d'un lock ou d'un `pack.yaml` est échappée **là où un message la cite**. Les appelants qui ne font que relayer une erreur (`warn: {e}`, `?` jusqu'à `main`) ne changent pas : l'erreur y arrive déjà sûre.

- **Masquer d'abord, échapper ensuite** : `mask_url_secrets` cherche l'URL brute dans le texte ; une URL échappée avant ne serait plus trouvée, et son secret passerait.
- `printable` pour une valeur d'une ligne (URL, nom, version, id) ; `printable_text` pour une sortie d'outil (stderr) ou une erreur YAML qui peut tenir sur plusieurs lignes.
- Une erreur déjà échappée, relayée par un message qui échappe à nouveau (`git_failure` relayée par `masked`), ne change pas : `printable_text` est idempotent (test de T4).
- Le texte de chaque message ne change pas ; seule la valeur interpolée passe par la fonction.
- Les numéros de ligne sont ceux de la tête du 2026-12-02 ; T5 décale ceux de `starters_registry/mod.rs` : retrouver chaque site par son texte.
- Un site **sûr** (verdict sans changement) l'est parce que sa valeur est validée à un alphabet sans caractère de contrôle avant le message, ou construite par `armadai` ; la raison est écrite à côté.
- Chaque test de site appelle la fonction du site (ou la commande, pour un site qui n'écrit que sur le terminal) et compare la chaîne ou la ligne entière ; sa mutation retire l'échappement **de ce site seul**. Un test qui passe par un relais ne mute pas un autre site.

**Option écartée (B, au point de sortie).** Le plan recommandait d'échapper dans `main` (`Error: {}` + `printable_text(&format!("{e:?}"))`, `main` rendant `ExitCode`), avec le masquage à la source. Dimitri a choisi A le 2026-12-02 ; B n'est pas construite, `main.rs` n'est pas touché.

### T6 (cli-specialist) — B6 : sources de la synchronisation (#502)

**Livré** : `d042eba`, puis `6e1b6de` après un rejet de `guardian` sur `d042eba`. Approuvée à `6e1b6de`, où `guardian` a mesuré le site 14 au binaire.
- Le rejet portait sur le refus de `skills add` (`cli/skills.rs:277`), qui imprimait encore l'ESC brut alors que le CHANGELOG disait `skills add` couvert. Il a ajouté le site 14 et son test.
- Les 13 autres sites ont été confirmés.
- Les lignes d'affichage de `skills show` et `skills info` vont à #594.
- Les écarts de construction sont listés plus bas (1 à 5). Ils sont complets :
  - site 14 : ligne 14 du tableau ;
  - forme du test du site 6 : écart 3 ;
  - ligne du CHANGELOG complétée par T7 : case du CHANGELOG, en fin de tâche.

Dépend de T4 (et de T5 pour le test du site 7). Fichiers :
- `crates/armadai/src/cli/skills.rs` (site 14) ;
- `crates/armadai/src/starters_registry/mod.rs` ;
- `crates/armadai/src/skills_registry/sync.rs` ;
- `crates/armadai/tests/pack_cmd.rs`, `crates/armadai/tests/skills_sync.rs`, `crates/armadai/tests/init_pack_sources.rs` ;
- `CHANGELOG.md`.

Liste vérifiée des sites (lus le 2026-12-02) :

| # | Site | Ce qu'il cite | Traitement |
|---|---|---|---|
| 1 | `starters_registry/mod.rs:84-87`, `the history of {} was rewritten at the source` | `redact_url(url)` | extrait dans `fn history_rewritten_warning(url: &str) -> String` (même texte), qui cite `printable(&redact_url(url))` ; l'appel devient `eprintln!("{}", history_rewritten_warning(url))` |
| 2 | `mod.rs:155-159`, `git_failure` | argv et stderr de `git` | `printable_text` sur le message, **après** le pli de `mask_url_secrets`. Couvre `git_output` (`mod.rs:122`), donc `pack/cache.rs:140`, `343`, `351`, `369`, `pack/lock.rs:387`, et les appels directs `pack/lock.rs:356`, `384` |
| 3 | `mod.rs:418`, `fetch_archive` : `let shown = redact_url(url)` | URL de la source, dans `cannot stage {shown}` (441), `could not install archive {shown}` (447) et le `label` passé à `extract_archive` (444) et `reject_escaping_links` (445) | `let shown = printable(&redact_url(url))` |
| 4 | `mod.rs:559`, `download_to` : `let shown = redact_url(url)` | URL dans `download {shown} refused` (564), `not found` (587), `could not run` (589), `failed` (593) | `let shown = printable(&redact_url(url))`. Couvre aussi `cli/models.rs:110` et `cli/update.rs:78`, `100`, `124`, `139` |
| 5 | `mod.rs:593-597`, stderr de `curl` | stderr brute, non masquée (curl peut citer l'URL) | `printable_text(&mask_url_secrets(stderr.trim(), url))` |
| 6 | `mod.rs:275-278`, `failed to list archive entries for {label}: {}` | stderr de `tar` ou `unzip` | `printable_text(&String::from_utf8_lossy(&stderr))` |
| 7 | `mod.rs:303-307`, refus zip-slip | `{unsafe_entry}`, nom lu de l'archive | `printable(unsafe_entry)` |
| 8 | `mod.rs:521-525`, refus d'un lien | `'{link}'`, chemin d'un lien de l'archive | `printable` sur `path.strip_prefix(&root).unwrap_or(&path).display().to_string()` |
| 9 | `mod.rs:619-622`, `sync_warning` | `{url}` de la source | la ligne cite `printable(&redact_url(url))` ; `mask_url_secrets(&line, url)` reste appliqué, pour l'URL que `err` peut citer brute |
| 10 | `skills_registry/sync.rs:53`, `check_source` : `let shown = redact_url(source)` | source de `registries.yaml` ou tapée, dans les trois refus (55, 58, 68) | `let shown = printable(&redact_url(source))` |
| 11 | `sync.rs:97-101`, `sync_all` : `warn: failed to sync {}: {}` | `redact_url(source)` | `printable(&redact_url(source))` ; `e` est déjà sûre (sites 10, 12, 13) |
| 12 | `sync.rs:117-123`, `git clone failed for {}: {}` | stderr de `git` | `printable_text(&mask_url_secrets(&stderr, url))` |
| 13 | `sync.rs:136-142`, `git pull failed for {}: {}` | stderr de `git` | `printable_text(&mask_url_secrets(&stderr, source))` |
| 14 | `cli/skills.rs:277`, `cmd_add`, `Invalid source '{}'. Use owner/repo, …` (frère du site 10, relevé par `guardian` au rejet de `d042eba`) | `redact_url(source)` | `printable(&redact_url(source))` ; test `skills_add_escapes_an_unparsable_source` (`skills_sync.rs`, ligne entière), mutation : retirer `printable` → rouge |

Sites relus et **sûrs**, sans changement :
- `mod.rs:88-91` (`git {} failed`, passé à `masked`) : argv constant et dossier du cache construit par `armadai`.
- `mod.rs:150-152`, `masked` : relaie une erreur déjà échappée (site 2) ou le message ci-dessus ; `mask_url_secrets` ne réintroduit aucun caractère.
- `mod.rs:244-263`, `270` (`refusing archive {label}: {reason}`) : `label` vient des sites 3 ou 20 (T7), `reason` est un texte fixe ou une erreur d'E/S locale.
- `mod.rs:394-396` (`check_extracted_size`) : `label` déjà sûr, stderr jetée (`Stdio::null`).
- `sync.rs:126` (`Cloned {}`), `140`, `147`, `149` : `url` et `repo` sont construits à partir de `owner`/`repo`, que `check_source` limite à `[A-Za-z0-9._-]`.
- Les relais : `mod.rs:629`, `pack/mod.rs:140` (dont `pack add` vers `main`) et `714`, `cli/pack.rs:352`, `cli/init.rs:388-391` (via `sync_warning`) ; `cli/models.rs:128-131` (via `download_to`).

- [x] Chaque ligne du tableau. Le constructeur relit chaque site et chaque verdict « sûr », confirme ou corrige, et ajoute tout message de ces deux fichiers qui cite une valeur venue d'une source ou d'un outil et qui manque au tableau. Le site 14, dans un troisième fichier, a été ajouté au rejet.
- [x] Vérifier que le `--` devant les arguments de `git` (`sync.rs:113`, `mod.rs:105`) est toujours là.

**Étape de mesure (avant le test du site 6).** Le site 6 ne se déclenche qu'avec une stderr de `tar` ou `unzip` qui porte un caractère de contrôle, et la règle garde les vrais `tar`/`unzip` (pas de faux outil). Le constructeur mesure, avec `gtar` et `bsdtar`, la stderr de `tar -tzf` sur un fichier corrompu nommé `x<ESC>[31m.tar.gz` : `tar -tzf "$(printf 'x\033[31m.tar.gz')" 2>&1 | od -c`. Si un des deux outils recopie l'ESC brut, le test du site 6 s'écrit avec cet outil (le cas GNU est celui de la CI). Si aucun ne le recopie brut, **le site 6 ne se déclenche par aucun test raisonnable** : le constructeur le rapporte avec la sortie, garde le traitement, et `guardian` relit le site à la main.

Tests, un par site. Chaque attendu est une égalité sur la chaîne ou la ligne entière ; `\u{1b}` dans un attendu désigne le texte de l'échappement, l'ESC brut est écrit `<ESC>`.

| Site | Test | Déclencheur | Attendu | Mutation (→ rouge) |
|---|---|---|---|---|
| 1 | `history_rewritten_warning_escapes_the_url` (unitaire) | `history_rewritten_warning("https://h/a<ESC>[31m\u{202e}?sig=SECRETSECRET")` | `  warn: the history of https://h/a\u{1b}[31m\u{202e}?*** was rewritten at the source; its cache was reset to it` | retirer `printable` du site 1 |
| 2 | `git_failure_masks_then_escapes_stderr` (unitaire) | `git_failure(&["clone", "--", "https://u:SECRETSECRET@h/r<ESC>"], "fatal: one<ESC>[31m\u{202e}\nhint: two\r")` | `git clone -- https://***@h/r\u{1b} failed: fatal: one\u{1b}[31m\u{202e}` + `\n` réel + `hint: two\u{d}`, sans `SECRETSECRET` | (a) retirer `printable_text` → rouge ; (b) l'appliquer **avant** le masquage → rouge (l'URL de l'argv, échappée, n'est plus trouvée : `SECRETSECRET` reste) |
| 3 | `fetch_archive_escapes_the_source_it_refuses` (unitaire, `#[cfg(unix)]`) | `fetch_archive` avec un `fake_curl` qui sert une archive dont l'unique entrée est un lien `l` vers `/` ; URL `https://h/a<ESC>[31m.tar.gz` | `refusing archive https://h/a\u{1b}[31m.tar.gz: link 'l' points outside the archive` | retirer `printable` du site 3 |
| 4 | `download_to_escapes_the_url_it_refuses` (unitaire) | `download_to("true", "http://h/a<ESC>[31m\u{202e}", …)` | `download http://h/a\u{1b}[31m\u{202e} refused: archive sources must use an https:// URL` | retirer `printable` du site 4 |
| 5 | `download_to_masks_and_escapes_curl_stderr` (unitaire, `#[cfg(unix)]`) | `fake_curl` qui écrit sur stderr `curl: (22) https://h/a.tar.gz?sig=SECRETSECRET`, puis `second\r<ESC>[31m\a`, et sort en 22 | `download https://h/a.tar.gz?*** failed (exit status: 22): curl: (22) https://h/a.tar.gz?***` + `\n` réel + `second\u{d}\u{1b}[31m\u{7}` | (a) retirer le masque → rouge (`SECRETSECRET`) ; (b) retirer `printable_text` → rouge |
| 6 | `list_archive_entries_escapes_the_tool_stderr` (si la mesure le permet) | `list_archive_entries` sur le fichier corrompu de la mesure | la chaîne entière, `\u{1b}` à la place de l'ESC | retirer `printable_text` du site 6 |
| 7 | `extract_archive_escapes_an_unsafe_entry_name` (unitaire, `#[cfg(unix)]`, après T5) | archive (`tar_gz`) dont un fichier s'appelle `..\<ESC>[31m.md`, construite et listée sous `LC_ALL=C` | `refusing to extract archive lbl: unsafe entry path '..\\u{1b}[31m.md' (zip-slip guard)` : le `\` réel reste un `\`, l'ESC devient `\u{1b}` | retirer `printable` du site 7 |
| 8 | `reject_escaping_links_escapes_the_link_name` (unitaire, `#[cfg(unix)]`) | un arbre avec un lien `l<ESC>[31m` vers `/` | `refusing archive lbl: link 'l\u{1b}[31m' points outside the archive` | retirer `printable` du site 8 |
| 9 | `sync_warning_escapes_and_masks_the_url` (unitaire) | (a) `sync_warning("https://h/a<ESC>[31m\u{202e}?sig=SECRETSECRET", &anyhow!("boom"))` ; (b) `sync_warning("https://h/x?sig=SECRETSECRET", &anyhow!("at https://h/x?sig=SECRETSECRET"))` | (a) `  warn: failed to sync starter source https://h/a\u{1b}[31m\u{202e}?***: boom` ; (b) `  warn: failed to sync starter source https://h/x?***: at https://h/x?***` | (a) retirer `printable` du site 9 → rouge ; (b) retirer `mask_url_secrets` → rouge |
| 10, 11 | `a_source_with_a_control_character_is_escaped_in_its_refusal` (`skills_sync.rs`) | source `o<ESC>[31m/r`, écrite dans `registries.yaml` en YAML échappé (`"o\\e[31m/r"`), refusée par `check_source` | la ligne entière `  warn: failed to sync o\u{1b}[31m/r: Invalid source 'o\u{1b}[31m/r'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.` | (a) retirer `printable` du site 10 → rouge ; (b) du site 11 → rouge. Un test pour deux sites : une source à caractère de contrôle est toujours refusée par `check_source`, les deux sites se déclenchent donc ensemble ; chaque mutation est jouée seule |
| 12 | `sync_escapes_git_clone_stderr_and_keeps_its_lines` (`skills_sync.rs`, critères 6 et 8) | variante de `fake_git` qui, pour `clone`, écrit `fatal: one<ESC>[31m\u{202e}` puis `hint: two` et sort en 128 ; source `https://github.com/acme/tools` | une ligne de stderr égale `  warn: failed to sync https://github.com/acme/tools: git clone failed for https://github.com/acme/tools.git: fatal: one\u{1b}[31m\u{202e}`, la suivante égale `hint: two` ; aucun octet `0x1b` ni U+202E dans la stderr | (a) retirer `printable_text` → rouge ; (b) `printable` au lieu de `printable_text` → rouge (le `\n` devient `\u{a}`, critère 8) |
| 13 | `pull_failure_escapes_git_stderr` (`skills_sync.rs`) | dossier `skills-registry/repos/acme/tools/.git` créé d'avance ; variante de `fake_git` qui, pour `pull`, écrit `fatal: one<ESC>[31m` et sort en 1 | la ligne `  warn: failed to sync https://github.com/acme/tools: git pull failed for <cfg>/skills-registry/repos/acme/tools: fatal: one\u{1b}[31m` | retirer `printable_text` du site 13 |

Tests de critère, de bout en bout (une commande, la sortie entière) :
- Critères 6 et 7, `pack sync` : `sync_escapes_and_masks_a_failing_archive_source` (`pack_cmd.rs`, `#[cfg(unix)]`) :
  - source archive `https://example.com/a<ESC>[31m\u{202e}b.tar.gz?sig=SECRETSECRET` dans `registries.yaml` (YAML échappé) ;
  - faux `curl` qui sort en 22 et écrit sur stderr une ligne avec `\e[31m`, `\a`, `\r`, U+202E et l'URL entière ;
  - attendu : les octets de la stderr ne contiennent ni `0x1b`, ni `0x07`, ni `\r`, ni la suite UTF-8 de U+202E, ni `SECRETSECRET` ; la ligne `  warn: failed to sync starter source …` est comparée entière.

  Mutations : site 9 sans `printable` → rouge ; site 5 sans `printable_text` → rouge ; site 5 sans masque → rouge.
- Critère 6, `pack add` : `add_escapes_a_failing_source` (`pack_cmd.rs`) : même source, via `pack add --source`. L'erreur remonte à `main` par `sync_or_stop` ; attendu : mêmes absences d'octets, et la ligne `Error: …` comparée entière. Mutation : site 5 sans `printable_text` → rouge (`main` n'échappe rien).
- Critère 6, `init --pack` : `init_pack_escapes_a_failing_source_warning` (`init_pack_sources.rs`, sur le modèle de `note_escapes_control_characters`) : une source utilisateur qui échoue avec la même URL. Attendu : la ligne d'avertissement entière, sans octet interdit. Mutation : site 9 sans `printable` → rouge.
- `skills sync` : le test du site 12 est son test de critère.
- `models_wiki.rs:144` (`models_sync_failure_is_one_error_line`) reste vert sans retouche : `printable_text` garde le `\n`, que `cli/models.rs` remplace toujours par `; `.

Bilan livré : 14 sites, 13 tests de site et 3 tests de critère.
- Le site 14 et son test viennent du rejet de `d042eba`.
- Le test du site 6 a la forme de l'écart 3.
- Les sites 10 et 11 partagent un test, avec une mutation chacun.

**Écarts constatés à la construction de T6** (écrits après coup) :
1. Site 2 : le plan ne détectait pas un échappement posé *avant* le masque, parce que `mask_url_secrets` masque aussi userinfo et requête isolément ; le test ajoute un second argument `https://h/q?sig=SECRET<ESC>SECRET` (ESC dans le secret). Et `hint: two\r` finit par `\r` que `trim()` retire : le test utilise `hint: two\rmore`.
2. Site 7 : `tar_gz` archive `.`, le nom listé est `./..\<ESC>[31m.md`, d'où `'./..\\u{1b}[31m.md'`.
3. Site 6 : mesure faite. `bsdtar` 3.5.3 et `gtar` 1.35 ne recopient pas l'ESC dans leur stderr ; `unzip -Z1` sur un `.zip` absent nommé `x<ESC>[31m.zip` le recopie brut. Le test (unitaire, `list_archive_entries`, zip absent, ignoré sans `unzip`) fait `starts_with` du préfixe + pas d'ESC + `contains` du chemin échappé, et non la chaîne entière : la stderr contient le dossier temporaire et la formulation propre à chaque version d'`unzip`.
4. Masque du site 5 de bout en bout : le retirer ne rougit ni `pack sync` ni `pack add`, car `sync_warning` masque la ligne entière une seconde fois ; seul le test unitaire du site 5 le détecte (rouge).
5. Sites 10 et 11 : un test pour deux, une mutation chacune, comme prévu.
6. Numérotation : le site 14 de T6 (`cli/skills.rs`, ajouté au rejet) n'est pas le site 14 de T7 (`pack/cache.rs:45`). Dans la section de T7, « site 14 » désigne toujours `pack/cache.rs`.

- [x] CHANGELOG `### Security` : les URL, noms d'entrée d'archive et sorties d'outils (`curl`, `git`, `tar`) cités dans les erreurs et les avertissements de synchronisation, et les valeurs de pack, d'index et de lock citées par `pack` et `init` (T7), n'envoient plus de caractère de contrôle ni de présentation bidirectionnelle au terminal (forme `\u{…}`) ; la stderr de `curl` est masquée (#502). La ligne écrite par T6 (`d042eba`) ne cite que les valeurs de la synchronisation ; T7 la complète des valeurs de pack, d'index et de lock, sans nouvelle ligne. La ligne livrée nomme aussi `unzip`, `skills add`, `update` et `models sync` (sites 4, 6 et 14), ainsi que ce qui n'est pas encore couvert (#594). Elle ne contredit pas le plan.
- Commits :
  - `fix(cli): escape control and bidi characters where sync messages cite them (#502)` (`d042eba`) ;
  - `fix(cli): escape the source skills add refuses to parse (#502)` (`6e1b6de`).

### T7 (cli-specialist) — B6 : sources de `pack` et `init` (#502)

**Livré** en trois passes, approuvée par `guardian` à `e5b56c9`. La famille des erreurs YAML est fermée, ce que `guardian` a mesuré au binaire.

1. **Première passe** : `1116b13` (code et tests) et `1080eec` (plan : mesures et écarts).

   Rejet de `guardian` sur `1080eec` :
   - les sites 14, 15 et 21 **se déclenchent**, parce que `serde-saphyr` cite U+202E brut ;
   - 4 fuites mesurées : la version de la note de `status`, le nom de pack de `project.yaml` dans `add_in`, les URL de `add_in` quand une source est dans plusieurs registres, et le nom de pack d'`init --pack` (deux sites) ;
   - la ligne #502 du CHANGELOG est fausse telle quelle ;
   - le tableau des tests du plan ne correspond plus au code.

   Ces points sont dans « Écarts du constructeur » plus bas.
2. **Deuxième passe** : `45f55e2` (valeurs restantes), `17ad5b9` (deux échappements retirés, que les tests ont montrés redondants ou hors périmètre) et `4879e96` (plan : relevé complet).

   Rejet de `guardian` sur `4879e96` : les 7 points précédents sont levés. Reste la famille des erreurs d'analyse YAML citées brutes :
   - `project.yaml` dans `pack/mod.rs` (`add_in`) ;
   - `StarterPack::load` d'`init --pack` ;
   - le chargement des standards dans `effective.rs`.

   S'y ajoute une ligne du plan (`changed.push`).
3. **Troisième passe** : `e5b56c9`.
   - L'échappement se fait **à la source**, dans `StarterPack::load` (`armadai-core`, `starter.rs:58-60`) :
     ```rust
     .map_err(|e| anyhow::anyhow!("{}", printable_text(&e.to_string())))
     ```
     Il couvre tous ses appelants : `init --pack`, la couche standards d'`effective.rs`, `pack test` et `validate`.
   - Le même échappement s'applique à l'erreur d'analyse de `project.yaml` dans `add_in` et à `read_listed` (`native_pack.rs`).
   - Les trois lignes correspondantes sont en fin de tableau de la deuxième passe.

Issues de suite :
- #594, étendue : la liste « hors périmètre » ci-dessous ;
- #601 : `status::id12` coupe à 12 octets (`pack/status.rs:136`), ce qui paniquerait sur un caractère multi-octet placé à la frontière. C'est le piège noté plus bas, non corrigé dans ce lot.

Dépend de T4 ; indépendante de T6 (ses tests n'appellent ni `git_failure` ni `sync_warning`). Fichiers prévus :
- `crates/armadai/src/pack/cache.rs`, `crates/armadai/src/pack/lock.rs`, `crates/armadai/src/pack/source.rs`, `crates/armadai/src/pack/mod.rs` ;
- `crates/armadai/src/cli/pack.rs`, `crates/armadai/src/cli/init.rs` ;
- `crates/armadai/tests/pack_cmd.rs`, `crates/armadai/tests/init_pack_sources.rs`.

Fichiers touchés en plus par les passes 2 et 3 :
- `crates/armadai-core/src/starter.rs` (`StarterPack::load`) ;
- `crates/armadai/src/cli/native_pack.rs` ;
- `crates/armadai/src/pack/effective.rs`, `pack/resolve.rs`, `pack/status.rs` ;
- `crates/armadai/tests/init_pack.rs`.

Changement par rapport à la version précédente du plan : les `eprintln!("  warn: {e}")` de `cli/pack.rs` ne changent plus ; l'échappement descend aux sites de `pack/` qui créent ces erreurs, et un test par site remplace les deux tests de l'ancienne version.

Liste vérifiée des sites (lus le 2026-12-02) :

| # | Site | Ce qu'il cite | Traitement |
|---|---|---|---|
| 14 | `pack/cache.rs:45`, `{} is not readable: {e}` | erreur YAML de `armadai-packs.yaml`, fichier de la source | `printable_text(&e.to_string())` |
| 15 | `pack/cache.rs:230`, même texte | erreur YAML du `versions.yaml` du cache | `printable_text(&e.to_string())` |
| 16 | `pack/cache.rs:291`, `pack {name} has an invalid name or version id: {name}` | nom de pack de l'index, cité **parce qu'**invalide | `printable(name)`, aux deux places |
| 17 | `pack/cache.rs:116`, `pack {pack} has a version without commit or digest` | `pack`, avant sa validation | une liaison `let shown = printable(pack)` en tête de `ensure_snapshot_in`, partagée avec 18 et 19 |
| 18 | `pack/cache.rs:121`, `… invalid name or version id: {pack}` | `pack` invalide, aux deux places | même liaison |
| 19 | `pack/cache.rs:125`, `… invalid name or version id: {id}` | `id` (commit ou digest de `versions.yaml`) invalide | `printable(&id)` |
| 20 | `pack/cache.rs:136`, `let label = format!("{pack} {}", available.version)` | version de `versions.yaml` (brute pour une source archive), citée aux lignes 149, 156, 159, 161 | `printable(&available.version)` |
| 21 | `pack/lock.rs:165`, `{shown}: {e}` | erreur YAML du lock | `printable_text(&e.to_string())` |
| 22 | `pack/lock.rs:336`, `pack {pack} … invalid name or version id: {tag}` | `pack` et `resolved.tag` du lock, invalides | `printable` sur les deux |
| 23 | `pack/lock.rs:367`, `invalid commit id: {commit}` | `resolved.commit` du lock, invalide | `printable(commit)` |
| 24 | `pack/source.rs:74-82`, `the source {recorded} matches …` (deux refus) | source enregistrée dans `project.yaml`, le lock ou le manifeste | `let shown = printable(recorded)`, cité par les deux |
| 25 | `cli/pack.rs:327-332`, `note: {} comes from .armadai/project.yaml ({} {})` | `recorded(&e.source)` et `e.name`, de `project.yaml` | `printable` sur les deux |
| 26 | `cli/pack.rs:344-348`, `Synced {}: …` (stdout) | `recorded(&s.url)` | `printable` |
| 27 | `cli/pack.rs:627-632`, `lost_commit_warning` | `pack` (manifeste ou lock), `version` (lock, non validée), `recorded(url)` | `printable` sur les trois |
| 28 | `pack/mod.rs:156-163`, `(cached: {cached})` | versions de `versions.yaml` | `printable` sur chaque version avant le `join` |
| 29 | `cli/pack.rs:412-428`, `report_masking` (`{s}` aux lignes 413, 417, 422, 427) | une source citée de `project.yaml` ou du lock | `printable` là où chaque `s` est poussé dans `MaskOutcome` ; le constructeur nomme ces sites |
| 30 | `cli/init.rs:273-276`, `agent '{name}' not found in pack at {}` | nom lu du `pack.yaml` du pack, et `src`, qui le contient | `printable` sur `name` et sur `src.display().to_string()` |
| 31 | `cli/init.rs:296`, `skill '{name}' is not bundled in the pack` | nom lu du `pack.yaml` | `printable(name)` |

Sites relus et **sûrs**, sans changement :
- `cli/pack.rs:295`, `433`, `613`, `669`, `718`, `733`, `763` (`warn: {e}`) : relaient des erreurs échappées à leur source (respectivement 24 ; 21 et des erreurs d'E/S locales, **déduit** pour 433 : le constructeur relit `mask_*_secrets` et le confirme ; 21 ; 23 et 2 ; 23 et 2 ; 16 à 20, 2, 7 et 8 ; 22 et 2).
- `cli/pack.rs:748-760` (`tag {} of {what} {} now points to` / `no longer exists`) : atteints seulement si `tag_moved` a rendu `Ok`, donc après `valid_tag` (`lock.rs:311-322`), qui limite `pack` à `[a-z0-9-]` et `tag` à `<pack>-v<semver>`.
- `pack/mod.rs:299-303` (`is outside the range`) : `one.version` est la version de `best`, choisie par `resolve::best` dans une plage semver (**déduit** : une version non semver n'est jamais `best` ; le constructeur le confirme dans `resolve.rs`).
- `cli/init.rs:488` : déjà `printable(redact_url)` à la source ; `pack_name` est l'argument tapé.
- `pack/cache.rs:140-148`, `pack/lock.rs:356`, `384`, `387` : erreurs de `git`, échappées par le site 2 (T6).

**Étape de mesure (avant les tests des sites 14, 15 et 21).** Ces sites ne se déclenchent avec un caractère de contrôle que si l'erreur de `serde-saphyr` en cite un brut. serde formate une chaîne inattendue par `{:?}` (déjà échappée), mais `unknown field` et un éventuel extrait de la ligne fautive peuvent la citer brute. Le constructeur mesure, par un test temporaire retiré ensuite, le texte de `armadai_model::yaml::from_str` pour `Index`, `Versions` et `RawLock` sur un document à clé inconnue `"a\e": 1` et sur un document à valeur `"\e"` d'un type faux, et le rapporte. Si aucun document ne fait apparaître un caractère de contrôle brut dans l'erreur, **ces trois sites ne se déclenchent par aucun test raisonnable** : le constructeur le rapporte avec la sortie, garde le traitement, et `guardian` relit les sites à la main.

Tests, un par site, égalité sur la chaîne ou la ligne entière (`<ESC>` = octet brut, `\u{1b}` = texte de l'échappement) :

| Site | Test | Déclencheur | Attendu | Mutation (→ rouge) |
|---|---|---|---|---|
| 14 | `sync_escapes_an_unreadable_index` (`pack_cmd.rs`, si la mesure le permet) | `archive_of` avec un `armadai-packs.yaml` remplacé par le document de la mesure | la ligne `  warn: <cache>/armadai-packs.yaml is not readable: …` entière | retirer `printable_text` du site 14 |
| 15 | `sync_escapes_an_unreadable_versions_file` (`pack_cmd.rs`, si la mesure le permet) | `versions.yaml` du cache de la source écrit à la main avec le document de la mesure, puis `pack sync` | la ligne entière | retirer `printable_text` du site 15 |
| 16 | `sync_escapes_an_invalid_pack_name_from_the_index` (`pack_cmd.rs`) | index d'archive qui déclare un pack `bad<ESC>[31m` (YAML échappé) | `  warn: pack bad\u{1b}[31m has an invalid name or version id: bad\u{1b}[31m`, aucun octet `0x1b` | retirer `printable` du site 16 |
| 17, 18, 19 | `ensure_snapshot_escapes_the_name_and_id_it_refuses` (unitaire, `pack/cache.rs`) | trois appels directs à `ensure_snapshot_in` : (a) `pack = "p<ESC>"`, `Available` sans commit ni digest ; (b) `pack = "p<ESC>"`, commit valide ; (c) `pack = "p"`, commit `c<ESC>` | (a) `pack p\u{1b} has a version without commit or digest` ; (b) `pack p\u{1b} has an invalid name or version id: p\u{1b}` ; (c) `pack p has an invalid name or version id: c\u{1b}` | une par site : (a) le site 17 cite `{pack}` brut ; (b) le site 18 de même ; (c) retirer `printable` du site 19. Chaque cas ne déclenche qu'un site |
| 20 | `ensure_snapshot_escapes_the_version_in_its_label` (unitaire, `pack/cache.rs`) | source archive, dossier du pack présent dans le clone jetable, `Available { version: "1<ESC>", digest: Some(<autre digest>) }` | `the cache no longer holds pack p 1\u{1b} (digest <digest calculé par tree_digest dans le test>): run \`armadai pack sync\`` | retirer `printable` du site 20 |
| 21 | `lock_read_escapes_its_parse_error` (unitaire, `pack/lock.rs`, si la mesure le permet) | `read_file` sur le document de la mesure | la chaîne entière | retirer `printable_text` du site 21 |
| 22 | `tag_moved_escapes_a_refused_tag` (unitaire, `pack/lock.rs`) | `tag_moved(<dossier jetable>, "p", Resolved { tag: "p-v1<ESC>", commit: <40 hex>, … })` : le refus précède tout `git` | `pack p has an invalid name or version id: p-v1\u{1b}` | retirer `printable` de `{tag}` |
| 23 | `keep_commit_escapes_a_refused_commit` (unitaire, `pack/lock.rs`) | `keep_commit(<dossier jetable>, "c<ESC>")` : le refus précède tout `git` | `invalid commit id: c\u{1b}` | retirer `printable` du site 23 |
| 24 | `real_url_in_escapes_the_recorded_source` (unitaire, `pack/source.rs`) | (a) `real_url_in("https://h/<ESC>?***", &[])` ; (b) la même avec deux entrées `https://h/<ESC>?a=1` et `https://h/<ESC>?a=2` | les deux refus entiers, `https://h/\u{1b}?***` en texte | retirer la liaison `printable` → les deux cas rougissent |
| 25, 26 | `sync_escapes_an_unregistered_project_source` (`pack_cmd.rs`) | `project.yaml` dont la source de pack est `https://example.com/a<ESC>[31m.tar.gz`, absente de `registries.yaml` ; le faux `curl` d'`archive_of` la sert | sur stderr, `note: https://example.com/a\u{1b}[31m.tar.gz comes from .armadai/project.yaml (pack <nom>), not from your registries.yaml` ; sur stdout, `Synced https://example.com/a\u{1b}[31m.tar.gz: 1 pack(s), 1 version(s)` ; lignes entières | (a) retirer `printable` du site 25 → rouge ; (b) du site 26 → rouge. Un test pour deux sites : la même source déclenche les deux lignes ; chaque mutation est jouée seule |
| 27 | `lost_commit_warning_escapes_its_values` (unitaire, `cli/pack.rs`) | `lost_commit_warning("pack", "p<ESC>", "1\u{202e}", <40 hex>, "https://h/<ESC>")` | la ligne entière | trois mutations, une par valeur |
| 28 | `resolve_in_escapes_cached_versions` (unitaire, `pack/mod.rs`) | `versions.yaml` écrit à la main sous un registre jetable, version `"1\e"` (YAML échappé), puis `resolve_in(…, "^2", …)` | `no cached version of pack p matches ^2 (cached: 1\u{1b}): run \`armadai pack sync\`` | retirer `printable` du site 28 |
| 29 | `sync_escapes_a_source_it_masks` (`pack_cmd.rs`) | `project.yaml` porte en clair `https://example.com/a<ESC>[31m.tar.gz?sig=SECRETSECRET`, que `registries.yaml` donne aussi : `pack sync` la masque | `  .armadai/project.yaml: the secret in the source https://example.com/a\u{1b}[31m.tar.gz?*** is now masked`, entière, sans `SECRETSECRET` (le texte exact de `{file}` est relu par le constructeur) | retirer `printable` du site 29 |
| 30, 31 | `init_pack_escapes_missing_agent_and_skill_names` (`init_pack_sources.rs`) | un pack ancien format (sans `format: 1`) dont `pack.yaml` liste l'agent `a<ESC>[31m` et la skill `s<ESC>[31m`, absents du pack (`unsafe_name`, `init.rs:258`, ne refuse que `/`, `\` et `..`) | `  warn: agent 'a\u{1b}[31m' not found in pack at <…>/agents/a\u{1b}[31m.md` et `  warn: skill 's\u{1b}[31m' is not bundled in the pack: not added`, entières | (a) retirer `printable` du site 30 → rouge ; (b) du site 31 → rouge. Un test pour deux sites, deux mutations jouées seules |

Bilan : 18 sites, 13 tests (les sites 14, 15 et 21 dépendent de la mesure ; 17 à 19, 25 et 26, 30 et 31 partagent un test, avec une mutation par site).

Le tableau ci-dessus est le tableau prévu ; certains noms de tests ont changé à la livraison (voir « Écarts »). Le bilan livré est le suivant :
- les 18 sites du tableau, les sites 14, 15 et 21 compris (ils se déclenchent) ;
- le site ajouté `id12` ;
- les sites du relevé de la deuxième passe ;
- la famille des erreurs YAML de la troisième passe.

Chaque site corrigé a un test et une mutation rouge, sauf les deux exceptions que les écarts nomment : le `warn` de `Undo` et `changed.push` des standards.

- [x] Le constructeur relit chaque ligne des deux tableaux et chaque verdict « sûr », confirme ou corrige, et ajoute tout message de ces fichiers qui cite une valeur venue d'une source, d'un index, d'un `versions.yaml`, d'un lock ou d'un outil, dans le périmètre de la synchronisation (`pack sync`, `pack add`, `init --pack`), et qui manque au tableau. Il a fallu trois passes : le relevé complet est dans les écarts.
- Commits :
  - `fix(cli): escape the values pack and init quote from a source or a project file (#502)` (`1116b13`) ;
  - `fix(cli): escape the remaining values pack and init quote from a source, a lock or a pack (#502)` (`45f55e2`) ;
  - `refactor(cli): leave out two escapes the tests showed to be redundant or out of scope (#502)` (`17ad5b9`) ;
  - `fix(cli): escape the YAML parse errors of pack.yaml and project.yaml and the link names read_listed refuses (#502)` (`e5b56c9`) ;
  - les commits du plan : `1080eec` et `4879e96`.

  Le sujet prévu, `fix(pack): …`, a été livré sous le type `fix(cli)`.

**Hors périmètre, relevé et non traité** (liste de la première version du plan). Une partie a été corrigée à la deuxième passe : `pinned_refusal` et les sept sites d'`effective.rs` (tableau des écarts, 2e passe). Le reste va à #594. La spec borne B6 au chemin de synchronisation ; ces messages citent une valeur d'un lock, d'un pin ou d'un snapshot de pack sur d'autres chemins (`link`, `pack update`, `pack pin`, `models sync`) : `pack/effective.rs:265-271`, `308-322`, `332-342`, `424`, `447-452`, `462`, `517` ; `pack/copy.rs:375`, `391`, `405`, `417` ; `pack/lock.rs:203-205`, `261-265` ; `cli/models.rs:116` (erreur du catalogue). Voir Q2.

**Écarts du constructeur (T7, 2026-12-03).**
- **Mesure `serde-saphyr` (corrigée après le rejet du guardian)** : un ESC ou un caractère de contrôle brut dans le document est refusé par le lecteur (déjà échappé dans l'erreur), et une valeur `"\e"` échappée revient échappée (`{:?}`). **Mais `{:?}` n'échappe pas U+202E** : une clé inconnue de `RawLock` (`deny_unknown_fields`) et une clé en double (`duplicate mapping key: ‮k`, pour `Index` et `Versions`) le citent brut. Les sites 14, 15 et 21 se déclenchent donc, avec U+202E : tests `sync_escapes_an_unreadable_index`, `sync_escapes_an_unreadable_versions_file` (`pack_cmd.rs`, clé en double) et `read_file_escapes_its_parse_error` (`lock.rs`, clé inconnue), ligne entière, une mutation chacun (rouge).
- **Verdicts « sûr » confirmés** : `cli/pack.rs` `Err(e)` de `report_masking` (ex-433) : les erreurs sont celles de `read_pin` (site 21 et des chemins locaux), d'E/S locales et de `lock::write`, dont le refus `pinned_refusal` est inatteignable (`sort_for_masking` met une source sous pin dans `pinned`, `lock::write` n'est alors pas appelé) ; `{file}` du site 29 : constante (`.armadai/pack.lock` ou `.armadai/project.yaml`).
- **Verdict corrigé : `pack/mod.rs` `in_range` (ex-299)** : `one.version` (les deux appelants passent une version qui parse en semver) et `d.version` (déjà passé par `parse_range`) sont sûrs, mais **`d.name` est le nom de `project.yaml`, non validé** : `printable(&d.name)`. Même liaison dans `resolve_in` (`no cached version of {what} {name}`, `way_out`).
- **Site 29** : `report_masking` extrait `masking_lines(file, &MaskOutcome) -> (stdout, stderr)` (pur, même texte) ; l'échappement est appliqué à la citation, pas aux `push` (les champs de `MaskOutcome` restent les sources telles quelles, le test existant les compare). Un seul test (`masking_lines_escape_each_source_they_cite`) à quatre valeurs distinctes ; une mutation par catégorie.
- **Sites 30 et 31** : messages extraits en `missing_agent_warning` et `missing_skill_warning` (même texte) pour être testés ; un test.
- **Site ajouté (voie de `pack sync`)** : `cli/pack.rs`, avertissements `tag … now points to` / `no longer exists` : `status::id12(&r.id())` cite le commit du lock **non validé** (`keep_commit` a refusé, `tag_moved` continue) : `printable(...)`. Test `sync_escapes_the_lock_commit_it_cites_in_the_tag_warnings`.
- **Hors périmètre, pour #594** (messages hors de la voie de synchronisation qui citent une valeur de lock ou de `project.yaml`, mesurés par lecture, non corrigés) : `pinned_refusal` (`lock.rs`), les lignes de `pack pin` et `pack unpin` (`cli/pack.rs`), les lignes de résumé de `pack update` et `pack add` (`Pack {name}: {was} -> …`, `pack/mod.rs`), `others_lines`, les messages de `effective.rs` qui citent `lock.pack` ou `name` (l.340-375). Le CHANGELOG le dit.
- `pack/mod.rs:665` (`pack add <name>`) et `cli/init.rs` `ensure!(… {asked})` : la saisie de l'utilisateur, pas une source ; inchangés.
- Piège repéré, non corrigé : `status::id12` coupe à 12 octets (`&id[..12]`) : une valeur de lock à caractère multi-octet à la frontière ferait paniquer. Issue #601.

**Écarts, 2e passe (rejet du guardian sur `1080eec`) : relevé complet des messages de `pack sync`, `pack add`, `pack update` (référence) et `init --pack` qui citent une valeur de lock, `project.yaml`, `registries.yaml`, index, `versions.yaml` ou `pack.yaml`.**

Tests du tableau, écarts : site 22 `tag_moved_escapes_the_name_and_tag_it_refuses` ; site 24 `a_masked_source_that_matches_nothing_or_several_is_escaped` ; sites 25-26 par une source git `file://` dont le dossier porte un ESC ; site 28 de bout en bout (`add_escapes_the_cached_versions_it_lists`) ; ajoutés `update_outside_the_range_escapes_the_project_pack_name` et `update_with_no_matching_version_escapes_the_project_pack_name` (ligne entière).

| Message | Valeur | Verdict | Test (mutation rouge) |
|---|---|---|---|
| `pack/status.rs` `note` (`pack sync`) | pack, version du lock | corrigé | `the_note_escapes_the_pack_and_both_versions`, `sync_escapes_the_locked_version_in_its_note` |
| `pack/mod.rs` `add_in` : `already references pack {there}` | nom de `project.yaml` | corrigé | `add_escapes_the_pack_name_the_project_already_references` |
| `add_in` : `is in several of your sources` | URL de `registries.yaml` | corrigé | `add_in_several_sources_escapes_their_urls` |
| `Undo::message` et son `warn` | pack, version (lock, `project.yaml`) | corrigé (le `warn` « could not put the record back » : pas de test, il faut une écriture qui échoue) | `the_undo_message_escapes_the_pack_and_version` |
| `lock.rs` `pinned_refusal` (`add`, `update`) | pack, version du pin | corrigé | `the_pin_refusal_escapes_the_pack_and_version` |
| `effective.rs` : `lock_missing`, lock ou pin pour un autre pack, sans commit, nom ou id invalide, snapshot absent, YAML invalide du pack | nom de `project.yaml`, lock, erreur YAML | corrigé (7 sites) | sept tests `effective::tests` |
| `resolve.rs` `parse_range` | plage de `project.yaml` | corrigé (`printable(s)` ; l'erreur de `semver` échappe son caractère elle-même) | `a_range_that_does_not_parse_is_shown_escaped` |
| `init.rs` `pack '{}' uses format {n}`, `Created .armadai/ from pack` (legacy) | nom de `pack.yaml` | corrigé | `init_pack_escapes_the_pack_name_of_an_unsupported_format`, `..._of_a_legacy_pack` |
| `native_pack.rs` : `is invalid`, `Created .armadai/ from pack` (natif), automation (`id`, `run`, événement), lien refusé | nom, automation, nom de lien du pack | corrigé | `init_pack_escapes_*` (`init_pack.rs`) |
| `init.rs` `note: … {source}` | libellé de source | sûr : déjà échappé dans `armadai-core` (`the_note_escapes_control_characters`) | existant |
| `native_pack.rs` `skills/{} exists, kept`, `{} exists, kept` | dossier, fichier du pack | sûr : un id refusé (`bad-id`) avant l'écriture ; essai rejeté par la mesure | n/a |
| `native_pack.rs` `{} is a symbolic link, refused` (`read_listed`) | arbre du projet, pas d'une source | hors périmètre à la 2e passe ; **remplacé à la 3e passe** : corrigé (ligne `read_listed` plus bas, le nom vient d'un dépôt cloné) | n/a |
| `pack/mod.rs` `changed.push("pack {d.name} …")` | nom de `project.yaml` | sûr par la lecture de `resolve_in` (échoue avant, `cached: none`) ; `d.pack` et `d.resolved.version` du lock (standards retirés) : corrigés (`printable`), sans test (le sujet n'apparaît que si `check` échoue après le retrait d'un standard du lock : aucun scénario raisonnable) | n/a |
| `pack/mod.rs` `Pack {name}: {was} -> …`, `others_lines` | lock, `project.yaml` | hors périmètre (lignes de résumé, #594) | n/a |
| `pack pin`, `pack unpin`, `copy.rs` (mise à jour d'un pack copié), `vars.rs`, `Diagnostic::render` (`validate`, `link`), avertissements de `migrate` (pack legacy), erreurs d'E/S qui nomment un fichier du pack | lock, manifeste, pack | hors périmètre, #594 |  n/a |
| `StarterPack::load` (`armadai-core`, un seul point) : erreur d'analyse du `pack.yaml` (`init --pack` l.507 et 511, `effective.rs` standards, `pack test`, `validate`) | corrigé (`printable_text` à la source de l'erreur) | `load_shows_the_parse_error_of_a_pack_yaml_escaped` (core), `init_pack_escapes_the_parse_error_of_a_pack_yaml`, `a_standards_pack_with_an_unreadable_pack_yaml_is_shown_escaped` (`{e:#}`) |
| `pack/mod.rs` `add_in` : erreur d'analyse de `project.yaml` | corrigé | `add_escapes_the_parse_error_of_project_yaml` |
| `native_pack.rs` `read_listed` : `{} is a symbolic link, refused` (`pack add`, `pack update` via `effective.rs`, nom venu d'un dépôt cloné) | corrigé (revient sur le verdict « hors périmètre ») | `read_listed_escapes_the_link_it_refuses` |
| Lecteurs YAML de la famille : `pack/mod.rs` `with_standards` (`.ok()`), `status.rs`, `effective.rs` l.78 (`.ok()`), `manifest.rs` (`.ok()`) | sûr : l'erreur n'est pas citée | n/a |
| `registries.yaml` (`config.rs`), `referents.rs` | sûr : fichiers de l'utilisateur, écrits ou tenus par lui | n/a |
| `copy.rs` l.404-421 (`project.yaml` fusionné, copie), `vars.rs` l.23 | hors périmètre, #594 | n/a |
| `referents.rs` | fichier du dossier de configuration de l'utilisateur, écrit par `armadai` | sûr | n/a |

### T8 (schema-specialist) — B2 : `validate` refuse `registries:` (#479)

**Livré** : `1ba4cdc` (test) et `59c64b5` (doc et CHANGELOG), approuvée par `guardian` à `59c64b5`.
- `guardian` a vu la mutation rouge. Le test lance le binaire par `cargo_bin` : pas de binaire périmé.
- La mutation jouée n'est pas celle prévue : c'est le retrait de `#[serde(deny_unknown_fields)]` (voir les écarts).

Fichiers : `crates/armadai/tests/validate_new_format.rs`, `docs/wiki/project-format.md`, `CHANGELOG.md`.

**Étape de mesure.**
- [x] Lancer `armadai validate` (binaire reconstruit, `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` isolés) sur un projet minimal dont `project.yaml` porte `registries:\n  starters:\n    - https://example.com/s.git`.
- [x] Rapporter la stderr et le code de sortie exacts (mesuré : le diagnostic sort sur stdout, code 1). La forme déduite au § 0.3 se confirme ou se corrige ici.

- Test `validate_refuses_a_registries_key_in_project_yaml` (`validate_new_format.rs`) : code de sortie non nul, et la ligne de diagnostic mesurée comparée **entière** (`project.yaml:<l>:<c>: error[invalid-yaml]: unknown field `registries`, …`). Mutation prévue : ajouter à `Manifest` un champ `#[serde(default)] registries: Option<serde_json::Value>`. Elle n'a pas été jouée, parce qu'elle ne compile pas. **Mutation jouée** : retirer `#[serde(deny_unknown_fields)]` de `Manifest` → rouge. Ensuite, retirer la mutation et vérifier que `git diff --stat crates/armadai-model` est vide.
- [x] `project-format.md` (après la l.664) : une phrase. `validate` refuse une clé `registries:` dans `project.yaml` (`invalid-yaml`, clé inconnue) ; les registres se déclarent dans le `registries.yaml` de l'utilisateur, décrit plus bas.
- [x] CHANGELOG `### Changed` : les registres de projet ne sont pas repris dans le nouveau format (abandon assumé) ; `migrate` les rapporte et dit quoi coller dans `registries.yaml` ; `validate` refuse la clé (#479).

  **Suggestion de `guardian` à l'approbation, non appliquée.** La ligne livrée dit « `armadai migrate` reports each source it drops with the entries to paste ». Or les entrées à coller ne valent que pour les registres `skills` et `starters`. Ce n'est pas une contradiction avec le plan, dont la phrase a la même imprécision. C'est une retouche de texte à faire avant la fusion, si `lead` la retient : elle ne touche aucun code.
- Après la fusion, `lead` ferme #479 en citant cette ligne du CHANGELOG et `project-format.md`.
- Commit : `test(validate): pin the refusal of a registries key in project.yaml (#479)`. La doc et le CHANGELOG vont dans un commit `docs: say where project registries go now (#479)`, un seul type par sujet. Livrés : `1ba4cdc` et `59c64b5`.

**Écarts du constructeur (T8, 2026-12-03).**
- **Mesure** (binaire reconstruit, `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés) : stdout `<root>/.armadai/project.yaml:2:1: error[invalid-yaml]: unknown field `registries`, expected one of schema_version, name, pack, standards, targets, outputs, coordinator, policy, native, ui, sessions, herdr`, puis `1 error(s), 0 warning(s)`, code 1. La forme déduite au § 0.3 se confirme.
- **Mutation** : retirer `#[serde(deny_unknown_fields)]` de `Manifest` : rouge (`stdout="0 error(s), 0 warning(s)\n"`), restauré, `touch`, `git diff --stat crates/armadai-model` vide. Un champ `registries` ajouté au type ne compile pas (initialiseur de `Manifest` ailleurs) : non jouée.
- **`migrate`** : déjà couvert (`migrate/convert/tests.rs`, `registry_lines` et voisins : lignes `registries.<type>` et avertissement) ; rien ajouté.
- **CHANGELOG** : une entrée `### Changed` sous `## Unreleased` (la doc change) ; celle de rc.15 sur `migrate` reste. Deux commits : `test(validate)` puis `docs`.
- Piège : `cat` est `bat` dans ce shell, un `cat >> fichier <<EOF` n'a rien écrit ; `command cat`.

## 4. Essai réel (préparé par `validator`, script `essai.sh`)

Un seul script par PR. Il isole `HOME`, `ARMADAI_CONFIG_DIR` et `CLAUDE_CONFIG_DIR` dans une copie jetable, joue chaque bloc, compare la sortie attendue et imprime un résumé à coller.
- PR 1 :
  - (B3) 10 `armadai config starters-dir add /opt/essai-<i>` lancés ensemble, puis `armadai config starters-dir list` : 10 lignes ; 10 `remove` ensemble : 0 ligne. Les deux, 5 fois.
  - (B4) `armadai pack add` (ou `init --pack`) d'une source archive locale servie par un faux `curl`, dont l'URL a une majuscule : le dossier de cache a le suffixe `~<32 hex>`.
  - (B4, repli de T3b et T3c) un cache laissé sous la clé de rc.15 (dossier renommé à la main, pour une URL à majuscule et pour une archive à fragment-jeton) : `armadai link` réussit sans rien écrire dans le registre, aucune sortie ne contient le jeton ; puis `armadai pack sync` réussit, et `link` réussit encore une fois l'ancien dossier déplacé hors du registre.
  - (B1) Le manifeste forgé du critère 2 : `armadai unlink` refuse, et le fichier extérieur est présent.
  - (B1, hors script, par `validator`) sonde Windows de `resolve_real` : racine `C:\…`, racine verbatim `\\?\…`, entrées de manifeste écrites avec `/` (T1, Livré).
- PR 2 :
  - (B5) un projet dont la source archive (faux `curl`) contient `é.md` ; `LC_ALL=C armadai pack sync` réussit et le fichier est dans le cache.
  - (B6) la source à `\e[31m` et U+202E : la sortie de `pack sync` et celle de `pack add` passées par `od -c` ne montrent ni `033` ni `342 200 256`.

## 5. Mesures consignées en cours de lot

### T5 : échappement de `tar` dans `tar -tzf` (mesuré le 2026-12-03, bsdtar 3.5.3 / libarchive 3.7.4 et GNU tar 1.35, macOS)

Fichiers de l'essai : `é.md`, `a\b.md` (un `\` réel), `a\101.md` (`\` réel suivi de chiffres), `t<TAB>x.md`, `c<ESC>[31m.md`, `n<LF>x.md`, `r<CR>x.md`. Commande : `LC_ALL=<loc> <outil> -tzf <archive>`, les deux archives (`tar -czf`, `gtar -czf`) listées par les deux outils, locales `C` et `fr_FR.UTF-8` (`en_US.UTF-8` n'est pas plus parlante : même famille UTF-8). Les 8 listages concordent sur ce tableau (noms listés, tels qu'imprimés) :

| Nom réel | Locale `C` (bsdtar et GNU tar) | Locale UTF-8 (bsdtar et GNU tar) |
|---|---|---|
| `é.md` | GNU : `\303\251.md` ; bsdtar : `e\314\201.md` (il relit le nom sous sa forme décomposée sur APFS) | `é.md` brut |
| `a\b.md` | `a\\b.md` (`\` doublé) | `a\\b.md` |
| `a\101.md` | `a\\101.md` (doublé, donc jamais confondu avec `\101`) | `a\\101.md` |
| `t<TAB>x.md` | `t\tx.md` | `t\tx.md` |
| `c<ESC>[31m.md` | `c\033[31m.md` | `c\033[31m.md` |
| `n<LF>x.md` | `n\nx.md` (une seule ligne) | `n\nx.md` |
| `r<CR>x.md` | `r\rx.md` | `r\rx.md` |

Réponses : (1) oui, les deux outils doublent un `\` réel ; (2) un octet >= 0x80 sort en `\ooo` à 3 chiffres en locale `C`, brut en UTF-8 ; un octet de contrôle sort en `\ooo` (ESC : `\033`), sauf `\t` `\n` `\r` ; (3) oui, un nom à LF tient sur une ligne. Aucune forme imprévue par la conception. `gtar` listant une archive de bsdtar affiche en plus des entrées `._*` (AppleDouble) et des avertissements `LIBARCHIVE.xattr` : propres à macOS, sans effet sur l'échappement.

Les mesures de T6 et de T7 sont consignées dans les écarts de leur tâche, pas ici :
- T6, écart 3 : la stderr de `tar` ne recopie pas l'ESC, celle d'`unzip` le recopie brut ;
- T7, premier écart : `serde-saphyr` cite U+202E brut dans une clé inconnue ou en double.

## Questions pour Dimitri

1. **Q1, B6 : où échapper les erreurs.** Répondue le 2026-12-02 : « À chaque source » (option A). T6 et T7 sont écrites pour A ; B est écartée (§ 3, règles communes à T6 et T7).
2. **Q2, B6 : les messages hors du chemin de synchronisation.** Répondue le 2026-12-02 : « Issue de suite (Recommandé) » (option A) ; issue #594. Texte de la question, pour mémoire : le relevé de T7 a trouvé une vingtaine de messages qui citent sans échappement une valeur d'un lock, d'un pin ou d'un snapshot de pack, sur `link`, `pack update`, `pack pin` et `models sync` (liste à la fin de T7). La spec borne B6 au chemin de synchronisation.
   - A. Issue de suite, hors de ce lot : B6 reste dans son périmètre, et la PR 2 garde sa taille.
   - B. Les traiter dans ce lot, par une tâche T7b de même forme (un test par site) : la classe est fermée partout, mais la PR 2 grossit d'environ moitié.
   - **Recommandation : A.** Ces valeurs viennent de fichiers du projet ou du cache, pas d'une source distante lue pendant la synchronisation. Le diagramme des règles communes à T6 et T7 vaut aussi pour B.
