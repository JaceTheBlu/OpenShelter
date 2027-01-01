# Matrice de parité

Ce document liste chaque mécanique de Fallout Shelter et son équivalent dans OpenShelter. Les noms propres à Fallout Shelter de la colonne « Référence FS » ne servent qu'à identifier la mécanique : ils ne doivent jamais passer dans le code, les données ou les textes du jeu (`CLAUDE.md` § 2).

Statuts (audit R.13, 2027-01-01) :
- `fait` (ancien `done`) : implémenté, avec au moins un test ou un fichier qui le prouve ;
- `partiel` : une partie de la mécanique manque ;
- `absent` : rien dans le jeu ;
- `écart voulu` : le comportement diffère par décision ;
- `verified` : vérifié en jeu par un humain face au jeu de référence. Aucune ligne ne l'est encore.

La liste a été établie à partir de la connaissance générale du jeu de référence, sans y jouer. Les lignes ajoutées par l'audit (P-026, P-027, P-114 à P-116, P-208, P-309, P-310) comme le comportement détaillé des autres restent à vérifier en jouant. La colonne « Preuve ou écart » donne les fichiers (et leurs tests, dans le même fichier ou le fichier `_tests.rs` voisin).

## Phase 1 — Le cœur

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut | Preuve ou écart |
|---|---|---|---|---|---|---|
| P-001 | Grille en vue en coupe | Grille de l'abri | Grille de 27 × 24 cellules | T1.01 | fait | `crates/core/src/model/grid.rs`, `godot/shelter/shelter_view.gd`, `godot/tests/test_shelter_view.gd` |
| P-002 | Construire une salle | Construction | `BuildRoomCommand` | T1.02 | fait | `crates/core/src/commands/build_room.rs`, `godot/tests/test_build_menu.gd` |
| P-003 | Ascenseurs | Elevator | Monte-charge | T1.02 | fait | `crates/core/src/commands/build_elevator.rs` |
| P-004 | Fusion jusqu'à 3 de large | Merge | Fusion 1 à 3 modules | T1.03 | fait | `crates/core/src/commands/merge.rs` |
| P-005 | 3 niveaux d'amélioration | Upgrade | 3 niveaux | T1.04 | fait | `crates/core/src/commands/upgrade_room.rs` ; coûts × 5 (R.12) |
| P-006 | Détruire une salle | Destroy | Destruction avec remboursement | T1.04 | fait | `crates/core/src/commands/destroy_room.rs` |
| P-007 | Trois ressources vitales | Power, Water, Food | Énergie, eau, nourriture | T1.07 | fait | `crates/core/src/systems/consumption.rs` ; cycles × 10 (R.12) |
| P-008 | Monnaie | Caps | Piles | T1.07 | fait | `packs/base/resources.json`, `crates/core/src/commands/collect.rs` |
| P-009 | Collecte manuelle de la production | Collect | Collecte, piles bonus | T1.07 | fait | `crates/core/src/commands/collect.rs`, `crates/core/src/systems/production.rs` |
| P-010 | Stockage limité | Storage Room | Entrepôt | T1.08 | fait | `crates/core/src/systems/storage.rs` |
| P-011 | Pénurie d'énergie qui éteint des salles | Power shortage | Désactivation par distance | T1.08 | écart voulu | `crates/core/src/systems/consumption.rs` ; les salles d'énergie ne sont jamais désactivées (Q-180, encore ouverte) |
| P-012 | Pénurie de nourriture (santé) et d'eau (radiation) | Food / Water shortage | Pareil | T1.08, T1.10 | fait | `crates/core/src/systems/health.rs` |
| P-013 | Sept statistiques | S.P.E.C.I.A.L. | Sept aptitudes (vigor, acuity, stamina, charm, knowledge, dexterity, fortune) | T1.05 | fait | `packs/base/aptitudes.json`, `crates/core/src/systems/production.rs` |
| P-014 | Affectation par glisser-déposer | Drag & drop | Affectation | T1.06, T1.24 | fait | `crates/core/src/commands/assign_resident.rs`, `crates/core/src/commands/swap_resident.rs`, `godot/tests/test_resident_drag_and_list.gd` |
| P-015 | Bonheur | Happiness | Moral | T1.09 | fait | `crates/core/src/systems/morale.rs` |
| P-016 | Santé et radiation | Health, Radiation | Santé, radiation | T1.10 | fait | `crates/core/src/systems/health.rs` ; la radiation ne part qu'avec un anti-rad (Q-185, parité) |
| P-017 | Accélérer la production avec risque | Rush | Accélération | T1.11 | fait | `crates/core/src/commands/rush.rs` |
| P-018 | Incendie | Fire | Incendie | T1.12 | fait | `crates/core/src/systems/incidents.rs`, `godot/tests/test_incidents_display.gd` |
| P-019 | Nuisibles | Radroaches, Mole rats | Rats, scarabées foreurs, sangsues | R.19 | fait | `packs/base/incidents/`, `crates/core/src/systems/infestation.rs` |
| P-020 | Pillards qui attaquent la porte | Raiders | Pillards | T1.13 | fait | `crates/core/src/systems/raids.rs` |
| P-021 | Porte de l'abri | Vault Door | Porte du sas | T1.13 | fait | `crates/core/src/systems/raids.rs`, `packs/base/rooms/entrance.json` |
| P-022 | Déblocage des salles par population | Unlock by dwellers | Déblocage par population maximale | T1.14 | fait | `crates/core/src/systems/unlocks.rs`, `crates/core/tests/base_pack.rs` ; seuils propres au jeu, jusqu'à 95 (R.12) |
| P-023 | Logement et limite de population | Living Quarters | Dortoir | T1.05 | fait | `crates/core/src/state/cache.rs` ; plafond de 200 habitants (R.12, `rules.max_population`) |
| P-024 | Sauvegarde | Save | Sauvegarde JSON | T1.15 | fait | `crates/core/src/save/codec.rs`, `crates/core/tests/save_roundtrip.rs`, `godot/platform/save_storage.gd`, `godot/tests/test_save_recovery.gd` (T1.15, R.06) |
| P-025 | Progression hors ligne | Offline | Rattrapage plafonné | T1.16 | fait | `crates/core/src/offline.rs`, `godot/ui/offline_report_screen.gd` |
| P-026 | Autres attaques de la porte | Deathclaws, Feral ghouls | Rafleurs de vivres, second type de pillards | R.19 | fait | `packs/base/incidents/gleaners.json`, `crates/core/src/systems/raids.rs` ; des pillards, pas de créatures |
| P-027 | Nuisibles sortant de la terre à côté d'une salle | Mole rats | Apparition selon la position (bord, étage le plus profond) | R.19 | fait | `crates/core/src/systems/infestation.rs` et `infestation_tests.rs` |

