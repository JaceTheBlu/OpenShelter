# CLAUDE.md — OpenShelter

Ce fichier est lu en premier par tout agent IA qui travaille sur le dépôt. Il est **la source de vérité sur la façon de travailler**. Il doit rester à jour : toute nouvelle convention, commande ou règle décidée pendant une tâche est ajoutée ici dans la même PR.

---

## 1. Le projet en 5 lignes

OpenShelter est un **moteur open source de jeu de gestion d'abri souterrain**, moddable, sur le modèle d'OpenTTD.
**Objectif actuel : la parité de gameplay avec Fallout Shelter** (toutes ses mécaniques), avec **100 % de contenu original**.
**Simulation en Rust** (`crates/core`, sans Godot), **affichage en Godot 4** (`godot/`, GDScript typé), reliés par un pont GDExtension (`crates/godot`, godot-rust).
Contenu : **fichiers JSON** dans `packs/`.
Plan complet : `docs/ROADMAP.md`. État de la parité : `docs/PARITY.md`.

---

## 2. Règles absolues (ne jamais enfreindre)

1. **Aucun contenu de Fallout Shelter ni de la licence Fallout.** Interdits dans le code, les données, les noms de fichiers, les commentaires, les commits, les assets et les textes du jeu :
   `Fallout`, `Vault` (au sens abri), `Vault-Tec`, `Vault Boy`, `Pip-Boy`, `S.P.E.C.I.A.L.` (et l'acronyme `SPECIAL`), `Nuka`, `Quantum`, `caps`/`capsules` (comme monnaie), `Stimpak`, `RadAway`, `Mr Handy`, `lunchbox`, `Deathclaw`, `ghoul`, `radroach`, `molerat`, `Brotherhood`, `Overseer`, `dweller`, et tout nom de personnage, lieu, objet ou quête de la licence.
   Ces noms ne peuvent apparaître **que dans la documentation** (`CLAUDE.md`, `README.md`, `docs/`), pour décrire la parité ou les interdits. Seules autres exceptions, des textes de licence non modifiables dont le texte juridique contient un mot de la liste : la GPL du projet (`LICENSE`), la licence d'une police (`godot/addons/gut/fonts/OFL.txt`) et les mentions générées par `tools/make_notices.py` (`THIRD_PARTY_NOTICES.md`, `godot/legal/notices.txt`) ; le reste des addons est vérifié. La CI les cherche dans tout le reste du dépôt (`openshelter-cli forbidden`, règles dans `tools/forbidden_terms.txt`, dont l'en-tête décrit le format ; tout terme ajouté ici y est ajouté aussi). Les tests de cet outil utilisent des mots inventés, jamais les vrais termes.
   Aucune valeur d'équilibrage copiée depuis des wikis ou du datamining : nos valeurs sont dans `docs/GAME_RULES.md`.
   Aucun asset (image, son, police) qui ne soit pas sous licence compatible (CC0, CC-BY, CC-BY-SA, OFL) et listé dans `CREDITS.md`.
2. **Séparation des couches.**
   - `crates/core` ne dépend **jamais** de Godot ni du crate `godot`, et ne touche ni au disque (sauf `data/loader.rs` pour lire les packs), ni au réseau, ni à l'horloge système.
   - `crates/godot` (le pont) ne contient **aucune règle de jeu** : il convertit et transmet.
   - `godot/` (GDScript) ne contient **aucune règle de jeu** : il envoie des commandes, lit des instantanés, affiche.
   Voir `docs/ARCHITECTURE.md`.
3. **Aucun contenu de jeu codé en dur.** Salles, ressources, aptitudes, incidents, objets, noms : tout vient des packs JSON. Le code ne connaît que des identifiants lus dans les données.
4. **Déterminisme.** Dans `crates/core` : aléatoire uniquement via `SimRng` ; temps uniquement via le paramètre `delta` ; **pas de `f32`/`f64`** ; **pas de `HashMap`/`HashSet`** (utiliser `BTreeMap`, `BTreeSet`, `Vec`) ; pas de threads. Même graine + mêmes commandes = même état, octet pour octet.
5. **Pas de `unsafe`** dans `crates/core` et `crates/cli` (`#![forbid(unsafe_code)]`). Pas de `unwrap()`, `expect()` ni `panic!` dans le code hors tests, sauf invariant prouvé et commenté (`// INVARIANT: …`). Aucun panic ne doit traverser le pont vers Godot.
6. **Pas de nouvelle dépendance** (crate, addon Godot, outil) sans ADR validé par un humain. La liste autorisée est dans `docs/DECISIONS.md` (ADR-011).
7. **Une tâche = une branche = une PR.** Ne jamais mélanger deux tâches de la ROADMAP.
8. **Si une règle de jeu n'est pas spécifiée dans `docs/GAME_RULES.md`, ne pas l'inventer.** Ajouter la question dans `docs/QUESTIONS.md` et s'arrêter sur cette partie.
9. **Ne jamais désactiver, supprimer, ignorer (`#[ignore]`) ou affaiblir un test pour faire passer la CI.** Ne jamais ajouter `#[allow(clippy::…)]` pour faire taire un lint sans justification écrite à côté.

