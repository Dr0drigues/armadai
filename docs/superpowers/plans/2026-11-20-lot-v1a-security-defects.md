# Plan du lot v1-a : sécurité et défauts récents

Spec : `docs/superpowers/specs/2026-11-20-lot-v1a-security-defects-design.md` (A1 à A9, 13 critères). Cadre : réponse de `framer` du 2026-11-20, reprise ci-dessous. Worktree `<worktree>`.

Les mesures de ce plan ont été faites par des agents `Explore` en lecture seule et par `claude-code-guide` (2026-11-20). Chaque fait est marqué **mesuré** (sortie de commande vue), **lu** (code ou doc lus) ou **déduit**. Le diff du lock pour `jiff` a été mesuré par `lead` (§ 0.3) ; celui de `rustix` l'a été par un `--dry-run`. Les réponses de Dimitri du 2026-11-20 aux questions de ce plan sont reportées au § 6.

## 0. Contraintes globales

### 0.1 Décisions de Dimitri (cadre, mot pour mot)

- jiff : « Minimum (Recommandé) » — `default-features = false`, `std` + fuseau du système ; l'architecte mesure la liste exacte des paquets nouveaux au lock, Dimitri la valide à la relecture du plan.
- Dates : « Forme d'avant (Recommandé) » — écrire la forme exacte de chrono pour `since`, `expires_at`, `linked_at` ; lire les formes d'avant ; un test relit un état écrit par rc.15.
- Refus d'un lien : « Erreur de link (Recommandé) » — erreur de `link` sans code de diagnostic, texte proche de `read_tree_skipping` (« points outside ») + nom du fichier ; texte exact validé au plan.
- Découpe : « Deux PR (Recommandé) » — PR 1 : A1, A2, A5, A7, A8, A9 ; PR 2 : A3, A4, A6.
- Fragment : « #*** + réécriture », précisé par « Commande explicite (Recommandé) » : `pack sync` réécrit le lock du checkout pour masquer le jeton du fragment, refuse sous un pin avec un message qui dit quoi faire ; les lecteurs (`pack::lock::read`, gate, hook `grant`, `link`) n'écrivent jamais et masquent à l'affichage.
- Garde Edit : « Ne pas l'ajouter (Recommandé) » si la doc de Claude Code ne confirme pas `Edit(//**/.armadai/state/grants.yaml)` ; extrait exact (phrase, URL, date) consigné au plan ; si confirmée, sous `policy.grants` seulement, retirée par `unlink`.
- Règles durables écrites dans `armadai-rules` (2026-11-20) : liens dans `.armadai` ; URL toujours masquées ; `--` devant git.

### 0.2 Règles applicables (armadai-rules)

- Barrière complète, code retour lu, sans tube : `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `cargo build -p armadai-core`, `cargo build -p armadai-model`. `CARGO_TARGET_DIR=<worktree>/target`.
- `frozen/armadai-audit` reste compilable (`cd frozen/armadai-audit && cargo check --all-targets && cargo test`) dès qu'`armadai-core` change (tâches 2, 12). Il ne dépend pas d'`armadai` ni de `chrono` (**lu** : son `Cargo.toml` ne cite pas chrono, son lock non plus ; il dépend d'`armadai-core` par chemin).
- `armadai-model` reste pur : la tâche 4 n'ajoute aucune dépendance.
- Tout paquet nouveau au lock est validé par Dimitri : la tâche 8 s'arrête si le lock diffère de la liste validée.
- Un hook ne rend jamais `allow` sur un doute ; un grant ne lève jamais un `deny` ; état local sous `<git dir>/armadai/`.
- Aucun test réseau : dépôt git local (`Env` de `tests/pack_cmd.rs`) ou faux `git` sur `PATH` (`fake_git`, `tests/pack_cmd.rs:334`).
- Chaque test ajouté ou changé est muté (mutation nommée dans la tâche, rouge vu, restauration avec `touch`, `cargo build` avant un essai au binaire). Fixtures à valeurs distinctes, égalités de lignes entières plutôt que `contains`.
- `env_lock()` non réentrant ; `--bin armadai` ou `--test <nom>`, toujours `--no-fail-fast`.
- Textes nouveaux : ceux de la section 5, validés par Dimitri avant d'écrire ; ensuite golden mis à jour mécaniquement.
- Manifeste en `version: 1` ; un document machine écrit par la version précédente se relit (état de `grant` de rc.15, tâche 9).
- Conventional Commits, un type par sujet, en anglais, sans `Co-Authored-By` ; le constructeur commite sa tâche ; PR ouverte par `lead`, pas de fusion sans accord.
- Shell : `/usr/bin/grep`, `/bin/ls`, rien en arrière-plan, jamais `git stash`, copies jetables par `scratch.sh`.
- Essais au binaire : `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés.

### 0.3 Mesures faites pour le plan

**A1, `rustix`.** **Lu** : `tempfile-3.27.0/Cargo.toml:91-93` déclare `rustix` `version = "1.1.4"`, `features = ["fs"]` (contrainte `^1.1.4`, qui accepte 1.1.6). **Mesuré** (`cargo update -p rustix --dry-run`, code 0, à la racine) :
```
    Updating crates.io index
     Locking 1 package to latest Rust 1.97.1 compatible version
    Updating rustix v1.1.4 -> v1.1.6
note: pass `--verbose` to see 47 unchanged dependencies behind latest
warning: not updating lockfile due to dry run
```
Seul `rustix` bouge (`linux-raw-sys 0.12.1` reste). Même résultat dans `frozen/armadai-audit` ; on n'y touche pas (brief : pas nécessaire, l'audit CI ne lit pas ce lock).

**A2, `jiff`.** **Lu** (crates.io, 2026-11-20) : dernières versions `0.2.46` (2026-11-15), `1.0.0` (2026-11-15), `1.0.1` (2026-11-18). Décidé (Dimitri, 2026-11-20 : « 1.0.1 (Recommandé) ») : `jiff` 1.0.1, fonctionnalités `std`, `tz-system`, `tzdb-zoneinfo`, sans `serde`. Contrainte écrite `version = "1.0.1"` (caret, `^1.0.1`), comme les autres dépendances du dépôt ; une montée en 1.x passe par une PR (Dependabot) qui montre le diff du lock. Une contrainte `=1.0.1` bloquerait les correctifs de sécurité de la ligne 1.x. **Lu** (manifeste de 0.2.46) : `std = ["alloc", "jcore/std", …]`, `tz-system = ["std", "dep:windows-link"]` (`windows-link` sous `cfg(windows)`, déjà au lock), `tzdb-zoneinfo = ["std"]` (aucune dépendance), `serde = ["dep:serde_core"]`. Dépendances non optionnelles : `jiff-core` (`jcore`), `jiff-static` (sous `cfg(any())`, présent au lock quand même), `portable-atomic` et `portable-atomic-util` (sous `cfg(not(target_has_atomic = "ptr"))`).

**Mesuré** par `lead` (2026-11-20, `cargo metadata` sur une copie jetable, commande ci-dessous ; même résultat pour `=0.2.46` et `=1.0.1`, aux versions près), **validé par Dimitri le 2026-11-20** :
- **Ajoutés (5)** : `jiff` 1.0.1, `jiff-core` 1.0.1, `jiff-static` 1.0.1, `portable-atomic` 1.15.0, `portable-atomic-util` 0.2.8.
- **Retirés** (rapport de `lead` : « 24 » ; 23 noms listés) : `android_system_properties`, `bumpalo`, `cc`, `chrono`, `core-foundation-sys`, `find-msvc-tools`, `futures-core`, `futures-task`, `futures-util`, `iana-time-zone`, `iana-time-zone-haiku`, `js-sys`, `shlex`, `slab`, `wasm-bindgen`, `wasm-bindgen-macro`, `wasm-bindgen-macro-support`, `wasm-bindgen-shared`, `windows-core`, `windows-implement`, `windows-interface`, `windows-result`, `windows-strings`. T8 et T9 rapportent le diff réel et le comparent à ces listes. Levé par T9 (`d1dedc0`) : 23 noms retirés, exactement ceux-ci, conformes à cette liste ; le « 24 » comptait aussi `rustix` 1.1.4 → 1.1.6 (T1), compté une fois de plus par version. `cargo audit` propre.

**Versions verrouillées par T8** (diff du lock de T8) : `jiff` 1.0.3, `jiff-core` 1.0.2, `jiff-static` 1.0.3, `portable-atomic` 1.15.0, `portable-atomic-util` 0.2.8 : les mêmes cinq paquets, `jiff`, `jiff-core` et `jiff-static` à une version de correctif plus récente que celle mesurée le 2026-11-20. La contrainte reste le caret `version = "1.0.1"`, que 1.0.3 satisfait. Décidé (Dimitri, 2026-11-30 : « Garder 1.0.3 (Recommandé) »).

**Ajoutés par T9w** (`d2baf3e`, compilés pour Windows seulement) : `jiff-tzdb` 1.0.0 et `jiff-tzdb-platform` 1.0.0, acceptés au lock par la décision de Dimitri du 2026-11-30 (« Mesurer puis corriger (Recommandé) », § 6). Sous macOS, `cargo tree -i jiff-tzdb` ne rend rien. `cargo audit` propre (129 paquets).

Commande employée :
```bash
d=$(bash <worktree>/.claude/skills/armadai-rules/scripts/scratch.sh new jifflock)
# (si le script n'est pas dans le worktree : <repo>/.claude/skills/armadai-rules/scripts/scratch.sh)
rsync -a --exclude target --exclude .git <worktree>/ "$d/"
cd "$d"
for v in "=0.2.46" "=1.0.1"; do
  cp <worktree>/crates/armadai/Cargo.toml crates/armadai/Cargo.toml
  cp <worktree>/Cargo.lock Cargo.lock
  sed -i '' "s/^chrono = .*/jiff = { version = \"$v\", default-features = false, features = [\"std\", \"tz-system\", \"tzdb-zoneinfo\"] }/" crates/armadai/Cargo.toml
  cargo metadata --format-version 1 >/dev/null; echo "jiff $v rc=$?"
  diff <worktree>/Cargo.lock Cargo.lock | /usr/bin/grep -A1 '^[<>] name'
done
cd /; bash …/scratch.sh rm "$d"
```

**Fonctionnalités de `jiff`** (décidé, Dimitri, 2026-11-20) : `std`, `tz-system`, `tzdb-zoneinfo`. Raisons : **Lu** dans `src/tz/system/mod.rs` de 0.2.46 : quand `TZ` est défini, un nom IANA passe par la base de fuseaux, et un `TZ` défini mais introuvable rend l'erreur `FailedEnvTz` **sans** retomber sur `/etc/localtime` ; sans `tzdb-zoneinfo`, la base est vide sur Unix. Donc avec `std` + `tz-system` seuls, un utilisateur qui a `TZ=Europe/Paris` verrait ses heures en `Etc/Unknown` (UTC) : régression. `tzdb-zoneinfo` lit la base du système (`/usr/share/zoneinfo`) et n'ajoute aucun paquet (**lu** ; la mesure ci-dessus, faite avec cette fonctionnalité, n'en montre pas d'autre). Sans `serde` : les dates s'écrivent par deux fonctions `serialize_with`/`deserialize_with` (texte), il faut de toute façon écrire la forme de chrono à la main.

**Formes écrites par chrono** (**lu**) :
- `since`, `expires_at` (`grant_hook.rs:48-75`, serde de `DateTime<Utc>`, `chrono-0.4.45/src/datetime/serde.rs:45`) : `SecondsFormat::AutoSi`, suffixe `Z`. Fraction de 0, 3, 6 ou 9 chiffres : aucune si nulle, 3 si multiple de 1 ms, 6 si multiple de 1 µs, sinon 9. Exemples : `2026-11-10T09:00:00Z`, `2026-11-20T09:12:34.123400Z` (et non `.1234`).
- Les tests de `link_new_cli.rs:1473-1514` écrivent des états avec `to_rfc3339()`, forme `…+00:00` : la lecture doit accepter `Z` **et** un décalage, avec fractions.
- `linked_at` (`linker/manifest.rs:767`) : `to_rfc3339_opts(Secs, true)` → `2026-11-20T09:12:34Z`.
- `cli/journal.rs:53-60` : heure locale `%Y-%m-%d %H:%M`, repli `ts.to_string()`.
- `cli/models.rs:138` : UTC `%Y-%m-%d %H:%M UTC`.
- `flow_status/render.rs:143-146` : UTC `%H:%M:%S` ou `%Y-%m-%d %H:%M:%S`, repli `"?"`.
- `flow_status/json.rs:87-89` : UTC `%Y-%m-%dT%H:%M:%SZ`.

