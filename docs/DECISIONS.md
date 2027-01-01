# Décisions techniques (ADR)

Chaque décision structurante est notée ici. Format : contexte, décision, conséquences, statut (`proposed`, `accepted`, `superseded by ADR-xxx`).
Un agent peut **proposer** un ADR (statut `proposed`). Seul un humain le passe à `accepted`. Un ADR `proposed` ne doit pas être appliqué dans le code.

---

## ADR-001 — Simulation en Rust, affichage en Godot 4
- **Statut :** accepted (remplace la version « tout GDScript » du 2026-12-30)
- **Contexte :** les modèles d'IA qui écriront la majorité du code commettent des erreurs de typage, d'état partagé et de logique. Le jeu est très chargé en interface (menus, listes, panneaux).
- **Décision :**
  - la simulation est une bibliothèque **Rust** pure (`openshelter-core`), compilée et testée sans Godot ;
  - l'affichage et l'interface sont faits dans **Godot 4** (GDScript typé), qui charge la simulation par **GDExtension** (`openshelter-godot`, godot-rust) ;
  - un outil en ligne de commande (`openshelter-cli`) valide les packs et simule sans affichage.
- **Pourquoi :** le compilateur Rust et clippy bloquent beaucoup d'erreurs avant l'exécution ; le core est réutilisable (serveur, outils de modding, WebAssembly) ; Godot reste le plus efficace pour l'interface. Écarté : tout Godot (moins de garanties, simulation liée au moteur), tout Rust avec Bevy (interface laborieuse, API instable).
- **Versions :** Rust stable **1.100.1** figé dans `rust-toolchain.toml` (T0.01, édition 2024, `rust-version = "1.100.1"`) ; Godot **4.8** stable (build officiel `4.8.stable.official.6b1d9928d`) figé dans `.godot-version` (T0.11) ; `tools/test_godot.sh` refuse un autre Godot. Toute montée de version = ADR dédié + PR qui ne fait que ça.

## ADR-002 — Contenu en JSON, schémas générés
- **Statut :** accepted
- **Contexte :** les moddeurs doivent pouvoir écrire du contenu sans outil ni connaissance de Rust ou de Godot.
- **Décision :** fichiers JSON dans `packs/`, lus par `serde` (`deny_unknown_fields`). Les JSON Schema de `schemas/` sont **générés** depuis les structures Rust (`schemars`), jamais écrits à la main ; la CI vérifie qu'ils sont à jour. Validation complète par `openshelter-cli validate`.
- **Conséquences :** une seule source de vérité pour le format (le code), documentée dans `docs/DATA_FORMAT.md`. Pas de commentaires dans le JSON.

## ADR-003 — Séparation core / pont / affichage
- **Statut :** accepted
- **Décision :** voir `docs/ARCHITECTURE.md` § 1. Le core ne connaît pas Godot ; le pont ne contient aucune règle ; Godot ne contient aucune règle.
- **Conséquences :** le pont est un peu verbeux (conversions), en échange de tests simples et d'un moteur réutilisable.

## ADR-004 — Entiers pour les quantités, le temps et les probabilités
- **Statut :** accepted
- **Décision :** `Milli(i64)`, `Ms(u64)`, `Bp(u32)` ; aucun flottant dans le core ; règles d'arrondi dans `docs/GAME_RULES.md` § 0.
- **Pourquoi :** déterminisme sur toutes les plateformes (y compris pour un futur multijoueur), pas d'erreurs d'arrondi accumulées.

## ADR-005 — Licences
- **Statut :** accepted (décision du porteur du projet, 2027-01-01, appliquée en R.34)
- **Contexte :** OpenTTD est sous GPL-2.0, ce qui garantit que les forks restent libres.
- **Décision :** code sous GPL-3.0-or-later (texte : `LICENSE`) ; contenu du pack de base sous CC-BY-SA 4.0 (texte : `packs/base/LICENSE`) ; assets tiers acceptés en CC0, CC-BY, CC-BY-SA, OFL.
- **Écarté :** code sous MIT ou MIT/Apache-2.0 (usage courant en Rust, autorise des forks fermés).
- **Conséquences :** `cargo deny` vérifie que les dépendances sont compatibles avec la licence choisie. Pas d'en-tête de licence dans les fichiers sources. Les assets générés par le projet déjà publiés en CC0 (`CREDITS.md`) le restent (Q-240). Le jeu livré montre la GPL dans l'écran Crédits ; le texte de la CC-BY-SA voyage avec le pack.

