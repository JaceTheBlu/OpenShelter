# Glossaire

Vocabulaire du projet : terme français utilisé dans la documentation et le jeu (pack provisoire), identifiant anglais utilisé dans le code et les données. Les noms du pack provisoire sont volontairement génériques.

## Termes généraux

| Français | Code / données | Remarque |
|---|---|---|
| Abri | `shelter` | Jamais « vault » |
| Résident | `resident` | Jamais « dweller » |
| Salle | `room` | |
| Module | `module` | Une salle fait 1 à 3 modules de 3 cellules |
| Cellule | `cell` | Unité de la grille (`grid cell`). À ne pas confondre avec la monnaie `cells` |
| Monte-charge | `elevator` | |
| Sas d'entrée | `entrance` | |
| Porte du sas | `door` | |
| Étage | `floor` | 0 en haut |
| Colonne | `column` | |
| Fusion | `merge` | |
| Amélioration | `upgrade` | |
| Accélération | `rush` | |
| Collecte | `collect` | |
| Cycle de production | `cycle` | Une salle prête (`ready`) attend la collecte |
| Moral | `morale` | Équivalent du bonheur |
| Sexe | `sex` (`female`, `male`) | Tiré à 50/50 à la génération |
| Capacité de population | `population_capacity` | Base + dortoirs |
| Population maximale atteinte | `max_population_reached` | Sert aux déblocages |
| Santé | `health` | |
| Radiation | `radiation` | |
| Aptitude | `aptitude` | Jamais « stat » ni « special » dans les noms |
| Incident | `incident` | |
| Pillards | `raiders` | Terme générique autorisé |
| Pénurie | `shortage` | |
| Progression hors ligne | `offline catch-up` | |
| Pack | `pack` | |
| Définition | `def` | Suffixe `*Def` |
| Pas de simulation | `tick` | 100 ms |
| Simulation (bibliothèque Rust) | `openshelter-core` | Aussi « le core » |
| Pont | `openshelter-godot`, `SimulationBridge` | Couche GDExtension |
| Instantané (complet, incrémental) | `snapshot` (`get_snapshot`), `changes` (`get_changes`, `Tracker`) | Vue de la partie envoyée à l'affichage ; l'incrémental ne contient que ce qui a changé |
| Points de base | `Bp` | 10 000 = 100 % |
| Responsable de l'abri | `warden` | Jamais « overseer » |

## Ressources (pack `base`)

| Français | Identifiant |
|---|---|
| Énergie | `base:power` |
| Eau | `base:water` |
| Nourriture | `base:food` |
| Piles (monnaie) | `base:cells` |
| Trousse de soin | `base:medkit` |
| Anti-rad | `base:antirad` |
| Accélérateur | `base:accelerator` |
| Ferraille | `base:scrap` |

## Aptitudes (pack `base`)

| Français | Identifiant | Abréviation FR | Abréviation EN |
|---|---|---|---|
| Vigueur | `base:vigor` | VIG | VIG |
| Acuité | `base:acuity` | ACU | ACU |
| Endurance | `base:stamina` | END | STA |
| Charme | `base:charm` | CHA | CHA |
| Savoir | `base:knowledge` | SAV | KNO |
| Dextérité | `base:dexterity` | DEX | DEX |
| Fortune | `base:fortune` | FOR | FOR |

## Salles (pack `base`, phase 1)

| Français | Identifiant |
|---|---|
| Sas d'entrée | `base:entrance` |
| Dortoir | `base:dormitory` |
| Générateur | `base:generator` |
| Station d'eau | `base:water_plant` |
| Cuisine | `base:kitchen` |
| Entrepôt | `base:storage` |

## Incidents (pack `base`, phase 1)

| Français | Identifiant |
|---|---|
| Incendie | `base:fire` |
| Rats | `base:rats` |
| Pillards | `base:raiders` |
