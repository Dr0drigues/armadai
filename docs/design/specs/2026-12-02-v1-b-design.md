# Lot v1-b : défauts anciens avant la clôture de la v1

## 1. Intention

Dimitri a fait entrer dans la v1 toutes les issues ouvertes (2026-11-20 : « Fais le point 2 avant de finaliser la v1 »). Le lot v1-a (sécurité et défauts récents) est fusionné (#588, #593). Ce lot v1-b porte sur six défauts anciens, relevés à des revues de PR passées : #367 (libellé d'un diagnostic de `unlink`), #479 (registres de projet perdus à la migration), #489 (écriture concurrente de la config), #492 (collision de dossier de cache sur système de fichiers insensible à la casse), #501 (tar.gz à nom unicode refusé en locale C), #502 (avertissements qui affichent des URL ou des sorties d'outils sans les rendre sûres). Aucun ne casse une commande courante ; les corriger ou les trancher est la condition posée par Dimitri pour clore #260.

Chaque constat a été relu dans le code de master `24599f9` (lecture seule, rien exécuté sauf mention). Les six existent encore, #479 en partie traité (voir B2). Mandat de Dimitri (journal, 2026-12-02) : fusion en squash sur CI verte après revue et validation ; les recommandations sans effet sur un texte visible ni sur la conception sont prises par `lead` ; les textes visibles et les choix de conception reviennent à Dimitri.

## 2. Objectifs, non-objectifs, anti-objectifs

Objectifs :
1. B1 (#367). `resolve_real` ne retombe plus sur le lexical quand un `..` suit une composante absente.
2. B2 (#479). Trancher le sort des `registries:` de projet et le dire (voir Questions pour Dimitri, Q1).
3. B3 (#489). Deux `armadai config starters-dir add|remove` simultanés ne perdent aucun ajout.
4. B4 (#492). Deux sources aux URL qui ne diffèrent que par la casse n'ont jamais le même dossier de cache (Q2).
5. B5 (#501). Un tar.gz dont un nom est unicode est accepté en locale C ; le refus des `\` réels reste (Q3).
6. B6 (#502). Aucun avertissement ni message d'erreur du chemin de synchronisation n'envoie au terminal un caractère de contrôle ou de présentation bidirectionnelle venu d'une URL, d'un nom d'entrée ou de la sortie d'un outil.

Non-objectifs : le secret de la source gardé dans le `.git/config` du clone du cache (issue ouverte le 2026-12-02, hors lot) ; le verrou sous Windows (le module de verrou existant n'en a pas, voir B3) ; toute évolution du format de `project.yaml`, du lock ou du manifeste (sauf si Q1 option B) ; `frozen/`.

Anti-objectifs : aucune dépendance nouvelle ni paquet nouveau au lock ; aucun accès réseau ajouté à `link` ; aucun jeton, chemin de machine ou identifiant dans les fixtures et la doc ; aucune ligne de sortie nouvelle hors de celles écrites en entier ci-dessous.

## 3. Contraintes

- `armadai-rules` : barrière complète ; chaque test se mute (la mutation est nommée au plan) ; essai du binaire avec `HOME`, `ARMADAI_CONFIG_DIR`, `CLAUDE_CONFIG_DIR` isolés ; aucun test réseau (faux `curl` et faux `git` sur `PATH`, archive locale) ; `unsafe` confiné à un module commenté (B3 réutilise `crates/armadai/src/file_lock.rs`, qui le porte déjà) ; toute URL affichée passe par `redact_url` ou `mask_url_secrets`.
- Textes visibles : ce lot n'en ajoute aucun de nouveau. Il réutilise les messages existants, sauf la forme d'échappement des caractères (celle de `printable`, `\u{202e}`). Si Dimitri choisit Q1 option C, le texte du diagnostic est celui de la question.
- Un document écrit par la version précédente se relit : le dossier de cache change de nom pour certaines URL (B4), l'ancien reste sur disque.
- Une compatibilité à garder : B1 ne change pas ce que `resolve_real` rend quand aucun `..` ne suit une composante absente.

## 4. Conception

### B1. `resolve_real` et le `..` après une composante absente (#367)

Constat (existe encore). `linker/manifest.rs:383` : la boucle `while !existing.exists()` (l.392-401) empile `file_name()` et remonte ; un chemin qui finit par `..` n'a pas de `file_name()`, la boucle s'interrompt avec `existing = root/x/..`, `canonicalize` échoue, et le repli `Err(_) => resolve(project_root, field)` (l.410) rend le lexical pur : aucun lien symbolique n'est suivi, même sur le préfixe qui existe. Le test `resolve_real_normalizes_a_parent_escape_through_a_missing_intermediate` (l.2076) n'attend que `a/../b == root/b` sans lien : il fige le repli. Aucun test ne combine un `..` après un manquant avec un alias de chemin ou un lien. `decide_created_dir` (l.606) en hérite : `dir_path != resolved_target_root`, le bras `IsTargetRoot` est raté, le verdict tombe en `Untrusted` et accuse le système de fichiers à tort (libellé, comme le dit l'issue).

À mesurer au plan (hypothèse, non exécutée) : l'issue dit « libellé seul », mais l'exemple `missing/../link/x` avec `link` vers l'extérieur rend `root/link/x`, sans suivre `link`. Si une entrée de manifeste forgée passe alors `is_trusted`, ce serait plus qu'un libellé. Le plan exécute ce cas avant d'annoncer la gravité, et la note de version la dit.

Mesuré (T1, 2026-12-02) : plus qu'un libellé. Sur master, `link` et `unlink` supprimaient un fichier hors du projet par une entrée de manifeste forgée de cette forme ; la note de version est en `### Security`.

Comportement attendu. Dans `resolve_real`, un `..` qui suit une composante absente retire la dernière composante empilée (une composante absente n'est pas un lien), un `.` se saute ; **quand la pile des absents se vide, la résolution réelle reprend** (les liens qui suivent sont suivis). Le préfixe existant reste canonicalisé. Le repli lexical ne subsiste que pour l'échec de `canonicalize` (droits), comme le dit déjà la doc de la fonction. Le test existant (l.2076 avant T1) garde son sens. Correction du 2026-12-02 : la version précédente de ce paragraphe traitait toute la suite lexicalement après la première absence, ce qui laissait `x/../link/f` sans suivre `link` (critère 2 rouge) ; voir le plan, T1.

Crate : `armadai` (`linker/manifest.rs`).

### B2. Registres de projet (#479)

Constat. Les `registries:` de projet ne se lisent que dans l'ancien `.armadai/config.yaml` (`armadai-core/src/project.rs:74`, `find_project_config_from`), que `migrate` supprime. Consommateurs : `starters_registry::effective_starter_sources` (mod.rs:29), `skills_registry::cache::effective_sources` (cache.rs:177), `armadai-core/src/starter.rs:412-425` (`find_pack`). `armadai-model` n'a aucun champ `registries` ; `Manifest` est en `deny_unknown_fields` (`types.rs:94`), donc un `registries:` dans `project.yaml` est refusé comme clé inconnue (texte exact du diagnostic de `validate` non relu). Déjà fait : `migrate` rapporte chaque source abandonnée (`migrate/convert.rs:553`, ligne `Dropped`) et un avertissement donne les entrées à coller dans le `registries.yaml` utilisateur (CHANGELOG, « project registries, #479 » ; doc `project-format.md:659-694`, `starter-packs.md:834-842`). Donc la perte n'est plus silencieuse à la migration. Reste : le choix du modèle (la question de l'issue) et, pour un projet natif, un `registries:` que seul le message générique de clé inconnue explique.

Comportement attendu : voir Q1. Recommandation : abandon assumé (option A), sans changement de code.

### B3. Verrou sur la config utilisateur (#489)

Constat (existe encore). `cli/config.rs` : `starters_dir_add` (l.94) lit `try_load_user_config()`, dédoublonne, pousse, appelle `save_starters_dir` (l.147) qui réécrit atomiquement (`compile::patch::write_atomic`) ; `starters_dir_remove` (l.121) fait de même. Aucun verrou entre la lecture et l'écriture : deux appels concurrents écrasent l'ajout l'un de l'autre. Ce sont les deux seuls lecture-modification-écriture de `config.yaml` (`init` n'écrit qu'un fichier absent, `models sync` écrit le cache du catalogue, aucune commande n'écrit `registries.yaml`).

Verrous déjà présents : `crates/armadai/src/file_lock.rs` (`lock_exclusive`, `libc::flock`, reprise sur `EINTR`, non-op hors Unix marqué `shortcut:`), utilisé par `journal.rs`. `libc` est déjà déclaré (unix). Aucune dépendance à ajouter.

Comportement attendu. `add` et `remove` prennent un verrou exclusif sur un fichier voisin `config.yaml.lock` (dans le dossier de config, jamais le fichier de config lui-même, qui est remplacé par renommage), puis lisent, modifient et écrivent sous le verrou, et le relâchent à la fin. N appels simultanés persistent N éléments distincts. Les contrôles actuels de `save_starters_dirs` (lien, propriétaire, `nlink`) restent. Le fichier `.lock` n'est jamais supprimé par `armadai` et reste hors de tout `unlink` (il n'est pas écrit par `link`). Hors Unix : même non-op que `file_lock.rs`, déjà documenté.

Crate : `armadai` (`cli/config.rs`, `file_lock.rs`).

### B4. Casse et dossier de cache (#492)

Constat (existe encore). `cache_key` (`armadai-core/src/registries.rs:213`) : pour une URL « simple » (`is_plain_url`, l.248 : schéma minuscule, `[A-Za-z0-9.-]` et `/`, 60 caractères au plus), la clé est `<préfixe>-<8 hex>`, un condensat de 32 bits (`DefaultHasher`, tronqué en `u32`) ; le préfixe est présenté comme injectif, ce qui est faux sur APFS/NTFS quand deux URL ne diffèrent que par la casse (le préfixe garde la casse, deux préfixes ne diffèrent que par elle). Le condensat 32 bits se collisionne en 0,05 s (mesure de l'issue, non rejouée). `DefaultHasher` n'a pas de stabilité garantie entre versions de Rust : le test `cache_key_of_a_plain_url_is_unchanged` fige une valeur. Aucun test ne couvre la casse.

Comportement attendu (recommandation, Q2 option A). Une URL simple n'a la clé `<préfixe>-<8 hex>` que si tout son chemin est en minuscules ; une URL simple contenant une majuscule reçoit la clé longue `<préfixe>~<32 hex>` (SHA-256), comme les autres. Conséquence : les URL en minuscules (cas général) gardent leur dossier ; les URL avec majuscule se resynchronisent une fois dans un nouveau dossier, l'ancien reste. Correction du 2026-12-02 : il n'y a pas de source de starters par défaut ; la version précédente en citait une à tort.

Mesuré à T3 : le défaut est réel, par collision **forgée** du condensat de 32 bits (deux URL qui ne diffèrent que par la casse, même clé `…-831ece12`, un seul dossier sur APFS), pas par hasard. Mesuré aussi à T3 : sans autre mesure, après la mise à jour, `link`, `list` et toute commande qui lit le projet s'arrêtaient jusqu'au `pack sync`, et le gate refusait toute délégation sous `policy.delegation: strict` (revue de branche, 2026-12-02).

Repli sur l'ancien dossier (décisions de Dimitri) :
- 2026-12-02, « Relire l'ancien dossier (Recommandé) » : si un chemin du magasin `packs/` manque sous la nouvelle clé et existe sous la clé de rc.15, il est lu là, jamais écrit, jusqu'au prochain `pack sync`. `pack sync` reprend sous la nouvelle clé chaque snapshot verrouillé que seul l'ancien dossier garde, puis l'ancien dossier ne sert plus et peut être supprimé à la main. `pack update` seul ne reprend que la version qu'il verrouille. Rien ne s'arrête à la mise à jour (plan, T3b).
- 2026-12-02, « Étendre le repli (Recommandé) » : le même repli couvre les sources dont l'URL a un `#fragment`, dont le dossier a aussi changé de nom avec #544 (v1-a). Mesuré au binaire rc.15 : seules les archives à fragment sans requête changent de nom ; une source git à fragment était impossible en rc.15 (plan, T3c).
- Le nom du dossier laissé par rc.15 pour une URL à fragment **peut contenir le jeton du fragment**. Le repli le lit, mais aucun message ne le montre : un chemin lu sous l'ancienne clé est toujours cité sous la clé courante. Les notes de version disent de supprimer ce dossier à la main une fois la source synchronisée.

Crates : `armadai-core` (`registries.rs`), `armadai` (`pack/cache.rs`, `pack/effective.rs`, `cli/pack.rs`, `cli/pack_test.rs`), doc `starter-packs.md`.

### B5. tar.gz à nom unicode en locale C (#501)

Constat (existe encore). `list_archive_entries` (`starters_registry/mod.rs:207`) lance `tar -tzf` sans locale forcée ; en locale C, tar affiche les octets non ASCII en `\ooo` ; `archive_entry_is_safe` (l.174) refuse tout nom contenant `\`. Un pack tar.gz dont un fichier a un nom unicode est donc refusé. L'extraction (`tar -xzf`) écrit les noms réels, sans échappement. Le zip (`unzip -Z1`) n'est pas concerné.

Comportement attendu (recommandation, Q3 option A). Les noms listés sont décodés de l'échappement de tar avant la garde : `\ooo` (octal) devient l'octet, `\\` devient `\`, `\n`, `\t` etc. leur caractère ; le nom décodé est lu en UTF-8 (un nom non UTF-8 reste refusé). La garde ne change pas : un nom qui contient un vrai `\` (décodé) ou un `..` est refusé. La forme exacte de l'échappement de GNU tar et de bsdtar (dont celle d'un `\` littéral) se mesure au plan sur les deux, avec des archives de test construites dans les deux locales ; le message de refus existant est inchangé, mais le nom cité passe par `printable` (B6).

Crate : `armadai` (`starters_registry/mod.rs`).

### B6. Messages sûrs pour le terminal (#502)

Constat (existe encore). `printable` (`armadai-core/src/starter.rs:179`) n'échappe que `is_control()` : U+202E (bidi) et ses voisins (U+200B-200F, U+2028-2029, U+202A-202E, U+2066-2069, U+FEFF, catégories Cf et Zl) passent tels quels. Il n'est appliqué qu'à `init` (`cli/init.rs:138`, `175`, `185`). Non protégés (relevé par balayage mécanique, non prouvé exhaustif ; les points 5 à 7 sont à relire ligne à ligne au plan) :
1. `sync_warning` (`starters_registry/mod.rs:619`) : masque les secrets de l'URL mais pas les caractères de contrôle ; appelé de `mod.rs:629`, `pack/mod.rs:140` et `714`, `cli/pack.rs:352`, `cli/init.rs:388`.

   Note du 2026-12-03 : la liste ci-dessus n'était pas complète. Dimitri a décidé « Les ajouter (Recommandé) » : U+00AD, U+061C, U+180E et U+2060–U+2064 sont échappés eux aussi (plan, T4b).
2. `download_to` (`mod.rs:591-598`) : la stderr de `curl` est reprise telle quelle, sans `mask_url_secrets` (curl cite parfois l'URL), sans `printable`. Même fonction pour `pack/cache.rs`, `update`, `cli/models.rs:110`.
3. Refus zip-slip (`mod.rs:303`) : le nom d'entrée est cité brut.
4. `list_archive_entries` (`mod.rs:~275`) : la stderr de `tar` ou `unzip` est reprise brute.
5. `skills_registry/sync.rs` (l.119-141) : chemin du dépôt et stderr de `git`.
6. Les `eprintln!("  warn: {e}")` de `cli/pack.rs` (l.295, 433, 613, 669, 718, 733, 763) et `pack/cache.rs` (l.45, 230, 291), sûrs seulement si l'erreur a été masquée à sa source.
7. `cli/init.rs:488` (`note: ... {source}`) : masquage non vérifié.

Comportement attendu :
- `printable` échappe aussi la liste ci-dessus (liste écrite à la main, `std` n'a pas de catégorie Cf ; ses appelants de `init` en profitent). Forme inchangée : `\u{202e}`. Depuis la décision du 2026-12-03 (« Les ajouter (Recommandé) »), la liste comprend aussi U+00AD, U+061C, U+180E et U+2060–U+2064 (plan, T4b).
- Une fonction sœur `printable_text` (même liste) laisse passer `\n` et `\t` : elle sert aux sorties multi-lignes d'outils (stderr de git, curl, tar), où tout échapper rendrait le message illisible ; `\r`, `\e` et le reste restent échappés (un `\r` peut effacer une ligne).
- Passent par ces fonctions, après masquage : `sync_warning`, `git_failure`, `download_to` (stderr masquée avec `mask_url_secrets` puis `printable_text`), les deux messages de `list_archive_entries`/`extract_archive`, les messages de `skills_registry/sync.rs`. Les `eprintln!("{e}")` des points 6 et 7 sont lus un par un au plan : soit l'erreur est déjà sûre à sa source, soit elle passe par `printable_text` ; le plan en livre la liste vérifiée.
- Le texte de chaque message ne change pas.

Crates : `armadai-core` (`starter.rs`), `armadai` (`starters_registry/`, `skills_registry/sync.rs`, `cli/pack.rs`, `pack/`, `cli/init.rs`).

## 5. Critères d'acceptation

1. (B1) Manifeste forgé avec `created_dirs: ["<chemin aliasé>/x/../.claude"]` (`x` absent, alias de chemin vers la racine canonique du projet) : `armadai unlink` refuse l'élément avec le libellé « le manifeste sort de la racine » (celui de `resolve`), pas celui qui accuse le système de fichiers ; aucun fichier n'est touché.
2. (B1) Entrée forgée `x/../link/f` où `x` est absent et `link` un lien vers un dossier hors du projet : `unlink` la refuse comme sortant du projet et ne touche pas le fichier cible.
3. (B3) 10 `armadai config starters-dir add <dossier-i>` lancés ensemble (dossiers absolus distincts) : `armadai config starters-dir list` (ou le fichier) en montre 10, sur 5 répétitions ; `remove` simultanés de 10 éléments en laissent 0.
4. (B4) Deux URL simples dont le chemin ne diffère que par la casse ont deux clés de cache qui ne diffèrent pas que par la casse (comparées en minuscules, elles diffèrent) ; une URL simple toute en minuscules garde sa clé d'avant.
5. (B5) Un tar.gz dont un fichier s'appelle `é.md`, construit avec la locale C : `LC_ALL=C armadai pack sync` (source archive locale servie par un faux `curl`) réussit, et le fichier est présent dans le cache ; la même archive avec une entrée `..\x` ou `../x` est refusée.
6. (B6) Source dont l'URL contient `\e[31m` et `\u{202e}` (ou nom d'entrée d'archive, ou stderr d'un faux `curl` ou `git` qui les émet) : l'avertissement ou l'erreur de `pack sync`, `pack add`, `init --pack` et `skills sync` ne contient aucun octet `0x1b`, `0x07`, `\r` ni U+202E, et montre `\u{1b}` et `\u{202e}`.
7. (B6) Même cas avec un jeton dans la stderr du faux `curl` (`...?sig=SECRETSECRET`) : le message ne le contient pas.
8. (B6) Une stderr de `git` sur deux lignes garde ses deux lignes (le `\n` n'est pas échappé).
9. (B2) Selon Q1 : option A, `armadai validate` sur un `project.yaml` à `registries:` sort non nul et nomme la clé ; la doc dit où déclarer ses registres (`registries.yaml`) ; aucune autre sortie ne change.
10. La barrière complète passe ; `cd frozen/armadai-audit && cargo check --all-targets && cargo test` passe si `armadai-core` a changé ; `Cargo.lock` est inchangé.

Essai réel avec Dimitri : `armadai config starters-dir add` en parallèle (B3), puis `armadai pack sync` sur un projet qui a une source au nom unicode et sa locale forcée en C (B5).

## 6. Risques

- B1 : voir le doute sur la gravité (plus qu'un libellé ?) ; le plan l'exécute d'abord. Un test qui ne combine pas les trois conditions (`..` après manquant, alias de chemin, racine canonique) ne prouve rien : le test les combine.
- B3 : un test de concurrence qui passe à vide est le défaut classique ; la mutation (retirer le verrou) doit le rendre rouge, répété 5 fois. Un verrou sur un fichier voisin suppose un dossier de config inscriptible.
- B4 : les utilisateurs d'URL avec majuscule (ou à fragment) resynchronisent une fois ; l'ancien dossier est lu jusque-là, puis reste mort sur disque, et son nom peut contenir un jeton ; à dire dans les notes de version. Le test qui figeait une URL à majuscule change de valeur.
- B5 : ambiguïté du décodage si bsdtar n'échappe pas un `\` littéral ; mesure obligatoire sur les deux tars avant d'écrire (GNU tar est disponible sur le poste, `gtar` 1.35, mesuré au plan : les deux mesures se font en local).
- B6 : le balayage des sites est mécanique ; un site oublié laisse la classe ouverte. Le critère 6 se joue sur chaque commande, et le plan liste les sites relus.
- Le lot est à la limite de taille (10 critères) : découpe proposée, deux PR. PR1 « chemins et cache » : B1, B3, B4. PR2 « archives et messages » : B5, B6, B2. Si le plan les juge faibles, une seule PR.

## Questions ouvertes

Voir Questions pour Dimitri, dans la réponse de l'analyste. Reste à mesurer au plan : gravité réelle de B1 (critère 2) ; échappement de tar des deux implémentations (B5) ; texte exact du diagnostic de `validate` pour `registries:` (B2) ; liste vérifiée des sites de B6.
