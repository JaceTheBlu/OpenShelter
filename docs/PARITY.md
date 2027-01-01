# Matrice de parité

Ce document liste chaque mécanique de Fallout Shelter et son équivalent dans OpenShelter. Les noms propres à Fallout Shelter de la colonne « Référence FS » ne servent qu'à identifier la mécanique : ils ne doivent jamais passer dans le code, les données ou les textes du jeu (`CLAUDE.md` § 2).

Statuts :
- `todo` : pas commencé ;
- `done` : implémenté et testé (tâche de la ROADMAP terminée) ;
- `verified` : vérifié en jeu par un humain, comportement jugé équivalent.

La liste a été établie à partir de la connaissance générale du jeu. Elle doit être vérifiée en jouant à Fallout Shelter (tâche T5.22). Toute mécanique manquante est ajoutée ici avec un nouvel identifiant.

## Phase 1 — Le cœur

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut |
|---|---|---|---|---|---|
| P-001 | Grille en vue en coupe | Grille de l'abri | Grille de 27 × 24 cellules | T1.01 | done |
| P-002 | Construire une salle | Construction | `BuildRoomCommand` | T1.02 | done |
| P-003 | Ascenseurs | Elevator | Monte-charge | T1.02 | done |
| P-004 | Fusion jusqu'à 3 de large | Merge | Fusion 1 à 3 modules | T1.03 | done |
| P-005 | 3 niveaux d'amélioration | Upgrade | 3 niveaux | T1.04 | done |
| P-006 | Détruire une salle | Destroy | Destruction avec remboursement | T1.04 | done |
| P-007 | Trois ressources vitales | Power, Water, Food | Énergie, eau, nourriture | T1.07 | done |
| P-008 | Monnaie | Caps | Piles | T1.07 | done |
| P-009 | Collecte manuelle de la production | Collect | Collecte, piles bonus | T1.07 | done |
| P-010 | Stockage limité | Storage Room | Entrepôt | T1.08 | done |
| P-011 | Pénurie d'énergie qui éteint des salles | Power shortage | Désactivation par distance | T1.08 | done |
| P-012 | Pénurie de nourriture (santé) et d'eau (radiation) | Food / Water shortage | Pareil | T1.08, T1.10 | done |
| P-013 | Sept statistiques | S.P.E.C.I.A.L. | Sept aptitudes (vigor, acuity, stamina, charm, knowledge, dexterity, fortune) | T1.05 | done |
| P-014 | Affectation par glisser-déposer | Drag & drop | Affectation | T1.06, T1.24 | done |
| P-015 | Bonheur | Happiness | Moral | T1.09 | done |
| P-016 | Santé et radiation | Health, Radiation | Santé, radiation | T1.10 | done |
| P-017 | Accélérer la production avec risque | Rush | Accélération | T1.11 | done |
| P-018 | Incendie | Fire | Incendie | T1.12 | done |
| P-019 | Nuisibles | Radroaches, Mole rats | Rats | T1.12 | done |
| P-020 | Pillards qui attaquent la porte | Raiders | Pillards | T1.13 | done |
| P-021 | Porte de l'abri | Vault Door | Porte du sas | T1.13 | done |
| P-022 | Déblocage des salles par population | Unlock by dwellers | Déblocage par population maximale | T1.14 | done |
| P-023 | Logement et limite de population | Living Quarters | Dortoir | T1.05 | done |
| P-024 | Sauvegarde | Save | Sauvegarde JSON | T1.15 | todo |
| P-025 | Progression hors ligne | Offline | Rattrapage plafonné | T1.16 | done |

