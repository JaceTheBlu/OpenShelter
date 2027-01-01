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

## Phase 2 — Vie de l'abri

| Français | Code / données | Remarque |
|---|---|---|
| Expérience | `xp` | Total gagné depuis l'arrivée |
| Niveau | `level` | 1 à `rules.progression.max_level` |
| Passage de niveau | `level up` (`ResidentLeveledUp`) | |
| Santé gagnée par les niveaux | `health_gained` | Santé max = `base_max_health + health_gained` |
| Rareté | `rarity` (`rarities.json`) | Commun `base:common`, rare `base:rare`, légendaire `base:legendary` |
| Résident légendaire | `legend` (`residents/`) | Personnage nommé, unique, de la rareté la plus haute |
| Rang de rareté | `rank` | 0 = la plus commune |
| Arrivée | `arrival` (`ResidentArrived`, `source`) | Naissance, radio, errant, caisse |
| Résident errant | `wanderer` | Arrive seul au sas |
| Entraînement | `training` | Salle de catégorie `training` |
| Étape de la vie | `stage` (`adult`, `child`) | |
| Enfant | `child` | |
| Parents, apparentés | `parents`, `related` | |
| Rapprochement | `courtship` | Avant la formation d'un couple, dans un dortoir |
| Lien (couple) | `bond` | Couple formé pour `couple_bond_seconds` |
| Grossesse | `pregnancy` | |
| Naissance | `birth` | |
| Recrutement (radio) | `recruitment` | |
| Trousse de soin | `medkit` | Jamais le nom de l'objet de soin de la licence |
| Anti-rad | `antirad` | Idem |
| Tombé (résident à 0 point de santé) | `fallen` | Peut être réanimé |
| Réanimation | `revive` | |
| Retirer un corps | `dismiss` | |
| Expulsion | `evict` | |
| Renommer | `rename` | |

### Salles (pack `base`, phase 2)

| Français | Identifiant |
|---|---|
| Infirmerie | `base:infirmary` |
| Laboratoire | `base:laboratory` |
| Radio | `base:radio` |
| Salle de musculation | `base:weight_room` |
| Poste d'observation | `base:lookout` |
| Salle de cardio | `base:cardio_room` |
| Bibliothèque | `base:library` |
| Salle d'adresse | `base:games_room` |
| Salon | `base:lounge` |
| Salle de jeux | `base:card_room` |
| Centrale | `base:power_station` |
| Purificateur | `base:purifier` |
| Serre | `base:greenhouse` |

## Phase 3 — Équipement

| Français | Code / données | Remarque |
|---|---|---|
| Objet | `item` (`ItemId`) | Genre : `kind` |
| Arme | `weapon` | Dégâts `damage: [min, max]` |
| Tenue | `outfit` | Bonus d'aptitude |
| Débris | `junk` | Ingrédient, se recycle |
| Ferraille | `scrap` (`base:scrap`) | Ressource |
| Recycler | `scrap` (`ScrapItem`) | |
| Inventaire | `inventory` | Objets rangés (non équipés) |
| Ranger, rendre, recevoir | `store`, `give_back`, `receive` | |
| Équiper, déséquiper | `equip`, `unequip` | Emplacements `weapon`, `outfit` |
| Atelier | `workshop` (champ `crafting`) | |
| Fabrication, chantier | `craft` | |
| Recette | `recipe` | |
| Ingrédient | `ingredient` | |
| Plan | `plan` | Débloque une recette ; jamais « blueprint » de la licence |
| Apparence d'un résident | `look` (`SetAppearance`) | Coiffure, couleurs, barbe |
| Salon de coiffure | `hair_salon` (champ `salon`) | Change l'apparence contre des piles |
| Thème de salle | `theme` | Visuel seulement |

### Contenu (pack `base`, phase 3)

| Français | Identifiant |
|---|---|
| Atelier d'armes | `base:weapon_workshop` |
| Atelier de couture | `base:outfit_workshop` |
| Atelier de décoration | `base:theme_workshop` |
| Armes | `base:wrench`, `base:crowbar`, `base:slingshot`, `base:nail_gun`, `base:hunting_bow`, `base:revolver`, `base:carbine`, `base:shotgun`, `base:storm_lance`, `base:ember_rifle`, `base:iron_verdict` |
| Tenues | `base:work_overalls`, `base:lab_coat`, `base:hiking_gear`, `base:apron`, `base:padded_jacket`, `base:formal_suit`, `base:athletic_wear`, `base:scout_cloak`, `base:pioneer_coat`, `base:gambler_vest`, `base:scholar_robe` |
| Débris | `base:copper_wire`, `base:screws`, `base:adhesive_tape`, `base:glass_jar`, `base:fabric_roll`, `base:spring`, `base:gear`, `base:circuit_board` |
| Thèmes | `base:rustic` (Rustique), `base:neon` (Néon), `base:greenery` (Verdure) |

## Phase 4 — Extérieur