## ADR-006 — Langues du projet
- **Statut :** accepted
- **Décision :** code, commentaires et commits en anglais ; documentation en français ; textes du jeu localisés (fr, en au minimum).

## ADR-007 — Parité de gameplay sans contenu de la licence
- **Statut :** accepted
- **Décision :** toutes les mécaniques de Fallout Shelter sont reproduites avec des noms, textes, graphismes, sons et valeurs originaux. Liste des termes interdits dans `CLAUDE.md` § 2, vérifiée automatiquement en CI (`openshelter-cli forbidden`, T0.06).

## ADR-008 — Outils de qualité
- **Statut :** accepted
- **Décision :**
  - Rust : `rustfmt`, `clippy` (`-D warnings`, `pedantic`), `cargo test`, `cargo-deny` (licences, sources, doublons), `cargo-llvm-cov` (couverture, informatif) ;
  - Godot : GUT (tests de fumée), gdtoolkit (`gdformat`, `gdlint`), versions figées ;
  - CI : GitHub Actions.

## ADR-009 — Pas de simulation fixe de 100 ms
- **Statut :** accepted
- **Décision :** pas fixe de 100 ms de jeu, accumulateur dans `Simulation::advance()`, ordre des systèmes figé (`docs/ARCHITECTURE.md` § 3.3). Les systèmes lents tournent tous les N pas (constantes dans `constants.rs`).

## ADR-010 — Pont GDExtension avec godot-rust (gdext)
- **Statut :** accepted
- **Contexte :** godot-rust (crate `godot`) est la liaison Rust officieuse de référence pour Godot 4. Elle est encore en version 0.x : l'API change entre versions mineures.
- **Décision :**
  - version exacte figée dans `Cargo.toml` (`godot = "=0.x.y"`, T0.11), compatible avec la version de Godot de `.godot-version` ;
  - **figé en T0.11 : `godot = "=0.5.6"`** avec la fonction `api-4-7` (niveau d'API le plus récent livré par cette version ; une extension compilée pour l'API 4.7 tourne sur Godot 4.8 par compatibilité ascendante, vérifié par les tests GUT : `API v4.7, runtime v4.8`). `godot/openshelter.gdextension` déclare `compatibility_minimum = 4.7` ;
  - outils Godot figés en T0.11 : **GUT 9.7.1** (`godot/addons/gut/`, copié tel quel depuis le tag `v9.7.1` de `github.com/bitwes/Gut`, licence MIT ; GUT n'a pas encore de version pour Godot 4.8, la 9.7.1 vise 4.7 et passe sur 4.8 ; seuls ses fichiers `.import` ont été réécrits par l'import de Godot 4.8) et **gdtoolkit 4.8.0** (`requirements-dev.txt`) ;
  - le pont expose **une seule classe** (`SimulationBridge`) et des types Godot simples (`int`, `String`, `Dictionary`, `Array`) ; les commandes et événements passent par leur sérialisation `serde` ;
  - toute la surface godot-rust est confinée dans `crates/godot`, pour qu'une montée de version ne touche que ce crate.
- **Conséquences :** si godot-rust devient inutilisable, le pont peut être remplacé (par exemple par un échange JSON via une API C) sans toucher au core.

## ADR-011 — Dépendances autorisées
- **Statut :** accepted
- **Règle :** seules ces dépendances sont autorisées. Toute autre exige un nouvel ADR.

| Crate | Où | Usage |
|---|---|---|
| `serde`, `serde_json` (feature `arbitrary_precision`) | core, cli, pont | Données, sauvegardes, commandes |
| `schemars` | core | Génération des JSON Schema |
| `thiserror` | core, pont | Enums d'erreur |
| `rand_core`, `rand_chacha` | core | Générateur `SimRng` |
| `log` | core, cli, pont | Journalisation |
| `godot` (gdext) | pont uniquement | GDExtension |
| `clap` | cli | Arguments en ligne de commande |
| `anyhow` | cli uniquement | Erreurs du binaire |
| `env_logger` | cli | Sortie des journaux |
| `proptest`, `insta` | dev | Tests de propriété, snapshots |
| `criterion` | dev | Benchmarks |

Addons Godot tiers : GUT uniquement (`godot/addons/openshelter_notifications/` est du code du projet, ADR-013). Outils : `cargo-deny`, `cargo-llvm-cov`, `cargo-ndk` (Android), gdtoolkit.

Greffon Android (ADR-013), compilation seulement, rien d'ajouté au jeu livré : bibliothèque Android de Godot `org.godotengine:godot:4.8.0.stable` (Maven Central, `compileOnly`, à monter avec `.godot-version`), plugin Gradle Android `com.android.library` 8.13.2 (celui du modèle de build de Godot 4.8), Gradle 8.13 ou plus (essayé : 8.14.9).