---

## 3. Ordre de lecture avant toute tâche

1. Ce fichier en entier.
2. `docs/ROADMAP.md` : trouver la tâche, ses dépendances et ses critères d'acceptation.
3. Les documents cités par la tâche (au minimum `docs/CONVENTIONS.md`, `docs/ARCHITECTURE.md`).
4. `docs/GAME_RULES.md` et `docs/DATA_FORMAT.md` si la tâche touche au gameplay ou aux données.
5. La section « État actuel » ci-dessous.

---

## 4. Déroulé d'une tâche (obligatoire)

1. **Vérifier** que toutes les dépendances de la tâche sont au statut `done` dans `docs/ROADMAP.md`. Sinon, s'arrêter et le signaler.
2. **Créer la branche** `task/<ID>-<slug>` (ex. `task/T1.04-room-merge`).
3. **Écrire les tests d'abord**, à partir des critères d'acceptation. Ils doivent échouer.
4. **Implémenter** le minimum pour faire passer les tests, en respectant `docs/CONVENTIONS.md`.
5. **Lancer les contrôles** (section 5). Tout doit passer.
6. **Mettre à jour la documentation** (section 6).
7. **Commit** au format de `docs/CONVENTIONS.md` § 7, puis PR avec le template.
8. **Mettre à jour la section « État actuel »** de ce fichier.

Taille d'une PR : viser moins de 400 lignes modifiées hors données et tests. Si la tâche est plus grosse, la découper et le noter dans `docs/ROADMAP.md`.

---

## 5. Commandes

> Rust : la version de `rust-toolchain.toml` est installée automatiquement par `rustup`. Godot : commande `godot`, version de `.godot-version` (build officiel, depuis les releases GitHub de Godot) ; si l'exécutable n'est pas dans le `PATH` sous ce nom, le désigner par la variable `GODOT` (`GODOT=/chemin/vers/godot ./tools/check.sh`). Outils Python : `pip install -r requirements-dev.txt`.