**A3, garde `Edit`.** Extraits de la doc officielle (`claude-code-guide`, lus le 2026-11-20 sur https://code.claude.com/docs/en/permissions, section « Read and Edit ») :
- « Read and Edit rules both use gitignore pattern syntax with four distinct pattern types: »
- tableau « How path patterns match » : `//path` « Absolute path from filesystem root », exemple `Read(//Users/alice/secrets/**)` ; `/path` « Path relative to the settings source ».
- « In gitignore patterns, `*` matches within a single path segment and can appear at any position in the pattern, while `**` matches across directories. »
- tableau « How deep a pattern matches » : `Read(//**/.env)` bloque « any `.env` anywhere on the filesystem ».
- « `Edit` rules apply to all built-in tools that edit files. »

La doc ne donne aucun exemple d'un motif à plusieurs segments sous `//**/` ni d'un **dossier** à point (`.armadai/…`) : la couverture de `/x/y/.armadai/state/grants.yaml` par `Edit(//**/.armadai/state/grants.yaml)` est une **déduction** (sémantique gitignore), pas une confirmation. Selon la décision « Ne pas l'ajouter (Recommandé) », **la règle n'est pas ajoutée**, ce que Dimitri a confirmé le 2026-11-20 sur ce constat (« Ne pas l'ajouter (Recommandé) »). La limite est écrite dans `link.md` (T11).

**A4, installation par copie.** **Lu** : le commit d'un pack installé par copie est dans `.armadai/link-manifest.yaml`, `Manifest.packs: BTreeMap<String, InstalledPack>` (`linker/manifest.rs:191-210`, `InstalledPack { source, version, id, files }`). `check_lock` (`cli/pack.rs:384`) ne lit que `lock::read(root)` ; `installed_packs` ne sert dans `pack sync` qu'au signal « newer » (`cli/pack.rs:368-370`). **Le cas copie n'est pas couvert par `check_entry`.** Décidé (Dimitri, 2026-11-20 : « Les couvrir (Recommandé) ») : T13 le couvre.

**A5, chemin d'un projet simple.** **Lu** : `effective::build` rend `in_place` pour un projet sans pack ni variable (`pack/effective.rs:363-377`) ; le chargeur lit alors `agents/`, `templates/`, `commands/`, `flows/`, `automations/`, `project.yaml`, `skills/*/SKILL.md` par `read_to_string` (`armadai-model/src/load.rs:273`, aucune vérification de lien). `check_outgoing_links` (`cli/link.rs:970`) ne regarde que `.claude` et `.armadai` eux-mêmes. Les dossiers de skills et `native/<cible>` passent par `read_tree_skipping`, qui refuse déjà un lien sortant (`compile/mod.rs:215`, « {path} points outside {dir} »). Aucun test aujourd'hui ne lie `.armadai/agents/x.md` hors de `.armadai` sous `link`.

## 1. Structure : deux PR, la deuxième empilée sur la première

```mermaid
flowchart LR
  subgraph PR1["PR 1 : fix/v1a-security-defects"]
    T1["T1 cli : A1 rustix"]
    T2["T2 schema : A8 redact_url #***"] --> T3["T3 cli : A8 carries_secret + pack sync réécrit le lock et project.yaml"]
    T4["T4 schema : A9 pack_vars::unrendered"] --> T5["T5 adapter : A9 lignes approximated"]
    T6["T6 cli : A5 liens hors .armadai"]
    T2 --> T7["T7 cli : A7 skills_registry"]
    T8["T8 adapter : A2 jiff + linked_at"] --> T9["T9 cli : A2 grant, journal, flow status, models"]
    T9 -->|"sonde Windows"| T9w["T9w adapter : A2 fuseau sous Windows"]
  end
  subgraph PR2["PR 2 : fix/v1a-robustness (part de master e227e43, PR 1 fusionnée)"]
    T10["T10 cli : A3 worktree, find_project, journal"] --> T11["T11 adapter : A3 gate"]
    T10 --> T12["T12 schema : A3 armadai-core"]
    T13["T13 cli : A4 refs/armadai/locked"]
    T14["T14 cli : A6 historique réécrit"]
  end
  T3 -->|"cli/pack.rs, tests/pack_cmd.rs"| T13
  T2 -->|"redact_url masque #"| T14
```

Les flèches portent la dépendance : un fichier partagé ou une fonction dont la tâche suivante a besoin. Les tâches d'une même PR sans flèche entre elles sont indépendantes ; l'ordre de leurs numéros est l'ordre conseillé.

**Choix : point de départ de la PR 2.**

| Option | Coût | Ce qu'on gagne |
|---|---|---|
| A. `fix/v1a-robustness` part de `fix/v1a-security-defects` (empilée) | PR 2 ne fusionne qu'après PR 1 ; après le squash de PR 1, `git rebase --onto master <tête de PR 1> fix/v1a-robustness` (fait par `lead`) | T13 modifie `check_entry` dans `cli/pack.rs` et `tests/pack_cmd.rs`, que T3 modifie aussi ; T14 nomme la source avec `redact_url`, qui ne masque le fragment qu'après T2. Aucun conflit, et l'avertissement d'A6 est masqué dès son écriture. |
| B. Part de `master` | Conflits probables dans `cli/pack.rs::sync` et `tests/pack_cmd.rs` ; un test d'A6 avec une URL à fragment ne passerait qu'après fusion de PR 1 | Les deux PR fusionnent dans n'importe quel ordre. |

**Décidé : A** (Dimitri, 2026-11-20 : « Empilée sur la PR 1 (Recommandé) »). La PR 2 suit la PR 1 de toute façon (même lot, même clôture), et elle a besoin de son masquage.

**Ce qui s'est fait.** La PR 1 a été fusionnée avant le début de la PR 2 (#588, squash `e227e43` sur `master`). `fix/v1a-robustness` est donc partie de `master` à `e227e43`, et non de la tête de PR 1 : le rebase prévu par l'option A n'a pas eu lieu, il n'était plus nécessaire. Les deux raisons de l'option A tiennent quand même : `master` porte déjà `cli/pack.rs` et `tests/pack_cmd.rs` de T3, et le masquage du fragment de T2.

## 2. PR 1 : tâches

### T1 (cli-specialist) — A1 : `rustix` 1.1.6

Fichiers : `Cargo.lock` seulement.
- [ ] `cargo update -p rustix` à la racine ; `git diff Cargo.lock` ne montre que `rustix` 1.1.4 → 1.1.6 (version et checksum). Tout autre paquet qui bouge : s'arrêter et le rapporter.
- [ ] `cargo tree -i rustix --locked` montre 1.1.6.
- [ ] Barrière complète. Ne pas toucher à `frozen/armadai-audit/Cargo.lock`.
- Test : aucun (pas de code). Vérification : `/usr/bin/grep -n 'name = "rustix"' -A1 Cargo.lock` montre `version = "1.1.6"`.
- Commit : `build(deps): bump rustix to 1.1.6 (RUSTSEC-2026-0486)`.

### T2 (schema-specialist) — A8 : le fragment masqué dans `armadai-core`

Fichiers : `crates/armadai-core/src/registries.rs`.
- [ ] `redact_url(url: &str) -> String` (l.131) : après le masque de la requête, un fragment non vide devient `#***`. Couper au premier `?` ou `#` : `?` en premier donne `?***`, `#` suivi d'au moins un caractère donne `#***`. `https://h/p?a=1#t` → `https://h/p?***` (la requête masquée avale le reste) ; `https://h/p#TOKEN12345?x` → `https://h/p#***` (le `?` dans le fragment ne compte pas) ; `https://h/p#t` → `https://h/p#***` ; `https://h/p#` (fragment vide) inchangé. (Corrigé en `931346e` après une revue : l'ordre « `?` puis `#` » laissait `#TOKEN12345` en clair devant un `?` du fragment.)
- [ ] `mask_url_secrets(text, url) -> String` (l.154) : masque aussi le fragment de `url` (et de sa forme réécrite) dans `text`.
- [ ] `cache_key(url) -> String` (l.201) : le préfixe lisible s'arrête avant `#` comme avant `?`. Clé d'une URL sans fragment inchangée.
- [ ] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- Tests (dans `registries.rs`) :
  - `redact_url_masks_a_fragment_like_a_query` : égalités exactes sur `https://example.com/p.tar.gz#TOKEN` → `https://example.com/p.tar.gz#***`, `https://u:p@h/x#T` → `https://***@h/x#***`, `https://h/p?a=1#t` → `https://h/p?***`, `https://h/p#TOKEN12345?x` → `https://h/p#***`, `https://h/p#` → `https://h/p#`. Mutation : supprimer le traitement du `#` → rouge ; mutation : couper d'abord au `?` → rouge sur `#TOKEN12345?x`.
  - `mask_url_secrets_masks_a_fragment` : un message contenant l'URL à `#TOKEN` ne contient plus `TOKEN` et contient la forme `#***` (égalité de la ligne). Mutation : idem.
  - `cache_key_never_carries_the_fragment` : `cache_key("https://example.com/p.tar.gz#TOKEN")` ne contient pas `TOKEN` ; `cache_key_of_a_plain_url_is_unchanged` reste vert. Mutation : laisser `#` dans le préfixe → rouge.
- Commit : `fix(core): mask the fragment of a source url (#544)`.

### T3 (cli-specialist) — A8 : le lock et l'enregistrement masqués, réécriture par `pack sync`

Dépend de T2. Fichiers : `crates/armadai/src/pack/source.rs`, `crates/armadai/src/cli/pack.rs`, `crates/armadai/src/pack/lock.rs` (lecture seule de ses fonctions), `crates/armadai/src/pack/effective.rs`, `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`.

**Corrigé après la revue de branche (rejet du reviewer sur `f0cb6d8`, 2026-11-30) : voir C2.** Le masquage par `pack sync` décrit ci-dessous détruisait la seule copie d'une source à secret absente de `registries.yaml`. Décidé (Dimitri, 2026-11-30 : « Masquer si retrouvable (Recommandé) ») : `pack sync` ne masque une source, dans le lock comme dans `project.yaml`, que si `registries.yaml` redonne l'URL réelle ; sinon il ne réécrit rien et affiche S8e. Les puces ci-dessous gardent l'historique de la tâche ; là où elles diffèrent de C2, C2 prévaut.

**Projet d'avant le correctif** (jeton en clair dans `project.yaml` **et** dans le lock). Le rejet de `guardian` sur `6bdb1ed` a montré qu'après un `pack sync` qui masque le lock, `link` échouait (« lock is for …#*** but project.yaml references …#TOKENFRAG », `effective.rs:296`). Décidé (Dimitri, 2026-11-27 : « (c) ») :
- `link` compare la source de `project.yaml` et celle du lock sous leur forme masquée (`source::recorded`), sans rien écrire ;
- `pack sync` masque aussi la valeur entière de `source:` dans `project.yaml` (sous `pack:` et `standards:`), par `mask_source_values` (`cli/pack.rs`, appelée par `mask_project_secrets`), ligne S8c par source masquée ; sous un pin, il ne réécrit pas `project.yaml` non plus, ligne S8d, comptée comme un échec comme S8b. **Depuis C2 : seulement pour une source que `registries.yaml` redonne (`source::can_mask`).**
- `mask_source_values` ne remplace que des valeurs `source:` entières (`f62d2d1`). Raison : la première version (`5b21188`, `text.replace` sur toutes les occurrences, la plus courte d'abord) corrompait `project.yaml` et laissait une fin de jeton (`#***XX`) quand une source en préfixait une autre (rejet de `guardian` sur `5b21188`).
- Limites (corrigées en C2) : un texte `source: <source exacte>` dans un commentaire **est** réécrit. Mesure du reviewer : `# source: https://…#TOKENFRAG` devient `# source: '…#***'`. Une valeur derrière une ancre ou un alias YAML, ou écrite sur une autre ligne que sa clé, n'est pas réécrite et donne la ligne S8f.

- [ ] `carries_secret` (`pack/source.rs:15`) : `url.contains(['?', '#'])` ; un fragment compte comme un secret (`recorded` écrit alors `redact_url`). Le test `only_what_carries_a_secret_is_masked` gagne le cas `#TOKEN`. (Un cas « `#` vide » ne pouvait pas échouer, rejet de `guardian` sur `6bdb1ed` : `redact_url` laisse de toute façon un `#` vide inchangé.)
- [ ] `lock_of` passe par `source::recorded` : `pack update` écrivait sinon la source en clair dans le lock.
- [ ] `effective.rs` : la comparaison source de `project.yaml` / source du lock se fait sur les formes masquées ; les messages d'erreur qui citent la source de `project.yaml` (`effective.rs:306` et `:313` au moment du rejet) la masquent.
- [ ] Affichage : toute ligne de `pack sync`, `pack status`, `pack update` qui affiche `PackLock::source` (lu depuis un lock d'avant le correctif, donc peut-être en clair) passe par `redact_url`. Inventaire à faire : `/usr/bin/grep -rn '\.source' crates/armadai/src/cli/pack.rs crates/armadai/src/pack/` ; rapporter la liste des sites.
- [ ] `pack sync` (`cli/pack.rs::sync`, après `check_lock`) : `fn mask_lock_secrets(root: &Path) -> anyhow::Result<MaskOutcome>` avec `enum MaskOutcome { Nothing, Masked(Vec<String>), Pinned(Vec<String>) }` (les `String` sont les sources masquées). Lit `lock::read_committed(root)` ; pour chaque entrée dont `source::recorded(&e.source) != e.source`, remplace par la forme masquée. Si `lock::read_pin(root)` rend un pin : rien n'est écrit, `Pinned` (texte S8b, compté comme un échec de la synchronisation comme les autres avertissements). Sinon `lock::write(root, &lock)` puis texte S8a par source. Aucun autre lecteur n'écrit.
- [ ] `real_url_in` retrouve l'entrée réécrite (`redact_url(registre) == "…#***"`) : vérifié par un test.
- Tests :
  - `pack_cmd.rs` : `sync_masks_a_fragment_secret_left_in_the_lock` : un lock écrit à la main avec `source: file://…/origin#TOKENFRAG`, la même URL dans `registries.yaml` ; `pack sync` sort 0, la ligne S8a est sur la sortie (égalité de ligne), `.armadai/pack.lock` ne contient plus `TOKENFRAG` et contient `#***`, et un `link` qui suit réussit (retrouve la source). Mutation : ne pas appeler `mask_lock_secrets` → rouge ; mutation : `carries_secret` sans le cas `#` → rouge.
  - `pack_cmd.rs` : `sync_under_a_pin_does_not_rewrite_the_lock_and_says_what_to_do` : même lock, pin posé par la commande `armadai pack pin` (pas un fichier de pin écrit à la main) ; `pack sync` a la ligne S8b, `.armadai/pack.lock` et le pin sont octet pour octet inchangés, code de sortie celui d'une synchronisation avec un échec (comme `sync_continues_after_a_failing_source`). Mutation : supprimer la garde du pin → rouge (et `lock::write` refuserait : le test vérifie la ligne S8b exacte, pas seulement l'échec).
  - `pack_cmd.rs` : `add_records_a_fragment_secret_masked` : `pack add` d'une source à `#TOKENFRAG` ; ni `.armadai/pack.lock`, ni le nom du dossier `registry/starters/*`, ni la sortie ne contiennent `TOKENFRAG` (critère 9). Mutation : revenir à l'ancien `carries_secret` → rouge.
  - Un lock sans secret : dans `sync_signals_a_moved_tag`, la sortie entière (déjà comparée) n'a pas de ligne S8a. Mutation : traiter toute entrée comme masquée (afficher S8a pour chacune) → rouge.
  - `cli/pack.rs` : `mask_source_values_rewrites_whole_values_only` : une source qui en préfixe une autre, et la même URL ailleurs dans le texte ; seules les valeurs `source:` entières sont réécrites, aucun reste de jeton. Mutation : revenir au `text.replace` de `5b21188` → rouge.
  - Projet d'avant le correctif (décision (c)) : `pack sync` masque le lock et `project.yaml` (lignes S8a et S8c), puis `link` réussit ; sous un pin, lignes S8b et S8d, lock et `project.yaml` octet pour octet inchangés. Le constructeur rapporte les noms exacts de ces tests (`5b21188`, `f62d2d1`). Mutations : comparer les sources en clair dans `effective.rs` → rouge ; ne pas appeler `mask_project_secrets` → rouge.
- Doc : `starter-packs.md`, paragraphe « secrets dans l'URL » : fragment masqué, réécriture du lock et de `project.yaml` par `pack sync`, refus sous pin, limites (commentaire, ancre, alias, valeur sur plusieurs lignes).
- Commit : `fix(pack): mask a fragment secret in the lock and rewrite it on sync (#544)`.

### T4 (schema-specialist) — A9 : détection pure

Fichiers : `crates/armadai-model/src/pack_vars.rs`.
- [ ] `pub fn unrendered(path: &Path, text: &str) -> BTreeSet<String>` : vide si `scope(path)` est `Some` (fichier rendu) ; sinon `names(text)` (qui ignore déjà `\{{`). `path` est relatif à `.armadai/` (`skills/s/scripts/run.sh`, `native/claude/x.json`, `flows/f.yaml`).
- Tests (`pack_vars.rs`) :
  - `unrendered_names_a_variable_outside_the_scope` : `skills/s/scripts/run.sh` avec `echo {{var.x}} {{ var.y }}` → `{"x","y"}` (égalité). Mutation : rendre toujours vide → rouge.
  - `unrendered_is_empty_inside_the_scope` : `agents/a.md` et `skills/s/SKILL.md` avec `{{var.x}}` → vide. Mutation : ignorer `scope` → rouge.
  - `unrendered_ignores_an_escaped_or_agent_placeholder` : `\{{var.x}}` et `{{name}}` dans `flows/f.yaml` → vide. Mutation : ne pas sauter l'échappement dans `scan` → rouge (vérifier que ce test, et non un autre, rougit).
- Commit : `feat(model): find pack variables left outside the rendered files (#547)`.

### T5 (adapter-specialist) — A9 : lignes `approximated`

Dépend de T4. Fichiers : `crates/armadai/src/pack/effective.rs`, `crates/armadai/src/cli/link.rs` (`report_view` ~949 et lecture de `native/` ~425), `crates/armadai/tests/pack_link.rs`, `docs/wiki/link.md`, `docs/wiki/starter-packs.md`.
- [ ] `Effective` gagne `pub uses_vars: bool` : vrai si `files_names` a trouvé au moins un nom (`effective.rs:375` et `:493`) ou si `.armadai/vars.yaml` existe ; faux dans `in_place` sans `vars.yaml`.
- [ ] Dans `link`, si `view.uses_vars`, pour chaque cible, chaque fichier que cette cible copie et que `scope` ne rend pas (fichiers d'un dossier de skill autres que `SKILL.md`, depuis `view.sources/.armadai/skills` ; `root/.armadai/native/<cible>/**` ; `flows/*.yaml` et `automations/*.yaml` pour une cible qui les compile) : lire en UTF-8 (non UTF-8 : sauter), `pack_vars::unrendered(rel, text)` ; si non vide, `report.push(target, format!("file {rel}"), Status::Approximated, Some(<raison S9>))`. Contenu écrit et code retour inchangés. Le constructeur dresse la liste exacte de ce que chaque cible copie (Claude, OpenCode, Codex, Copilot) et la rapporte.
- Tests (`pack_link.rs`, projet `VARS_PROJECT`) :
  - `a_variable_outside_the_rendered_files_is_reported_per_file` : `skills/s/scripts/run.sh` avec `{{var.x}}` et `native/claude/x.json` avec `{{var.x}}` ; `link --target claude` : les deux lignes S9 exactes (égalité de ligne, texte et `--json`), `.claude/skills/s/scripts/run.sh` contient toujours `{{var.x}}` littéral, code 0. Mutation : ne pas pousser la ligne → rouge ; mutation : pousser pour les fichiers du `scope` aussi → rouge (une ligne de plus, comparer l'ensemble des lignes `file `).
  - `an_escaped_or_agent_placeholder_is_not_reported` : `\{{var.x}}` et `{{name}}` → aucune ligne `file `. Mutation : `names` sans échappement → rouge.
  - `a_project_without_variables_gets_no_line` : projet simple sans `vars.yaml` ni `{{var.…}}` rendu, mais un script avec `{{var.x}}` → aucune ligne. Mutation : `uses_vars` toujours vrai → rouge.
  - `vars_yaml_alone_makes_a_project_use_variables` : `vars.yaml` présent, aucune variable rendue, un script avec `{{var.x}}` → la ligne. Mutation : ignorer `vars.yaml` → rouge.
  - Ajoutés au rejet de `guardian` sur `ecd244a` (`ec154cb`) : `claude_reports_a_flow_and_an_automation_with_a_variable` (branche flows/automations de Claude dans `cli/link.rs`) et `vars_yaml_alone_makes_a_pack_project_use_variables` (`vars.yaml` sans variable rendue dans un projet à pack, chemin pack d'`effective.rs`). Mutations : retirer la branche flows/automations → rouge ; ignorer `vars.yaml` sur le chemin pack → rouge.
- Limite (Dimitri, 2026-11-20 : « Issue à part (Recommandé) ») : une variable dans une frontmatter n'est pas signalée ; renvoyée à l'issue #583. `starter-packs.md` ne prétend plus le contraire (`ec154cb`).
- Commit : `feat(link): report pack variables left outside the rendered files (#547)`.

### T6 (cli-specialist) — A5 : un lien qui sort de `.armadai` refusé par `link`

Fichiers : `crates/armadai/src/cli/native_pack.rs`, `crates/armadai/src/cli/link.rs`, `crates/armadai/tests/link_outgoing_links.rs` (ou un fichier nouveau `tests/link_inner_links.rs`), `crates/armadai/src/pack/effective.rs` (le commentaire l.368-369 seulement), `docs/wiki/link.md`, `docs/wiki/project-format.md`.
- [ ] `pub(crate) fn links_leaving(root: &Path) -> anyhow::Result<()>` dans `native_pack.rs` : base = `canonicalize(root/.armadai)` (le lien `.armadai` suivi est la base) ; parcourt la même liste que `read_listed` (`project.yaml`, `agents`, `templates`, `commands`, `skills` récursif, `flows`, `automations`) ; pour chaque entrée lien (`symlink_metadata`), `canonicalize` ; cible hors de la base, ou lien qui ne se résout pas : erreur S5 qui nomme le fichier. Les liens qui restent sous la base passent.
- [ ] Un lien vers un **dossier** qui reste sous `.armadai` est parcouru lui aussi (le chargeur le suit) : `metadata` (qui suit le lien) dit si c'est un dossier, et un ensemble `seen` de chemins canoniques arrête un cycle (un dossier déjà vu n'est pas relu). Le chemin rapporté par S5 est celui que voit le chargeur, sous le lien de dossier (`.armadai/agents/x.md`, pas `.armadai/pool/x.md`). Ajouté en `b04966e` après le rejet de `guardian` sur `4ea0007` : `agents` lié vers `pool`, dont un fichier sort de `.armadai`, était copié.
- Lien cassé : pour un fichier que lit le chargeur (un agent, par exemple), `load_project()` échoue d'abord ; `link` sort sur `error[invalid-yaml]: cannot read file…` puis `the project is invalid; nothing was written`, et rien n'est écrit. S5 ne sort que pour un fichier que le chargeur ne lit pas (`skills/s/scripts/r.sh` cassé, par exemple).
- [ ] `link::execute` : appeler `links_leaving(&root)` **après** `load_project()` (un projet à pack ou variables a déjà refusé tout lien avec « is a symbolic link, refused », message inchangé) et **avant** `prepare` (rien n'est écrit). `validate`, `list`, `inspect`, `unlink` n'appellent pas la fonction.
- [ ] Mettre à jour le commentaire d'`effective.rs:368-369` (un lien n'est plus « no reason to refuse it » pour `link`).
- Tests (intégration, binaire, `tests/link_inner_links.rs`) :
  - `a_link_out_of_armadai_is_refused_by_link_for_each_kind` : boucle sur `agents/x.md`, `templates/t.md`, `commands/c.md`, `flows/f.yaml`, `skills/s/SKILL.md`, `automations/a.yaml`, `project.yaml` (les deux derniers ajoutés en `b04966e` : sans eux, les mutations qui oubliaient ces sites restaient vertes), chacun dans un projet neuf, lié vers un fichier hors de `.armadai` contenant `MARQUEUR-<kind>` : `link --target claude` sort 1, stderr égale `Error: ` + S5 (chemin du lien), aucun fichier sous `.claude/` ni `link-manifest.yaml` n'est créé, aucun fichier écrit ne contient le marqueur. Le test vérifie qu'il a fait 7 tours (compteur). Mutation : `links_leaving` rend `Ok(())` → rouge ; mutation : ne parcourir que `agents` → rouge sur `templates` (la boucle nomme le cas en échec).
  - `a_link_inside_armadai_is_read` : `agents/x.md` → `../shared/x.md` sous `.armadai` : code 0, contenu compilé. Mutation : refuser tout lien → rouge.
  - `a_linked_armadai_folder_is_the_base` : `.armadai` lui-même lien vers un dossier partagé hors du checkout, `agents/x.md` lien vers un fichier de ce dossier partagé : code 0 (la note T10 existante reste). Mutation : base = `root/.armadai` non canonisé → rouge.
  - `a_variable_project_still_refuses_any_link_with_the_old_message` : le test existant `a_plain_project_with_a_link_and_no_variable_is_read_in_place` (`effective.rs:1141`) et `the_executable_bit_is_kept_and_links_are_refused` restent verts sans changement ; en intégration, un projet à variable avec un lien sortant : stderr égale `Error: {root}/.armadai/agents/o.md is a symbolic link, refused` (égalité exacte depuis `b04966e`). Mutation : appeler `links_leaving` avant `load_project` → rouge.
  - Ajoutés en `b04966e` (rejet de `guardian` sur `4ea0007`) :
    - `a_file_link_out_behind_a_linked_agents_folder_is_refused` et `a_file_link_out_behind_a_linked_templates_folder_is_refused` : le dossier (`agents`, `templates`) est un lien vers un dossier sous `.armadai`, dont un fichier sort ; stderr égale `Error: ` + S5 avec le chemin sous le lien de dossier. Mutation : ne pas descendre dans un lien de dossier → rouge.
    - `a_folder_link_cycle_inside_armadai_ends` : un lien de dossier qui pointe vers un ancêtre sous `.armadai` ; `link` se termine. Mutation : sans `seen` → le parcours ne finit pas.
    - `a_broken_link_among_the_files_the_loader_does_not_read_is_refused` : `skills/s/scripts/r.sh` lien cassé → S5, rien d'écrit. Mutation : sauter un lien qui ne se résout pas → rouge.
- Doc : `link.md` (refus, base résolue), `project-format.md` (fichiers liés).
- Commit : `fix(link): refuse a source file linked outside .armadai (#541)`.

### T7 (cli-specialist) — A7 : `skills_registry`

Dépend de T2 (masque du fragment). Fichiers : `crates/armadai/src/skills_registry/sync.rs`, `crates/armadai/src/cli/skills.rs` (`cmd_add` ~272), test nouveau `crates/armadai/tests/skills_sync.rs`.
- [ ] `parse_source` garde sa signature ; une `fn check_source(source: &str) -> anyhow::Result<(String, String)>` appelée par `sync_repo` (et par `cmd_add`, qui abandonne son `split('/')` propre pour elle) refuse avant tout `git` : source qui commence par `-` (S7a) ; `owner` ou `repo` hors `[A-Za-z0-9._-]`, commençant par `-`, ou valant `.`/`..` (S7b) ; source illisible (message existant, l.49, avec la source masquée). Toute source affichée passe par `redact_url`.
- [ ] `clone` : `git clone --depth 1 -- <url> <dest>` ; `dest` par `path_arg` (pas de `to_str().unwrap_or`).
- [ ] `sync_all` (l.70), `clone` (l.88, 91), `pull` (l.103) : source et erreur passent par `redact_url` / `mask_url_secrets`.
- Tests (`tests/skills_sync.rs`, faux `git` sur `PATH` qui ajoute son argv à un journal et sort 1 pour `clone` ; `ARMADAI_CONFIG_DIR`, `HOME` jetables ; sources données par la configuration que lit `skills sync`, à repérer par le constructeur) :
  - `skills_sync_passes_double_dash_before_the_url` : journal égal à `clone --depth 1 -- https://github.com/acme/tools.git {cfg}/skills-registry/repos/acme/tools` (ligne entière comparée depuis `b7b41f3` : un argument ajouté ne passe plus). Mutation : retirer `--` → rouge.
  - `a_source_starting_with_a_dash_is_refused_before_git` : `--upload-pack=x/y` → stderr a la ligne S7a, journal vide. Mutation : supprimer le refus → rouge (journal non vide).
  - `owner_and_repo_outside_the_alphabet_are_refused_before_git` : `../x`, `a/..`, `./x`, `o/.`, `o$/r`, `o/-r` → une ligne S7b chacune (égalités), journal vide ; vérifier chaque tour. Mutation : retirer le test de `..` → rouge sur `../x` ; retirer celui de `.` → rouge sur `./x` (`./x` et `o/.` ajoutés en `b7b41f3`, rejet de `guardian` sur `db3e1b7`).
  - `skills_add_masks_a_refused_source` (`b7b41f3`) : `skills add 'a/b?sig=…'` → stderr égale `Error: Invalid source 'a/b?***'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.` Mutation : `check_source` affiche la source brute → rouge.
  - `a_failed_sync_masks_the_source` : source `https://github.com/o/r?sig=SECRETSECRET` → stderr ne contient pas `SECRETSECRET` et contient la ligne `  warn: failed to sync https://github.com/o/r?***: …` exacte. Mutation : `eprintln!("{source}")` brut → rouge.
  - Les tests unitaires existants de `parse_source` et `repo_dir` restent verts.
- Message d'une source à un seul segment : `cmd_add` passe par `check_source`, donc « Invalid source '{source}'. Use owner/repo or a GitHub URL. » (source masquée) remplace l'ancien « Invalid source format. Use owner/repo or owner/repo/skill-name » de `skills add`, qui ne rappelle donc plus la forme `owner/repo/skill-name`. Tranché à la revue de branche (Dimitri, 2026-11-30 : « Rappeler les 3 formes (Recommandé) ») : `skills add` seul dit `Invalid source '{source}'. Use owner/repo, owner/repo/skill-name or a GitHub URL.` (S7c, C3).
- Commit : `fix(skills): pass -- to git and refuse unsafe sources (#543)`.

### T8 (adapter-specialist) — A2, partie 1 : `jiff` au lock, `linked_at`

Liste des paquets validée par Dimitri le 2026-11-20 (§ 0.3). Fichiers : `crates/armadai/Cargo.toml`, `Cargo.lock`, `crates/armadai/src/linker/manifest.rs`.
- [ ] Ajouter `jiff = { version = "1.0.1", default-features = false, features = ["std", "tz-system", "tzdb-zoneinfo"] }` à côté de `chrono` (retiré en T9). `git diff Cargo.lock` : les paquets ajoutés égalent exactement les 5 du § 0.3 ; sinon s'arrêter et rapporter. Fait : `jiff` 1.0.3, `jiff-core` 1.0.2, `jiff-static` 1.0.3, `portable-atomic` 1.15.0, `portable-atomic-util` 0.2.8 (§ 0.3 ; Dimitri, 2026-11-30 : « Garder 1.0.3 (Recommandé) »).
- [ ] `manifest.rs:767` : `format!("{:.0}", jiff::Timestamp::now())`. Vérifier par test que la forme est `AAAA-MM-JJTHH:MM:SSZ` (pas de fraction, `Z`).
- Tests (dans `manifest.rs`) :
  - `linked_at_has_the_seconds_form` : la valeur écrite a 20 caractères, finit par `Z`, sans fraction, et se relit par `parse::<jiff::Timestamp>()`. Mutation : `{}` sans `.0` (fraction) → rouge.
  - `a_manifest_written_by_rc15_still_reads` : relit la fixture `crates/armadai/tests/fixtures/link-manifest/written-by-rc15.yaml`, générée par le vrai binaire rc.15 (pas écrite à la main), (`include_str!`) et retrouve son `linked_at`. Mutations : celles du constructeur, rejouées par `guardian` (deux, rouges ; journal du 2026-11-30).
- Mesure de la revue : la forme écrite par jiff est identique à celle de chrono (`to_rfc3339_opts(Secs, true)`) sur 9 instants limites et sur 100 000 tirages.
- Commit : `build(deps): add jiff and write linked_at with it (#576)`.

### T9 (cli-specialist) — A2, partie 2 : `grant`, état de `grant`, `journal`, `flow status`, `models` ; `chrono` retiré

Dépend de T8. Fichiers : `crates/armadai/src/cli/grant.rs`, `crates/armadai/src/claude_adapter/grant_hook.rs` (types `ActiveGrant` et lecture de l'état seulement), `crates/armadai/src/cli/journal.rs`, `crates/armadai/src/cli/models.rs`, `crates/armadai/src/flow_status/render.rs`, `crates/armadai/src/flow_status/json.rs`, `crates/armadai/tests/{journal,grant_cli,link_new_cli}.rs`, `crates/armadai/Cargo.toml`, `Cargo.lock`.

**Choix : une seule tâche pour `grant.rs` et `grant_hook.rs`.** `ActiveGrant` (dans `claude_adapter/grant_hook.rs`) est le type que `cli/grant.rs` construit ; changer son type de date sans changer `grant.rs` ne compile pas. Options : (a) une tâche `cli` qui change aussi la déclaration d'`ActiveGrant` et les quatre fonctions de date du hook, sans toucher à sa logique (recommandé : un commit qui compile, un relecteur) ; (b) deux tâches avec une conversion chrono ↔ jiff provisoire dans `grant.rs`, retirée ensuite (plus de code, un commit intermédiaire qui garde les deux dépendances). Recommandation : (a) ; le guardian relit le diff du hook comme du domaine adapter.

Livré en `d1dedc0`, complété en `488570a` (rejet de `guardian` sur `d1dedc0`) ; la section décrit le code livré (**lu** : diffs des deux commits, rapport `Explore` du 2026-11-30). Noms de l'API jiff 1.0 : le type zoné est `jiff::ZonedDateTime` (importé `ZonedDateTime as Zoned` dans `grant.rs`), la conversion est `to_zoned_datetime`.

- [x] `grant_hook.rs` : `pub fn format_instant(t: Timestamp) -> String` (forme AutoSi de chrono : `{t:.0}`, `{t:.3}`, `{t:.6}` ou `{t:.9}` selon que `t.subsec_nanosecond()` est nul, multiple de 1 ms, de 1 µs, ou non ; suffixe `Z`). Deux modules serde privés : `mod instant` (`serialize` par `collect_str(&format_instant(*t))`, `deserialize` par `String` puis `parse()`, qui lit `Z` et tout décalage, avec ou sans fraction) et `mod instant_opt` (même chose pour `Option<Timestamp>`, `None` → `serialize_none`). `ActiveGrant { #[serde(with = "instant")] since: Timestamp, #[serde(default, skip_serializing_if = "Option::is_none", with = "instant_opt")] expires_at: Option<Timestamp>, … }`. Pas de fonctionnalité `serde` de `jiff`.
- [x] `grant.rs` : `Duration` → `jiff::SignedDuration` ; `NaiveTime` → `jiff::civil::Time` ; `Env { now: Zoned, … }` (le fuseau voyage avec `now`, plus de générique `Tz`). `fn local(tz: &TimeZone, date: civil::Date, time: Time) -> Option<Timestamp>` : `tz.to_ambiguous_timestamp(date.to_datetime(time))` ; `AmbiguousOffset::Gap` → `None`, sinon `earlier()` (pli → la plus tôt des deux). `next_local(now: &Zoned, time: Time) -> Result<Timestamp, String>` : aujourd'hui si après `now.timestamp()`, sinon `today.tomorrow()` ; trou → l'erreur actuelle « {HH:MM} does not exist in your time zone » (`time.strftime("%H:%M")`). `hhmm(at: Timestamp, tz: &TimeZone)` par `to_zoned_datetime`. `plan_grant` : fin = `env.now.timestamp().checked_add(span)`, dépassement → texte S10 du § 5 (« the end of grant {level} is out of range »), là où chrono plantait. `execute_grant` : `Zoned::now()`.
- [x] Faux fuseau `Paris` de chrono (`struct Paris`, `impl TimeZone`, `fn summer`) retiré ; l'aide de test `paris(utc)` prend `TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3")` : règles d'Europe/Paris sans base de fuseaux, donc indépendant de la machine.
- [x] `the_local_zone_is_read_under_tz_europe_paris` garde son sous-processus `TZ=Europe/Paris` (`local_zone_probe`, `TimeZone::system()`) : il exige `tzdb-zoneinfo` et mesure la vraie lecture du fuseau système.
- [x] `cli/journal.rs` : `jiff::Timestamp::from_second(t)` puis heure locale `%Y-%m-%d %H:%M`, repli `ts.to_string()` ; `models.rs`, `render.rs`, `json.rs` : `Timestamp::from_second(..)` formaté en UTC, mêmes formats et replis qu'avant.
- [x] Tests d'intégration : `tests/journal.rs` fixe `TZ=Europe/Paris` dans l'environnement du binaire (un fuseau non UTC, pour distinguer une heure UTC d'une heure locale) et calcule l'heure attendue par `TimeZone::get("Europe/Paris")` ; `grant_cli.rs` et `link_new_cli.rs` passent à `jiff` ; `link_new_cli.rs` gagne `hours_from_now(hours, offset_form)` et écrit `until` en `+00:00` et `since` en `Z` dans `the_grant_hook_allows_only_while_a_level_is_on` et `active_level_state`.
- [x] `chrono` retiré de `crates/armadai/Cargo.toml`.
- Tests (les tests nommés existants gardent leurs assertions ; seules leurs aides changent) :
  - `until_time_is_today_before_the_hour_and_tomorrow_after`, `a_time_the_zone_skips_is_refused`, `a_time_the_zone_has_twice_is_the_first_one`, `the_list_shows_each_level_and_its_state`, `a_level_whose_step_started_is_shown_ended`, `a_time_of_day_reads_hh_mm`, `durations_read_hours_minutes_and_seconds` : verts. Mutations : règle POSIX sans heure d'été (`CET-1`) → `a_time_the_zone_skips_is_refused` rouge ; `later()` au pli → `a_time_the_zone_has_twice_is_the_first_one` rouge ; ne pas passer au lendemain → `until_time_…` rouge.
  - `the_test_zone_is_paris` : mêmes chaînes attendues (`2027-03-28T01:59:00+01:00`, `2027-03-28T03:00:00+02:00`, `2027-10-31T02:00:00+01:00`), produites par `Zoned` formaté `%Y-%m-%dT%H:%M:%S%:z`. Mutation : règle POSIX décalée d'une semaine → rouge.
  - Nouveau `a_state_written_by_rc15_reads_back` (`grant_hook.rs`) : littéral de fichier d'état tel que rc.15 l'écrit, tout en `Z`, fractions de 0, 3, 6 et 9 chiffres : niveau `a` (`since: 2026-11-20T09:12:34.123400Z`, 6 ; `expires_at: 2026-11-20T18:00:00Z`, 0), niveau `b` (`since: 2026-11-19T07:05:06.123456789Z`, 9 ; `expires_at: 2026-11-19T09:00:00.500Z`, 3), niveau `c` ajouté en `488570a` (`since: 2026-11-18T06:01:02.123456780Z`, 9 chiffres qui finissent par 0). Les instants relus sont comparés (`c` : `2026-11-18T06:01:02.12345678Z`), puis le fichier réécrit est égal au littéral octet pour octet. Mutations : `{t}` au lieu de `format_instant` (jiff élague à `.1234`) → rouge ; branche 9 chiffres retirée ou confondue avec un élagage → rouge sur `c` (cette branche n'était pas couverte avant `488570a`).
  - Nouveau `a_state_with_an_offset_reads_as_the_same_instant` (`grant_hook.rs`) : `since: 2026-11-20T10:12:34.123456+00:00` et `expires_at: 2026-11-20T12:00:00+01:00` se relisent `…10:12:34.123456Z` et `…11:00:00Z`, et se réécrivent en `Z` (égalité du fichier entier). Mutation : lecture qui exige `Z` → rouge ; décalage ignoré → rouge sur `+01:00`.
  - Nouveau `a_span_past_the_end_of_time_is_refused` (`grant.rs`, `488570a`) : `span` de 99 999 999 h sur `read-logs` → `plan_grant` rend exactement `the end of grant read-logs is out of range`. Mutation : `checked_add(..).unwrap()` → panique, rouge.
  - `the_state_reads_back_and_a_bad_one_reads_as_none` : vert sans changement (littéral `Z` et `since: nope`).
  - Journal : `tests/journal.rs`, sous `TZ=Europe/Paris`, compare l'heure affichée à celle calculée dans le test. Mutation : formater en UTC au lieu du fuseau système → rouge.
- [x] Mesure finale (journal du 2026-11-30, constructeur de `d1dedc0`, et diff relu par `Explore`) : diff du lock de T9 = 23 noms retirés, aucun ajouté ; ce sont les 23 noms du § 0.3. Avec T8 : 5 ajoutés (§ 0.3). L'écart 23/24 du § 0.3 est levé : le « 24 » comptait aussi `rustix` 1.1.4 → 1.1.6 (T1), compté une fois de plus par version dans un diff contre `master`. `cargo audit` propre. Puis T9w (`d2baf3e`) : 2 ajoutés, `jiff-tzdb` 1.0.0 et `jiff-tzdb-platform` 1.0.0, compilés pour Windows seulement (décision de Dimitri du 2026-11-30, § 0.3).
- Limites connues :
  - Un état écrit par rc.15 dont l'échéance est absurde (an `+13434`, écrit par `--for 99999999h`) n'est plus relu : `grants.yaml does not read`, et le hook ne donne aucun avis (jamais d'`allow` sur un état illisible). Constat de `guardian` sur `d1dedc0` ; pas de correctif. Tant que ce fichier est là, `grant`, `revoke <niveau>` et `revoke --all` sortent tous en 1 sur `grants.yaml does not read …; delete it and run the command again` (mesure du reviewer sur `f0cb6d8`). La seule issue est de supprimer le fichier d'état que nomme le message, puis de relancer la commande. (Corrigé le 2026-11-30 : la version précédente de cette ligne disait à tort qu'il suffisait de relancer `armadai grant` ou `armadai revoke`.)
  - `tests/journal.rs` (par `TimeZone::get("Europe/Paris")`) et `the_local_zone_is_read_under_tz_europe_paris` dépendent de `/usr/share/zoneinfo` de la machine de test ; les tests de `grant.rs` non (règle POSIX).
  - Windows : `tzdb-zoneinfo` ne lit aucun dossier hors Unix ; un binaire Windows montrait ses heures en UTC (`Etc/Unknown`). Confirmé par la sonde de T9w, corrigé en `d2baf3e`. Limite qui reste : la CI du dépôt ne tourne pas sous Windows. Depuis C4, un test relit `crates/armadai/Cargo.toml` et exige la section `cfg(windows)` : sa suppression rougit. Un changement de comportement de `jiff` sous Windows, lui, n'est gardé par rien.
- Commits : `fix(deps): replace chrono with jiff (RUSTSEC-2026-0543, #576)` (`d1dedc0`) ; `test(grant): cover the nine-digit instant form and the out-of-range end of a grant` (`488570a`).

### T9w (adapter-specialist) — A2 : fuseau horaire sous Windows

Décidé (Dimitri, 2026-11-30 : « Mesurer puis corriger (Recommandé) »). Constat de `guardian` sur `d1dedc0` (**déduit** alors, non mesuré) : `tzdb-zoneinfo` n'a aucune base à lire hors Unix, donc sous Windows les heures (`grant --until`, `journal show`) seraient en UTC. **Mesuré** par la sonde, run 46389393672 (`windows-latest`, fuseau `Romance Standard Time`) : sans la fonctionnalité, `iana_name = None` et `local_now = 2026-11-30T09:20:53.7494332Z[Etc/Unknown]` ; avec `--features jiff/tzdb-bundle-platform`, `iana_name = Some("Europe/Paris")` et `local_now = 2026-11-30T10:20:58.4778593+01:00[Europe/Paris]`. Le constat est confirmé et corrigé en `d2baf3e`. Tâche construite par `adapter-specialist`.

- [x] Sonde (branche jetable `probe/jiff-windows-tz`, jamais fusionnée) : un job sur un runner Windows de la CI, fuseau du runner réglé par `tzutil /s "Romance Standard Time"`, qui imprime `jiff::tz::TimeZone::system()` et l'heure locale. Deux passes, sorties citées ci-dessus (run 46389393672) : sans la fonctionnalité, `Etc/Unknown` (UTC) ; avec `tzdb-bundle-platform`, `Europe/Paris` en `+01:00`.
- [x] **Si** la première passe montre UTC (ou `Etc/Unknown`) et la seconde l'heure locale (cas mesuré) : `crates/armadai/Cargo.toml` gagne une section `[target.'cfg(windows)'.dependencies]` qui ajoute `tzdb-bundle-platform` aux fonctionnalités de `jiff` pour Windows seulement (Unix garde `tzdb-zoneinfo`). Fait en `d2baf3e`. Paquets nouveaux au lock : `jiff-tzdb` 1.0.0 et `jiff-tzdb-platform` 1.0.0, acceptés par la décision du 2026-11-30, aucun autre. `cargo audit` propre (129 paquets), barrière complète. Sous macOS, `jiff-tzdb` n'est pas compilé (`cargo tree -i jiff-tzdb` ne rend rien).
- [x] Preuve finale : run 46390113988 sur `59638c0`, enfant direct de `d2baf3e` qui n'ajoute que la sonde, lancé avec `--locked` et sans option en plus : `iana_name = Some("Europe/Paris")`. La section `cfg(windows)` suffit, sans fonctionnalité passée à la main.
- Non applicable : « **Si** la première passe montre déjà l'heure locale » (elle montrait `Etc/Unknown`).
- Non applicable : « Autre résultat (seconde passe aussi en UTC, ou échec du job) » (la seconde passe et la preuve finale montrent `Europe/Paris`).
- Test : la sonde elle-même, sorties citées ci-dessus. Aucun test du dépôt ne peut changer le fuseau de Windows, et la CI du dépôt ne tourne pas sous Windows (limite reprise en T9).
- Commit : `fix(deps): read the Windows time zone with jiff's bundled database (#576)` (`d2baf3e`).

### Tests hors des tâches prévues (ajoutés à la PR 1)

Deux tests venus de `master` échouaient selon la charge ou la langue de la machine ; corrigés sur la branche de la PR 1, sans changer le code qu'ils protègent.
- `cli::herdr::tests::rename_tab_gives_up_with_the_last_error` (`cli/herdr.rs`) : il bornait le temps écoulé et rougissait sous la charge d'une suite complète. `034935a` a d'abord relevé la borne au seuil du défaut (1,5 s), encore instable (2/5 suites complètes, rejet de `guardian` sur T3) ; `27890c2` injecte la pause (`rename_tab_with`) et compte les pauses demandées au lieu de lire l'horloge.
- `pack::lock::tests::a_failing_git_reports_git_s_own_message` (`pack/lock.rs`) : il comparait le message anglais de git et rougissait sous une locale française. `dd2bc85` compare le message de git dans la langue où il répond ; 5 suites complètes vertes sous `fr_FR` (rapport du constructeur, journal du 2026-11-30).

### Corrections après la revue de branche (2026-11-30)

Le reviewer a rejeté la revue de la branche de la PR 1 sur `f0cb6d8` : rejets 1 à 6, plus des suggestions que `lead` a retenues. Les extraits de code viennent d'`Explore` (lecture seule, 2026-11-30). Les numéros de ligne sont ceux de `f0cb6d8`.

**Tâches à refaire** :
- T2, complétée par C1.
- T3, par C2, et C5 pour le changelog.
- T6, par C4 (test du cycle).
- T7, par C3.
- T9, par C4 (test de `models`). Sa ligne fausse des limites est déjà corrigée.
- T9w, par C4 (test du `Cargo.toml`).

T1, T4, T5 et T8 ne changent pas. L'ordre est C1, C2, C3, C4, puis C5 : un seul constructeur à la fois dans le worktree, et C5 vient après C2 parce qu'il annonce ses lignes. La PR 2 se rebase sur la nouvelle tête, comme prévu au § 1 (T13 touche `cli/pack.rs::sync`). (Sans objet au bout du compte : la PR 1 a été fusionnée avant le début de la PR 2, partie de `master` à `e227e43` ; voir § 1.)

**État (2026-11-30)** : C1 à C5 sont faits et approuvés par `guardian`, tête `17f6ed5`. Commits : `d96aafb` (C1) ; `5a4117e` et `f723dfe` (C2) ; `0d17fcd` et `168fe26` (C3) ; `e6afc29` (C4) ; `17f6ed5` (C5). Source : journal du lot, de 11:08 à 11:38, et `git show --stat` de ces commits, relus par `Explore`. Ce qui a différé du plan est noté sous chaque correction, au paragraphe « Livré ». Suite : nouvelle revue de la branche de la PR 1.

**Décision de `pack sync`, source par source (C2) :**

```mermaid
flowchart TD
  E["source en clair à secret<br/>(entrée du lock, ou source: de project.yaml)"] --> R{"source::can_mask(clair, effective_starter_sources())<br/>real_url_in(recorded(clair)) == clair ?"}
  R -- "non (absente, ou plusieurs entrées)" --> K["rien d'écrit pour elle<br/>ligne S8e"]
  R -- "oui" --> P{"pin de ce checkout ?"}
  P -- "oui" --> B["rien d'écrit<br/>S8b (lock) / S8d (project.yaml), comptées comme échec"]
  P -- "non" --> W["valeur réécrite masquée<br/>lock::write / mask_source_values"]
  W --> V{"sources relues :<br/>encore en clair ?"}
  V -- "non" --> A["S8a (lock) / S8c (project.yaml)"]
  V -- "oui (ancre, alias, valeur sur une autre ligne)" --> F["S8f (project.yaml)"]
```

`pack sync` décide source par source, jamais pour le fichier entier : une source retrouvable est masquée même si une autre ne l'est pas. Une source non retrouvable donne S8e avant toute question de pin, car dépinner ne la rendrait pas masquable. S8a et S8c se déduisent des sources relues après l'écriture, pas de ce que `mask_source_values` croit avoir fait. Ainsi, un commentaire réécrit ne fait pas annoncer « is now masked » pour une valeur restée en clair.

#### C1 (schema-specialist) — rejet 4 : le fragment court

Complète T2. Fichiers : `crates/armadai-core/src/registries.rs` (tests seulement).
- [x] Test `mask_url_secrets_masks_a_short_fragment` : `url = "https://u:p@example.com/p.git#SHORT"`, `text = "fatal: unable to access 'https://example.com/p.git#SHORT/'"`. git cite l'URL sans identifiants : la première réécriture de `mask_url_secrets` (l'URL entière) ne la trouve donc pas. `assert_eq!(mask_url_secrets(text, url), "fatal: unable to access 'https://example.com/p.git#***/'")`, égalité de la ligne entière.
- Mutation : supprimer `text = text.replace(&format!("#{fragment}"), "#***");` (l.176) → rouge : le fragment de 5 caractères reste, et la règle des 8 caractères ne le prend pas. Rejouer cette mutation sur toute la suite de `registries.rs` et rapporter quels tests rougissent.
- [x] `cd frozen/armadai-audit && cargo check --all-targets && cargo test`.
- Commit : `test(core): cover the masking of a short fragment (#544)`.
- Livré : `d96aafb`, approuvé par `guardian` du premier coup. Conforme au plan : la mutation de la l.176 rougit.

#### C2 (cli-specialist) — rejets 1, 2, 3 : ne masquer que ce qui se retrouve

Remplace la partie « réécriture » de T3. Fichiers : `crates/armadai/src/pack/source.rs`, `crates/armadai/src/cli/pack.rs`, `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`.

Code :
- [x] `pack/source.rs` : `pub fn can_mask(clear: &str, known: &[RegistrySource]) -> bool { real_url_in(&recorded(clear), known).is_ok_and(|u| u == clear) }`. Doc d'une ligne : masquer une source que `registries.yaml` ne redonne pas détruirait la seule copie de l'identifiant.
- [x] `cli/pack.rs` : `MaskOutcome` devient une structure de listes. Chaque liste porte les sources masquées par `recorded`.
  ```rust
  #[derive(Default)]
  struct MaskOutcome {
      masked: Vec<String>,      // S8a / S8c
      pinned: Vec<String>,      // S8b / S8d, comptées comme échec
      kept: Vec<String>,        // S8e : registries.yaml ne la redonne pas
      unrewritten: Vec<String>, // S8f (project.yaml seulement)
  }
  ```
  `report_masking(file, outcome)` imprime dans cet ordre : S8a/S8c (stdout), S8b/S8d (stderr, comptées), S8e (stderr), S8f (stderr). S8e et S8f ne comptent pas comme un échec (Dimitri, 2026-11-30 : « Non (Recommandé) ») : `report_masking` rend 0 pour eux, et un `pack sync` qui n'a pas d'autre échec sort en 0, comme en rc.15. S8b et S8d, et une erreur, restent comptés comme un échec : code de sortie 1.
- [x] `mask_lock_secrets(root: &Path, known: &[RegistrySource])` et `mask_project_secrets(root: &Path, known: &[RegistrySource])`. Dans `sync` (l.363-364), `known` est `effective_starter_sources()`, relu exprès. Ce n'est **pas** la variable `sources` de `sync` : celle-ci contient aussi les sources du projet, ajoutées comme non enregistrées (l.300-313), et avec elle `can_mask` serait toujours vrai, ce qui ramènerait le défaut. Le test `sync_leaves_a_source_registries_yaml_does_not_give_back` attrape cette confusion.
- [x] `mask_lock_secrets` traite chaque entrée dont `recorded(&l.source) != l.source` :
  - `!can_mask` : l'entrée va dans `kept` et garde sa valeur ;
  - sinon, sous un pin : `pinned` ;
  - sinon : l'entrée est masquée et va dans `masked`.
  `lock::write` seulement si `masked` est non vide et qu'aucun pin n'est posé.
- [x] `mask_project_secrets` fait le même partage avant d'écrire : `kept`, `pinned`, et les sources à masquer. Il les réécrit par `mask_source_values(text, &a_masquer) -> String` (la liste `done` sort de la signature) et n'écrit le fichier que si le texte change. Il relit ensuite les sources déclarées (`status::declared` et `standards_refs`, comme l.422-430). Une source à masquer qui n'est plus en clair va dans `masked`, une qui l'est encore dans `unrewritten`.
- [x] Doc de `mask_source_values` (l.451-454) : dire ce que la fonction fait vraiment. Elle réécrit tout texte `source: <source exacte>` dont la clé est précédée d'un blanc, d'un `-`, d'un `{` ou d'une `,`, **commentaire compris**. Elle ne réécrit pas une valeur derrière une ancre (`&a`) ou un alias (`*a`), ni une valeur écrite sur une autre ligne que sa clé ; `mask_project_secrets` signale ces cas par S8f.

Tests (`pack_cmd.rs`, sauf mention) :
- [x] `sync_masks_the_secrets_of_a_source` (l.347) devient `sync_leaves_a_source_registries_yaml_does_not_give_back` (rejet 1, mesure 1).
  - Même mise en place : `good` est dans `project.yaml` seulement. Copier d'abord les octets de `.armadai/pack.lock` et de `.armadai/project.yaml`.
  - Premier `pack sync` : code 1, car la source `bad` échoue comme avant. `run.out` égale `Synced {shown}: 1 pack(s), 1 version(s)\n`. stderr contient les deux lignes S8e entières (`.armadai/pack.lock`, puis `.armadai/project.yaml`). Les deux fichiers restent octet pour octet inchangés.
  - Second `pack sync` : les mêmes lignes S8e, aucune ligne `matches none of your sources`.
  - `link --target claude` sort en 0.
  - Mutations : `can_mask` rend toujours `true` → rouge (fichiers réécrits, et le `link` qui suit sort en 1) ; passer à `mask_*` la variable `sources` de `sync` → rouge.
- [x] Nouveau `sync_masks_nothing_when_registries_yaml_is_empty` (mesure 2). `fragment_lock()`, puis `env.registries(&[])`. `pack sync` sort en 0 (S8e ne compte pas comme un échec) et imprime les lignes S8e du lock et de `project.yaml` (égalité de ligne), aucune ligne S8a ni S8c ; les fichiers restent octet pour octet inchangés. `link --target claude` sort en 0 après comme avant. Mutation : `can_mask` toujours vrai → rouge.
- [x] Nouveau `sync_masks_each_source_it_can_give_back`. `fragment_lock()`, plus un pack de normes à fragment, mis en place comme dans `a_standards_pack_with_a_fragment_secret_is_masked_the_same_way` (l.3790). L'URL du pack de normes **n'est pas** dans `registries.yaml`, celle du pack y est. **Livré autrement** (`f723dfe`, voir « Livré » plus bas) : une archive à deux packs.
  - `pack sync` sort en 0 : S8a et S8c pour le pack, S8e (deux lignes) pour les normes.
  - Le lock relu montre le pack masqué et les normes en clair.
  - Mutation : décider pour le fichier entier (ne rien masquer dès qu'une source n'est pas retrouvable) → rouge ; compter S8e ou S8f comme un échec → rouge, ici et dans `sync_masks_nothing_when_registries_yaml_is_empty`, qui exigent le code 0.
- [x] Nouveau `sync_names_a_source_value_it_cannot_rewrite`. `fragment_lock()`, puis, dans `project.yaml`, la valeur de `source:` passe à la ligne suivante, indentée (un scalaire YAML ordinaire sur une autre ligne que sa clé).
  - `pack sync` : S8a pour le lock, **pas** de S8c, la ligne S8f entière ; `project.yaml` reste inchangé.
  - `link` sort en 0 : il compare les formes masquées.
  - Mutation : ne pas relire les sources après la réécriture, et déduire S8c de ce que fait `mask_source_values` → rouge.
- [x] Tests existants, verts sans changement d'assertion, car leurs sources sont dans `registries.yaml` : `sync_masks_a_fragment_secret_left_in_the_lock` (l.3703), `a_standards_pack_with_a_fragment_secret_is_masked_the_same_way`, `a_masked_lock_matches_a_clear_source_of_project_yaml_and_update_keeps_it_masked` et les tests du pin (S8b, S8d). Le constructeur rapporte tout test dont il a dû changer une assertion, avec la raison.
- [x] `cli/pack.rs`, `mask_source_values_rewrites_whole_values_only` (l.782), rejets 2 et 3. Le test gagne trois lignes :
  - `resource: <source exacte>`, qui reste intacte ;
  - `# source: <source exacte>`, réécrite en `# source: '<masquée>'` ;
  - `source: &a <source exacte>`, qui reste intacte.
  Égalité du texte entier. Mutations : `.is_none_or(|_c| true)` (l.467) → rouge sur `resource:` ; sauter les lignes de commentaire → rouge sur le commentaire. Le test fixe ainsi le comportement que la doc décrit.
- [x] `pack/source.rs` : `can_mask_needs_the_real_url_back`, trois cas :
  - URL présente dans `known` → vrai ;
  - URL absente → faux ;
  - deux entrées qui ne diffèrent que par leurs identifiants → faux.
  Mutation : rendre `true` → rouge sur le deuxième cas.

Doc (`docs/wiki/starter-packs.md`, paragraphe « A project added before… », l.515-534) :
- [x] Dire que `pack sync` ne masque une source que si `registries.yaml` redonne son URL réelle, avec ses identifiants. Sinon il laisse les deux fichiers tels quels et imprime S8e, parce que masquer détruirait la seule copie de l'identifiant.
- [x] Remplacer « a comment that holds the token is not rewritten » : un texte `source: <source>` dans un commentaire est réécrit lui aussi, les autres commentaires ne le sont pas.
- [x] Nommer les limites : une valeur derrière une ancre ou un alias, ou écrite sur une autre ligne que sa clé, n'est pas réécrite, et S8f le dit.
- [x] Ajouter les blocs de S8e et S8f à côté de ceux de S8a à S8d.
- Commit : `fix(pack): mask a source on sync only when registries.yaml gives it back (#544)`.
- Livré : `5a4117e`, rejeté par `guardian`, complété par `f723dfe` (`test(pack): cover pack sync masking each source it can give back (#544)`), puis approuvé. Écarts au plan, d'après les guardians :
  - `mask_source_values(text: &str, sources: &[String]) -> String` ne rend plus que la `String` (elle rendait `(String, Vec<String>)`) : c'est ce que le plan demandait, et la liste de ce qui est masqué vient de la relecture des sources.
  - `sync_masks_each_source_it_can_give_back` n'est pas venu avec `5a4117e` : le cas mixte n'y était testé qu'en unitaire, et `guardian` a rejeté pour ce manque. Ajouté par `f723dfe`, avec une mise en place autre que celle du plan : une archive à deux packs, `pack add demo` puis `pack add rules --standards`, les deux sources remises en clair, puis `registries.yaml` réduit à la source de `demo`. Le test exige : `pack sync` sort en 0 ; `demo` est masquée dans `pack.lock` et `project.yaml` ; `rules` reste en clair avec sa ligne S8e sur stderr ; `link` et un second `pack sync` sortent en 0. Trois mutations rouges (rapport du constructeur, journal de 11:37).
  - Test unitaire en plus du plan : `masking_is_decided_source_by_source` (`cli/pack.rs`), qui fixe le partage source par source.
  - Aides ajoutées : `sort_for_masking`, `declared_sources` (`cli/pack.rs`) et `kept_line` (`pack_cmd.rs`).

#### C3 (cli-specialist) — rejet 5 et suggestions sur `skills`

Complète T7. Fichiers : `crates/armadai/src/cli/skills.rs`, `crates/armadai/src/skills_registry/cache.rs`, `crates/armadai/tests/skills_sync.rs`.
- [x] `cmd_add` (l.272) : avant `check_source`, une source qui ne commence pas par `-` et que `parse_source` ne lit pas (`None`) → `anyhow::bail!("Invalid source '{}'. Use owner/repo, owner/repo/skill-name or a GitHub URL.", redact_url(source))` (S7c, texte de Dimitri). `check_source` garde son texte pour `skills sync`.
- [x] `build_index` (`cache.rs:43`) et `cmd_info` (`skills.rs:385`) : `check_source(source).ok()` au lieu de `parse_source(source)`. Une source refusée est ignorée sans message : `skills sync` l'a déjà signalée.
- Tests :
  - [x] Une aide `fake_git(dir) -> (PathBuf, PathBuf)` (dossier du faux `git`, journal), extraite de `sync` (`skills_sync.rs:11-51`) et employée par `sync` comme par les tests de `skills add`.
  - [x] `skills_add_masks_a_refused_source` (l.114) : `PATH` mène au faux `git`. En plus de l'égalité existante, le journal reste vide. Mutations : `check_source` affiche la source brute → rouge ; retirer l'appel à `check_source` de `cmd_add` → rouge, **par stdout et non par le journal** (la ligne d'origine, « rouge par le journal », était fausse : voir « Livré » plus bas).
  - [x] Nouveau `skills_add_names_the_three_forms` : `skills add 'foo?sig=SECRETSECRET'` sous le faux `git`. Une ligne de stderr égale `Error: Invalid source 'foo?***'. Use owner/repo, owner/repo/skill-name or a GitHub URL.`, `SECRETSECRET` est absent, le journal est vide. Mutation : retirer la garde de `cmd_add` (on retombe sur le texte à deux formes) → rouge.
  - [x] Nouveau `a_refused_source_is_left_out_of_the_index`, dans `cache.rs`, sous `env_lock()` avec un `ARMADAI_CONFIG_DIR` jetable. Mise en place : un `SKILL.md` sous `repo_dir("o", "r$")`, un autre sous `repo_dir("o", "r")`. `build_index(&["o/r$".into(), "o/r".into()])` ne rend que l'entrée de `o/r`, comparée par égalité des chemins ; `o/r` sert de témoin positif. Mutation : revenir à `parse_source` → rouge.
  - [x] `cmd_info` : le constructeur écrit un test par le binaire si `skills info` lit un index qu'on peut poser à la main. Sinon, il rapporte pourquoi ce site reste sans test, et dit que sa mutation n'est alors gardée par rien. Fait : test par le binaire `skills_info_ignores_the_repo_of_a_refused_source` (`skills_sync.rs`).
- Commit : `fix(skills): name the three source forms in skills add and skip refused sources (#543)`.
- Livré : `0d17fcd`, rejeté par `guardian`, complété par `168fe26` (`test(skills): assert skills add prints nothing before refusing a source (#543)`), puis approuvé. Écarts au plan, d'après les guardians :
  - L'aide `add()` de `skills_sync.rs` exige un stdout vide au refus (`168fe26`). Raison : une mutation laissait sortir le secret sur stdout, dans la ligne `Syncing a/b?sig=…`, et aucun test ne la voyait.
  - La ligne du plan « retirer `check_source` de `cmd_add` → rouge par le journal » était fausse. Sous cette mutation, le secret sort sur stdout dans `Syncing …` (constat de `guardian` sur `0d17fcd`). C'est l'assertion sur stdout de `168fe26` qui attrape cette mutation, pas le journal du faux `git`.
  - `skills_info_ignores_the_repo_of_a_refused_source` exige aussi que `skills info bad` n'imprime pas `--- SKILL.md ---` (`168fe26`).
  - Aides ajoutées à `skills_sync.rs` : `fake_git`, `path_with`, `add`.
  - Suggestion de `guardian` pour la revue, non faite : vérifier aussi en positif que `skills info good` imprime `--- SKILL.md ---` (journal de 11:35).

#### C4 (cli-specialist) — suggestions : tests bornés et fixés

Fichiers : `crates/armadai/tests/link_inner_links.rs`, `crates/armadai/tests/cargo_manifest.rs` (nouveau), `crates/armadai/src/cli/models.rs`.
- [x] `a_folder_link_cycle_inside_armadai_ends` (l.224) : borner le lancement de `link` à 60 s.
  - Si `Command` vient d'`assert_cmd` : `.timeout(Duration::from_secs(60))`, comme `tests/journal.rs:50`. Sinon : le motif `try_wait` + `kill` de `tests/flow_status_cli.rs:722-732`.
  - Un dépassement fait échouer le test, avec un message qui le dit.
  - La borne suit le seuil du défaut : sans garde, le parcours ne finit pas (2^40 branches), alors qu'un `link` normal finit bien en dessous de 60 s.
  - Mutation : retirer l'ensemble `seen` → le test **rougit** en 60 s au plus, au lieu de bloquer. 5 passes du fichier.
- [x] `cargo_manifest.rs`, test `the_windows_build_reads_the_bundled_time_zones` : lit `concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")` et exige que la ligne qui suit `[target.'cfg(windows)'.dependencies]` égale `jiff = { version = "1.0.1", default-features = false, features = ["tzdb-bundle-platform"] }`, la ligne 61 telle quelle. L'égalité entière est voulue : tout changement de cette ligne passe par une revue. Mutations : supprimer la section → rouge ; retirer `tzdb-bundle-platform` → rouge.
- [x] `models.rs` : extraire `fn fetched_label(fetched_at: u64) -> String` des lignes 138-140, sans changer le comportement. Test `fetched_label_is_the_utc_minute` : `fetched_label(1_796_073_600) == "2026-11-30 21:20 UTC"`. L'instant tombe l'après-midi, pour qu'une heure sur 12 diffère. Mutations : `%I` au lieu de `%H` → rouge ; formater dans le fuseau du système → rouge sous `TZ=Europe/Paris`. Le constructeur lance ce test une fois sous `TZ=Europe/Paris` et le rapporte.
- Commit : `test: bound the link cycle test and pin the Windows time zone feature and the models date`.
- Livré : `e6afc29`, approuvé par `guardian` (3 mutations rouges, journal de 11:36). Écart au plan, d'après le guardian :
  - Le délai seul ne suffisait pas. Le délai de 60 s est posé dans l'aide `link()` (`c.timeout(Duration::from_secs(60))`), mais le fils tué à 60 s laissait le test vert. Le test exige donc aussi un code de sortie : `assert!(out.status.code().is_some(), "link was still walking the folder link cycle after 60 s and was killed")`.
  - **Suggestion pour la revue** : le commentaire du test (vers `link_inner_links.rs:233`, d'après `lead`) dit que la descente s'arrête « before the OS stops it ». Or c'est l'échec de `metadata` à 33 liens imbriqués (limite de macOS) qui arrête la descente. Le commentaire est à corriger.

#### C5 (cli-specialist) — `CHANGELOG.md`

Après C2. Fichier : `CHANGELOG.md`, section `## Unreleased` (aujourd'hui une seule entrée, sous `### Changed`).
- [x] Ajouter une section `### Security` avec trois entrées. Le texte ci-dessous est un point de départ ; le constructeur l'ajuste à ce que le code fait vraiment.
  - `` `link` refuses a source file of `.armadai/` linked outside `.armadai/`: it would copy a foreign file into the compiled files. A link that stays inside `.armadai/` is still read. ``
  - `` A token in the fragment of a pack source URL (`#…`) is masked like a query (`#***`) in the lock, in messages and in the name of the cache directory, so a source with a fragment gets a new cache directory. ``
  - `` `pack sync` masks a secret that an earlier version left in clear in `.armadai/pack.lock` and in a `source:` of `.armadai/project.yaml`, but only when your `registries.yaml` gives the real URL back; otherwise it changes nothing and says to add the source there. ``
- [x] Le constructeur mesure ce que devient l'ancien dossier de cache, celui dont le nom contient le jeton, et le rapporte. S'il reste sur le disque, la deuxième entrée le dit : l'utilisateur doit savoir qu'un nom de dossier porte encore le jeton.
- Commit : `docs: announce the v1-a security fixes in the changelog`.
- Livré : `17f6ed5`, sous le sujet `docs(changelog): announce the v1-a security fixes` (et non celui du plan). Écarts au plan :
  - La section `### Security` annonce tout le lot, pas seulement les trois entrées prévues : `rustix` (#561), `chrono` remplacé par `jiff` (#576), le fragment masqué en `#***` (#544), `pack sync` qui ne masque que ce que `registries.yaml` redonne (#544), le refus des liens sortants par `link` (#541), les variables de pack laissées telles quelles (#547), `--` devant `git` et les sources refusées de `skills` (#543), et le refus d'une fin de `grant` hors limites.
  - L'ancien dossier de cache, dont le nom porte le jeton, reste sur le disque. Le CHANGELOG le dit et demande de le supprimer à la main.

## 3. PR 2 : tâches (branche `fix/v1a-robustness`, partie de `master` à `e227e43`, après la fusion de la PR 1)

**État (2026-12-01, après la revue de branche)** : T10 à T14 sont faits et approuvés par `guardian` (T14 à `e6f7905`, journal du 2026-12-01, 08:36). Le plan a été mis à jour en `e80c68a`. La revue de la branche a rejeté `e80c68a` (journal, 08:45) : corrections C6 à C9, plus bas ; T13, T14 et T10 sont complétées par elles. Commits : T10 `203e568` et `9207cea` ; T11 `c7749d7` et `0f01fe9` ; T12 `36524c7` ; T13 `b26e1a5` et `d77f497` ; T14 `9b533e9` et `e6f7905`. La branche est partie de `origin/master` à `e227e43` (squash de la PR 1, #588) et non de la tête de PR 1 : le rebase prévu au § 1 n'a pas eu lieu, il n'était plus nécessaire (journal du 2026-11-30, 17:09). Sources : `git log --oneline e227e43..HEAD` et `git show --stat` de chaque commit, relus par `Explore` le 2026-12-01 ; journal du lot du 2026-11-30 17:09 au 2026-12-01 08:27. Les écarts au plan sont notés sous chaque tâche, au paragraphe « Livré » ; les numéros de ligne sont ceux de `e6f7905`. C6 à C9 sont faits et approuvés par `guardian` à `df79219` (commits `547430e`, `5ad5961`, `5109758`, `df79219`), plan coché en `9725a06`. La nouvelle revue de la branche a approuvé `9725a06` (barrière verte, 2291 tests). Suite : validation, puis essai réel et PR 2.

### A3 : une seule règle pour le `.git` le plus proche

```mermaid
flowchart TD
  S["dossier courant d"] --> Q{"d/.git : symlink_metadata ok ?"}
  Q -- "non" --> P{"d a .armadai/project.yaml ?"}
  P -- "oui" --> F["projet trouvé : d"]
  P -- "non" --> U["d = parent"] --> Q
  Q -- "oui (dossier, fichier, lien cassé)" --> P2{"d a .armadai/project.yaml ?"}
  P2 -- "oui" --> F
  P2 -- "non" --> N["arrêt : no ArmadAI project found / gate sans avis"]
  F --> G["git_dir_checked(d) pour l'état local : Err(.git) = refus (journal, pin, grant) ; le gate juge le projet de d, jamais allow (mesuré : delegation strict → deny)"]
```

Corrigé le 2026-12-01 (suggestion du reviewer sur `e80c68a`, C9) : le nœud G disait « gate : aucun avis ». Mesuré au binaire par le reviewer : un projet en `delegation: strict` dans le **même** dossier qu'un `.git` lien cassé reçoit `deny`, pas une sortie vide. Le gate trouve ce projet (nœud F) et le juge (**déduit** de `find_root`, qui s'arrête à `d`) ; il ne rend jamais `allow` sur ce cas. « Aucun avis » ne vaut que pour le nœud N : un sous-dossier sans `.armadai` propre sous un `.git` cassé (critère 4). Aucun changement de code.

Aujourd'hui `find_project`, `find_root`, `legacy_root`, `journal::state_dir` et `find_project_config_from` testent `.git` avec `exists()`, faux pour un lien cassé : ils montent au-dessus. Après : la présence de l'entrée `.git` (n'importe quel type) arrête la montée, et tout ce qui a besoin du dossier git passe par `git_dir_checked`. `git_dir_of` disparaît.

### T10 (cli-specialist) — A3 : `worktree`, `find_project`, journal

Fichiers : `crates/armadai/src/worktree.rs`, `crates/armadai/src/compile/mod.rs` (`find_project` seulement), `crates/armadai/src/journal.rs`, `crates/armadai/src/cli/journal.rs`, `crates/armadai/tests/journal.rs`, test nouveau `crates/armadai/tests/broken_dot_git.rs`, `docs/wiki/policy-gate.md`, `docs/wiki/link.md`.
- [x] `worktree.rs` : `pub(crate) fn has_dot_git(d: &Path) -> bool { d.join(".git").symlink_metadata().is_ok() }` (l.36) ; `main_checkout_of(dir) -> Option<PathBuf>` (l.65) passe par `git_dir_checked(dir).ok().flatten()` ; `git_dir_of` supprimé (plus aucune occurrence sous `crates/`).
- [x] `find_project` (`compile/mod.rs:392`, condition l.404) : `if crate::worktree::has_dot_git(d) { break; }`. Message inchangé. Faire `/usr/bin/grep -rn 'join(".git")' crates/armadai/src` et rapporter chaque site restant avec sa raison.
- [x] `journal::state_dir(root) -> anyhow::Result<PathBuf>` (l.66) : `git_dir_checked(root)` ; `Err(dot_git)` → erreur S3 ; la montée utilise `has_dot_git` (l.72). Appelants adaptés (`cli/journal.rs`, et tout autre appelant de `state_dir`).
- [x] Ajouté en `9207cea` (décision de Dimitri du 2026-11-30, § 6) : `fn check_git_dir(root)` (`journal.rs:51`) porte la garde S3. Elle est appelée en tête de `journal_dir` (l.98, appel l.100), donc aussi pour un `sessions.journal_dir` nommé, et dans `state_dir` (appel l.68). Elle vaut pour `journal add` comme pour `journal show`.
- Tests :
  - `worktree.rs` : `main_checkout_of_is_none_behind_a_gitdir_that_leads_nowhere` (l.240) : `.git` fichier `gitdir: <absent>/.git/worktrees/w` → `None`. Mutation : garder `git_dir_of` → rouge.
  - `compile/mod.rs` : `find_project_stops_at_a_dangling_dot_git_link` (l.469, unix) : parent avec projet, enfant avec `.git` lien cassé → `Err` « no ArmadAI project found ». Mutation : `.exists()` → rouge.
  - `tests/broken_dot_git.rs` : `link_and_unlink_stop_at_a_dangling_dot_git` (l.52, critère 3) : codes non nuls, stderr égal au message « no ArmadAI project found … », fichiers du parent (`.claude/`, manifeste, état de `grant` posé par `grant`) octet pour octet inchangés. Mutation : `.exists()` dans `find_project` → rouge.
  - `tests/journal.rs` : `journal_add_refuses_a_gitdir_that_leads_nowhere` (l.417, critère 4) : code non nul, stderr égal à `Error: ` + S3, aucun fichier nouveau sous `<checkout principal>/.armadai/state/`. Mutation : `state_dir` sans la garde → rouge.
  - Ajouté en `9207cea` : `tests/journal.rs` : `a_named_journal_dir_is_refused_too_under_a_gitdir_that_leads_nowhere` (l.438) : même checkout cassé, `sessions.journal_dir` nommé ; `journal add` et `journal show` sont refusés par S3. Mutations : sans la garde dans `journal_dir` → rouge sur `add` ; la même mutation avec `show` lancé d'abord → rouge sur `show`.
- Commit : `fix: stop at the nearest .git whatever its kind (#573)`.
- Livré : `203e568`, rejeté par `guardian` (un `sessions.journal_dir` nommé échappait à la garde S3), complété par `9207cea` (`fix(journal): refuse a named journal dir under a .git that leads nowhere (#573)`), approuvé (journal du 2026-12-01, 07:57 : le test mord sur `add` et sur `show`, mutations rejouées). Écarts au plan :
  - Décision de Dimitri du 2026-11-30 (« Refuser toujours (Recommandé) ») : la garde S3 vaut aussi pour un `sessions.journal_dir` nommé, pour `add` et `show`. D'où `check_git_dir` et le test ajouté.
  - Trois fixtures hors plan ajustées en `203e568`. Elles écrivaient un `.git` fichier `gitdir:` vers un dossier git qu'elles ne créaient pas, ce qui est désormais un `.git` qui ne mène nulle part ; elles créent maintenant ce dossier (`<checkout principal>/.git/worktrees/wt`), sans changer leurs assertions : `claude_adapter/policy_gate.rs::a_worktree_session_is_policed_via_the_main_checkout`, `tests/flow_record.rs::a_worktree_session_logs_into_the_main_checkout`, `tests/flow_status_cli.rs::a_worktree_reads_the_logs_of_its_main_checkout`.
  - Docs : `docs/wiki/link.md` (`203e568`, `9207cea`) et `docs/wiki/policy-gate.md` (`203e568`).
  - Suggestions de `guardian`, non bloquantes, laissées à la revue de branche : une ligne vide perdue dans le doc-comment de `state_dir` ; `check_git_dir` appelé deux fois sur le chemin par défaut (`journal_dir` puis `state_dir`), à commenter ou à éviter.

### T11 (adapter-specialist) — A3 : le gate

Dépend de T10. Fichiers : `crates/armadai/src/claude_adapter/policy_gate.rs`.
- [x] `find_root` (l.41, condition l.47) et `legacy_root` (l.56, condition l.62) : `has_dot_git`. `resolve_project` (l.73) : inchangé, il hérite du nouveau `main_checkout_of`.
- [x] Garde `Edit(//**/.armadai/state/grants.yaml)` : **non ajoutée** (§ 0.3 ; Dimitri, 2026-11-20 : « Ne pas l'ajouter (Recommandé) »). `docs/wiki/link.md`, section des niveaux de `grant` : une phrase dit que l'état d'un projet hors git (`.armadai/state/grants.yaml`) n'est gardé par `Edit(/.armadai/state/grants.yaml)` que si le projet est la racine de la session.
- Tests (`policy_gate.rs`) :
  - `no_opinion_under_a_dangling_dot_git` (l.827, unix) : parent avec projet en `delegation: strict`, enfant avec `.git` lien cassé ; la charge `{"tool_name":"Agent",…}` → sortie vide (aucun avis) (critère 4). Mutation : `.exists()` dans `find_root` → rouge (le gate jugerait le parent).
  - `no_opinion_behind_a_gitdir_that_leads_nowhere` (l.841) : idem avec `gitdir:` absent et pas de projet local. Mutation réelle (voir « Livré ») : retirer `.filter(|g| g.is_dir())` dans `worktree::git_dir_checked` → rouge.
  - Intégration : `tests/broken_dot_git.rs` : `the_gate_says_nothing_under_a_dangling_dot_git` (l.95 ; binaire `armadai __claude-policy-gate`, stdout vide, code 0).
  - Ajouté en `0f01fe9` : `tests/broken_dot_git.rs` : `the_gate_does_not_warn_about_a_legacy_project_above_a_dangling_dot_git` (l.141). Mutation : `.exists()` dans `legacy_root` → rouge.
- Commit : `fix(gate): give no opinion under a .git that leads nowhere (#573)`.
- Livré : `c7749d7`, approuvé par `guardian` (journal du 2026-12-01, 08:02), complété par `0f01fe9` (`test(gate): cover legacy_root stopping at a dangling .git (#573)`), approuvé, mutation rejouée (08:07). Écarts au plan :
  - La mutation prévue pour `no_opinion_behind_a_gitdir_that_leads_nowhere` (« `main_checkout_of` par l'ancien `git_dir_of` ») n'était plus possible : `git_dir_of` a été supprimé en T10. La mutation réelle retire `.filter(|g| g.is_dir())` dans `worktree::git_dir_checked`.
  - Aucun test ne mordait sur `legacy_root` (suggestion de `guardian`, retenue par `lead`) : d'où le test de `0f01fe9`.

### T12 (schema-specialist) — A3 : `armadai-core`

Dépend de T10 (même règle). Fichiers : `crates/armadai-core/src/project.rs`.
- [x] `find_project_config_from` (l.170, condition l.205) : `dir.join(".git").symlink_metadata().is_ok()` (pas de dépendance vers `armadai` : la ligne est recopiée, une ligne).
- [x] `frozen/armadai-audit` compile et ses tests passent.
- Test : `find_project_config_stops_at_a_dangling_dot_git` (l.750, unix). Mutation : `.exists()` → rouge.
- Commit : `fix(core): stop the project search at a dangling .git (#573)`.
- Livré : `36524c7`, approuvé par `guardian` (journal du 2026-12-01, 08:11 : mutation rejouée, `.git` dossier et fichier inchangés, audit gelé vert). Seul écart : la condition est à la l.205 et non 203 (deux lignes de commentaire au-dessus).

### A4 et A6 : la synchronisation d'une source git

```mermaid
sequenceDiagram
  participant S as pack sync
  participant F as GitFetcher::fetch
  participant C as clone du cache
  participant K as check_entry
  S->>F: fetch(url, clone)
  F->>C: git fetch --force -q (échec = erreur, panne)
  F->>C: git rev-parse --verify -q HEAD
  alt HEAD absent (cache cloné d'une origine vide)
    F->>C: git reset --hard -q FETCH_HEAD (sans S6, sans merge-base)
  else HEAD présent
    F->>C: git merge-base --is-ancestor HEAD FETCH_HEAD
    alt en avance rapide (code 0)
      F->>C: git reset --hard -q FETCH_HEAD
    else réécrit (code 1)
      F-->>S: avertissement S6 (source masquée)
      F->>C: git reset --hard -q FETCH_HEAD
    else autre code
      F-->>S: erreur masquée, rien réinitialisé
    end
  end
  S->>K: pour chaque entrée du lock du checkout, puis chaque copie (check_copies)
  K->>C: git rev-parse --verify --quiet --end-of-options <commit>^{commit}
  alt présent (code 0)
    K->>C: git update-ref refs/armadai/locked/<commit> <commit>
    K->>C: ensure_snapshot_in (git archive si le snapshot manque ; lock seulement)
  else absent (code 1) et snapshot absent, ou copie
    K-->>S: avertissement S4 (pack ou standards, version, commit 12), compté comme un échec
  end
```

Mis à jour le 2026-12-01 d'après le code livré (`b26e1a5`, `e6f7905`) : test de présence par `rev-parse --verify` (T13), cas du HEAD absent (T14).

### T13 (cli-specialist) — A4 : `refs/armadai/locked/<commit>` et commit perdu

Fichiers : `crates/armadai/src/cli/pack.rs` (`check_entry` ~407, `sync` ~368), `crates/armadai/src/pack/lock.rs` (une fonction), `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`. Packs installés par copie couverts (Dimitri, 2026-11-20 : « Les couvrir (Recommandé) »).
- [x] `lock.rs` : `pub fn keep_commit(clone: &Path, commit: &str) -> anyhow::Result<bool>` (l.363) : `git -C <clone> rev-parse --verify --quiet --end-of-options <commit>^{commit}` (et non `cat-file -e`, voir « Livré ») ; code 1 → `Ok(false)` ; autre code non nul → erreur ; présent → `git -C <clone> update-ref refs/armadai/locked/<commit> <commit>` (idempotent), `Ok(true)`. Garde avant tout `git` : `valid_id(commit)` et pas de préfixe `sha256-`. Jamais d'autre référence touchée.
- [x] `check_entry` (`cli/pack.rs:677`, appel l.702) : pour une entrée à commit (pas d'archive), appeler `keep_commit` avant `ensure_snapshot_in`. `Ok(false)` et snapshot absent → ligne S4 (`lost_commit_warning`, l.627), compte 1, pas d'appel à `git archive` ; `Ok(false)` et snapshot présent → rien (le snapshot suffit à `link`).
- [x] Vérifier par le test que `complete_clone` (`fetch --force --prune --prune-tags`) ne supprime pas `refs/armadai/locked/*` (refspec par défaut d'un clone) ; sinon s'arrêter et rapporter.
- [x] Copie (`check_copies`, `cli/pack.rs:637`, appel de `keep_commit` l.656) : dans `sync`, pour chaque `InstalledPack` de `Manifest.packs` (`linker/manifest.rs:191-210`) dont `id` est un commit (pas `sha256:`) et dont la source (retrouvée par `source::real_url_in`, comme une entrée du lock) a été synchronisée, appeler `keep_commit` sur le clone `registry/starters/<cache_key>`. Commit absent : ligne S4 avec la `version` de l'enregistrement (aucun snapshot à reconstruire, la copie est dans le projet). `pack sync` n'écrit jamais le manifeste. Un même commit au lock et en copie : une seule référence (`update-ref` idempotent), une seule ligne S4.
- Tests (`pack_cmd.rs`, dépôt `Env` local) :
  - `sync_keeps_a_ref_to_each_locked_commit_and_survives_a_gc` (critère 5) : `pack add`, `pack sync`, `git tag -d` à l'origine, `pack sync`, `git -C <clone> gc --prune=now`, suppression du snapshot, `pack sync` sort 0 ; `git -C <clone> for-each-ref --format=%(refname) refs/armadai/locked` égale `refs/armadai/locked/<commit>` ; `link` réussit. Mutation : ne pas appeler `update-ref` → rouge.
  - `sync_names_a_locked_commit_already_lost` (critère 13) : lock dont le commit n'est pas dans le clone, snapshot absent → stderr contient la ligne S4 entière, ne contient pas `not a valid object name`. Mutation : laisser `ensure_snapshot_in` lancer `git archive` → rouge.
  - `sync_keeps_a_ref_to_the_commit_of_a_copied_pack` : pack installé par copie (aucune entrée au lock pour lui), tag supprimé à l'origine, `pack sync`, `gc --prune=now` : `for-each-ref --format=%(refname) refs/armadai/locked` égale `refs/armadai/locked/<commit de la copie>`, et `git -C <clone> cat-file -e <commit>` réussit. Mutation : ne pas parcourir `Manifest.packs` → rouge.
  - `sync_names_a_copied_pack_whose_commit_is_lost` : `InstalledPack.id` absent du clone → la ligne S4 entière, une seule fois. Mutation : sauter la ligne pour une copie → rouge.
  - `sync_signals_a_gone_tag` reste vert (texte M3b inchangé).
  - Ajouté en `d77f497` : `sync_says_once_a_commit_both_locked_and_copied` (l.4141, sous `LC_ALL=C`) : un même commit perdu, au lock et en copie, donne une seule ligne S4. Mutation : retirer le dédoublonnage (`cli/pack.rs:663`) → rouge.
- Commit : `fix(pack): keep a ref to every locked or copied commit in the cache (#540)`.
- Livré : `b26e1a5`, rejeté par `guardian` (le dédoublonnage de `cli/pack.rs:663` n'était gardé par aucun test ; comportement correct), complété par `d77f497` (`test(pack): say once a commit both locked and copied is lost (#540)`), approuvé (journal du 2026-12-01, 08:19 et 08:23). Écarts au plan, acceptés par `guardian` :
  - `keep_commit` teste la présence par `rev-parse --verify --quiet --end-of-options <commit>^{commit}` et non `cat-file -e` : `cat-file -e` sort en 128 sur un commit absent (mesuré avec git 2.56.1, rapport du constructeur), qu'on ne distingue pas d'une vraie erreur ; `rev-parse --verify --quiet` sort en 1. Le diagramme A4/A6 suit.
  - Déroulé réel de `sync_keeps_a_ref_to_each_locked_commit_and_survives_a_gc` (`pack_cmd.rs:4074`) : `pack add demo@^1.0` puis `pack sync`, la référence `refs/armadai/locked/<c2>` existe ; `git tag -d demo-v1.1.0` à l'origine ; `gc_clone(c1)` (l.4041) dans le clone du cache : `reset --hard c1`, `update-ref -d` de toutes les références sauf `refs/armadai/*` et la cible de HEAD, `reflog expire --expire=now --all`, `gc --prune=now` ; `cat-file -e c2` réussit ; snapshot supprimé ; `pack sync` réussit, sans ligne S4, la référence est toujours là et le snapshot est reconstruit ; `link` réussit. Raison de ce déroulé : sans T14, l'origine ne pouvait pas perdre le commit (un historique réécrit cassait `pack sync`), donc le test retire lui-même toute autre attache du commit dans le clone. Il prouve le critère 5.
  - Une copie dont le commit est perdu compte comme un échec de la synchronisation, comme une entrée du lock (spec A4 : « compté comme un échec de la synchronisation »).
  - `{what}` de S4 vaut `pack` ou `standards` pour une entrée du lock (`cli/pack.rs:619-620`), toujours `pack` pour une copie (l.664). Le § 5 est corrigé en conséquence.
  - `sync_names_a_locked_commit_already_lost` (l.4101) tourne sous `LC_ALL=C` : il exige l'absence de `not a valid object name`, texte anglais de git.
  - Autres emplacements : `sync_keeps_a_ref_to_the_commit_of_a_copied_pack` l.4116, `sync_names_a_copied_pack_whose_commit_is_lost` l.4129 ; aides de test `clone_dir`, `locked_refs`, `gc_clone`, `installed_by_copy`, `lost_line`. Doc : `starter-packs.md`.

### T14 (cli-specialist) — A6 : historique réécrit à l'origine

Dépend de T2 (masque du fragment, déjà sur la branche). Fichiers : `crates/armadai/src/starters_registry/mod.rs` (`GitFetcher::fetch` l.52-73), `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`.
- [x] Clone existant (`GitFetcher::fetch`, `starters_registry/mod.rs:53-111`) : `fetch --force -q` (erreur → erreur masquée, comme aujourd'hui) ; puis, **si HEAD existe** (`rev-parse --verify -q HEAD`), `merge-base --is-ancestor HEAD FETCH_HEAD` : 0 → `reset --hard -q FETCH_HEAD` ; 1 → ligne S6 (`redact_url(url)`) puis `reset --hard -q FETCH_HEAD` ; autre code → erreur. **HEAD absent** (cache cloné d'une origine vide) : `reset --hard -q FETCH_HEAD`, sans S6 ni `merge-base` (ajouté en `e6f7905`). Le cache ne garde rien à soi : `reset --hard` est sans perte.
- [x] Clone neuf : `dest` par `path_arg` au lieu de `to_str().unwrap_or(".")`.
- [x] Vérifier sur un clone `--depth 1` (chemin des starters, jamais approfondi) qu'une avance rapide ordinaire ne donne pas S6 (le test ci-dessous le couvre).
- Tests :
  - `pack_cmd.rs` : `sync_recovers_from_a_rewritten_history` (l.4155, critère 7) : source locale synchronisée, `commit --amend` et branche forcée à l'origine ; `pack sync` sort 0, stderr a la ligne S6 exacte, `git -C <clone> rev-parse HEAD` égale le HEAD de l'origine ; un second `pack sync` n'a pas S6. Mutation : garder `pull --ff-only` → rouge.
  - `starters_registry/mod.rs` : `a_fast_forward_is_silent_even_shallow` (l.1122) : clone `--depth 1`, un commit de plus à l'origine, `fetch` → pas de S6, HEAD à jour. Mutation : toujours afficher S6 → rouge.
  - `a_failed_pull_masks_the_url_query` (l.1027) : adapté au `fetch`, toujours vert ; une panne (origine supprimée) reste une erreur, et le message cite ` fetch --force`. Mutation : traiter tout échec comme réécriture → rouge.
  - Ajouté en `e6f7905` : `a_cache_cloned_empty_follows_its_origin` (l.1069) : cache cloné d'une origine vide, puis un commit à l'origine ; `fetch` (dans un processus enfant) réussit, sans S6, et le HEAD du cache égale celui de l'origine. Mutation : lancer `merge-base` même sans HEAD → rouge (code 128 → erreur), vue par le constructeur et rejouée par `guardian` sur `e6f7905` (`mod.rs:1083`).
  - Ajouté en `e6f7905` : `a_fetch_without_a_branch_is_an_error_not_a_rewrite` (l.1092) : le cache récupère par `+refs/heads/*:refs/remotes/origin/*`, la branche de l'origine est supprimée (HEAD détaché) ; `fetch` échoue, sans S6 (`merge-base` sort avec un autre code que 0 ou 1). Mutation : traiter le code 128 comme une réécriture → rouge, vue par le constructeur et rejouée par `guardian` sur `e6f7905` (`mod.rs:1118`).
  - Les mutations de ces deux tests sont celles que `guardian` a demandées sur `9b533e9`. La ré-revue de `e6f7905` a ajouté une mutation (un cache avec HEAD traité comme vide) : `sync_recovers_from_a_rewritten_history` rougit, donc le cas « HEAD absent » ne masque pas une vraie réécriture.
- Commit : `fix(pack): reset a source cache whose history was rewritten (#542)`.
- Livré : `9b533e9`, rejeté par `guardian` (journal du 2026-12-01, 08:27), complété par `e6f7905` (`fix(pack): let a cache cloned empty follow its origin (#542)`), approuvé par `guardian` (journal du 2026-12-01, 08:36 : mutations M1 à M4 rouges, barrière verte, 2289 tests). La revue de branche a ensuite trouvé que le masquage de S6 n'était vu par aucun test : complétée par C6. Écarts au plan :
  - Régression trouvée par `guardian` sur `9b533e9` : un cache cloné d'une origine vide n'a pas de HEAD, `merge-base` y sort en 128 et le cache ne se réparait plus. Correction : sans HEAD, `reset --hard` sans S6 ni `merge-base`. « Autre code → erreur » ne vaut donc que lorsque HEAD existe.
  - Le cas « autre code de `merge-base` » n'était gardé par aucun test : d'où `a_fetch_without_a_branch_is_an_error_not_a_rewrite`.
  - `a_failed_pull_masks_the_url_query` vérifie aussi ` fetch --force` dans le message : la mutation « ignorer l'échec du fetch » ne mordait pas avant cette assertion (rapport du constructeur, rejoué par `guardian` sur `e6f7905` : rouge à `mod.rs:1032`). ` fetch --force` vient de l'argv, pas de la sortie de git : indépendant de la langue.
  - Les tests de la sortie d'erreur passent par un processus enfant (`fast_forward_child` l.1151, `fetch_in_child` l.1055) : `eprintln!` n'est pas capturable dans le processus du test.
  - Aides ajoutées : `git_in`, `fast_forward_child`, `fetch_in_child`. Doc : `starter-packs.md` (`9b533e9`).

### Corrections après la revue de branche de la PR 2 (2026-12-01)

Le reviewer a rejeté la revue de la branche `fix/v1a-robustness` sur `e80c68a`, avec retour au plan : rejets 1 à 4, plus trois suggestions que `lead` a retenues comme corrections mineures. Les numéros de ligne ci-dessous sont ceux du worktree relu le 2026-12-01 (**lu**) ; là où ils diffèrent de ceux du rejet, l'écart est dit.

**Tâches à refaire** :
- T14, complétée par C6 (test du masquage de S6).
- T13, complétée par C7 (test du masquage de S4) ; sa doc, par C9.
- T10, par C9 (deux commentaires de `journal.rs`).
- Le CHANGELOG de la PR 2, par C8 (T10 à T14 n'y avaient rien écrit).

T11 et T12 ne changent pas. Le diagramme A3 (nœud G) est corrigé dans ce plan même, sans changement de code (C9, partie plan, déjà faite). Ordre : C6, C7, C8, C9, un seul constructeur à la fois dans le worktree ; C8 après C6 et C7 parce qu'il cite S4 et S6 tels que les tests les fixent. Tout est du domaine `cli-specialist` (T13, T14, T10 et C5 l'étaient). Puis nouvelle revue de la branche.

#### C6 (cli-specialist) — rejet 1 : aucun test ne voit le masquage de S6

Complète T14. Fichier : `crates/armadai/src/starters_registry/mod.rs` (tests seulement).

**Lu** : la ligne S6 est aux l.84-87 (`eprintln!("  warn: the history of {} was rewritten at the source; …", redact_url(url))`), et non 94-97 comme le dit le rejet. `GitFetcher::fetch` ne passe `url` qu'aux messages : `git -C <dest> fetch --force -q` (l.56) prend le remote `origin` du clone. Les tests de S6 existants (`sync_recovers_from_a_rewritten_history`, `pack_cmd.rs`) emploient une source sans secret : la mutation `redact_url(url)` → `url` reste verte.

- [x] Nouveau test `a_rewritten_history_warning_masks_the_source`, dans le module de tests de `mod.rs` (à côté de `a_cache_cloned_empty_follows_its_origin`, mêmes aides `git_in`, `write`, `fetch_in_child`) :
  - origine locale `origin` (`git init -q`, un commit `a`) ; `url_clair = format!("file://{}", origin.display())` ; `GitFetcher.fetch(&url_clair, &dest)` clone le cache, dont `origin` est donc `url_clair` ;
  - réécriture à l'origine : `commit --amend -qm a2` (contenu changé avant, pour un autre arbre) ;
  - `fetch_in_child(SECRET_S6, &dest)` avec `const SECRET_S6: &str = "https://u:TOKUSER61@h.invalid/x?sig=SIGSECRET62#FRAGSECRET63";` : trois secrets distincts deux à deux, aucun n'est sous-chaîne d'un autre ;
  - le processus enfant sort en 0 ; une ligne de stderr égale exactement `  warn: the history of https://***@h.invalid/x?*** was rewritten at the source; its cache was reset to it` (`err.lines().any(|l| l == attendu)`, et le compte de ces lignes vaut 1) ; stderr ne contient ni `TOKUSER61`, ni `SIGSECRET62`, ni `FRAGSECRET63` ; HEAD du cache égale HEAD de l'origine (le `fetch` est bien passé par `origin`, pas par l'URL à secret, qui n'existe pas).
  - La forme masquée attendue vient de T2 : la requête masquée avale le fragment (`https://h/p?a=1#t` → `https://h/p?***`), l'identifiant devient `***@`. Le constructeur la vérifie sur `redact_url` avant d'écrire l'égalité ; si elle diffère, il le rapporte au lieu d'adapter l'attendu à ce que rend le code.
- Mutations :
  - `redact_url(url)` → `url` (l.86) → rouge (égalité de ligne, et les trois secrets présents) ;
  - retirer l'`eprintln!` de la branche `Some(1)` → rouge (aucune ligne) : le test voit le cas où le signal doit apparaître, pas seulement l'absence du secret.
  Le constructeur rapporte, pour chaque mutation, le test qui rougit et la sortie vue ; restauration par `touch`.
- Commit : `test(pack): check that the rewritten-history warning masks its source (#542)`.
- Livré : `547430e`. Forme masquée `https://***@h.invalid/x?***` confirmée par le test. Mutations `redact_url(url)` → `url` et `eprintln!` retiré : rouges, vues par le constructeur et rejouées par `guardian` à `df79219`.

#### C7 (cli-specialist) — rejet 2 : aucun test ne voit le masquage de S4

Complète T13. Fichier : `crates/armadai/src/cli/pack.rs` (tests seulement).

**Lu** : `lost_commit_warning` est aux l.626-633 (`source::recorded(url)` l.631), et non 151-157 comme le dit le rejet. `source::recorded` ne masque qu'une source qui porte un secret (`carries_secret`, `pack/source.rs:15`) : les tests S4 existants (`pack_cmd.rs`, sources `file://` sans secret) ne distinguent pas `recorded(url)` de `url`.

- [x] Nouveau test unitaire `lost_commit_warning_masks_the_source`, dans le module de tests de `cli/pack.rs` :
  ```rust
  assert_eq!(
      lost_commit_warning(
          "standards",
          "rules",
          "1.2.0",
          "0123456789abcdef0123456789abcdef01234567",
          "https://u:TOKUSER71@h.invalid/x?sig=SIGSECRET72#FRAGSECRET73",
      ),
      "  warn: standards rules 1.2.0: commit 0123456789ab is no longer in the cache of https://***@h.invalid/x?*** and its snapshot is gone; run armadai pack update to lock a version the source still has"
  );
  ```
  Valeurs distinctes deux à deux (`standards` et non `pack`, pour qu'une permutation de `what` et `pack` rougisse). Même réserve qu'en C6 sur la forme masquée : vérifiée sur `redact_url`, écart rapporté.
- Mutations : `source::recorded(url)` → `url` (l.631) → rouge ; `status::id12(commit)` → `commit` → rouge ; `{what} {pack}` permutés → rouge.
- Commit : `test(pack): check that the lost-commit warning masks its source (#540)`.
- Livré : `5ad5961`. Mutations `source::recorded(url)` → `url`, `id12` retiré, `{what} {pack}` permutés : rouges, vues par le constructeur et rejouées par `guardian` à `df79219`.

#### C8 (cli-specialist) — rejet 3 : le CHANGELOG n'annonce pas la PR 2

Après C6 et C7. Fichier : `CHANGELOG.md`, section `## Unreleased`.

Spec § 6 : A3 (et A5, déjà annoncé par la PR 1) « à annoncer dans les notes de version » ; A4 : « les références s'accumulent ». **Lu** : `## Unreleased` a `### Security` (la PR 1, C5) puis `### Changed` ; les versions publiées rangent `### Added`, `### Changed`, `### Fixed`, puis `### Known limits` (rc.15) ; rc.14 range sous `### Fixed` la première moitié de #572 (« A `.git` that leads nowhere … is refused instead of falling back to a parent checkout »).

**Choix des rubriques.**

| Option | Coût | Ce qu'on gagne |
|---|---|---|
| A. `### Fixed` pour #573, #540, #542, et une ligne `### Known limits` pour l'accumulation des références | deux rubriques nouvelles | même forme que rc.14 (le défaut voisin de #572 était sous `### Fixed`) et rc.15 (une limite connue a sa rubrique) ; la limite ne se perd pas au milieu d'une entrée |
| B. Tout sous `### Security`, comme la PR 1 | aucune rubrique nouvelle | mais #573, #540 et #542 sont des défauts de robustesse, pas de sécurité : la rubrique mentirait |
| C. `### Fixed` seul, limite dans l'entrée de #540 | une rubrique | forme de la PR 1 (C5 a mis la limite de `grant` dans son entrée) ; la limite est moins visible |

**Décidé : A** (forme des versions publiées, rc.14 et rc.15 ; aucune règle ne fixe autre chose). `### Fixed` après `### Changed`, `### Known limits` en dernier. Le texte ci-dessous est un point de départ, en anglais ; le constructeur l'ajuste à ce que le code fait vraiment (code de sortie, messages tels que les tests les fixent), et rapporte chaque écart.

- [x] `### Fixed` :
  - `` A project is no longer found above a `.git` that leads nowhere (a broken link, or a `gitdir:` to a missing folder): from a folder under such a `.git` with no `.armadai` of its own, every project command stops with `no ArmadAI project found` instead of acting on the project of a parent folder, and the delegation gate gives no opinion there. A project under a `.git` being repaired is therefore not found from such a subfolder until the `.git` is repaired (`git worktree repair`) (#573). ``
  - `` `journal add` and `journal show` refuse a checkout whose `.git` leads nowhere, even when `sessions.journal_dir` names the folder (`journal refused: <path>/.git does not lead to a git directory, where this checkout keeps its journal; repair it (git worktree repair) and run the command again`), and write nothing in the main checkout (#573). ``
  - `` `pack sync` keeps a reference, `refs/armadai/locked/<commit>`, to the commit of each entry of the lock of the checkout and of each pack installed by copy, in the clone of the pack cache: a tag deleted at the source no longer lets a `git gc` take that commit away (#540). ``
  - `` When such a commit is already gone (taken by a `git gc` before this version), for a lock entry whose snapshot is missing or for a pack installed by copy, `pack sync` names it (`warn: pack <name> <version>: commit <12 characters> is no longer in the cache of <source> and its snapshot is gone; run armadai pack update to lock a version the source still has`) instead of printing git's error, and exits non-zero. A lost commit stays lost (#540). ``
  - `` A git source whose history was rewritten at the origin (amend, forced branch) is followed: `pack sync` resets its cache to the origin and warns once (`warn: the history of <source> was rewritten at the source; its cache was reset to it`), the source masked, instead of failing at every run. A network failure is still an error (#542). ``
- [x] `### Known limits` :
  - `` The `refs/armadai/locked/<commit>` references pile up in the clone of the pack cache, one per locked commit, and nothing deletes them (#540). ``
- [x] Vérifications du constructeur, rapportées : le code de sortie de `pack sync` sur S4 (1, `sync_names_a_locked_commit_already_lost`) ; l'absence de S6 au second `pack sync` (`sync_recovers_from_a_rewritten_history`) ; que la mention du gate tient (`the_gate_says_nothing_under_a_dangling_dot_git`, sortie vide). Rien de privé, aucun chemin de machine.
- Commit : `docs(changelog): announce the v1-a robustness fixes`.
- Livré : `5109758`. Écart : l'entrée S4 écrit `<pack or standards>` (mot réel de `{what}`, § 5). Entrées relues contre le code par `guardian` à `df79219`.

#### C9 (cli-specialist) — suggestions : commentaires de `journal.rs`, doc de S4

Fichiers : `crates/armadai/src/journal.rs`, `docs/wiki/starter-packs.md`. (Partie plan, déjà faite par l'architecte : le nœud G du diagramme A3, voir sous le diagramme.)
- [x] `journal.rs`, doc-comment de `state_dir` (l.62-65) : une ligne `///` vide entre la phrase de la l.64 et « A `.git` that leads nowhere is refused (`check_git_dir`). » (l.65), pour qu'elle forme son propre paragraphe.
- [x] `journal.rs`, sur le chemin par défaut `check_git_dir` est appelé deux fois (`journal_dir`, l.100, puis `state_dir`, l.68) : un commentaire d'une ligne au second appel, qui dit pourquoi on le garde (`state_dir` est public et peut être appelé seul ; le double appel ne coûte qu'une lecture de `.git`). Pas de changement de code : retirer l'un des deux appels ouvrirait l'un des deux chemins, et les tests de T10 ne le verraient qu'en partie.
- [x] `docs/wiki/starter-packs.md`, paragraphe « The cache. » (l.101-114, **lu**) : la l.109 dit « When a commit is already gone from the clone and its snapshot too », ce qui ne couvre pas une copie (la l.107-108 ne la nomme que pour la référence). Ajouter qu'un pack installé par copie n'a pas de snapshot : dès que son commit manque au clone, il reçoit la même ligne (mot `pack`, version de l'enregistrement du manifeste), et `pack sync` sort aussi non nul.
- Test : aucun (commentaires et doc). `cargo fmt --all -- --check` et `cargo clippy --all-targets -- -D warnings` suffisent pour `journal.rs` ; le constructeur les lance et lit leur code retour.
- Commit : `docs: say S4 covers copied packs and comment the journal git dir check`.
- Livré : `df79219`, sans changement de comportement. Barrière complète verte à `df79219` (2291 tests), mesurée par `guardian`.

## 4. Essai réel (préparé par `validator`)

`armadai link` d'un projet réel à variables (A9), `armadai grant <niveau> --until HH:MM` (A2), `flow status`, `journal show` (heures). `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés.

## 5. Textes validés par Dimitri (2026-11-20 : « Validés »)

`{…}` est remplacé à l'exécution ; toute source affichée est masquée (`redact_url`).

- **S3** (A3, `journal add` / `journal show`, erreur, préfixe `Error: `) :
  `journal refused: {chemin}/.git does not lead to a git directory, where this checkout keeps its journal; repair it (git worktree repair) and run the command again`
- **S4** (A4, `pack sync`, avertissement) :
  `  warn: {what} {pack} {version}: commit {commit 12 car.} is no longer in the cache of {source} and its snapshot is gone; run armadai pack update to lock a version the source still has`
  (`{what}` : le mot déjà employé par les avertissements voisins, `pack` ou `standards` ; toujours `pack` pour un pack installé par copie. Corrigé le 2026-12-01 d'après le code de T13 : la version validée disait `standards pack`, mot que le code n'emploie pas.)
- **S5** (A5, `link`, erreur, préfixe `Error: `) :
  `{chemin du lien} points outside {dossier .armadai résolu}; link copies no file from outside .armadai: replace the link by the file, or point it inside .armadai`
- **S6** (A6, synchronisation d'une source git, avertissement) :
  `  warn: the history of {source} was rewritten at the source; its cache was reset to it`
- **S7a** (A7, `skills sync` / `skills add`, erreur) :
  `Invalid source '{source}'. A source cannot start with '-'.`
- **S7b** (A7) :
  `Invalid source '{source}'. Owner and repo take only letters, digits, '.', '_' and '-', cannot start with '-' and cannot be '.' or '..'.`
  (Le message existant `Invalid source '{source}'. Use owner/repo or a GitHub URL.` garde son texte, source masquée ; l'avertissement de `sync_all` garde sa forme `  warn: failed to sync {source}: {erreur}`, masquée.)
- **S8a** (A8, `pack sync`, information) :
  `  .armadai/pack.lock: the secret in the source {source} is now masked`
- **S8b** (A8, `pack sync` sous un pin, avertissement, compté comme un échec) :
  `  warn: .armadai/pack.lock shows a secret of {source} in clear and this checkout pins its pack, so pack sync does not rewrite it: run armadai pack unpin, armadai pack sync, then armadai pack pin`
- **S8c** (A8, `pack sync`, information ; décision (c), Dimitri, 2026-11-27, texte « Validés ») :
  `  .armadai/project.yaml: the secret in the source {source} is now masked`
- **S8d** (A8, `pack sync` sous un pin, avertissement, compté comme un échec ; même décision, « Validés », 2026-11-27) :
  `  warn: .armadai/project.yaml shows a secret of {source} in clear and this checkout pins its pack, so pack sync does not rewrite it: run armadai pack unpin, armadai pack sync, then armadai pack pin`
- **S8e** (A8, C2, `pack sync`, avertissement ; une ligne par fichier et par source ; non compté comme un échec ; validé par Dimitri le 2026-11-30 : « Validés », et « Non (Recommandé) » pour le compte des échecs) :
  `  warn: {file} shows a secret of {source} in clear that your registries.yaml does not give back, so pack sync leaves it as it is (masking it would lose it): add this source with its credentials, once, to your registries.yaml, then run armadai pack sync again`
  (`{file}` : `.armadai/pack.lock` ou `.armadai/project.yaml`. « once » couvre aussi le cas où plusieurs entrées ne diffèrent que par leurs identifiants.)
- **S8f** (A8, C2, `pack sync`, avertissement ; `project.yaml` seulement ; non compté comme un échec ; validé par Dimitri le 2026-11-30 : « Validés », et « Non (Recommandé) » pour le compte des échecs) :
  `  warn: .armadai/project.yaml shows a secret of {source} in clear in a form pack sync does not rewrite (an anchor, an alias or a value on another line than its key): replace that value by '{source}' yourself`
- **S7c** (A7, C3, `skills add` seulement, erreur, préfixe `Error: ` ; texte de Dimitri, 2026-11-30 : « Rappeler les 3 formes (Recommandé) ») :
  `Invalid source '{source}'. Use owner/repo, owner/repo/skill-name or a GitHub URL.`
- **S9** (A9, ligne de rapport de `link`, texte et `--json`) :
  `{cible}: file {chemin sous .armadai}: approximated ({{var.x}}, {{var.y}} left as is: only the native key of project.yaml, agents, templates, commands and SKILL.md are rendered; write \{{ for a literal)`
  Exemple : `claude: file skills/s/scripts/run.sh: approximated ({{var.x}} left as is: only the native key of project.yaml, agents, templates, commands and SKILL.md are rendered; write \{{ for a literal)`
- **S10** (A2, `grant --for`, erreur, préfixe `Error: ` ; validé par Dimitri le 2026-11-30 : « Validé ») :
  `the end of grant {level} is out of range`
  (remplace un plantage de chrono pour une durée énorme, par exemple `--for 99999999h`.)
- Garde `Edit` d'A3 : aucune ligne nouvelle (règle non ajoutée) ; la ligne « grant state guard » de `compile/claude.rs:179-186` est inchangée.

## 6. Décisions de Dimitri sur ce plan (2026-11-20)

- `jiff` : « 1.0.1 (Recommandé) », fonctionnalités `std`, `tz-system`, `tzdb-zoneinfo`, sans `serde`, liste des paquets mesurée du § 0.3 validée. Contrainte `version = "1.0.1"` (caret), choix de l'architecte (§ 0.3).
- Garde `Edit(//**/.armadai/state/grants.yaml)` : « Ne pas l'ajouter (Recommandé) » (T11).
- Packs installés par copie : « Les couvrir (Recommandé) » (T13).
- Textes S3 à S9 : « Validés » (§ 5).
- PR 2 : « Empilée sur la PR 1 (Recommandé) » (§ 1).

Décisions prises pendant les tâches :
- 2026-11-20, variables non rendues d'une frontmatter ou de `project.yaml` : « Issue à part (Recommandé) » (issue #583, T5).
- 2026-11-27, projet d'avant le correctif (jeton en clair dans `project.yaml` et le lock) : « (c) », `link` compare les formes masquées et `pack sync` masque aussi `project.yaml` (T3) ; textes S8c et S8d : « Validés ».
- 2026-11-30, `jiff` verrouillé en 1.0.3 (`jiff-core` 1.0.2, `jiff-static` 1.0.3) au lieu de 1.0.1 mesuré au plan : « Garder 1.0.3 (Recommandé) » ; contrainte inchangée, caret `1.0.1` (§ 0.3, T8).
- 2026-11-30, texte `the end of grant {level} is out of range` : « Validé » (S10, § 5 ; T9).
- 2026-11-30, fuseau horaire sous Windows : « Mesurer puis corriger (Recommandé) » ; sonde sur un runner Windows de la CI, `tzdb-bundle-platform` pour Windows seulement si UTC est confirmé, `jiff-tzdb-platform` et `jiff-tzdb` acceptés au lock dans ce cas (T9w).
- 2026-11-30, revue de branche de la PR 1 rejetée sur `f0cb6d8` : `pack sync` détruisait la seule copie d'une source à secret absente de `registries.yaml` → « Masquer si retrouvable (Recommandé) » (C2, T3) ; message de `skills add` → « Rappeler les 3 formes (Recommandé) » (S7c, C3).
- 2026-11-30, textes S8e et S8f : « Validés » (§ 5).
- 2026-11-30, S8e et S8f ne comptent pas comme un échec de `pack sync` : « Non (Recommandé) ». `pack sync` sort en 0 comme en rc.15 ; S8b et S8d restent comptés comme un échec (C2).
- 2026-11-30, un `sessions.journal_dir` nommé sous un `.git` qui ne mène nulle part : « Refuser toujours (Recommandé) ». La garde S3 vaut aussi pour lui, pour `journal add` et `journal show` (`check_git_dir`, T10, `9207cea`).

Choix de l'architecte, sans question à Dimitri :
- 2026-12-01, rubriques du CHANGELOG de la PR 2 : `### Fixed` et `### Known limits`, forme de rc.14 et rc.15 (C8, option A).

Aucune question n'est ouverte.