| Français | Code / données | Remarque |
|---|---|---|
| Extérieur, dehors | `outside`, `away` | Jamais le nom de la région de la licence |
| Exploration, expédition | `exploration`, `expedition` | Un résident seul |
| Explorateur | `explorer` | |
| Tour (d'exploration) | `round` | 60 s dans `base` |
| Rencontre | `encounter` (`quiet`, `combat`, `find`, `event`) | |
| Trouvaille | `find` | |
| Ennemi | `enemy` | |
| Rappel, retour, arrivée | `recall`, `returning`, `returned` | |
| Journal, entrée, variante | `journal`, `entry`, `variant` | Modèles de phrases |
| Table de butin | `loot table` (`loot_tables/`) | |
| Butin | `loot` | |
| Bureau du responsable | `warden_office` (champ `quest_office`) | Jamais « overseer » |
| Lieu, carte | `location`, `map` | |
| Quête, salle de quête | `quest`, `quest room` | |
| Équipe | `team` (`TeamId`) | 1 à 3 membres |
| Dialogue, option, test | `dialogue`, `option`, `check` | |
| Combat de quête | `quest combat` | |
| Jauge de critique, coup critique | `crit charge`, `critical` | |
| Cible | `target` | |
| Accélérateur | `accelerator` (`base:accelerator`) | Jamais le nom de la boisson de la licence |

### Contenu (pack `base`, phase 4)

| Français | Identifiant |
|---|---|
| Bureau du responsable | `base:warden_office` |
| Ennemis | `base:feral_dog` (Chien errant), `base:scavenger` (Pilleur), `base:burrower` (Fouisseur), `base:rust_crawler` (Rampeur rouillé), `base:marauder` (Maraudeur), `base:ash_stalker` (Rôdeur des cendres), `base:warlord` (Chef de bande) |
| Lieux | `base:dry_well` (Puits asséché), `base:radio_mast` (Antenne relais), `base:sealed_depot` (Dépôt scellé), `base:rail_yard` (Gare de triage), `base:dam` (Barrage) |
| Quêtes | `base:first_steps`, `base:supply_run`, `base:lost_signal`, `base:sealed_depot`, `base:rail_yard`, `base:dam_gates` |

## Phase 5 — Compléments

| Français | Code / données | Remarque |
|---|---|---|
| Animal | `pet` | Objet de genre `pet`, un par résident |
| Bonus d'animal | `bonus` (`xp_gain`, `production_speed`…) | Valeur tirée à la réception |
| Robot de service | `robot` (`RobotId`, `base:service_bot`) | Jamais le nom du robot de la licence |
| Caisse, carte | `crate`, `card` | Jamais le nom de la boîte de la licence |
| Caisse de ravitaillement | `base:supply_crate` | |
| Caisse d'animal | `base:pet_crate` | |
| Garantie (d'une caisse) | `guaranteed` | Rang minimal d'une carte |
| Compteur | `stat` (`StatKey`) | Ce que mesurent les objectifs |
| Objectif quotidien | `objective` (`daily`) | 3 emplacements dans `base` |
| Emplacement d'objectif | `slot` | |
| Nouveau tirage | `reroll` | |
| Succès | `achievement` | Internes au jeu |
| Mode de jeu | `mode` (`base:normal`, `base:survival`) | |
| Mode Survie | `survival` | |
| Modificateur | `modifier` | |
| Visiteur rare | `visitor` | Personnage générique, jamais celui de la licence |
| Amélioration de la porte | `door` (champ du sas) | |
| Saison | `season` | Fête des récoltes `base:harvest_festival`, Nuit la plus longue `base:longest_night`, Retour du printemps `base:spring_return` |
| Occurrence (d'une saison) | `occurrence` | Année de son début |
| Cadeau de saison | `gift` | |
| Décor de saison | `decor` | Clé lue par Godot |
| Date du calendrier | `calendar` (`SetCalendarDate`) | Envoyée par Godot |
| Prévision des notifications | `notification_forecast` | Requête du core |

### Contenu (pack `base`, phase 5)

| Français | Identifiant |
|---|---|
| Animaux | `base:terrier`, `base:tabby_cat`, `base:parrot`, `base:ferret`, `base:raven`, `base:shepherd_dog`, `base:siamese_cat`, `base:tortoise`, `base:owl`, `base:husky`, `base:rabbit`, `base:fox`, `base:snow_owl` |
| Thème de saison | `base:lanterns` (Lanternes) |

## Phase 3 — Équipement

| Français | Code / données | Remarque |
|---|---|---|
| Objet | `item` (`Item`, `items/`) | Arme, tenue ou débris |
| Arme | `weapon` | Ajoute des dégâts au combat |
| Tenue | `outfit` | Ajoute des bonus d'aptitude |
| Débris | `junk` | Ingrédient de fabrication |
| Inventaire | `inventory` | Objets rangés, non équipés |
| Ferraille | `scrap` (`base:scrap`) | Ressource issue du recyclage |
| Recycler | `scrap` (`ScrapItem`) | |
| Atelier | `workshop` (catégorie `crafting`) | Ateliers d'armes, de couture, de décoration |
| Fabrication, chantier | `craft` | Au plus un par atelier |
| Recette | `recipe` | |
| Plan | `plan` | Permet une recette qui le demande |
| Thème de salle | `theme` | Décor, sans effet sur les règles |
| Avertissement de risque | `risk` (`rules.risk`, `expedition_risk`, `quest_risk`) | Avant un départ ; n'interdit rien |