| Action | Commande |
|---|---|
| Tests Rust (tout le workspace) | `cargo test --workspace` |
| Un test précis | `cargo test -p openshelter-core rush_failure` |
| Formater | `cargo fmt --all` |
| Lint Rust | `cargo clippy --workspace --all-targets -- -D warnings` |
| Dépendances (licences, doublons) | `cargo deny check` |
| Valider les packs | `cargo run -p openshelter-cli -- validate packs` |
| Régénérer les schémas JSON | `cargo run -p openshelter-cli -- schema` |
| Chercher les termes interdits | `cargo run -p openshelter-cli -- forbidden` |
| Simuler sans affichage | `cargo run -p openshelter-cli -- simulate --hours 2 --seed 42` (option `--packs <dossier>`, défaut `packs`) |
| Régénérer les sprites placeholders | `python3 tools/make_placeholders.py [dossier_du_pack]` (défaut `packs/base`) |
| Réécrire la place des lits (`godot/effects/room_beds.json`) après un changement des dortoirs | `python3 tools/room_art.py` (`--check` dans `check.sh`) |
| Régénérer l'icône, le mot-symbole et l'image de démarrage | `python3 tools/make_brand.py` |
| Régénérer le thème du titre, l'ambiance et la musique de combat | `python3 tools/make_music.py [dossier]` (défaut `godot/audio`) |
| Reprendre les images du magasin (écran requis) | `godot --path godot --resolution 1280x720 -s "$PWD/tools/store_shots.gd"` (`store/README.md`) |
| Régénérer les sons et la musique de l'interface | `python3 tools/make_sounds.py [dossier]` (défaut `godot/audio`) |
| Compiler le pont pour Godot | `./tools/build.sh debug` |
| Compiler le pont pour Android | `./tools/build.sh android release` (`cargo-ndk`, NDK via `ANDROID_NDK_HOME`, ABI via `ANDROID_ABIS`, défaut `arm64-v8a x86_64`, API via `ANDROID_API`, défaut 28) |
| Construire le greffon de notifications Android | `./tools/build_android_plugin.sh` (appelé par `tools/build.sh android` ; `ANDROID_HOME`, Gradle ; ADR-013) |
| Copier les packs dans le projet (avant un export) | `./tools/stage_packs.sh` (vers `godot/packs/`, ignoré par git ; ADR-012) |
| Exporter l'APK | `godot --headless --path godot --install-android-build-template --export-release "Android" "$PWD/build/android/openshelter.apk"` (ou `--export-debug` ; build Gradle ; SDK, JDK, modèles d'export, clé : `docs/ARCHITECTURE.md` § 8) |
| Mesurer l'équilibrage sur des parties longues | `./tools/balance.sh [DOSSIER]` (`openshelter-cli simulate --player`, tableaux de `docs/BALANCE.md`) |
| Regénérer les mentions des composants tiers (après un changement de `Cargo.lock` ou de Godot) | `./tools/make_notices.py` (`--check` dans `check.sh`) |
| Exporter le jeu pour un ordinateur | `./tools/export_desktop.sh linux` ou `windows` (pont en release, packs copiés, export, démarrage vérifié ; ce qu'il faut : `README.md`) |
| Tests Godot (fumée, headless) | `./tools/test_godot.sh` (exécutable : `$GODOT`, sinon `godot`) |
| Vérifier que les tests Godot échouent sur un test cassé | `./tools/test_godot_selftest.sh` (même exécutable) |
| Lint GDScript | `gdformat --check godot && gdlint godot` |
| Contrôle complet (avant chaque commit) | `./tools/check.sh` |
| Lancer le jeu | `./tools/build.sh debug && godot --path godot` |
| Benchmarks et budgets | `./tools/bench.sh` (tous) ou `./tools/bench.sh offline` (filtre `criterion`) |
| Instructions d'un rattrapage de 24 h (plus stable que le temps ; `valgrind`) | `./tools/bench_instructions.sh [SAUVEGARDE]` |
| Régénérer l'abri de référence | `OPENSHELTER_BLESS=1 cargo test -p openshelter-core --test reference_save` |

`tools/check.sh` = `cargo fmt --check` + clippy + tests Rust + `cargo deny check` + validation des packs + schémas à jour + termes interdits + place des lits à jour + build du pont + lint GDScript + tests Godot (qui échouent aussi sur un script de test qui ne se charge pas) + auto-test de ces tests. Si un de ces scripts n'existe pas encore, c'est que la tâche T0.x correspondante n'est pas faite : `check.sh` saute alors l'étape avec un message `--> skipped: …` qui nomme la tâche. Un outil manquant pour une étape qui existe (`cargo-deny`, `gdformat`, Godot…) est une erreur.

Les benchmarks (`./tools/bench.sh`, quelques minutes) ne font pas partie de `check.sh` : les lancer quand une tâche touche un système du pas ; la CI les lance (job `bench`, bloquant).

Installer `cargo-deny` : `cargo install cargo-deny --locked`. `cargo deny check` télécharge la base d'avis de sécurité RustSec (accès réseau nécessaire).

---

## 6. Documentation constante : quoi mettre à jour, quand

| Si la tâche… | Mettre à jour |
|---|---|
| termine une tâche de la ROADMAP | `docs/ROADMAP.md` (statut), section « État actuel » ici, `CHANGELOG.md` |
| implémente une mécanique de parité | `docs/PARITY.md` (statut de la ligne) |
| ajoute ou modifie un champ JSON | `docs/DATA_FORMAT.md` + régénérer `schemas/` + `schema_version` si rupture |
| ajoute un module, un type central, un système | `docs/ARCHITECTURE.md` |
| ajoute une méthode au pont | `docs/ARCHITECTURE.md` § 6 |
| prend une décision technique, ajoute une dépendance | `docs/DECISIONS.md` (nouvel ADR) |
| crée une convention ou une commande | ce fichier + `docs/CONVENTIONS.md` |
| rencontre une règle de jeu manquante | `docs/QUESTIONS.md` |
| ajoute un asset | `CREDITS.md` (auteur, licence, source) |
| ajoute un terme du jeu | `docs/GLOSSARY.md` |
| change `GameState` | migration + `save_version` (voir `docs/ARCHITECTURE.md` § 5) |

Règle : **une PR qui change le comportement sans changer la doc associée est incomplète.**

Documentation du code : chaque élément `pub` a un commentaire `///` ; chaque module a un `//!` en tête. `cargo doc` ne doit produire aucun warning (`#![warn(missing_docs)]`).

---

## 7. Conventions en bref (détail : `docs/CONVENTIONS.md`)

- Code, identifiants, commentaires, messages de commit : **anglais**. Documentation dans `docs/` : **français**.
- Rust : `snake_case` (fonctions, modules, fichiers), `PascalCase` (types, variantes), `SCREAMING_SNAKE_CASE` (constantes). Formaté par `rustfmt`, zéro warning clippy (`pedantic` activé).
- Erreurs : `Result<T, E>` avec des enums d'erreur `thiserror`, jamais de `String` comme erreur.
- Unités : `Milli` (quantités, 1 unité = 1 000), `Ms` (temps), `Bp` (probabilités, 10 000 = 100 %). Jamais d'entier nu pour ces grandeurs dans une signature.
- GDScript : entièrement typé, `snake_case`, `class_name` en `PascalCase`, signaux au passé.
- Identifiants de contenu : `pack_id:thing_id` en `snake_case` (ex. `base:generator`).
- Pas de nombre magique : toute valeur de gameplay vient des données ; les constantes techniques sont dans `crates/core/src/constants.rs`.

---

## 8. Quand on ne sait pas

- Règle de jeu absente : `docs/QUESTIONS.md`, ne pas inventer.
- Choix technique non couvert : proposer un ADR dans `docs/DECISIONS.md` avec le statut `proposed`, ne pas l'appliquer.
- Erreur du compilateur incomprise : relire le message entier (il donne souvent la correction), puis `rustc --explain EXXXX`. Ne pas contourner le borrow checker avec des `clone()` en série, `Rc<RefCell<…>>` ou `unsafe` : restructurer (voir `docs/CONVENTIONS.md` § 3.6).
- API de godot-rust incertaine : se fier à la version figée dans `Cargo.lock` et à sa documentation locale (`cargo doc -p godot --open`), pas au souvenir d'une autre version. Même règle pour Godot.
- Test impossible à faire passer sans enfreindre une règle : s'arrêter, décrire le blocage dans la PR.
- Doute sur un nom (risque de ressemblance avec Fallout) : choisir un nom plus générique et le noter dans `docs/GLOSSARY.md`.

---

## 9. État actuel

> À mettre à jour à la fin de chaque tâche.

- **Phase en cours :** Phases 2 (playtest restant) et 3 — L'équipement (phases 0 et 1 terminées, playtest T1.29 reporté par le porteur du projet)
- **Phase 2 faite :** T2.01 (format des données), T2.02 (expérience et niveaux), T2.03 (rareté et arrivées), T2.04 (entraînement), T2.05 (couples), T2.06 (grossesses et enfants), T2.07 (radio), T2.08 (errants), T2.09 (trousses et anti-rad), T2.10 (tombés et réanimation), T2.11 (expulsion et renommage), T2.12 (pack `base`), T2.13 (`save_version` 2), T2.13b (performance hors ligne), T2.14 (pont phase 2), T2.15 (fiche du résident), T2.16 (vie de l'abri à l'écran), T2.17 (benchmarks), T2.17b (rattrapage de 24 h sous le budget PC)
- **Phase 3 (avancée en parallèle du pont et de l'interface de la phase 2) :** T3.01 (format des données), T3.02 (objets et inventaire), T3.03 (équiper), T3.04 (recyclage), T3.05 (ateliers), T3.06 (plans), T3.07 (thèmes), T3.08 (pack `base`), T3.09 (`save_version` 3), T3.10 (pont phase 3), T3.11 (inventaire et équipement), T3.12 (ateliers, plans, thèmes), T3.13 (benchmarks)
- **Phase 4 faite :** T4.01, T4.02, T4.03, T4.04, T4.05, T4.06, T4.07, T4.08, T4.09, T4.10, T4.11, T4.12, T4.13, T4.14, T4.15, T4.16, T4.17
- **Phase 5, core :** T5.01 à T5.15 et T5.20 (format, animaux, robots, caisses, objectifs, succès, modes, visiteur, porte, calendrier et saisons, prévision des notifications, pack `base`, `save_version` 5, benchmarks) ; restent le pont (T5.16), l'interface (T5.17, T5.18), les notifications de la plateforme (T5.19, faite en R.35), le playtest (T5.21) et l'audit de parité (T5.22)
- **Phase 5, pont et interface :** T5.16 à T5.18 faites (`ui/objectives/`, `ui/crates/`, `ui/robots/`, `ui/pets/`, `ui/new_game/`, `platform/calendar.gd`) ; restent T5.21 et T5.22 (T5.19 faite en R.35)
- **Passe qualité :** T1.40 à T1.46 faites (`docs/ROADMAP.md`)
- **Finitions d'interface :** T1.50, T1.51, T1.52, T1.53, T1.54, T1.55, T1.56 (toutes faites ; restent les questions Q-134 à Q-133 ; `docs/ROADMAP.md`)
- **Dernières tâches terminées :** fusion de la simulation de la phase 3 avec le pont et l'interface de la phase 2, T2.17b, T3.10, T3.11, T3.12
- **Préparation de la sortie :** R.01 à R.06 faites (marge du rattrapage, requêtes par image, format des nombres, cibles de 48 px, tutoriel, sauvegardes abîmées) ; Q-170 à Q-173 ouvertes
- **Préparation de la sortie, suite :** R.07 à R.11 faites (ouverture des écrans d'objets, grandes tailles de texte, export bureau `tools/export_desktop.sh`, équilibrage `docs/BALANCE.md`, mentions tierces) ; seule règle de jeu changée : les salles d'énergie ne sont jamais désactivées ; Q-180 à Q-185 ouvertes
- **Préparation de la sortie, retours de playtest :** R.14 (sexes visibles, couples du dortoir), R.15 (construction en carrousel) et R.16 (trajets des résidents par les monte-charges) faites ; Q-200 et Q-201 ouvertes
- **Parité (priorités 1 et 2, sauf notifications) :** R.17 (vente d'objets), R.18 (quêtes du jour, `save_version` 6), R.19 (menaces variées), R.20 (résidents légendaires), R.21 (salle à deux ressources) faites ; Q-210 et Q-211 ouvertes ; restent P-115, P-116 et les notifications
- **Suites de la parité :** R.22 (rattrapage : 153 millions d'instructions, `tools/bench_instructions.sh`), R.23 (carte des quêtes lisible, `ui/map/map_layout.gd`) et R.24 (contrôle visuel de R.17 à R.21) faites
- **Fin de la parité :** R.25 (nom de l'abri), R.26 (apparence et salon de coiffure, `save_version` 7), R.27 (quêtes hebdomadaires), R.28 (très grands textes) et R.29 (mortalité) faites ; Q-220 à Q-223 ouvertes ; restent les notifications
- **Finitions :** R.30 (panneau du salon de coiffure), R.31 (badge de la semaine), R.32 (très grands textes, revue écran par écran) et R.33 (avertissement avant un départ risqué, `rules.risk`) faites ; Q-230 et Q-231 ouvertes
- **Licence :** R.34 faite (ADR-005 `accepted`, Q-001 répondue) ; Q-240 ouverte
- **Notifications :** R.35 (T5.19) faite, ADR-013 `accepted` ; greffon dans `godot/android/plugins/notifications/` ; jamais essayé sur un appareil ; Q-241 ouverte
- **Retours de playtest (v16) :** R.37 (temps de jeu masqué par défaut), R.38 (arrivée du tutoriel, `save_version` 8), R.39 (défauts connus), R.40 (contrôle final) et R.41 (le sas débouche dehors) faites ; Q-260 et Q-261 ouvertes
- **Barre des ressources :** R.42 et R.43 faites : groupes de la barre du haut dans les données (`hud_groups` de `resources.json`), Q-270 répondue
- **Aperçu des améliorations :** R.44 et R.45 faites (`queries::upgrade_preview`, `ui/upgrade_dialog.gd`) ; Q-280 ouverte
- **Personnages :** R.46 à R.48 faites (`shelter/resident_painter.gd`, `resident_actions.gd`, `resident_props.gd`) ; Q-290 à Q-292 ouvertes ; jamais vues en mouvement sur un appareil
- **Effets et ambiance :** R.49 à R.51 faites (affichage seulement ; `Motion.calm()` coupe secousse, clignotement et vols d'icônes) ; Q-300 ouverte
- **Résidents, retours de revue :** R.52 et R.53 faites (`shelter/display_clock.gd`, `shelter/bed_spots.gd`, `effects/room_beds.json`, `work_gesture`) ; Q-310 et Q-311 ouvertes
- **Interface vivante :** R.54 et R.55 faites (`ui/button_juice.gd`, transitions de `ScreenManager`, `ResourceBar.hold` et `land`, `Motion.gauge_to` et `write`) ; Q-320 ouverte ; sons et mouvement jamais essayés sur un appareil
- **Modding (documentation) :** R.65 et R.66 faites (`docs/MODDING.md`, référence, et `MODDING.en.md` ; `examples/mods/`) ; les blocs JSON marqués des deux guides sont comparés aux fichiers d'exemple par `modding_guide.rs` : les modifier ensemble ; Q-370 et Q-371 ouvertes
- **Art des salles :** R.56 et R.57 faites (`tools/room_art.py` : une composition et une annexe par salle, trois niveaux ; dortoir en veilleuse la nuit, `night` de `godot/effects/room_lights.json`) ; après un changement du dessin, relancer `python3 tools/make_placeholders.py` ; Q-330 ouverte
- **Première impression :** R.60 faite (`ui/title_backdrop.gd`, `tools/make_brand.py`, image de démarrage) ; Q-350 ouverte ; R.61 faite (trois morceaux, fondus dans `audio/audio.gd`) ; musique jamais écoutée ; Q-351 ouverte ; R.62 faite (`store/`, `tools/store_shots.gd`) ; Q-352 ouverte
- **Revue des panneaux :** R.63 et R.64 faites (grandes images de l'aperçu d'amélioration, messages au-dessus des écrans, états vides illustrés, icônes devant les montants)
- **Tâche bloquée :** T1.28 — Build Android (APK arm64-v8a et x86_64, Android 9 minimum, produit et vérifié par son contenu ; reste à vérifier son démarrage sur un appareil ou un émulateur : pas de KVM dans l'environnement de l'agent ; voir `docs/ROADMAP.md`)
- **Prochaine tâche :** T3.14 — Playtest et équilibrage de la phase 3 ; T2.18 (playtest)
- **Points d'attention :**
  - licences (ADR-005) : code GPL-3.0-or-later (`LICENSE`, montré par l'écran Crédits via `tools/make_notices.py`), contenu de `packs/base` CC-BY-SA 4.0 (`packs/base/LICENSE`) ; pas d'en-tête de licence par fichier ;
  - versions figées : Rust 1.100.1, Godot 4.8 (ADR-001), `godot` 0.5.6 avec l'API 4.7, GUT 9.7.1, gdtoolkit 4.8.0 (ADR-010) ; GUT n'a pas encore de version pour Godot 4.8 (la 9.7.1 vise 4.7 et passe) ;
  - le pont (`crates/godot`) : `session.rs`, `snapshot.rs`, `residents.rs`, `tracker.rs`, `queries.rs` et `definitions.rs` sont testés par `cargo test`, `bridge.rs` et la partie `Variant` de `convert.rs` seulement par GUT (`./tools/test_godot.sh`, qui exige Godot : variable `GODOT` ou `godot` dans le `PATH`) ; chaque méthode du pont a un test GUT (`godot/tests/test_bridge_methods.gd`) ; les tests Rust du pont activent `test-support` (dépendance de développement), la bibliothèque chargée par Godot non (pas de commande `test_*` dans les tests GUT) ;
  - nouvelle variante de `Command` ou de `SimEvent` : l'ajouter aux tests de conversion de `crates/godot/src/convert.rs` (les `match` exhaustifs `command_type` et `event_type` ne compilent plus sinon) ;
  - formats des `Dictionary` du pont (instantané, détail de salle, requêtes, définitions) : `docs/ARCHITECTURE.md` § 6 ; toute nouvelle donnée de l'instantané y est documentée ; une requête dont l'UI a besoin est d'abord une fonction du core (`queries.rs`, ou `queries/display.rs` si elle ne sert qu'à l'affichage), puis un nom de `query` ou un champ de l'instantané ; la liste « Manques pour l'interface » de T1.17 est couverte depuis T1.17b ;
  - `main.gd` appelle `get_snapshot()` au début de la partie puis `get_changes()` à chaque frame (signaux `GameEvents.snapshot_received` et `changes_received`) ; il charge `res://../packs` (dossier du dépôt) ; un jeu exporté (fonctionnalité `template`) charge `user://packs`, copié depuis `res://packs` par `PackInstaller` quand l'empreinte change (ADR-012, `accepted`) : avant tout export, lancer `./tools/stage_packs.sh` ;
  - Android (T1.28, `docs/ARCHITECTURE.md` § 8) : APK 64 bits seulement (`arm64-v8a` et `x86_64`, ce dernier pour les émulateurs comme BlueStacks), `minSdk` 28 (Android 9, Q-250), `targetSdk` 36 ; `armv7-linux-androideabi` ne compile pas avec `godot` 0.5.6 (alignement de `RustVariant` sur 32 bits) ; changer le SDK minimum exige le build Gradle (modèle de build dans `godot/android/`, ignoré par git et exclu de `forbidden`, installé par `--install-android-build-template` ; Gradle télécharge depuis `services.gradle.org`, Maven Central — qui peut répondre 429, relancer — et `dl.google.com`) ; l'export Android exige `import_etc2_astc` (activé) ; icône placeholder dans `godot/icons/` ; le job CI `android` et ses étapes d'émulateur (lancement manuel) n'ont jamais tourné ;
  - interface (T1.18 à T1.26 et T1.30 à T1.34, `docs/ARCHITECTURE.md` § 7) : les vues lisent `Main.store` (miroir des instantanés) et agissent par `Main.send_command`, `ask` et `room_detail` ; les écrans passent par `ScreenManager` ; un test GUT qui instancie `main.tscn` met `save_path = ""` (sinon il lit et écrit `user://saves/`) ; aucun pack n'a de son : le crochet `IncidentView.player` ne joue rien, les sons viennent de `godot/audio/` (autoload `Audio`) ; Q-040 (choix provisoires de l'interface : rapport d'absence, pause, alertes, notifications) est ouverte ;
  - les tests GUT fixent la date envoyée au core (`godot/tests/pre_run.gd`, hors de toute saison) : un test d'une saison change `CalendarClock.fixed_date` puis la remet ;
  - toute liste défilante de l'interface est un `TouchScroll`, toute cible fait 48 px au moins (`godot/tests/test_touch.gd` parcourt les écrans : y ajouter tout nouvel écran) ;
  - textes de l'interface dans `godot/localization/ui.csv` ; les fichiers `.translation` générés à côté sont versionnés (relancer l'import de Godot après une modification) ;
  - `godot/addons/gut/` est gardé tel que publié : exclu de gdformat et gdlint, warnings GDScript des addons ignorés par Godot ;
  - la CI (`.github/workflows/ci.yml`, jobs `rust`, `bench`, `bridge` sur trois systèmes, `godot`, `android`) n'a pas encore tourné sur GitHub : seule sa syntaxe YAML a été validée (le téléchargement de Godot et la vérification SHA-512 ont été essayés à la main) ;
  - `schemas/` est généré : après tout changement d'une structure `Raw*`, lancer `cargo run -p openshelter-cli -- schema` ;
  - Q-004 (défaut de `bonus_cells`) et Q-005 (contenu défini par plusieurs packs) sont ouvertes ; le chargeur applique le choix strict ;
  - Q-006 (valeurs du pack `base` non fixées par `GAME_RULES.md` : tables d'incidents, piles bonus, `xp_reward`, amélioration du sas) est ouverte ; le pack `base` applique les choix provisoires qu'elle décrit ;
  - les sprites de `packs/base/assets/` sont des placeholders générés : après un changement des chemins de sprites ou d'icônes dans les données, relancer `python3 tools/make_placeholders.py` ;
  - `crates/core/tests/fixtures/packs/test_unmergeable/` est une copie de `test_minimal` avec une salle `test:lounge` (`mergeable: false`) : à garder alignée sur `test_minimal` ;
  - Q-015 (détails des incidents de salle) et Q-016 (détails des pillards) sont ouvertes ; T1.12 et T1.13 appliquent les choix qu'elles décrivent ;
  - format des packs : `schema_version` 2 depuis T1.13 (suppression de `rules.raid_steal_per_second`) ;
  - sauvegardes : `save_version` 2 (T2.13, migration `migrate_v1_to_v2`) ; tout champ ajouté à `GameState` (hors cache) change le format : une version par phase (`docs/ARCHITECTURE.md` § 5), migration et fixture de l'ancienne version ; Q-017 (version de pack exacte au chargement) est ouverte ;
  - hors ligne (T1.16) : `TickContext::step` et `offline` ; un nouveau système doit utiliser `ctx.step` (pas `TICK`) et dire s'il tourne hors ligne ; Q-018 est ouverte ; le pont expose `catch_up` depuis T1.17 ; hors ligne, l'expérience des collectes est gardée dans `TickContext::offline_xp` et donnée à la fin du rattrapage ; `systems/steady.rs` garde des valeurs d'un pas à l'autre : un système hors ligne qui change moral, santé, membres d'une salle ou aptitudes l'annonce par un événement écouté par `Steady::observe` ;
  - benchmarks (T1.27, T2.13b) : `./tools/bench.sh` échoue si une médiane dépasse le budget PC ; le rattrapage de 24 h coûte 159 millions d'instructions, environ 10 ms (budget PC 20 ms, `docs/PERFORMANCE.md` § 9) : tout ajout au pas hors ligne doit être mesuré (callgrind, plus stable que le temps) ; l'abri de référence (`crates/core/benches/fixtures/reference_save.json`) est généré : un test échoue s'il n'est plus à jour (format de sauvegarde, pack `base`, règles), le régénérer avec `OPENSHELTER_BLESS=1` ;
  - `Resident::aptitudes` est un `AptitudeValues` (`Vec` trié, sauvegardé comme un objet JSON) ; les identifiants de contenu sont partagés avec le registre (`Registry::share_ids`, `GameState::share_ids` au chargement) pour des comparaisons par pointeur (`ContentId::is_same`) : un nouvel identifiant lu à chaque pas devrait l'être aussi ;
  - `Command::TestStartIncident` (et l'erreur `unknown_incident`) n'existe qu'avec la fonction `test-support`, comme `TestAdjustStock` ;
  - le pack `test_minimal` n'a de table d'incidents aléatoires que pour le générateur : un test long qui ne veut pas d'incident aléatoire occupe une autre salle (la cuisine) ;
  - Q-010 (affectation explicite au sas) est ouverte ;
  - Q-050 (départage des ex aequo d'un échange, T1.32) est ouverte : l'ordre d'affectation n'est pas dans l'état, le plus petit identifiant départage ;
  - Q-009 (remboursement d'une salle de plusieurs modules, destruction des monte-charges) est ouverte ;
  - Q-008 (choix de fusion quand les trois salles dépassent 3 modules, salle conservée) est ouverte ;
  - `crates/core/tests/fixtures/packs/test_minimal/` est le pack de test de référence des tests du core (identifiants `test:*`, mêmes valeurs que `base` à sa création, mais indépendant de l'équilibrage) ;
  - `Command::TestAdjustStock` (et son événement et son erreur) n'existe qu'avec la fonction `test-support` ;
  - Q-011 (aptitude de fortune `rules.fortune_aptitude`, état de production à la fusion, arrondi de la fortune moyenne) est ouverte ; T1.07 applique les choix qu'elle décrit ;
  - Q-012 (détails de la pénurie d'énergie) est ouverte ; T1.08 applique les choix qu'elle décrit ; la faim et la soif (§ 2.4) n'agissent sur les résidents qu'avec T1.10 ;
  - `crates/core/tests/prop_invariants.rs` (256 cas de 200 commandes sur 1 h, environ 15 s en debug) : chaque nouvelle commande y est ajoutée ;
  - Q-014 (détails de l'accélération) est ouverte ; T1.11 applique les choix qu'elle décrit ;
  - Q-013 (régénération pendant la faim) est ouverte ; T1.10 applique le choix strict (pas de régénération) ;
  - la durée du cycle de production est recalculée à chaque pas (`systems/production.rs`) : la progression suit donc aussi les changements de moral ;
  - `GameState::max_population_reached` existe depuis T1.02 (déblocage des salles) et suit la population depuis T1.05 ; `announced_population` (T1.14) évite d'annoncer deux fois un déblocage ; en phase 1 la population ne croît jamais, aucun `RoomUnlocked` n'arrive en jeu ;
  - `new_game` crée `starting_population` résidents juste après le sas (identifiant 1) et le premier monte-charge (2) : dans `test_minimal`, les résidents ont les identifiants 3 à 8 et la première salle construite le 9 ;
  - `Simulation::from_save`, `to_save` et `catch_up` arrivent en T1.15 et T1.16 ;
  - `GameState` change à chaque tâche de la phase 1 (salles, monte-charges…) sans migration : aucune sauvegarde n'existe avant T1.15, `save_version` restera 1 jusque-là. `GameState::cache` (grille…) n'est pas sauvegardé et doit être reconstruit au chargement (`rebuild_cache`) ;
  - les fixtures de packs (`crates/core/tests/fixtures/packs/`) sont des dossiers de packs : chacun contient un ou plusieurs packs (`valid_single/test/pack.json`).
- **Combats à l'écran :** R.58 et R.59 faites (`shelter/combat_layer.gd`, `foe_squad.gd`, `foe_painter.gd`) ; Q-340 et Q-341 ouvertes