## Phase 2 — La vie de l'abri

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut | Preuve ou écart |
|---|---|---|---|---|---|---|
| P-101 | Niveaux 1 à 50 | Dweller level | Niveaux | T2.02 | fait | `crates/core/src/systems/progression.rs` |
| P-102 | Santé gagnée selon l'endurance | Endurance HP | Santé selon stamina | T2.02 | fait | `crates/core/src/systems/progression.rs` |
| P-103 | Rareté | Common / Rare / Legendary | Commun / rare / légendaire | T2.03 | fait | `crates/core/src/systems/resident_factory.rs`, `packs/base/rarities.json` ; les personnages nommés sont la ligne P-309 |
| P-104 | Salles d'entraînement | Training rooms | Une salle par aptitude | T2.04 | fait | `crates/core/src/systems/training.rs`, `godot/tests/test_family_and_training.gd` |
| P-105 | Couples et enfants | Pregnancy, children | Couples, grossesse, enfants | T2.05, T2.06 | fait | `crates/core/src/systems/family.rs` |
| P-106 | Recrutement par la radio | Radio Studio | Radio | T2.07 | fait | `crates/core/src/systems/recruitment.rs` |
| P-107 | Arrivants à la porte | Wasteland wanderers | Résidents errants | T2.08 | fait | `crates/core/src/systems/recruitment.rs`, `godot/ui/arrival_screen.gd` |
| P-108 | Soins | Stimpak, Medbay | Trousse de soin, infirmerie | T2.09 | fait | `crates/core/src/commands/use_medkit.rs` |
| P-109 | Anti-radiations | RadAway, Science Lab | Anti-rad, laboratoire | T2.09 | fait | `crates/core/src/commands/use_antirad.rs` |
| P-110 | Réanimation | Revive | Réanimation | T2.10 | écart voulu | `crates/core/src/commands/revive_resident.rs` ; refusée quand l'abri est plein (Q-185), corps gardés sans limite de temps à vérifier en jouant |
| P-111 | Expulsion | Evict | Expulsion | T2.11 | fait | `crates/core/src/commands/evict_resident.rs` |
| P-112 | Renommer un résident | Rename | Renommage | T2.11 | fait | `crates/core/src/commands/rename_resident.rs` |
| P-113 | Salles de production avancées | Nuclear Reactor, Garden, Water Purification | Centrale, serre, purificateur | T2.12 | fait | `packs/base/rooms/power_station.json`, `packs/base/rooms/greenhouse.json`, `packs/base/rooms/purifier.json`, `crates/core/tests/base_pack.rs` |
| P-114 | Salle qui produit nourriture et eau à la fois | Nuka-Cola Bottler | Jardin hydroponique : nourriture et eau | R.21 | fait | `packs/base/rooms/hydroponics.json`, `crates/core/src/commands/collect.rs`, `godot/ui/collect_gauges.gd` |
| P-115 | Changer l'apparence d'un résident | Barbershop | Aucun : apparence tirée de l'identifiant | — | absent | `godot/shelter/resident_view.gd` |
| P-116 | Nommer son abri | Vault number | Aucun | — | absent | `crates/core/src/simulation.rs` (`NewGameOptions`) |