## ADR-012 — Packs d'un jeu exporté (Android d'abord)
- **Statut :** accepted (décision du porteur du projet, appliquée en T1.28)
- **Contexte :** `main.gd` charge `res://../packs` (dossier du dépôt) et le core lit les packs avec `std::fs` (`data/loader.rs`). Dans un APK, le projet est dans l'archive : ni le dossier `packs/` du dépôt ni les fichiers de `res://` ne sont lisibles par `std::fs`.
- **Options :**
  1. inclure les packs dans le projet exporté (copie de `packs/` sous `godot/` à l'export, ou lien), puis les recopier de `res://` vers `user://packs/` au premier lancement (et à chaque changement de version) avant `load_packs` ; le core ne change pas ;
  2. faire lire les fichiers au pont par `FileAccess` de Godot et passer leur texte au core (nouvelle fonction du core qui charge depuis des textes) ; aucune copie, mais le chargeur du core change ;
  3. intégrer le pack `base` dans la bibliothèque (`include_str!`) ; écarté d'avance : contraire au modding.
- **Décision :** option 1.
  - Avant l'export, `tools/stage_packs.sh` copie `packs/` dans `godot/packs/` (ignoré par git : les sources ne sont pas dupliquées dans le dépôt), écrit `godot/packs/packs_hash.txt` (SHA-256 des chemins et contenus de tous les fichiers des packs) et donne à chaque fichier non JSON un `.import` à l'importeur `keep` : l'export le garde tel quel (une image reste un PNG lisible depuis `user://packs`). Les préréglages d'export prennent ces fichiers par le filtre d'inclusion `packs/*`.
  - Au lancement d'un jeu exporté (fonctionnalité `template`) qui contient `res://packs/packs_hash.txt`, `main.gd` appelle `PackInstaller.install()` (`godot/platform/pack_installer.gd`) : si `user://packs` n'existe pas ou n'a pas la même empreinte, il est remplacé par une copie de `res://packs` (sans les `.import`, empreinte écrite en dernier : une copie interrompue est refaite). Le pont reçoit le chemin absolu `ProjectSettings.globalize_path("user://packs")`.
  - Dans l'éditeur et sur PC depuis les sources, rien ne change : `res://../packs`.
  - Le core ne change pas (`std::fs` sur un vrai dossier).

## ADR-013 — Notifications locales sur mobile
- **Statut :** accepted (option 1, décision du porteur du projet, 2027-01-01, appliquée en T5.19)
- **Contexte :** la parité demande des notifications du système quand le jeu est en arrière-plan (P-409 : production prête, explorateur rentré…). Le core fournit seulement la prévision (`notification_forecast`, `docs/GAME_RULES.md` § 12.9), sans horloge ni accès au système. Godot 4.8 n'a pas d'API de notifications locales sur Android : il faut un greffon Android (code Java ou Kotlin appelé par `Engine.get_singleton`), donc une nouvelle dépendance (`CLAUDE.md` § 2.6).
- **Options :**
  1. écrire un petit greffon Android dans le dépôt (`godot/android/plugins/notifications/`, `AlarmManager` et `NotificationManager`, licence du projet), sans dépendance tierce ; desktop : aucune notification (le jeu tourne) ;
  2. utiliser un greffon communautaire publié (licence MIT ou compatible), figé par version, listé dans ADR-011 ;
  3. pas de notifications (P-409 hors parité).
- **Décision :** option 1 (pas de code tiers, surface minimale : programmer et annuler des notifications à un délai donné, demander la permission `POST_NOTIFICATIONS` d'Android 13 et plus). La partie core et pont (T5.13, T5.16) ne dépend pas de cette décision ; seule T5.19 l'attend.
- **Application (T5.19, R.35) :**
  - source : `godot/android/plugins/notifications/` (projet Gradle, Java, greffon Android v2 ; `.gdignore` sur `godot/android/plugins/`), construit par `tools/build_android_plugin.sh` (appelé par `tools/build.sh android`) ;
  - `godot/addons/openshelter_notifications/` : extension d'export écrite par le projet, activée dans `project.godot`, qui ajoute l'AAR (`bin/`, ignoré par git) à tout export Android ;
  - alarmes inexactes (`setAndAllowWhileIdle`), donc aucune permission d'alarme exacte ; une notification peut arriver en retard ; un redémarrage de l'appareil les perd (pas de `RECEIVE_BOOT_COMPLETED`).