## Phase 2 — La vie de l'abri

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut |
|---|---|---|---|---|---|
| P-101 | Niveaux 1 à 50 | Dweller level | Niveaux | T2.02 | done |
| P-102 | Santé gagnée selon l'endurance | Endurance HP | Santé selon stamina | T2.02 | done |
| P-103 | Rareté | Common / Rare / Legendary | Commun / rare / légendaire | T2.03 | done |
| P-104 | Salles d'entraînement | Training rooms | Une salle par aptitude | T2.04 | done |
| P-105 | Couples et enfants | Pregnancy, children | Couples, grossesse, enfants | T2.05, T2.06 | done |
| P-106 | Recrutement par la radio | Radio Studio | Radio | T2.07 | done |
| P-107 | Arrivants à la porte | Wasteland wanderers | Résidents errants | T2.08 | done |
| P-108 | Soins | Stimpak, Medbay | Trousse de soin, infirmerie | T2.09 | done |
| P-109 | Anti-radiations | RadAway, Science Lab | Anti-rad, laboratoire | T2.09 | done |
| P-110 | Réanimation | Revive | Réanimation | T2.10 | done |
| P-111 | Expulsion | Evict | Expulsion | T2.11 | done |
| P-112 | Renommer un résident | Rename | Renommage | T2.11 | done |
| P-113 | Salles de production avancées | Nuclear Reactor, Garden, Water Purification | Centrale, serre, purificateur | T2.12 | done |

## Phase 3 — L'équipement

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut |
|---|---|---|---|---|---|
| P-201 | Armes | Weapons | Armes | T3.03 | done |
| P-202 | Tenues avec bonus | Outfits | Tenues | T3.03 | done |
| P-203 | Inventaire limité | Storage capacity | Inventaire | T3.02 | done |
| P-204 | Débris et recyclage | Junk, Scrap | Ferraille, recyclage | T3.04 | done |
| P-205 | Ateliers de fabrication | Weapon / Outfit Workshop | Ateliers | T3.05 | done |
| P-206 | Plans | Recipes | Plans | T3.06 | done |
| P-207 | Thèmes de salles | Theme Workshop | Thèmes | T3.07 | done |

## Phase 4 — L'extérieur

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut |
|---|---|---|---|---|---|
| P-301 | Exploration solo | Wasteland exploration | Exploration | T4.04, T4.05 | done |
| P-302 | Journal d'exploration | Exploration log | Journal | T4.06 | done |
| P-303 | Butin | Loot | Tables de butin | T4.03 | done |
| P-304 | Bureau qui débloque les quêtes | Overseer's Office | Bureau du responsable | T4.07 | done |
| P-305 | Quêtes en équipe sur une carte | Quests | Quêtes | T4.08 | done |
| P-306 | Combat de quête | Quest combat | Combat de quête | T4.09 | done |
| P-307 | Coup critique | Critical hit | Coup critique | T4.09 | done |
| P-308 | Accélérer une attente | Nuka-Cola Quantum | Accélérateur | T4.10 | done |

## Phase 5 — Les compléments

| ID | Mécanique | Référence FS | Équivalent OpenShelter | Tâche | Statut |
|---|---|---|---|---|---|
| P-401 | Animaux | Pets | Animaux | T5.03 | done |
| P-402 | Robots | Mr. Handy | Robots de service | T5.04, T5.05 | done |
| P-403 | Caisses de récompenses | Lunchbox, Pet Carrier | Caisses de ravitaillement | T5.06 | done |
| P-404 | Objectifs quotidiens | Objectives | Objectifs | T5.07 | done |
| P-405 | Mode Survie | Survival Mode | Mode Survie | T5.09 | done |
| P-406 | Visiteur à attraper | Mysterious Stranger | Visiteur rare | T5.10 | done |
| P-407 | Améliorations de la porte | Vault Door upgrades | Porte du sas | T5.11 | done |
| P-408 | Events saisonniers | Halloween, Christmas | Thèmes saisonniers | T5.12 | done |
| P-409 | Notifications | Push notifications | Notifications système | T5.13, T5.19 | todo |
| P-410 | Succès | Achievements | Succès internes au jeu | T5.08 | done |

## Hors parité (volontairement)

| Mécanique | Raison |
|---|---|
| Achats intégrés, packs payants | Projet libre : tout se gagne en jouant |
| Publicités récompensées | Idem |
| Contenus propres à la licence Fallout (personnages, quêtes scénarisées, lieux) | Propriété intellectuelle : remplacés par du contenu original |