## Phase 3 — L'équipement

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut | Preuve ou écart |
|---|---|---|---|---|---|---|
| P-201 | Armes | Weapons | Armes | T3.03 | fait | `crates/core/src/commands/equip_item.rs`, `crates/core/src/systems/equipment_tests.rs` |
| P-202 | Tenues avec bonus | Outfits | Tenues | T3.03 | fait | `crates/core/src/commands/equip_item.rs`, `crates/core/src/systems/equipment_tests.rs` |
| P-203 | Inventaire limité | Storage capacity | Inventaire | T3.02 | fait | `crates/core/src/systems/inventory.rs`, `godot/tests/test_inventory.gd` |
| P-204 | Débris et recyclage | Junk, Scrap | Ferraille, recyclage | T3.04 | fait | `crates/core/src/commands/scrap_item.rs` ; la vente est la ligne P-208 |
| P-205 | Ateliers de fabrication | Weapon / Outfit Workshop | Ateliers | T3.05 | fait | `crates/core/src/systems/crafting_tests.rs`, `godot/tests/test_workshop.gd` |
| P-206 | Plans | Recipes | Plans | T3.06 | fait | `crates/core/src/systems/crafting.rs`, `godot/ui/workshop/plans_screen.gd` |
| P-207 | Thèmes de salles | Theme Workshop | Thèmes | T3.07 | fait | `crates/core/src/commands/set_room_theme.rs`, `packs/base/themes/` |
| P-208 | Vendre un objet contre de la monnaie | Sell | Vente contre des piles, valeur par rareté | R.17 | fait | `crates/core/src/commands/sell_item.rs`, `godot/ui/inventory/item_sale.gd`, `godot/tests/test_inventory.gd` |

## Phase 4 — L'extérieur

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut | Preuve ou écart |
|---|---|---|---|---|---|---|
| P-301 | Exploration solo | Wasteland exploration | Exploration | T4.04, T4.05 | fait | `crates/core/src/systems/exploration_tests.rs`, `godot/tests/test_exploration_ui.gd` |
| P-302 | Journal d'exploration | Exploration log | Journal | T4.06 | fait | `crates/core/src/systems/journal.rs` |
| P-303 | Butin | Loot | Tables de butin | T4.03 | fait | `crates/core/src/systems/loot.rs`, `packs/base/loot_tables/` |
| P-304 | Bureau qui débloque les quêtes | Overseer's Office | Bureau du responsable | T4.07 | fait | `packs/base/rooms/warden_office.json`, `crates/core/src/systems/quests_tests.rs` |
| P-305 | Quêtes en équipe sur une carte | Quests | Quêtes | T4.08, R.18 | fait | `crates/core/src/systems/quests_tests.rs`, `godot/tests/test_quests_ui.gd`, `packs/base/quests/` |
| P-306 | Combat de quête | Quest combat | Combat de quête | T4.09 | fait | `crates/core/src/systems/quest_combat_tests.rs` |
| P-307 | Coup critique | Critical hit | Coup critique | T4.09 | fait | `crates/core/src/commands/quest_critical.rs`, `crates/core/src/systems/quest_combat_tests.rs`, `godot/ui/quest_combat/crit_indicator.gd` |
| P-308 | Accélérer une attente | Nuka-Cola Quantum | Accélérateur | T4.10 | fait | `crates/core/src/commands/use_accelerator_tests.rs` |
| P-309 | Résidents légendaires uniques, nommés | Legendary dwellers | Dix résidents légendaires nommés, jamais en double | R.20 | fait | `packs/base/residents/`, `crates/core/src/systems/legends.rs` et `legends_tests.rs` |
| P-310 | Quêtes nombreuses et renouvelées | Daily and weekly quests | Vingt-six quêtes, dont dix « du jour » en rotation | R.18 | fait | `crates/core/src/queries/quests.rs`, `packs/base/quests/` ; pas de quêtes hebdomadaires |

