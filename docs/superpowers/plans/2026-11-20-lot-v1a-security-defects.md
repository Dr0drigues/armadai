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
  subgraph PR2["PR 2 : fix/v1a-robustness (part de PR 1)"]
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

**Projet d'avant le correctif** (jeton en clair dans `project.yaml` **et** dans le lock). Le rejet de `guardian` sur `6bdb1ed` a montré qu'après un `pack sync` qui masque le lock, `link` échouait (« lock is for …#*** but project.yaml references …#TOKENFRAG », `effective.rs:296`). Décidé (Dimitri, 2026-11-27 : « (c) ») :
- `link` compare la source de `project.yaml` et celle du lock sous leur forme masquée (`source::recorded`), sans rien écrire ;
- `pack sync` masque aussi la valeur entière de `source:` dans `project.yaml` (sous `pack:` et `standards:`), par `mask_source_values(text: &str, sources: &[String]) -> (String, Vec<String>)` (`cli/pack.rs`, appelée par `mask_project_secrets`), ligne S8c par source masquée ; sous un pin, il ne réécrit pas `project.yaml` non plus, ligne S8d, comptée comme un échec comme S8b.
- `mask_source_values` ne remplace que des valeurs `source:` entières (`f62d2d1`). Raison : la première version (`5b21188`, `text.replace` sur toutes les occurrences, la plus courte d'abord) corrompait `project.yaml` et laissait une fin de jeton (`#***XX`) quand une source en préfixait une autre (rejet de `guardian` sur `5b21188`).
- Limites annoncées (doc `starter-packs.md`) : une valeur `source:` derrière un commentaire, une ancre ou un alias YAML, ou écrite sur plusieurs lignes, n'est pas réécrite.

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
- Message d'une source à un seul segment : `cmd_add` passe par `check_source`, donc « Invalid source '{source}'. Use owner/repo or a GitHub URL. » (source masquée) remplace l'ancien « Invalid source format. Use owner/repo or owner/repo/skill-name » de `skills add`, qui ne rappelle donc plus la forme `owner/repo/skill-name`. **Point à revoir à la relecture de la branche.**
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
  - Un état écrit par rc.15 dont l'échéance est absurde (an `+13434`, écrit par `--for 99999999h`) n'est plus relu : `grants.yaml does not read`, et le hook ne donne aucun avis (jamais d'`allow` sur un état illisible). Constat de `guardian` sur `d1dedc0` ; pas de correctif : l'utilisateur relance `armadai grant` ou `armadai revoke`.
  - `tests/journal.rs` (par `TimeZone::get("Europe/Paris")`) et `the_local_zone_is_read_under_tz_europe_paris` dépendent de `/usr/share/zoneinfo` de la machine de test ; les tests de `grant.rs` non (règle POSIX).
  - Windows : `tzdb-zoneinfo` ne lit aucun dossier hors Unix ; un binaire Windows montrait ses heures en UTC (`Etc/Unknown`). Confirmé par la sonde de T9w, corrigé en `d2baf3e`. Limite qui reste : la CI du dépôt ne tourne pas sous Windows, donc rien n'empêche une régression future (par exemple la suppression de la section `cfg(windows)` de `crates/armadai/Cargo.toml`).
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

## 3. PR 2 : tâches (branche `fix/v1a-robustness`, partie de la tête de PR 1)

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
  F --> G["git_dir_checked(d) pour l'état local : Err(.git) = refus (journal, pin, grant), gate : aucun avis"]
```

Aujourd'hui `find_project`, `find_root`, `legacy_root`, `journal::state_dir` et `find_project_config_from` testent `.git` avec `exists()`, faux pour un lien cassé : ils montent au-dessus. Après : la présence de l'entrée `.git` (n'importe quel type) arrête la montée, et tout ce qui a besoin du dossier git passe par `git_dir_checked`. `git_dir_of` disparaît.

### T10 (cli-specialist) — A3 : `worktree`, `find_project`, journal

Fichiers : `crates/armadai/src/worktree.rs`, `crates/armadai/src/compile/mod.rs` (`find_project` seulement), `crates/armadai/src/journal.rs`, `crates/armadai/src/cli/journal.rs`, `crates/armadai/tests/journal.rs`, test nouveau `crates/armadai/tests/broken_dot_git.rs`, `docs/wiki/policy-gate.md`, `docs/wiki/link.md`.
- [ ] `worktree.rs` : `pub(crate) fn has_dot_git(d: &Path) -> bool { d.join(".git").symlink_metadata().is_ok() }` ; `main_checkout_of(dir) -> Option<PathBuf>` passe par `git_dir_checked(dir).ok().flatten()` ; `git_dir_of` supprimé.
- [ ] `find_project` (`compile/mod.rs:404`) : `if has_dot_git(d) { break; }`. Message inchangé. Faire `/usr/bin/grep -rn 'join(".git")' crates/armadai/src` et rapporter chaque site restant avec sa raison.
- [ ] `journal::state_dir(root) -> anyhow::Result<PathBuf>` : `git_dir_checked(root)` ; `Err(dot_git)` → erreur S3 ; la montée de la l.57 utilise `has_dot_git`. Appelants adaptés (`cli/journal.rs`, et tout autre appelant de `state_dir`).
- Tests :
  - `worktree.rs` : `main_checkout_of_is_none_behind_a_gitdir_that_leads_nowhere` : `.git` fichier `gitdir: <absent>/.git/worktrees/w` → `None`. Mutation : garder `git_dir_of` → rouge.
  - `compile/mod.rs` : `find_project_stops_at_a_dangling_dot_git_link` (unix) : parent avec projet, enfant avec `.git` lien cassé → `Err` « no ArmadAI project found ». Mutation : `.exists()` → rouge.
  - `tests/broken_dot_git.rs` : `link_and_unlink_stop_at_a_dangling_dot_git` (critère 3) : codes non nuls, stderr égal au message « no ArmadAI project found … », fichiers du parent (`.claude/`, manifeste, état de `grant` posé par `grant`) octet pour octet inchangés. Mutation : `.exists()` dans `find_project` → rouge.
  - `tests/journal.rs` : `journal_add_refuses_a_gitdir_that_leads_nowhere` (critère 4) : code non nul, stderr égal à `Error: ` + S3, aucun fichier nouveau sous `<checkout principal>/.armadai/state/`. Mutation : `state_dir` sans la garde → rouge.
- Commit : `fix: stop at the nearest .git whatever its kind (#573)`.

### T11 (adapter-specialist) — A3 : le gate

Dépend de T10. Fichiers : `crates/armadai/src/claude_adapter/policy_gate.rs`.
- [ ] `find_root` (l.47) et `legacy_root` (l.62) : `has_dot_git`. `resolve_project` (l.72) : inchangé, il hérite du nouveau `main_checkout_of`.
- [ ] Garde `Edit(//**/.armadai/state/grants.yaml)` : **non ajoutée** (§ 0.3 ; Dimitri, 2026-11-20 : « Ne pas l'ajouter (Recommandé) »). `docs/wiki/link.md`, section des niveaux de `grant` : une phrase dit que l'état d'un projet hors git (`.armadai/state/grants.yaml`) n'est gardé par `Edit(/.armadai/state/grants.yaml)` que si le projet est la racine de la session.
- Tests (`policy_gate.rs`) :
  - `no_opinion_under_a_dangling_dot_git` (unix) : parent avec projet en `delegation: strict`, enfant avec `.git` lien cassé ; la charge `{"tool_name":"Agent",…}` → sortie vide (aucun avis) (critère 4). Mutation : `.exists()` dans `find_root` → rouge (le gate jugerait le parent).
  - `no_opinion_behind_a_gitdir_that_leads_nowhere` : idem avec `gitdir:` absent et pas de projet local. Mutation : `main_checkout_of` par l'ancien `git_dir_of` → rouge.
  - Intégration : `tests/broken_dot_git.rs` : `the_gate_says_nothing_under_a_dangling_dot_git` (binaire `armadai __claude-policy-gate`, stdout vide, code 0).
- Commit : `fix(gate): give no opinion under a .git that leads nowhere (#573)`.

### T12 (schema-specialist) — A3 : `armadai-core`

Dépend de T10 (même règle). Fichiers : `crates/armadai-core/src/project.rs`.
- [ ] `find_project_config_from` (l.203) : `dir.join(".git").symlink_metadata().is_ok()` (pas de dépendance vers `armadai` : la ligne est recopiée, une ligne).
- [ ] `frozen/armadai-audit` compile et ses tests passent.
- Test : `find_project_config_stops_at_a_dangling_dot_git` (unix). Mutation : `.exists()` → rouge.
- Commit : `fix(core): stop the project search at a dangling .git (#573)`.

### A4 et A6 : la synchronisation d'une source git

```mermaid
sequenceDiagram
  participant S as pack sync
  participant F as GitFetcher::fetch
  participant C as clone du cache
  participant K as check_entry
  S->>F: fetch(url, clone)
  F->>C: git fetch --force -q (échec = erreur, panne)
  F->>C: git merge-base --is-ancestor HEAD FETCH_HEAD
  alt en avance rapide (code 0)
    F->>C: git reset --hard -q FETCH_HEAD
  else réécrit (code 1)
    F-->>S: avertissement S6 (source masquée)
    F->>C: git reset --hard -q FETCH_HEAD
  end
  S->>K: pour chaque entrée du lock du checkout
  K->>C: git cat-file -e <commit>^{commit}
  alt présent
    K->>C: git update-ref refs/armadai/locked/<commit> <commit>
    K->>C: ensure_snapshot_in (git archive si le snapshot manque)
  else absent et snapshot absent
    K-->>S: avertissement S4 (pack, version, commit 12)
  end
```

### T13 (cli-specialist) — A4 : `refs/armadai/locked/<commit>` et commit perdu

Fichiers : `crates/armadai/src/cli/pack.rs` (`check_entry` ~407, `sync` ~368), `crates/armadai/src/pack/lock.rs` (une fonction), `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`. Packs installés par copie couverts (Dimitri, 2026-11-20 : « Les couvrir (Recommandé) »).
- [ ] `lock.rs` : `pub fn keep_commit(clone: &Path, commit: &str) -> anyhow::Result<bool>` : `git -C <clone> cat-file -e --end-of-options <commit>^{commit}` ; absent → `Ok(false)` ; présent → `git -C <clone> update-ref refs/armadai/locked/<commit> <commit>` (idempotent), `Ok(true)`. Par `git_output`/`run_git`, jamais d'autre référence touchée.
- [ ] `check_entry` : pour une entrée à commit (pas d'archive), appeler `keep_commit` avant `ensure_snapshot_in`. `Ok(false)` et snapshot absent → ligne S4, compte 1, pas d'appel à `git archive` ; `Ok(false)` et snapshot présent → rien (le snapshot suffit à `link`).
- [ ] Vérifier par le test que `complete_clone` (`fetch --force --prune --prune-tags`) ne supprime pas `refs/armadai/locked/*` (refspec par défaut d'un clone) ; sinon s'arrêter et rapporter.
- [ ] Copie : dans `sync`, pour chaque `InstalledPack` de `Manifest.packs` (`linker/manifest.rs:191-210`) dont `id` est un commit (pas `sha256:`) et dont la source (retrouvée par `source::real_url_in`, comme une entrée du lock) a été synchronisée, appeler `keep_commit` sur le clone `registry/starters/<cache_key>`. Commit absent : ligne S4 avec la `version` de l'enregistrement (aucun snapshot à reconstruire, la copie est dans le projet). `pack sync` n'écrit jamais le manifeste. Un même commit au lock et en copie : une seule référence (`update-ref` idempotent), une seule ligne S4.
- Tests (`pack_cmd.rs`, dépôt `Env` local) :
  - `sync_keeps_a_ref_to_each_locked_commit_and_survives_a_gc` (critère 5) : `pack add`, `pack sync`, `git tag -d` à l'origine, `pack sync`, `git -C <clone> gc --prune=now`, suppression du snapshot, `pack sync` sort 0 ; `git -C <clone> for-each-ref --format=%(refname) refs/armadai/locked` égale `refs/armadai/locked/<commit>` ; `link` réussit. Mutation : ne pas appeler `update-ref` → rouge.
  - `sync_names_a_locked_commit_already_lost` (critère 13) : lock dont le commit n'est pas dans le clone, snapshot absent → stderr contient la ligne S4 entière, ne contient pas `not a valid object name`. Mutation : laisser `ensure_snapshot_in` lancer `git archive` → rouge.
  - `sync_keeps_a_ref_to_the_commit_of_a_copied_pack` : pack installé par copie (aucune entrée au lock pour lui), tag supprimé à l'origine, `pack sync`, `gc --prune=now` : `for-each-ref --format=%(refname) refs/armadai/locked` égale `refs/armadai/locked/<commit de la copie>`, et `git -C <clone> cat-file -e <commit>` réussit. Mutation : ne pas parcourir `Manifest.packs` → rouge.
  - `sync_names_a_copied_pack_whose_commit_is_lost` : `InstalledPack.id` absent du clone → la ligne S4 entière, une seule fois. Mutation : sauter la ligne pour une copie → rouge.
  - `sync_signals_a_gone_tag` reste vert (texte M3b inchangé).
- Commit : `fix(pack): keep a ref to every locked or copied commit in the cache (#540)`.

### T14 (cli-specialist) — A6 : historique réécrit à l'origine

Dépend de T2 (masque du fragment, déjà sur la branche). Fichiers : `crates/armadai/src/starters_registry/mod.rs` (`GitFetcher::fetch` l.52-73), `crates/armadai/tests/pack_cmd.rs`, `docs/wiki/starter-packs.md`.
- [ ] Clone existant : `fetch --force -q` (erreur → erreur masquée, comme aujourd'hui) ; `merge-base --is-ancestor HEAD FETCH_HEAD` : 0 → `reset --hard -q FETCH_HEAD` ; 1 → ligne S6 (`redact_url(url)`) puis `reset --hard -q FETCH_HEAD` ; autre code → erreur. Le cache ne garde rien à soi : `reset --hard` est sans perte.
- [ ] Clone neuf : `dest` par `path_arg` au lieu de `to_str().unwrap_or(".")`.
- [ ] Vérifier sur un clone `--depth 1` (chemin des starters, jamais approfondi) qu'une avance rapide ordinaire ne donne pas S6 (le test ci-dessous le couvre).
- Tests :
  - `pack_cmd.rs` : `sync_recovers_from_a_rewritten_history` (critère 7) : source locale synchronisée, `commit --amend` et branche forcée à l'origine ; `pack sync` sort 0, stderr a la ligne S6 exacte, `git -C <clone> rev-parse HEAD` égale le HEAD de l'origine ; un second `pack sync` n'a pas S6. Mutation : garder `pull --ff-only` → rouge.
  - `starters_registry/mod.rs` : `a_fast_forward_is_silent_even_shallow` : clone `--depth 1`, un commit de plus à l'origine, `fetch` → pas de S6, HEAD à jour. Mutation : toujours afficher S6 → rouge.
  - `a_failed_pull_masks_the_url_query` (l.992) : adapté au `fetch`, toujours vert ; une panne (origine supprimée) reste une erreur. Mutation : traiter tout échec comme réécriture → rouge.
- Commit : `fix(pack): reset a source cache whose history was rewritten (#542)`.

## 4. Essai réel (préparé par `validator`)

`armadai link` d'un projet réel à variables (A9), `armadai grant <niveau> --until HH:MM` (A2), `flow status`, `journal show` (heures). `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés.

## 5. Textes validés par Dimitri (2026-11-20 : « Validés »)

`{…}` est remplacé à l'exécution ; toute source affichée est masquée (`redact_url`).

- **S3** (A3, `journal add` / `journal show`, erreur, préfixe `Error: `) :
  `journal refused: {chemin}/.git does not lead to a git directory, where this checkout keeps its journal; repair it (git worktree repair) and run the command again`
- **S4** (A4, `pack sync`, avertissement) :
  `  warn: {what} {pack} {version}: commit {commit 12 car.} is no longer in the cache of {source} and its snapshot is gone; run armadai pack update to lock a version the source still has`
  (`{what}` : le mot déjà employé par les avertissements voisins, `pack` ou `standards pack`.)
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

Aucune question n'est ouverte.