## Phase 5 — Les compléments

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut | Preuve ou écart |
|---|---|---|---|---|---|---|
| P-401 | Animaux | Pets | Animaux | T5.03 | fait | `crates/core/src/systems/pets_tests.rs`, `godot/tests/test_phase5_items.gd` |
| P-402 | Robots | Mr. Handy | Robots de service | T5.04, T5.05 | fait | `crates/core/src/systems/robots_tests.rs`, `godot/tests/test_phase5_items.gd` |
| P-403 | Caisses de récompenses | Lunchbox, Pet Carrier | Caisses de ravitaillement | T5.06 | fait | `crates/core/src/systems/crates_tests.rs`, `godot/ui/crates/crate_reveal.gd` |
| P-404 | Objectifs quotidiens | Objectives | Objectifs | T5.07 | fait | `crates/core/src/systems/objectives_tests.rs`, `godot/tests/test_phase5_ui.gd` |
| P-405 | Mode Survie | Survival Mode | Mode Survie | T5.09 | fait | `crates/core/src/systems/modes_tests.rs`, `packs/base/modes.json` |
| P-406 | Visiteur à attraper | Mysterious Stranger | Visiteur rare | T5.10 | fait | `crates/core/src/systems/visitor_tests.rs`, `godot/shelter/visitor_layer.gd` |
| P-407 | Améliorations de la porte | Vault Door upgrades | Porte du sas | T5.11 | fait | `crates/core/src/commands/upgrade_room.rs`, `crates/core/src/systems/raids.rs` |
| P-408 | Events saisonniers | Halloween, Christmas | Thèmes saisonniers | T5.12 | fait | `crates/core/src/systems/seasons_tests.rs`, `godot/shelter/season_decor.gd` |
| P-409 | Notifications | Push notifications | Notifications système | T5.13, T5.19 | partiel | `crates/core/src/queries/notifications_tests.rs` : prévision et pont faits (T5.13, T5.16) ; aucune notification du système (T5.19, attend ADR-013) |
| P-410 | Succès | Achievements | Succès internes au jeu | T5.08 | fait | `crates/core/src/systems/objectives_tests.rs` |

## Hors parité (volontairement)

| Mécanique | Raison |
|---|---|
| Achats intégrés, packs payants | Projet libre : tout se gagne en jouant |
| Publicités récompensées | Idem |
| Contenus propres à la licence Fallout (personnages, quêtes scénarisées, lieux) | Propriété intellectuelle : remplacés par du contenu original |

## Reste à faire pour la parité

Bilan : 71 mécaniques, dont 58 faites, 4 partielles, 7 absentes et 2 écarts voulus. Aucun manque n'est trivial (chacun demande une règle, un champ ou du contenu) : rien n'a été codé pendant l'audit.

| Priorité | Manque | Lignes | Ce qu'il faut |
|---|---|---|---|
| 1 | Notifications du système | P-409 | décision humaine sur ADR-013, puis T5.19 |
| 1 | Vente d'objets | P-208 | Vendre un objet contre de la monnaie | Sell | Vente contre des piles, valeur par rareté | R.17 | fait | `crates/core/src/commands/sell_item.rs`, `godot/ui/inventory/item_sale.gd`, `godot/tests/test_inventory.gd` |
| 1 | Volume de quêtes et renouvellement | P-305, P-310 | surtout du contenu ; une règle de rotation quotidienne |
| 2 | Variété des menaces (porte et nuisibles) | P-019, P-026, P-027 | nouveaux types d'incident, dont un déclenché par la position |
| 2 | Résidents légendaires nommés | P-309 | format de données, sources (quêtes, caisses), textes originaux |
| 2 | Salle à deux ressources | P-114 | `production` à plusieurs ressources |
| 3 | Apparence des résidents | P-115 | champ dans l'état (migration), salle ou écran |
| 3 | Nom de l'abri | P-116 | champ dans l'état (migration), écran de nouvelle partie |

Hors mécaniques, avant la 1.0 : vérification en jeu de chaque ligne (`verified`), playtest et équilibrage (T5.21).
