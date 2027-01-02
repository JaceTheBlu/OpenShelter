# Questions ouvertes

Quand une règle de jeu, un format ou un comportement n'est pas spécifié, **on ne l'invente pas** : on ajoute une entrée ici et on s'arrête sur cette partie de la tâche. Un humain ou un modèle de conception répond, puis reporte la réponse dans le document concerné (`GAME_RULES.md`, `DATA_FORMAT.md`…) et passe l'entrée en `answered`.

Format :

```
## Q-156 — Caisses, objectifs et modes : points que la règle ne précise pas

- Statut : open
- Posée par : T5.06, T5.07, T5.09 (2027-01-01)
- Contexte : § 12.3, 12.4 et 12.7 ne disent pas comment arrivent les résidents tirés d'une caisse, ce qu'est une « carte », ce qui est gardé quand le mode normal est choisi à la main, ni ce que devient un objectif de saison quand elle finit.
- Options envisagées : les plus simples et les plus strictes.
- Réponse : provisoirement : résidents et robots d'une caisse arrivent avec l'origine `crate`, sans ligne de journal ; une carte réunit les résultats d'un tirage de la table ; un mode choisi explicitement est gardé tel quel ; un objectif de saison garde son emplacement après la fin de la saison.
- Reporté dans : `crates/core/src/systems/crates.rs`, `systems/objectives.rs`, `simulation.rs`

## Q-155 — Prévision des notifications : trajets et robots

- Statut : open
- Posée par : T5.13 (2027-01-01)
- Contexte : § 12.9 liste les genres sans préciser quels trajets d'équipe ni si un robot parti seul est prévu.
- Options envisagées et choix appliqués : `quest_arrived` couvre l'aller et le retour ; `robot_returned` couvre aussi un robot encore dehors (il rentre seul à sa durée maximale) ; `production_ready` seulement pour un cycle commencé et non en pause.
- Réponse : provisoirement les choix ci-dessus.
- Reporté dans : `crates/core/src/queries/notifications.rs`

## Q-154 — Mode et porte du sas

- Statut : open
- Posée par : T5.09 (2027-01-01)
- Contexte : § 12.5, `incident_damage` multiplie les dégâts des incidents « (résidents et robots) » ; les pillards à la porte utilisent aussi `damage_per_second`.
- Options envisagées et choix appliqués : la porte n'est pas multipliée (lecture stricte).
- Réponse : provisoirement ce choix.
- Reporté dans : `crates/core/src/systems/combat.rs`

## Q-153 — Compteurs d'objectifs : quand ils avancent

- Statut : open
- Posée par : T5.07 (2027-01-01)
- Contexte : § 12.4 dit que les compteurs mesurent les objectifs ; rien pour un contenu sans objectif, ni pour les récompenses des succès.
- Options envisagées et choix appliqués : (a) les compteurs ne sont tenus que si un pack définit un objectif ; (b) ce qu'une récompense de succès apporte (habitants, recyclage) est compté dans le même pas ; (c) un emplacement sans objectif possible reste vide et est retiré au pas suivant.
- Réponse : provisoirement les choix ci-dessus.
- Reporté dans : `crates/core/src/systems/{stats,objectives}.rs`

## Q-152 — Robots : points que la règle ne précise pas

- Statut : open
- Posée par : T5.04 (2027-01-01)
- Contexte : `GAME_RULES.md` § 12.2 ne dit pas tout.
- Options envisagées et choix appliqués : (a) un robot ne combat pas des pillards encore à la porte du sas (ils ne sont dans aucune salle) ; (b) le coup qui résout un incident ne blesse plus le robot, comme pour les résidents ; (c) `out_of_grid` d'un étage hors grille indique la colonne 0.
- Réponse : provisoirement les choix ci-dessus.
- Reporté dans : `crates/core/src/systems/robots.rs`

## Q-151 — Animaux : points que la règle ne précise pas

- Statut : open
- Posée par : T5.03 (2027-01-01)
- Contexte : `GAME_RULES.md` § 12.1 ne dit pas tout des effets.
- Options envisagées et choix appliqués (le plus simple et le plus strict) : (a) `child_rarity` : les poids des enfants sont petits (95 / 5 / 0) et un arrondi vers le bas annulerait l'animal ; les poids sont mis à l'échelle en proportion exacte (× 10 000 pour le rang 0, × (10 000 + v) au-delà). (b) `production_speed` ne vaut que pour les salles de production (§ 4.1), pas pour la radio. (c) `damage_resist` réduit aussi les dégâts des événements d'exploration et des salles de quête ; `radiation_resist` ne réduit pas la radiation des événements, seulement la soif et les tours. (d) Soif : le bonus divise le débit horaire avant la répartition par seconde (diviser chaque part arrondirait presque toujours à zéro). (e) Hors ligne, l'expérience des collectes est donnée en une fois : l'arrondi de `xp_gain` porte sur le total et peut différer de quelques points du jeu en direct. (f) Un animal pris comme ingrédient d'une recette puis rendu par l'annulation perd sa valeur ; aucun pack ne le fait.
- Réponse : provisoirement les choix ci-dessus.
- Reporté dans : `crates/core/src/systems/`

## Q-150 — Caisses et robots : blocs de règles obligatoires

- Statut : open
- Posée par : T5.01 (2027-01-01)
- Contexte : `DATA_FORMAT.md` § 15 dit `rules.robots` requis dès qu'un robot existe, sans le dire pour `rules.crates`.
- Options envisagées : (1) `rules.crates` facultatif, sans piles de remplacement ; (2) requis dès qu'une caisse existe.
- Réponse : provisoirement (2), le plus strict.
- Reporté dans : `crates/core/src/data/validate/extras.rs`

## Q-<numéro> — <titre court>
- Statut : open | answered
- Posée par : <tâche> (<date>)
- Contexte : où et pourquoi la question se pose
- Options envisagées : A / B / C
- Réponse : (vide tant que open)
- Reporté dans : (document et section)
```

---

## Q-001 — Licence du code
- Statut : answered
- Posée par : initialisation (2026-12-30)
- Contexte : ADR-005 propose GPL-3.0-or-later, alternative MIT.
- Options envisagées : A. GPL-3.0-or-later / B. GPL-2.0-or-later (comme OpenTTD) / C. MIT
- Réponse : A, avec le contenu du pack de base sous CC-BY-SA 4.0 (porteur du projet, 2027-01-01).
- Reporté dans : ADR-005, `LICENSE`, `packs/base/LICENSE`

## Q-003 — Longueur et premier caractère de la partie `thing_id` d'un identifiant
- Statut : open
- Posée par : T0.04 (2026-12-30)
- Contexte : `docs/CONVENTIONS.md` § 2.4 fixe 3 à 32 caractères `[a-z][a-z0-9_]*` pour `pack_id`, mais pour `thing_id` seulement « `snake_case` ASCII ». T0.04 applique `[a-z][a-z0-9_]*` (commence par une lettre), sans longueur maximale.
- Options envisagées : A. Garder `[a-z][a-z0-9_]*` sans maximum / B. Même borne que `pack_id` (32) / C. Autre borne (64…)
- Réponse :
- Reporté dans :

## Q-002 — Collecte manuelle ou automatique en jeu actif
- Statut : answered
- Posée par : initialisation (2026-12-30)
- Contexte : `GAME_RULES.md` § 4.3 impose la collecte manuelle (parité). Faut-il une option d'accessibilité de collecte automatique dès la phase 1 ?
- Options envisagées : A. Manuelle uniquement (parité stricte) / B. Option dans les paramètres, désactivée par défaut
- Réponse : A (T5.00). En jeu actif, la collecte automatique est une mécanique gagnée en jeu : les robots de service collectent leur étage (phase 5). Hors ligne, la collecte reste automatique (§ 8).
- Reporté dans : `docs/GAME_RULES.md` § 12.2

## Q-004 — Valeur par défaut de `production.bonus_cells`
- Statut : open
- Posée par : T0.07 (2026-12-30)
- Contexte : `docs/DATA_FORMAT.md` § 5 ne marque pas `bonus_cells` comme obligatoire mais ne donne pas de défaut. T0.07 applique `[0,0,0]` (aucune pile bonus), comme `upgrade_cost` et `power_per_hour`.
- Options envisagées : A. Défaut `[0,0,0]` / B. Champ obligatoire
- Réponse :
- Reporté dans :

## Q-005 — Contenu défini par plusieurs packs (bornes d'aptitudes, textes)
- Statut : open
- Posée par : T0.08 (2026-12-30)
- Contexte : `docs/DATA_FORMAT.md` ne dit pas quoi faire si deux packs chargés ont chacun un `aptitudes.json` (avec `base_min`, `base_max`, `bonus_max`), ni si deux packs définissent la même clé de localisation dans la même langue. T0.08 applique la règle la plus stricte : bornes identiques obligatoires, clé en double refusée (erreurs). Les surcharges de contenu sont prévues pour l'étape 2 (modding).
- Options envisagées : A. Erreur (choix actuel) / B. Le dernier pack dans l'ordre de chargement l'emporte / C. Bornes uniquement dans `rules`
- Réponse :
- Reporté dans :

## Q-007 — Construction du sas et refus de construction
- Statut : open
- Posée par : T1.02 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 1.1 dit que le sas est présent au début et unique (`DATA_FORMAT.md` § 5), sans dire si `BuildRoom` peut viser le type de catégorie `entrance`, ni dans quel ordre vérifier les règles de § 1.2 quand plusieurs sont violées. T1.02 applique : `BuildRoom` sur le sas est refusé (`not_buildable`) ; ordre des vérifications : type inconnu (`unknown_room_type`), sas, déblocage, grille, cellules occupées, adjacence, monnaie. La requête « emplacements valides » ne vérifie que la grille, l'occupation et l'adjacence (le coût et le déblocage sont affichés à part).
- Options envisagées : A. Choix actuel / B. Autre ordre, ou requête qui filtre aussi le coût et le déblocage
- Réponse :
- Reporté dans :

## Q-008 — Détails de la fusion des salles
- Statut : open
- Posée par : T1.03 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 1.3 ne dit pas (1) avec quelle voisine fusionne une salle construite entre deux salles du même type et du même niveau quand les trois ensemble dépassent 3 modules (ex. 2 à gauche, 1 au milieu, 1 à droite), (2) quelle salle garde son identifiant, (3) que faire des résidents en trop si une salle est au-delà de sa capacité pendant un incident (§ 6.2). T1.03 applique : (1) fusion avec la voisine de gauche d'abord, puis avec celle de droite si la largeur le permet ; (2) la salle d'identifiant le plus petit (la plus ancienne) est conservée ; (3) les résidents des deux salles sont tous gardés (hors incident, ils tiennent toujours dans la capacité de la salle fusionnée ; le cas de l'incident sera traité en T1.12).
- Options envisagées : (1) A. Gauche d'abord / B. La fusion qui donne la plus grande salle / C. Pas de fusion ; (2) A. La plus ancienne / B. Celle de gauche ; (3) A. Tout garder / B. Désaffecter l'excédent
- Réponse :
- Reporté dans :

## Q-009 — Remboursement d'une salle de plusieurs modules, destruction des monte-charges
- Statut : open
- Posée par : T1.04 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 1.4 rembourse « `refund_percent` du coût de construction actuel du module », sans préciser le cas d'une salle de 2 ou 3 modules, ni si les monte-charges peuvent être détruits (aucune commande prévue par `docs/ARCHITECTURE.md` § 3.4). T1.04 applique : remboursement = `refund_percent` × coût actuel d'un module du type (`build_cost_base + build_cost_step × modules existants`, la salle détruite comprise) × nombre de modules, arrondi à l'unité inférieure ; pas de destruction de monte-charge.
- Options envisagées : (1) A. Choix actuel / B. Somme des coûts des modules comme s'ils étaient retirés un par un / C. Un seul module remboursé ; (2) A. Pas de destruction / B. Commande `DestroyElevator` avec les mêmes règles de connexité
- Réponse :
- Reporté dans :

## Q-010 — Affectation explicite au sas
- Statut : open
- Posée par : T1.06 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 3.3 dit qu'un résident non affecté « se trouve dans le sas », et § 5 donne au sas une capacité de 2 (défense contre les pillards, § 6.3). Il ne dit pas si un résident peut être affecté explicitement au sas, ni si ces deux états diffèrent. T1.06 applique : `AssignResident` vers le sas est permis dans la limite de sa capacité (2 par module) et donne `room: Some(sas)`, distinct de `room: None` (non affecté, sans limite) ; réaffecter un résident à sa propre salle est accepté et produit l'événement.
- Options envisagées : A. Choix actuel / B. Le sas refuse les affectations explicites (seul `None`) / C. Les non-affectés comptent dans la capacité du sas
- Réponse :
- Reporté dans :

## Q-011 — Production : aptitude de fortune, fusion d'une salle en production, arrondis
- Statut : open
- Posée par : T1.07 (2026-12-30)
- Contexte : (1) `docs/GAME_RULES.md` § 4.3 et § 4.4 utilisent la « fortune » des résidents, mais `docs/DATA_FORMAT.md` § 4 interdit de nommer une aptitude dans le code : rien dans les données ne dit quelle aptitude est la fortune. (2) § 1.3 ne dit pas ce que devient l'état de production (cycle en cours, production prête) quand deux salles fusionnent. (3) § 4.3 ne dit pas si `fortune_moyenne` est arrondie avant d'être multipliée par 1 %. T1.07 applique : (1) nouveau champ facultatif `rules.fortune_aptitude` (`"fortune"` dans `base` et `test_minimal`) ; absent, la fortune vaut 0 ; (2) la salle conservée (la plus ancienne) garde son état, celui de la salle absorbée est perdu (une production prête de la salle absorbée est perdue) ; (3) la moyenne n'est pas arrondie à part : chance = `Σ fortune × 100 / résidents` en `Bp`, arrondie vers le bas une seule fois (même principe pour le risque d'accélération, T1.11). Le tirage de piles bonus est fait à chaque collecte, même à chance nulle.
- Options envisagées : (1) A. Champ `rules.fortune_aptitude` / B. Marqueur dans `aptitudes.json` ; (2) A. État de la salle conservée / B. L'état le plus avancé des deux / C. Cycle remis à zéro ; (3) A. Arrondi unique / B. Moyenne arrondie d'abord
- Réponse :
- Reporté dans :

## Q-012 — Détails de la pénurie d'énergie
- Statut : open
- Posée par : T1.08 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 2.4 ne dit pas (1) ce qu'est la « production » comparée à la consommation alors que la production arrive par collectes manuelles, (2) qui est « le générateur » ni ce que vaut la distance d'une salle qui n'en atteint aucun, (3) l'ordre à égalité de distance, (4) si une salle qui ne consomme pas d'énergie (le sas) est désactivée, (5) si la réactivation se fait d'un coup ou une salle à la fois, et le seuil d'une énergie sans plafond. T1.08 applique : (1) un taux horaire : Σ `output × modules × 1 h / cycle` des salles d'énergie actives dont le cycle avance (résidents présents, pas `ready`) ; (2) toute salle dont la production est `rules.power_resource`, distance en cellules parcourues dans l'abri (salles voisines sur l'étage, monte-charges entre étages) ; sans générateur atteignable, la salle est la plus éloignée ; (3) l'identifiant le plus grand (la plus récente) d'abord ; (4) non, seules les salles qui consomment sont désactivées ; (5) toutes les salles désactivées sont réactivées au même pas, la plus proche d'abord, dès que le stock dépasse 5 % de la capacité (au-dessus de 0 si la capacité est illimitée). Les effets de la faim et de la soif sur les résidents (§ 2.4) sont faits avec la santé, en T1.10.
- Options envisagées : (1) A. Taux des cycles en cours / B. Stock seulement (désactiver tant que le stock est à 0) ; (5) A. Toutes d'un coup / B. Une par pas
- Réponse :
- Reporté dans :

## Q-013 — Régénération pendant la faim, salle de la régénération
- Statut : open
- Posée par : T1.10 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 3.5 donne la régénération (`regen_per_hour`, 10) à « un résident affecté à une salle sans incident », et § 2.4 la perte de santé par la faim (`starvation_damage_per_hour`, 5), sans dire si les deux s'appliquent ensemble : un résident affecté gagnerait alors de la santé en pleine famine. Le texte ne dit pas non plus si le sas compte comme une salle (Q-010). T1.10 applique le choix le plus strict : pas de régénération tant que la nourriture est à 0 ; le sas (affectation explicite) compte comme une salle, un résident non affecté ne régénère pas. La radiation de la soif n'empêche pas la régénération (elle baisse seulement la santé maximale).
- Options envisagées : A. Pas de régénération pendant la faim (choix actuel) / B. Les deux s'additionnent / C. Pas de régénération pendant toute pénurie (faim ou soif)
- Réponse :
- Reporté dans :

## Q-014 — Détails de l'accélération
- Statut : open
- Posée par : T1.11 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 4.4 ne dit pas (1) si une accélération est permise dans une salle désactivée par une pénurie ou dont le cycle est en pause faute de résident, (2) si l'accélération qui échoue compte dans la chaleur, (3) si une accélération faite il y a exactement 10 minutes compte encore, (4) comment arrondir « au pourcent » le risque affiché, (5) ce que devient le cycle après un échec. T1.11 applique : (1) refus dans une salle désactivée ou sans cycle en cours (`not_producing`, choix strict) ; permis dans un cycle en pause sans résident (fortune nulle) ; (2) oui, réussie ou non ; (3) non : seules celles de moins de `rush_heat_window` comptent ; (4) au plus proche, moitié vers le haut (`rush_fail_percent`) ; (5) le cycle continue là où il en était, l'incident tiré démarre dans la salle (T1.12).
- Options envisagées : (1) A. Choix actuel / B. Permis tant que l'état n'est pas `ready` ; (4) A. Au plus proche / B. Vers le bas
- Réponse :
- Reporté dans :

## Q-015 — Détails des incidents de salle
- Statut : open
- Posée par : T1.12 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 6.1 et § 6.2 ne précisent pas plusieurs points. T1.12 applique : (1) délai de grâce : aucun tirage aux instants inférieurs ou égaux à `incident_grace` (premier tirage à 1 200 s dans `base`) ; (2) « un seul incident aléatoire actif » : l'origine (`random` ou `rush`) est gardée par les incidents nés d'une extension ; tant qu'un incident d'origine `random` est actif, le tirage n'a pas lieu (aucun tirage de `SimRng`) ; (3) salles candidates : occupées (au moins un résident, le sas compris), sans incident, dont la table filtrée (incidents de type `room` seulement, `min_population` ≤ population actuelle) n'est pas vide ; la salle est tirée uniformément ; (4) extension : une seule fois par incident, vers chaque salle qui touche la sienne sur l'étage (pas à travers un monte-charge), sas compris, sans incident ; l'incident étendu a la santé de son type × modules de sa nouvelle salle et ses propres délais ; (5) combat une fois par seconde : les résidents frappent d'abord, un incident résolu ne blesse plus ; sans résident, l'incident n'est ni blessé ni blessant ; (6) une salle en incident ne fusionne pas (ni comme salle gardée ni comme salle absorbée) ; son amélioration reste permise ; (7) les résidents affectés au-delà de la capacité restent dans la salle après l'incident (voir aussi Q-008 (3)) ; (8) la collecte reste permise pendant un incident, et la salle consomme toujours de l'énergie ; (9) ordre des refus : destruction `unknown_room`, `not_destructible`, `incident_in_progress`, `room_not_empty`, `would_disconnect` ; accélération `unknown_room`, `not_rushable`, `incident_in_progress`, `not_producing` ; (10) le malus de moral s'applique à tous les résidents dès qu'un incident est en cours, quel qu'il soit.
- Options envisagées : (1) A. Strictement après la grâce / B. Dès la fin de la grâce ; (2) A. Origine gardée par l'extension / B. Seul l'incident d'origine compte ; (4) A. Une fois / B. À chaque délai ; (5) A. Résidents d'abord / B. Simultané ; (6) A. Pas de fusion / B. L'incident suit la salle gardée ; (7) A. Restent / B. Retour au sas ; (8) A. Collecte permise / B. Refusée
- Réponse :
- Reporté dans :

## Q-016 — Détails des pillards
- Statut : open
- Posée par : T1.13 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 6.1 et § 6.3 ne précisent pas plusieurs points. T1.13 applique : (1) le délai de grâce des incidents vaut aussi pour les raids ; un seul raid à la fois ; pas de raid si le sas a déjà un incident ; (2) le type est tiré uniformément parmi les incidents `invader` dont `min_population` ≤ population ; (3) la porte repart à `door_health` à chaque raid ; les pillards lui infligent leurs `damage_per_second` ; tant qu'elle tient, les résidents du sas ne combattent pas et ne sont pas blessés ; (4) « la salle la plus proche » après la porte est le sas lui-même ; (5) « toutes les 15 s si personne ne les arrête » : ils changent de salle quand ils y ont passé `move_after_seconds` (comptées depuis leur entrée, ou depuis la destruction de la porte) et qu'aucun résident n'y est présent ; (6) « la salle adjacente suivante » : la salle non visitée, sans incident, la plus proche du sas en cellules parcourues (monte-charges compris), à égalité l'identifiant le plus petit ; quand toutes les salles atteignables sont visitées, ils restent dans la dernière jusqu'à être vaincus ; (7) leur santé est `health × modules` du sas au départ et ne se recharge pas d'une salle à l'autre ; (8) le vol a lieu à chaque seconde passée dans une salle qui a une production, combat ou pas, dès la seconde de leur arrivée, au plus le stock de monnaie.
- Options envisagées : (3) A. Porte neuve à chaque raid / B. Dégâts gardés ; (5) A. Salle vide / B. Toutes les 15 s même en combat ; (6) A. Ordre de distance au sas / B. Voisine directe seulement ; quand tout est visité : A. Restent / B. Repartent (fin du raid sans expérience)
- Réponse :
- Reporté dans :

## Q-017 — Compatibilité des packs au chargement d'une sauvegarde
- Statut : open
- Posée par : T1.15 (2026-12-31)
- Contexte : `docs/ARCHITECTURE.md` § 5 et `docs/ROADMAP.md` (T1.15) demandent de signaler les packs « manquants ou de version différente », sans dire si une version différente empêche le chargement. T1.15 applique le plus strict : une version différente (même un correctif) refuse le chargement (`save_pack_version_mismatch`) ; un pack chargé absent de la sauvegarde est accepté ; le temps pas encore simulé (moins de 100 ms) et les événements non lus ne sont pas sauvegardés.
- Options envisagées : A. Version exacte (choix actuel) / B. Même version majeure, avec un avertissement / C. Avertissement seulement
- Réponse :
- Reporté dans :

## Q-018 — Détails de la progression hors ligne
- Statut : open
- Posée par : T1.16 (2026-12-31)
- Contexte : `docs/GAME_RULES.md` § 8 ne précise pas plusieurs points. T1.16 applique : (1) les incidents en cours au départ sont figés (ni combat, ni propagation, ni fin) et bloquent toujours la production de leur salle ; (2) la collecte automatique a lieu à la fin du pas de 60 s où le cycle se termine, le temps en trop comptant pour le cycle suivant (aucune production perdue) ; une salle prête au départ est collectée ; une salle sans résident n'est pas collectée ; (3) le bonus de monnaie est tiré à chaque collecte comme en jeu ; (4) les événements produits hors ligne ne sont pas transmis à l'interface : seul le rapport l'est ; (5) « consommées » est la différence des stocks corrigée de la production, donc les pertes dues au stockage plein ne comptent ni en production ni en consommation ; (6) la durée « depuis la dernière sauvegarde » est mesurée côté Godot et passée à `catch_up` (le core n'a pas d'horloge).
- Options envisagées : (1) A. Figés / B. Résolus au retour / C. Combattus aussi en mode grossier ; (4) A. Rapport seul / B. Rapport et événements résumés
- Réponse :
- Reporté dans :

## Q-006 — Valeurs du pack `base` non fixées par `GAME_RULES.md`
- Statut : answered
- Posée par : T0.10 (2026-12-30)
- Contexte : `docs/GAME_RULES.md` § 5 et § 6 ne donnent pas toutes les valeurs des fichiers du pack `base`. Choix provisoires de T0.10, à confirmer ou corriger :
  1. Tables `random_incidents` et `rush_incidents` : seul le générateur en a, reprises de l'exemple de `docs/DATA_FORMAT.md` § 5 (aléatoire : incendie 3, rats 1 ; accélération : incendie 1). Station d'eau, cuisine, dortoir, entrepôt et sas n'en ont pas : aucun incident aléatoire n'y démarre, et la station d'eau et la cuisine ne peuvent pas être accélérées (table d'accélération vide).
  2. `bonus_cells` : `[5, 8, 12]` pour le générateur (exemple de `DATA_FORMAT.md`), absent (donc `[0, 0, 0]`, Q-004) pour la station d'eau et la cuisine.
  3. `xp_reward` : 20 pour l'incendie (exemple de `DATA_FORMAT.md`), 0 (défaut) pour les rats et les pillards.
  4. `upgrade_cost` du sas : `[0, 400, 1200]`, en lisant « pour toutes les salles ci-dessus » de § 5 au pied de la lettre, alors que la colonne « coût » du sas est « — ».
  5. `steal_per_second` des pillards : 2, comme `rules.raid_steal_per_second` ; la même valeur est donc à deux endroits. Laquelle fait foi ?
  6. Pas d'effet sonore (`sound`) pour les incidents : aucun son n'existe encore.
- Options envisagées : compléter `docs/GAME_RULES.md` § 5 et § 6 avec ces valeurs (ou d'autres), et supprimer le doublon du point 5.
- Réponse : tranché par la conception, voir le document cité.
- Reporté dans : `docs/GAME_RULES.md` § 5.x

## Q-040 — Comportement de l'interface : sauvegarde, absence, pause, notifications
- Statut : open
- Posée par : T1.26 (2026-12-31)
- Contexte : `docs/ROADMAP.md` T1.21 à T1.26 ne fixent pas ces comportements de l'interface. Choix provisoires, les plus simples :
  1. Le rapport hors ligne n'est montré qu'après au moins 60 s d'absence (`Main.MIN_REPORT_MS`) ; en dessous, le temps est rattrapé sans écran.
  2. Le menu pause arrête la simulation tant qu'il est ouvert ; les autres écrans (panneau de salle, liste des résidents) ne l'arrêtent pas.
  3. Sur mobile (application mise en pause par le système), le temps passé en arrière-plan est rattrapé au retour, avec le rapport ; sur PC, la perte du focus sauvegarde seulement (le jeu continue de tourner).
  4. Le fichier de sauvegarde est une enveloppe JSON `{"envelope": 1, "saved_at": <heure Unix en secondes>, "game": "<texte de SimulationBridge.save()>"}` dans `user://saves/shelter.json` (un seul emplacement) ; une sauvegarde illisible est ignorée (nouvelle partie, erreur affichée) sans être effacée.
  5. Une ressource limitée est en alerte (rouge, clignotante) quand son stock est à 0 ; aucune alerte avant (pas de seuil « bas »).
  6. Notifications montrées : incident (début, extension, entrée des pillards, fin), porte détruite, mort, déblocage, stockage plein, salle privée d'énergie ; un message encore affiché n'est pas répété ; chacun s'efface après 4 s.
  7. Le glisser-déposer d'un résident commence après 12 px de déplacement sur lui (seuil commun avec le déplacement de la caméra) ; lâché hors d'une salle ou sur sa salle, il ne se passe rien.
  8. Depuis T1.45 : la sauvegarde est chargée par « Continuer » (et non au lancement) ; « Nouvelle partie » la remplace après confirmation (l'ancienne reste en copie de secours `.bak`) ; retourner à l'écran titre sauvegarde d'abord.
- Options envisagées : confirmer, ou fixer d'autres valeurs (seuil du rapport, pause de la simulation, seuil d'alerte des ressources, plusieurs emplacements de sauvegarde).
- Réponse :
- Reporté dans :

## Q-050 — Échange par glisser-déposer : départage des résidents ex aequo
- Statut : answered
- Posée par : T1.32 (2026-12-31)
- Contexte : la demande du porteur du projet pour T1.32 départage les résidents ex aequo d'une salle pleine (même valeur de l'aptitude de la salle) par « le plus récemment affecté, puis le plus petit identifiant ». L'état ne garde pas l'ordre ni l'heure des affectations (`Room::residents` est un ensemble trié par identifiant) : le garder ajouterait un champ à `GameState`, donc `save_version` 2, une migration et une fixture de sauvegarde. Choix provisoire appliqué (`docs/GAME_RULES.md` § 3.3) : à égalité, le plus petit identifiant seulement.
- Options envisagées : garder ce choix ; ou enregistrer l'instant d'affectation de chaque résident (nouveau champ sauvegardé, `save_version` 2, migration qui met 0 aux résidents existants) pour départager par le plus récemment affecté.
- Réponse : garder le départage par plus petit identifiant (aucun changement de sauvegarde). Décision de conception.
- Reporté dans : `docs/GAME_RULES.md` § 3.3

## Q-041 — Apparence des résidents (coiffure, couleurs)
- Statut : open
- Posée par : T5.00 (2026-12-31)
- Contexte : le jeu de référence permet de changer l'apparence d'un résident dans une salle dédiée (coiffure, couleurs), sans effet de règle. `docs/PARITY.md` n'a pas de ligne pour cette mécanique, et les résidents du pack `base` sont des placeholders géométriques. T5.00 ne l'a pas spécifiée.
- Options envisagées : A. Ajouter une ligne de parité en phase 5 (salle d'apparence, champ `appearance` du résident, sprites par calque dans les packs) / B. Hors parité jusqu'au pack définitif de l'étape 3
- Réponse :
- Reporté dans :

## Q-042 — Dates des saisons et hémisphère
- Statut : open
- Posée par : T5.00 (2026-12-31)
- Contexte : `docs/GAME_RULES.md` § 12.8 date les saisons du pack `base` (récoltes en octobre, nuit la plus longue en décembre, printemps en mars) pour l'hémisphère nord, à partir de la date locale envoyée par Godot. Dans l'hémisphère sud, ces saisons tombent à contre-temps.
- Options envisagées : A. Dates fixes pour tous (choix appliqué) / B. Réglage de l'interface qui décale la date envoyée de six mois / C. Saisons doublées dans le pack (une par hémisphère) et réglage qui choisit
- Réponse :
- Reporté dans :

## Q-070 — Champs d'état de la phase 2 avant `save_version` 2

- Statut : answered
- Posée par : T2.02 (2026-12-31)
- Contexte : T2.02 à T2.06 ajoutent des champs à l'état, alors que `save_version` 2 et la migration n'arrivent qu'avec T2.13.
- Options envisagées : écrire tous les champs tout de suite (les sauvegardes et les empreintes de phase 1 changent) ; ne pas écrire un champ tant qu'il a sa valeur par défaut.
- Réponse : la deuxième (la plus stricte) : `#[serde(default, skip_serializing_if = …)]`. Une sauvegarde de phase 1 se recharge et une nouvelle partie garde la même empreinte. T2.13 fixe le format définitif : `save_version` 2 écrit tous les champs, les défauts provisoires sont retirés et `migrate_v1_to_v2` les ajoute aux anciennes sauvegardes.
- Reporté dans : ARCHITECTURE § 3.11

## Q-071 — Cas non précisés des couples et des enfants

- Statut : open
- Posée par : T2.05 (2026-12-31)
- Contexte : § 9.4 ne dit pas (1) si `SwapResident` est refusé pour un enfant ; (2) jusqu'où monte la radiation d'un résident dont la santé ne descend pas sous 1 point ; (3) ce que devient le rapprochement d'une salle absorbée par une fusion ; (4) si un dortoir désactivé ou en incident peut choisir un nouveau couple.
- Options envisagées : (1) refus / échange accepté ; (2) plafond à santé maximale − 1 / plafond inchangé ; (3) effacé / transféré ; (4) pas de choix / choix sans progression.
- Réponse : les plus strictes : (1) refus `resident_is_child`, après `unknown_room` ; (2) santé maximale − 1 point ; (3) effacé (les deux ne sont plus dans cette salle), un autre est choisi au pas suivant ; (4) pas de choix.
- Reporté dans : —

## Q-060 — Effet visuel d'un type d'incident : champ du format des packs
- Statut : open
- Posée par : T1.43 (2026-12-31)
- Contexte : `docs/DATA_FORMAT.md` § 6 donne à un incident `kind`, `effect` (image) et `sound`, mais rien qui dise quel effet animé l'affichage doit jouer (flammes, nuée, combat). La passe qualité ne modifie pas le format des packs. Choix provisoire : l'association est une donnée de l'affichage (`godot/effects/incident_styles.json`, par identifiant), avec un repli selon `kind` (`invader` : impacts ; `room` : fumée) pour les incidents des mods.
- Options envisagées : A. Champ facultatif du pack (`style`, liste fermée d'effets du moteur) / B. Garder la table côté affichage.
- Réponse :
- Reporté dans :

## Q-080 — Cas non précisés de la radio

- Statut : open
- Posée par : T2.07 (2026-12-31)
- Contexte : § 9.5 ne dit pas (1) si une radio déjà `ready` qui n'a plus de résident, est désactivée ou en incident recrute ; (2) ce que vaut le bonus de moral sans `rules.recruitment` (qui porte le plafond) ; (3) quels incidents coupent le bonus (« sans incident »).
- Options envisagées : (1) recrute / attend ; (2) bonus sans plafond / pas de bonus ; (3) tout incident / seulement ceux qui bloquent la production.
- Réponse : les plus strictes : (1) attend ; (2) pas de bonus ; (3) tout incident, comme le texte.
- Reporté dans : —

## Q-081 — Lien et emplacement d'un tombé

- Statut : open
- Posée par : T2.10 (2026-12-31)
- Contexte : § 9.4 dit que le lien disparaît si le partenaire est « expulsé ou perdu », § 9.8 que le réanimé garde son lien ; § 9.8 ne dit rien d'une salle absorbée par une fusion.
- Options envisagées : (1) lien effacé à la chute / gardé jusqu'au retrait ; (2) tombé renvoyé au sas / suit la salle conservée.
- Réponse : (1) « perdu » = retiré définitivement : le lien est gardé des deux côtés à la chute, effacé par `DismissFallen`, l'expulsion ou une mort sans réanimation ; (2) le tombé suit la salle conservée, comme ses anciens voisins.
- Reporté dans : —

## Q-082 — Deux quantités de stockage pour une salle

- Statut : open
- Posée par : T2.12 (2026-12-31)
- Contexte : § 9.12 ajoute les trousses et l'anti-rad au `storage_bonus` de l'entrepôt avec + 5 / + 8 / + 10, alors que `storage_bonus` n'avait qu'une quantité (+ 50 / + 75 / + 100) pour toutes ses ressources.
- Options envisagées : (1) même quantité pour toutes ; (2) champ facultatif de quantités par ressource ; (3) plusieurs bonus par salle.
- Réponse : (2) `storage_bonus.extra_amounts`, facultatif, ajouté à la quantité commune : les packs existants restent valides et `schema_version` ne change pas.
- Reporté dans : `data/raw.rs`, `state/cache.rs`, `packs/base/rooms/storage.json`

## Q-090 — Choix d'affichage de la phase 2 non précisés

- Statut : open
- Posée par : T2.16 (2026-12-31)
- Contexte : ni `GAME_RULES.md` § 9 ni le ROADMAP ne disent (1) si un stock de trousses ou d'anti-rad à 0 est une pénurie (la barre fait clignoter en rouge toute ressource limitée à 0, et ces deux stocks sont à 0 au début d'une partie) ; (2) si l'écran d'arrivée bloque le jeu ; (3) où toucher pour agir sur un tombé.
- Options envisagées : (1) clignoter / ne pas clignoter ; (2) écran modal / carte non bloquante ; (3) toucher le corps / passer par le panneau de la salle.
- Réponse : provisoirement, affichage seulement : (1) pas d'alerte pour les ressources de `rules.healing` ; (2) carte non bloquante, les arrivées de la partie en cours (naissances comprises) y sont listées ; (3) panneau de la salle (sas pour un tombé sans salle).
- Reporté dans : —

## Q-100 — Contenu de phase 3 dans `test_minimal`

- Statut : open
- Posée par : T3.01 (2026-12-31)
- Contexte : La fiche T3.01 demande d'ajouter à `test_minimal` un atelier et des objets ; les tests du pont et les tests GUT comptent les salles de `test_minimal`, et `godot/` ne devait pas être modifié (un autre travail y est en cours).
- Options envisagées : (1) compléter `test_minimal` et modifier les tests de `godot/` ; (2) pack de test séparé, copie de `test_minimal` complétée.
- Réponse : (2) `test_equipment` ; fusionné dans `test_minimal` avec le pont (T3.10), `test_equipment` supprimé.
- Reporté dans : `crates/core/tests/fixtures/packs/test_minimal/`, `tests/fixtures/saves/v3_test_minimal.json`

## Q-101 — Fonctions d'un atelier et ordre de `max_rank`

- Statut : open
- Posée par : T3.01 (2026-12-31)
- Contexte : `DATA_FORMAT.md` § 13.4 ne dit pas si un atelier peut aussi produire, entraîner ou recruter, ni si « croissant » interdit deux rangs égaux.
- Options envisagées : (1) cumul permis / refusé ; (2) strictement croissant / non décroissant.
- Réponse : Une salle a au plus une fonction parmi production, entraînement, radio et atelier ; `max_rank` est non décroissant (un niveau peut ne rien ouvrir).
- Reporté dans : `docs/DATA_FORMAT.md` § 13.4

## Q-102 — Ferraille annoncée par les événements et source de `TestGiveItem`

- Statut : open
- Posée par : T3.02 (2026-12-31)
- Contexte : `GAME_RULES.md` § 10.2 et § 10.6 ne disent pas si `scrap` des événements est la valeur de l'objet ou la quantité réellement ajoutée au stock plafonné ; la source d'un objet donné par la commande de test n'existe pas parmi `craft`, `loot`, `crate`, `quest`.
- Options envisagées : (1) valeur de l'objet ; (2) quantité ajoutée.
- Réponse : (2), comme `ProductionCollected` ; `TestGiveItem` utilise la source `loot`.
- Reporté dans : `crates/core/src/events.rs`

## Q-103 — Cas limites de l'équipement

- Statut : open
- Posée par : T3.03 (2026-12-31)
- Contexte : Un résident n'a qu'un emplacement de tenue et seules les tenues donnent un bonus : « deux bonus de 3 et 4 » (critère de T3.03) ne peut pas se produire par les commandes. § 10.3 ne dit pas ce que fait l'équipement d'un objet que le résident porte déjà ; `resident_away` suppose l'exploration (phase 4).
- Options envisagées : (1) refuser `item_in_use` ; accepter sans effet. (2) ajouter `resident_away` maintenant ou avec l'exploration.
- Réponse : Le plafond est vérifié sur la somme des bonus. Équiper un objet déjà porté, même par soi, est refusé (`item_in_use`). `resident_away` arrivera avec la phase 4 ; un tombé est `unknown_resident`. Un mort sans réanimation rend son équipement à l'inventaire.
- Reporté dans : `crates/core/src/commands/equip_item.rs`

## Q-104 — Cas limites des ateliers

- Statut : open
- Posée par : T3.05 (2026-12-31)
- Contexte : § 10.5 ne dit pas : si les événements `CancelCraft` signalent un stock plein, quels identifiants ont les ingrédients rendus, si un chantier peut démarrer sans résident, si une recette de thème peut être relancée pour un thème déjà possédé, ni si `crafts_ready` compte les chantiers déjà prêts au départ.
- Options envisagées : Ajouter des refus et des événements ; suivre la table de § 10.9 telle quelle.
- Réponse : La table est exhaustive : départ sans résident permis (le chantier attend), thème déjà possédé permis, pas de `StorageFull` à l'annulation, les ingrédients rendus sont de nouveaux objets, `crafts_ready` liste toutes les salles prêtes au retour.
- Reporté dans : `crates/core/src/commands/start_craft.rs`, `crates/core/src/offline.rs`

## Q-105 — Pack `base` de la phase 3 : points non précisés

- Statut : open
- Posée par : T3.08 (2026-12-31)
- Contexte : § 10.11 ne dit pas si la ferraille s'affiche dans le bandeau, quelle quantité l'entrepôt ajoute à son plafond, ni si les tenues ont un sprite de résident.
- Options envisagées : (1) ferraille cachée / affichée ; (2) quantité propre / commune ; (3) sprites de tenue / aucun.
- Réponse : Ferraille affichée ; l'entrepôt l'ajoute à sa quantité commune (+ 50 / + 75 / + 100) ; aucune tenue n'a de sprite (champ facultatif).
- Reporté dans : `packs/base/`

## Q-120 — Profondeur d'imbrication des tables de butin

- Statut : open
- Posée par : T4.01 (2026-12-31)
- Contexte : `DATA_FORMAT.md` § 14.2 dit « profondeur d'imbrication 4 au plus » sans dire si la table de départ compte.
- Options envisagées : (a) 4 tables au plus dans une chaîne, table de départ comprise ; (b) 4 entrées `table` successives, soit 5 tables.
- Réponse : (a), la plus stricte (le pack `base` en compte 2).
- Reporté dans : `DATA_FORMAT.md` § 14.2.

## Q-121 — Plusieurs `journal.json`

- Statut : open
- Posée par : T4.01 (2026-12-31)
- Contexte : `exploration.json` est limité à un pack chargé ; rien n'est dit pour `journal.json`.
- Options envisagées : (a) un seul pack le définit ; (b) les variantes des packs s'ajoutent ; (c) le dernier pack l'emporte.
- Réponse : (a), la plus simple et la plus stricte ; l'ajout de variantes par un mod pourra venir ensuite.
- Reporté dans : `DATA_FORMAT.md` § 14.4.

## Q-122 — `rules.accelerator` absent

- Statut : open
- Posée par : T4.02 (2026-12-31)
- Contexte : `DATA_FORMAT.md` § 14 rend les additions facultatives, sans dire ce que fait `UseAccelerator` sans `rules.accelerator`.
- Options envisagées : (a) refus `accelerator_disabled` (le code prévu pour les modes de la phase 5) ; (b) un nouveau code d'erreur ; (c) bloc obligatoire avec une quête.
- Réponse : (a), sans nouveau code.
- Reporté dans : `DATA_FORMAT.md` § 14.6.

## Q-123 — `AssignResident` et `SwapResident` d'un résident dehors

- Statut : open
- Posée par : T4.04 (2026-12-31)
- Contexte : `GAME_RULES.md` § 11.10 donne `resident_away` pour l'équipement, les soins et l'expulsion, mais ne cite pas l'affectation ni l'échange. § 11.0 dit qu'un résident dehors n'a pas de salle.
- Options envisagées : (a) refus `resident_away`, juste après `unknown_resident`, y compris pour le renvoi à l'entrée ; (b) affectation acceptée et appliquée au retour.
- Réponse : (a).
- Reporté dans : `GAME_RULES.md` § 11.10.

## Q-124 — Entrées de journal des combats et des événements

- Statut : open
- Posée par : T4.06 (2026-12-31)
- Contexte : `GAME_RULES.md` § 11.3 donne des entrées `found_*` pour une trouvaille et `healed` pour les soins de fin de tour, sans dire si le butin d'un ennemi, les ressources d'un événement ou les trousses utilisées pendant un combat ont leur entrée.
- Options envisagées : (a) non : `combat_won` et l'entrée de l'événement suffisent ; (b) une entrée par butin et par trousse.
- Réponse : (a). Les paramètres d'une entrée sont `resident` et `hours`, plus `enemy` (combats et chute en combat), `item` (objet ou plan), `resource` et `amount` (ressource trouvée), `amount` (soin, anti-rad) : un texte n'utilise que ceux de son genre.
- Reporté dans : `GAME_RULES.md` § 11.6.

## Q-125 — `max_count` et fusion

- Statut : open
- Posée par : T4.07 (2026-12-31)
- Contexte : une salle fusionnée compte pour une. Construire contre une salle existante du même type n'ajouterait pas de salle quand `max_count` est déjà atteint.
- Options envisagées : (a) refuser dès que `max_count` est atteint ; (b) accepter la construction qui fusionne.
- Réponse : (a), la plus stricte. Sans effet dans `base` (le bureau n'est pas fusionnable).
- Reporté dans : `GAME_RULES.md` § 11.7.

## Q-126 — Instant de départ d'une phase de quête

- Statut : open
- Posée par : T4.08 (2026-12-31)
- Contexte : § 11.7 écrit `walking { until: now + room_walk }` ; avec des pas de 60 s hors ligne, `now` dépendrait de la durée des pas, contre « le même résultat en jeu et hors ligne ».
- Options envisagées : (a) la phase suivante part de l'instant de l'échéance (arrivée, fin du dialogue, dernière attaque) ; (b) elle part de la fin du pas.
- Réponse : (a). Un choix du joueur part de l'instant de la commande.
- Reporté dans : `GAME_RULES.md` § 11.7.

## Q-127 — Cibles limites de l'accélérateur

- Statut : open
- Posée par : T4.10 (2026-12-31)
- Contexte : § 11.9 ne dit ni le temps restant d'un chantier en pause (sa durée dépend des résidents), ni la différence entre `unknown_target` et `nothing_to_accelerate`.
- Options envisagées : (a) seul un chantier qui avance peut être accéléré ; (b) un chantier en pause utilise sa dernière durée connue.
- Réponse : (a). `unknown_target` : pas d'expédition pour ce résident, équipe ou salle inexistante. `nothing_to_accelerate` : la cible existe sans échéance en cours (explorateur encore dehors, combat, dialogue, salle sans chantier qui avance, échéance déjà atteinte). Un chantier accéléré émet aussitôt `CraftReady`.
- Reporté dans : `GAME_RULES.md` § 11.9.

## Q-128 — Tables de butin du pack `base`

- Statut : open
- Posée par : T4.11 (2026-12-31)
- Contexte : `DATA_FORMAT.md` § 14.7 annonçait 8 tables, `GAME_RULES.md` § 11.12 en décrit 7, et ne donne aucune table de butin aux ennemis.
- Options envisagées : (a) les 7 tables décrites et `loot: null` pour les ennemis ; (b) une huitième table pour le butin des ennemis, au contenu inventé.
- Réponse : (a). « Plan de chaque recette de ce rang » compte aussi les thèmes à plan (rang du thème).
- Reporté dans : `DATA_FORMAT.md` § 14.7.

## Q-129 — Options des dialogues du pack `base`

- Statut : open
- Posée par : T4.11 (2026-12-31)
- Contexte : § 11.12 ne donne que le test de chaque dialogue, pas l'option par défaut (prise hors ligne et à l'échéance).
- Options envisagées : (a) « Signal perdu » : parler (charme 8) ou forcer (défaut) ; « Dépôt scellé » : étudier les registres (savoir 9) ou passer (défaut) ; « Vannes » : une seule option, peser sur le volant (vigueur 10), par défaut, car une option gratuite rendrait le test inutile ; (b) une seconde option sans effet aux vannes.
- Réponse : (a).
- Reporté dans : `packs/base/quests/`.

## Q-130 — Représentation des tombés d'une équipe décimée

- Statut : open
- Posée par : T4.12 (2026-12-31)
- Contexte : § 11.7 fait rentrer seul, avec une expédition sans butin, un membre réanimé après l'échec ; l'équipe, donc sa quête et son trajet, n'existe plus alors.
- Options envisagées : (a) créer à l'échec une expédition `fallen` par tombé, qui porte la durée du retour ; (b) garder la durée dans `Fallen`.
- Réponse : (a). Ces expéditions comptent dans `max_explorers`, comme toute expédition en `fallen`.
- Reporté dans : `GAME_RULES.md` § 11.7.
## Q-131 — Ordre de la liste « Qui prend cet objet ? »

- Statut : open
- Posée par : T1.51 (2026-12-31)
- Contexte : la tâche demande un tri « par gain d'aptitude décroissant » ; une arme ne change aucune aptitude, et ni `GAME_RULES.md` § 10.3 ni le ROADMAP ne disent comment comparer deux gains répartis sur plusieurs aptitudes.
- Options envisagées : (1) tenue : somme des points d'aptitude gagnés ; arme : dégâts moyens en plus de ceux de l'arme tenue ; (2) seulement l'aptitude de la salle du résident.
- Réponse : provisoirement (1), à égalité par identifiant ; ordre d'affichage seulement, sans effet sur les règles.
- Reporté dans : `godot/ui/inventory/equip_dialog.gd`

## Q-132 — Icône d'un thème de salle

- Statut : open
- Posée par : T1.52 (2026-12-31)
- Contexte : `docs/DATA_FORMAT.md` § 13 ne donne pas d'icône à un thème, alors que ses recettes et ses plans sont listés avec une icône.
- Options envisagées : (1) champ `icon` dans le format des thèmes (rupture à décider, hors de cette tâche) ; (2) icônes dans l'interface pour les thèmes du pack `base`, et pour les autres une partie du décor.
- Réponse : provisoirement (2) : `godot/icons/themes/base/<thème>.png`, dessinées par `tools/art.py` ; à déplacer dans le pack si le champ est ajouté.
- Reporté dans : `godot/game/content.gd`, `tools/art.py`

## Q-140 — Durée de survie d'un explorateur de départ

- Statut : answered
- Posée par : T4.16 (2027-01-01)
- Contexte : avec les valeurs du pack `base`, un résident de départ (niveau 1, sans arme ni trousse) tombe en 8 à 64 minutes, la moitié en moins de 24 minutes (`openshelter-cli simulate --explorers 6`, graines 1 à 20). Dans le jeu de référence, un débutant tient plusieurs heures. Les règles (`GAME_RULES.md` § 11) n'ont pas à changer : seules des valeurs de pack sont en cause. Aucune n'est appliquée (playtest T4.18).
- Options envisagées, mesurées de la même façon (durée minimale / médiane avant de tomber) :
  1. valeurs actuelles : 8 min / 24 min ;
  2. `exploration.json` : poids `combat` 10, `quiet` 60 : 15 min / 62 min ;
  3. dégâts de `feral_dog` [1, 1], `scavenger` [1, 2], `burrower` [1, 3] : 27 min / 72 min ;
  4. poids `combat` 12, `quiet` 58 et les dégâts de l'option 3 : 57 min / 111 min ;
  5. poids `combat` 10, `quiet` 60, dégâts [0, 1], [1, 1], [1, 2] : 104 min / 128 min.
  Les ennemis sont aussi ceux des quêtes : baisser leurs dégâts rend les quêtes plus faciles, alors que les poids ne touchent que l'exploration.
- Réponse : option 4 (décision du porteur de conception), à revoir au playtest. Mesure (graines 1 à 20, 6 explorateurs, sans arme ni trousse) : les 120 explorateurs tombent entre 57 et 148 min, médiane 111 min. Quêtes : les ennemis baissés ne portent que les premières quêtes, déjà gagnées d'avance auparavant ; les quêtes suivantes reposent sur des ennemis inchangés ; leur santé et leur nombre ne sont pas modifiés (à vérifier au playtest).
- Reporté dans : `packs/base/exploration.json`, `packs/base/enemies/`, `docs/GAME_RULES.md` § 11.12

## Q-134 — Inventaire empilé : quel exemplaire reçoit l'action

- Statut : open
- Posée par : T1.50 (2026-12-31)
- Contexte : une carte « ×N » réunit les exemplaires d'un même type ; ni le ROADMAP ni `GAME_RULES.md` ne disent lequel est équipé, recyclé ou retiré.
- Options envisagées : (1) l'exemplaire rangé de plus petit identifiant ; retrait choisi dans la liste des porteurs ; (2) demander à chaque fois.
- Réponse : provisoirement (1) ; les exemplaires d'un même type sont identiques pour les règles.
- Reporté dans : `godot/ui/inventory/inventory_screen.gd`

## Q-133 — Sens de « inactivité » pour les 30 images/s

- Statut : open
- Posée par : T1.56 (2026-12-31)
- Contexte : `PERFORMANCE.md` § 6 place la baisse à 30 images/s après 30 s sans entrée sous « Mobile » ; la tâche ne dit pas si le PC est concerné.
- Options envisagées : (1) mobile seulement ; (2) toutes les plateformes.
- Réponse : provisoirement (1), comme le texte de `PERFORMANCE.md`.
- Reporté dans : `godot/platform/options.gd`

## Q-160 — Orientation des écrans de la phase 5

- Statut : open
- Posée par : T5.17 (2027-01-01)
- Contexte : la consigne de la tâche parle d'un écran tactile en portrait, mais le projet est réglé en paysage (1280 × 720, `window/handheld/orientation=0`) et toute l'interface existante est faite pour ce format.
- Options envisagées : (1) garder le paysage ; (2) passer au portrait, ce qui demande de revoir tous les écrans.
- Réponse : provisoirement (1) ; les nouvelles cibles font 44 px au moins, et 56 px pour les actions principales des nouveaux écrans.
- Reporté dans : `godot/ui/`

## Q-161 — Animaux d'un même type dans l'inventaire

- Statut : open
- Posée par : T5.17 (2027-01-01)
- Contexte : les animaux d'un type diffèrent par leur valeur, alors que l'inventaire fait une carte par type (Q-134).
- Options envisagées : (1) une carte par type, le meilleur animal rangé est équipé d'abord et le plus faible relâché d'abord ; (2) une carte par valeur (jusqu'à plus de 200 cartes dans l'abri de référence) ; (3) laisser choisir l'exemplaire.
- Réponse : provisoirement (1) ; la liste « arme, tenue ou animal pour ce résident » montre chaque exemplaire et sa valeur.
- Reporté dans : `godot/ui/inventory/inventory_screen.gd`

## Q-162 — Date des tests Godot

- Statut : open
- Posée par : T5.18 (2027-01-01)
- Contexte : l'interface envoie la date du système au core ; selon le jour, une saison commencerait pendant les tests (cadeaux, messages).
- Options envisagées : (1) une date fixe hors saison, posée avant les tests par un script de GUT ; (2) la date du système.
- Réponse : provisoirement (1) (`godot/tests/pre_run.gd`).
- Reporté dans : `tools/test_godot.sh`, `godot/platform/calendar.gd`

## Q-163 — Visiteur enregistré sans règles de visiteur

- Statut : open
- Posée par : T5.18 (2027-01-01)
- Contexte : avec des packs sans `rules.visitor` (`test_minimal`), une sauvegarde qui contient un visiteur accepte `catch_visitor` sans rien faire : le visiteur reste. Le jeu ne peut pas créer cet état lui-même.
- Options envisagées : (1) laisser ; (2) retirer le visiteur au chargement ou refuser la commande.
- Réponse : aucune pour l'instant, le core n'est pas modifié.
- Reporté dans : —

## Q-170 — Espace des milliers en français

- Statut : open
- Posée par : R.03 (2027-01-01)
- Contexte : la typographie française demande une espace fine insécable (U+202F) pour les milliers, mais la police du thème (police par défaut de Godot) n'a pas ce caractère.
- Options envisagées : (1) espace insécable ordinaire (U+00A0) ; (2) U+202F en comptant sur les polices du système ; (3) embarquer une police qui l'a.
- Réponse : provisoirement (1), qui s'affiche partout.
- Reporté dans : `godot/ui/number_format.gd`

## Q-171 — Ordre des étapes du tutoriel

- Statut : open
- Posée par : R.05 (2027-01-01)
- Contexte : la liste demandée commence par « collecter une ressource », mais un nouvel abri n'a aucune salle de production : il n'y a rien à collecter avant d'en construire une et d'y mettre quelqu'un. Et un arrivant au sas (radio ou personne de passage) peut se faire attendre longtemps.
- Options envisagées : (1) construire, affecter, collecter, ouvrir les objectifs, accueillir un arrivant en dernier ; (2) l'ordre de la liste, avec une salle et une ressource données au départ (règle de jeu à ajouter dans le core).
- Réponse : provisoirement (1). Un arrivant est un événement `resident_arrived` de source radio, personne de passage ou caisse (pas une naissance). Une étape faite en avance n'est pas redemandée.
- Reporté dans : `godot/ui/tutorial/tutorial.gd`

## Q-172 — Quand le tutoriel s'affiche

- Statut : open
- Posée par : R.05 (2027-01-01)
- Contexte : « au premier lancement d'une nouvelle partie » ne dit pas quoi faire d'un joueur qui quitte au milieu, ni d'une partie sauvegardée avant l'arrivée du tutoriel.
- Options envisagées : (1) à chaque nouvelle partie tant qu'il n'est ni fini ni quitté, jamais en reprenant une partie sauf après « Revoir le tutoriel » ; (2) le reprendre aussi à « Continuer », à l'étape en cours.
- Réponse : provisoirement (1), le plus discret.
- Reporté dans : `godot/main.gd`

## Q-173 — Copie de secours en mode Survie

- Statut : open
- Posée par : R.06 (2027-01-01)
- Contexte : en mode Survie il n'y a qu'un emplacement et aucun chargement manuel. La copie de secours est un état un peu plus ancien : abîmer volontairement le fichier permettrait de revenir en arrière.
- Options envisagées : (1) proposer la copie dans tous les modes ; (2) la refuser en Survie et perdre la partie à la moindre corruption ; (3) la proposer en Survie en marquant la partie.
- Réponse : provisoirement (1), demandé par R.06 : elle n'est proposée que si le fichier ne se charge pas.
- Reporté dans : `godot/main.gd`

## Q-180 — Pénurie d'énergie : les générateurs

- Statut : open
- Posée par : R.10 (2027-01-01)
- Contexte : la règle § 2.4 désactivait aussi les salles d'énergie ; désactivées en cours de cycle, elles ne le finissaient jamais et la partie était perdue (3 graines sur 10 en parties à séances, `docs/BALANCE.md`).
- Options envisagées : (1) ne jamais désactiver les salles d'énergie ; (2) les désactiver en dernier et les réactiver dès qu'elles ont un résident ; (3) produire un minimum d'énergie même désactivées.
- Réponse : provisoirement (1), la plus simple qui rend le blocage impossible ; les salles d'énergie désactivées d'une ancienne sauvegarde sont réactivées.
- Reporté dans : `GAME_RULES.md` § 2.4, `crates/core/src/systems/consumption.rs`

## Q-181 — Production très supérieure à la consommation

- Statut : answered
- Posée par : R.10 (2027-01-01)
- Contexte : un module de production nourrit plus de 300 habitants ; les stocks restent au plafond (`docs/BALANCE.md`, constat 2).
- Options envisagées : (1) cycles de base ×10 (générateur 300/280/260 s, cuisine et eau 320/300/280 s) ; (2) consommation ×10 ; (3) laisser, le jeu étant voulu détendu.
- Réponse : (1) : cycles de base des six salles d'énergie, d'eau et de nourriture × 10 (décision de conception, R.12).
- Reporté dans : `packs/base/rooms/`, `GAME_RULES.md` § 5 et § 9.12, `docs/BALANCE.md`

## Q-182 — Plafond de population

- Statut : answered
- Posée par : R.10 (2027-01-01)
- Contexte : rien ne limite la population sinon la grille : plus de 600 habitants en 30 jours, au-delà de l'abri de référence des performances (200).
- Options envisagées : (1) plafond de 200 dans `pack.json` ; (2) coût des dortoirs qui monte plus vite ; (3) pas de plafond.
- Réponse : (1) : `rules.max_population` 200 dans le pack `base`, absent par défaut (décision de conception, R.12).
- Reporté dans : `GAME_RULES.md` § 3.3, `DATA_FORMAT.md`, `packs/base/pack.json`, `crates/core/src/state/cache.rs`

## Q-183 — Piles sans emploi

- Statut : answered
- Posée par : R.10 (2027-01-01)
- Contexte : après le jour 7 les piles s'accumulent (environ 20 000 par jour en présence continue).
- Options envisagées : (1) coûts d'amélioration ×5 et piles bonus `[2, 3, 5]` ; (2) nouvelles dépenses (contenu) ; (3) laisser.
- Réponse : (1) : coûts d'amélioration × 5 et piles bonus `[2, 3, 5]` (décision de conception, R.12).
- Reporté dans : `packs/base/rooms/`, `GAME_RULES.md` § 5 et § 9.12

## Q-184 — Moments morts après le premier abri complet

- Statut : answered
- Posée par : R.10 (2027-01-01)
- Contexte : plus de 70 % de temps sans nouveauté au jour 30 ; le déblocage de salle le plus haut est à 50 habitants.
- Options envisagées : (1) étaler les déblocages jusqu'à 200 habitants ; (2) objectifs et quêtes supplémentaires ; (3) les deux.
- Réponse : (1) : déblocages étalés jusqu'à environ 100 habitants, valeurs originales (décision de conception, R.12).
- Reporté dans : `packs/base/rooms/`, `packs/base/objectives/`, `GAME_RULES.md`

## Q-185 — Radiation permanente

- Statut : answered
- Posée par : R.10 (2027-01-01)
- Contexte : seul un anti-rad la retire ; les explorateurs en gardent à vie sans laboratoire. Un tombé ne peut pas être réanimé quand l'abri est plein.
- Options envisagées : (1) la radiation baisse de 1 par heure sans pénurie d'eau ; (2) laisser ; (3) réanimation permise au-delà de la capacité.
- Réponse : (2) : on laisse, pour la parité ; la réanimation au-delà de la capacité reste refusée (décision de conception, R.12).
- Reporté dans : aucun changement

## Q-190 — Piles bonus des salles de production avancées

- Statut : open
- Posée par : R.12 (2027-01-01)
- Contexte : Q-183 ramène les piles bonus à `[2, 3, 5]` à la place de `[5, 8, 12]`, valeurs des trois salles de base. La centrale, le purificateur et la serre ont `[15, 22, 30]`, l'infirmerie et le laboratoire `[8, 12, 18]`.
- Options envisagées : (1) les laisser : la décision ne les nomme pas, et leurs récoltes sont déjà dix fois plus rares pour les trois premières ; (2) les réduire dans le même rapport.
- Réponse : provisoirement (1). À revoir si les piles s'accumulent avec ces salles en playtest (T5.21).
- Reporté dans : `docs/BALANCE.md`

## Q-200 — Raison « un enfant » dans le dortoir

- Statut : open
- Posée par : R.14 (2027-01-01)
- Contexte : le panneau du dortoir dit pourquoi aucun couple ne se forme. La demande citait le cas d'un enfant, mais le core refuse d'affecter un enfant à une salle (`resident_is_child`) : il n'est jamais dans un dortoir.
- Options envisagées : (1) pas de message propre à l'enfant : un adulte seul voit « un seul adulte » ; (2) autoriser les enfants au dortoir (règle de jeu).
- Réponse : provisoirement (1), aucune règle changée.
- Reporté dans : `docs/ROADMAP.md` R.14

## Q-201 — Animations réduites et dépôt d'un résident

- Statut : open
- Posée par : R.16 (2027-01-01)
- Contexte : « Animations réduites » n'existait qu'à travers « Économie d'énergie », qui limite aussi les images par seconde. Après un glisser-déposer, la vue du résident est au point de dépôt.
- Options envisagées : (1) une option « Animations réduites » à part, l'économie d'énergie l'impliquant toujours ; le résident déposé repart de l'endroit où il a été pris ; (2) pas de nouvelle option ; trajet depuis le point de dépôt.
- Réponse : provisoirement (1).
- Reporté dans : `docs/ARCHITECTURE.md` § 7


## Q-210 — Légendaire promis par une quête sans place libre

- Statut : open
- Posée par : R.20 (2027-01-01)
- Contexte : une quête promet un résident légendaire et l'abri est plein au retour de l'équipe. La quête ne se refait pas forcément.
- Options envisagées : (1) monnaie de remplacement, le légendaire reste à trouver (caisses) ; (2) le garder en attente à la porte jusqu'à ce qu'une place se libère (état et écran en plus).
- Réponse : provisoirement (1), la règle existante des caisses.
- Reporté dans : `docs/GAME_RULES.md` § 13.4

## Q-211 — Quêtes hebdomadaires

- Statut : answered
- Posée par : R.18 (2027-01-01)
- Contexte : P-310 parle de quêtes quotidiennes et hebdomadaires ; seules les quêtes « du jour » ont été ajoutées.
- Options envisagées : (1) quotidiennes seulement ; (2) ajouter un second rythme hebdomadaire.
- Réponse : (2), demandée par la tâche R.27.
- Reporté dans : `docs/PARITY.md` P-310, `docs/GAME_RULES.md` § 14.3

## Q-220 — Nom d'un abri d'avant la version 7

- Statut : open
- Posée par : R.25
- Contexte : une sauvegarde de version 6 n'a pas de nom, et la migration ne lit pas les packs.
- Options envisagées : (1) nom vide, montré « Abri sans nom », que le joueur choisit depuis le menu ; (2) lui donner un nom des packs au chargement.
- Réponse : provisoirement (1). Le nom par défaut d'une nouvelle partie dépend de la graine sans tirage, et l'écran de nouvelle partie s'ouvre désormais même avec un seul mode.
- Reporté dans : `docs/GAME_RULES.md` § 14.1

## Q-221 — Salon de coiffure : forme et prix

- Statut : open
- Posée par : R.26
- Contexte : P-115 demande de changer l'apparence d'un résident ; la tâche laisse le prix, le déblocage et la forme.
- Options envisagées : (1) salle unique sans poste, débloquée à 24 résidents, construite 800 piles, changement à 150, 100 puis 60 piles selon le niveau ; (2) salle avec un coiffeur affecté et une durée.
- Réponse : provisoirement (1). Les niveaux servent à baisser le prix. Le joueur automatique ne la construit pas.
- Reporté dans : `docs/GAME_RULES.md` § 14.2

## Q-222 — Semaine et nombre de quêtes de la semaine

- Statut : open
- Posée par : R.27
- Contexte : la tâche demande une ou deux quêtes de la semaine, qui tournent de façon déterministe.
- Options envisagées : (1) semaine du lundi au dimanche d'après la date envoyée par l'hôte, deux quêtes, huit dans le pack ; (2) sept jours glissants depuis le début de la partie.
- Réponse : provisoirement (1), comme les quêtes du jour. Les quêtes de la semaine ne sont pas marquées sur la carte une fois faites.
- Reporté dans : `docs/GAME_RULES.md` § 14.3


## Q-223 — Mortalité en `sessions` (R.29)

- Contexte : les morts venaient des explorateurs restés dehors pendant une absence avec peu de trousses.
- Options envisagées : (1) joueur automatique plus prudent (niveau 10, 15 trousses et anti-rad) ; (2) adoucir l'exploration dans le pack (dégâts, radiation), ce qui change le jeu aussi en présence ; (3) rappel automatique hors ligne, une nouvelle règle.
- Réponse : provisoirement (1). Le pack est inchangé ; le risque pour une personne qui joue est à juger au playtest (T5.21).
- Reporté dans : `docs/BALANCE.md`

## Q-230 — Seuils de l'avertissement de risque (R.33)

- Contexte : la première cause de mort mesurée est le départ d'un résident trop faible ou mal équipé (Q-223).
- Options envisagées : (1) seuils du joueur automatique de R.29 (niveau 10, 10 trousses, 5 anti-rad), score pondéré par raison ; (2) simulation du trajet pour estimer une probabilité de mort, coûteuse et dépendante de la durée d'absence, inconnue au départ.
- Réponse : (1), dans `rules.risk` du pack. Confirmation à partir d'un score de 4 ; un avertissement seul en dessous. La tenue et l'animal ne comptent pas, seulement l'arme. Seuils à juger au playtest (T5.21).
- Reporté dans : `docs/GAME_RULES.md` § 11.13, `docs/DATA_FORMAT.md`

## Q-231 — Niveau demandé pour une quête (R.33)

- Contexte : un seuil unique ne convient pas à des quêtes de difficultés différentes.
- Réponse : la quête fait foi (`recommended_level`) ; la quête sans niveau conseillé ne signale jamais `low_level`. La quête du tutoriel donne un avertissement, sans confirmation.
- Reporté dans : `docs/GAME_RULES.md` § 11.13

## Q-240 — Licence des assets générés par le projet

- Statut : open
- Posée par : R.34
- Contexte : le contenu du pack de base passe sous CC-BY-SA 4.0 (ADR-005), mais ses images (`packs/base/assets/`), les sons et les icônes sont déjà listés en CC0 1.0 dans `CREDITS.md`.
- Options envisagées : (1) les assets générés restent en CC0, la CC-BY-SA couvre les données et les textes du pack ; (2) passer aussi ces assets sous CC-BY-SA 4.0.
- Réponse : provisoirement (1), rien n'est changé aux assets.
- Reporté dans : `CREDITS.md`

## Q-241 — Détails des notifications

- Statut : open
- Posée par : R.35
- Contexte : `GAME_RULES.md` § 12.9 demande de regrouper les `production_ready`, sans dire à quel moment ni avec quel délai minimal. Android ne peut pas afficher la demande de permission au-dessus d'un jeu en pause.
- Options envisagées : (1) la notification groupée part quand la dernière salle est prête / (2) quand la première l'est ; délai minimal de 60 s ou aucun ; permission demandée au retour du premier passage en arrière-plan ou pendant la mise en pause.
- Réponse : provisoirement (1), 60 s au moins, permission demandée au premier retour (et à l'activation de l'option). La toute première absence n'a donc pas de notification.
- Reporté dans : `docs/GAME_RULES.md` § 12.9

## Q-250 — SDK minimum et ABI de l'APK

- Statut : answered
- Posée par : porteur du projet (2027-01-01), l'APK ne s'installait pas sur BlueStacks
- Contexte : `minSdk` 34 (Android 14) écartait BlueStacks (Android 9 ou 11) et beaucoup de téléphones ; l'APK n'avait que `arm64-v8a`.
- Réponse : `minSdk` 28 (Android 9) et `x86_64` en plus de `arm64-v8a`. Le greffon de notifications ne demande la permission `POST_NOTIFICATIONS` qu'à partir d'Android 13 ; avant, il suit le réglage des notifications de l'application. L'APK passe d'environ 83 à 161 Mo.
- Reporté dans : `godot/export_presets.cfg`, `tools/build.sh`, `.github/workflows/ci.yml`, `docs/ARCHITECTURE.md` § 8

## Q-260 — Arrivée du tutoriel

- Statut : open
- Posée par : R.38
- Contexte : le tutoriel est un réglage de l'appareil, l'arrivée est une règle de la partie.
- Choix appliqués : une seule fois par partie (`tutorial_arrival`) ; le tutoriel fini ou quitté ferme l'arrivée de la partie (`end_tutorial`) ; une partie d'avant `save_version` 8 garde son arrivée (le tutoriel relancé depuis les options la donne) ; un raid en cours ne l'empêche pas, contrairement aux errants ; abri plein, la bulle le dit et « Passer » termine le tutoriel. `save_version` monte hors de la règle « une fois par phase ».
- Reporté dans : `docs/GAME_RULES.md` § 14.5

## Q-261 — Sortie du sas

- Statut : open
- Posée par : R.41
- Contexte : le sas doit déboucher physiquement dehors, sans changer de règle ni déplacer la grille.
- Choix appliqués : la falaise (et non le puits vers la surface) : le sas est toujours en colonne 0 de l'étage 0, le terrain à gauche de la grille devient le dehors, au niveau du sol du sas. Les arrivants, les explorateurs et les équipes y marchent ; les pillards s'y tiennent tant que la porte tient. Le visiteur rare n'entre par la porte que si sa salle est à l'étage du sas : plus bas, il apparaît sur place, car il ne reste que quelques secondes. Un résident lâché sur ce terrain est proposé pour l'exploration, comme à la surface.
- Reporté dans : `docs/ARCHITECTURE.md` § 7

## Q-270 — Groupes de la barre des ressources

- Statut : answered
- Posée par : R.42
- Contexte : le joueur veut les ressources différenciées par type (abri, crédits…) ; un mod doit pouvoir ajouter un groupe.
- Réponse (choix technique) : les groupes sont des données de pack (`hud_groups` de `resources.json`), pas une liste fixe du moteur. Ressource sans groupe ou de groupe inconnu : dernier groupe « Divers » (avertissement seulement pour un groupe inconnu, pour qu'un mod dont la dépendance change reste jouable). La règle d'alerte à 0 vient du groupe (`alert_on_empty`) et non d'identifiants dans `godot/` : un pack sans groupes n'a plus d'alerte de pénurie dans la barre.
- Reporté dans : `docs/DATA_FORMAT.md` § 3, `docs/ARCHITECTURE.md` §§ 6 et 7

## Q-280 — Contenu de l'aperçu d'une amélioration

- Statut : open
- Posée par : R.44
- Contexte : aucune règle ne dit quels chiffres montrer avant d'améliorer une salle.
- Choix appliqués : les chiffres propres à la salle qui dépendent de son niveau ou de sa largeur, avec les résidents présents ; « maintenant » est la salle seule, « après » la salle réunie quand l'amélioration la fusionne avec une voisine (une phrase le dit) ; la durée d'entraînement est la durée de base par point (celle de chaque résident dépend de sa valeur et de son moral) ; le risque d'accélération, le même à tous les niveaux, n'est pas montré ; le bouton « Améliorer » reste actif quand les piles manquent, pour voir l'aperçu.
- Reporté dans : `docs/ARCHITECTURE.md` § 6

## Q-290 — Moral à partir duquel un visage sourit ou se ferme

- Statut : open
- Posée par : R.46
- Contexte : les résidents montrent leur moral par le visage ; `docs/GAME_RULES.md` ne dit pas où sont les seuils.
- Choix appliqué (affichage seulement, `shelter/resident_painter.gd`) : sourire à partir de 70, visage fermé sous 40, neutre entre les deux.

## Q-291 — Heures de la nuit du dortoir

- Statut : open
- Posée par : R.47
- Contexte : les résidents d'un dortoir dorment « la nuit » ; le jeu n'a pas d'heure du jour, seulement la date réelle (§ 12.8).
- Choix appliqué (affichage seulement, `shelter/display_clock.gd`) : depuis R.52, l'heure de la journée d'affichage de Q-300 (la même que celle du ciel), de 22 h à 7 h, soit 4 min 30 s sur 12 min de temps de jeu ; avant, l'heure locale de l'appareil. Le sommeil ne change rien à la partie.

## Q-292 — Geste de travail d'un type de salle

- Statut : open
- Posée par : R.47
- Contexte : aucune donnée ne dit quel geste montrer dans une salle.
- Choix appliqué : déduit de la définition (catégorie, ressource produite comparée à celles des règles, fabrication, radio, bureau, salon) et, pour l'entraînement, du métier de production qui utilise la même aptitude ; aucun identifiant de salle dans `godot/`. Depuis R.52, un type de salle peut nommer son geste (`work_gesture`, `docs/DATA_FORMAT.md` § 5) ; le pack `base` le fait pour la serre et la culture hydroponique (`tend`, arrosoir).

## Q-300 — Jour et nuit à la surface

- Statut : open
- Posée par : R.50
- Contexte : le jeu n'a pas d'heure de la journée ; aucune règle ne dit la durée d'un jour.
- Choix appliqués : affichage seulement ; un jour dure 12 minutes du temps de jeu montré par le HUD et une partie commence en fin de matinée (`DisplayClock.DAY_MS`, `DisplayClock.START`, lues par le ciel et par le dortoir). Rien du jeu n'en dépend. Les teintes des lampes sont des données d'affichage (`godot/effects/room_lights.json`).
- Reporté dans : `docs/ARCHITECTURE.md` § 7

## Q-310 — Où sont les lits d'une salle

- Statut : open
- Posée par : R.52
- Contexte : les dormeurs se couchent sur les lits peints ; les images des salles ne disent pas où ils sont.
- Choix appliqué (affichage seulement) : un fichier d'affichage, `godot/effects/room_beds.json`, par type de salle, niveau et largeur en modules (un niveau absent prend celui du dessous, une largeur absente répète les lits d'un module). `tools/room_art.py` l'écrit à partir de ses dessins (`--check` dans `check.sh` et la CI) et un test vérifie qu'un oreiller est peint à ces places dans les images du dortoir, à chaque niveau et largeur. Une salle sans entrée (mod, thème qui déplace les lits) garde le matelas au sol ; un champ facultatif des packs réglerait ce cas.

## Q-311 — Quand l'arme d'un résident se voit

- Statut : open
- Posée par : R.52
- Contexte : une arme portée en permanence, même au lit, gêne la lecture ; aucune règle ne dit quand la montrer.
- Choix appliqué (affichage seulement) : à la sortie de l'abri et au retour, pendant un incident ou un raid dans sa salle, et sur les portraits (équipe de quête, coiffure). Le reste du temps les mains sont libres ou tiennent l'outil de la salle, y compris pour ceux qui gardent le sas.

## Q-320 — Volume à part pour les sons des boutons

- Statut : open
- Posée par : R.54
- Contexte : les options ont « Volume de la musique » et « Volume des effets » ; les sons des boutons (clic, confirmation, annulation) passent par les effets.
- Choix appliqué : pas de bus ni de réglage de plus ; baisser les effets les baisse aussi.

## Q-330 — Salles qui s'assombrissent la nuit

- Statut : open
- Posée par : R.56
- Contexte : la nuit de la surface est une horloge d'affichage (Q-300) ; aucune règle ne dit quelles salles baissent leurs lampes. Les résidents, eux, dorment selon l'heure de l'appareil (Q-291) : les deux nuits peuvent ne pas coïncider.
- Choix appliqué (affichage seulement) : les salles de catégorie `housing` passent en veilleuse, les autres restent allumées (`night` de `godot/effects/room_lights.json`). La nuit suivie est celle du ciel (`SurfaceSky`).
- Reporté dans : `docs/ARCHITECTURE.md` § 7

## Q-340 — Combien de menaces montrer pour un incident

- Statut : open
- Posée par : R.58
- Contexte : le core n'a qu'une santé par incident et par salle ; il ne connaît ni nombre d'ennemis ni positions.
- Choix appliqué (affichage seulement) : la santé est montrée comme un groupe de menaces (3 humains ; 2 à 10 autres selon le genre et la largeur) qui tombent une à une à mesure qu'elle baisse, avec une seule barre de vie. Les coups et les chiffres de dégâts sont déduits des baisses de santé de l'instantané.
- Reporté dans : `docs/ARCHITECTURE.md` § 7

## Q-341 — Où se tiennent les camps d'un combat

- Statut : open
- Posée par : R.58
- Contexte : aucune règle ne place les combattants dans la salle.
- Choix appliqué (affichage seulement) : les menaces tiennent la droite, ou la gauche quand elles arrivent de là (toujours dans le sas, côté porte) ; dans une salle large, les deux camps se rejoignent au milieu. Les résidents protégés par le core (enfants, grossesses) et ceux sans salle, montrés dans le sas, restent accroupis au fond.
- Reporté dans : `docs/ARCHITECTURE.md` § 7

## Q-350 — Numéro de version de la première publication

- Statut : open
- Posée par : R.60
- Contexte : le projet et les exports disaient `0.0.1` (code 1) ; aucune règle ne fixe la numérotation.
- Choix appliqué : version `0.1.0` (celle du pack `base`), code Android 1, dans `godot/project.godot` et `godot/export_presets.cfg`. Le code devra augmenter à chaque envoi sur un magasin.

## Q-351 — Quand la musique de combat se joue

- Statut : open
- Posée par : R.61
- Contexte : aucune règle ne dit quelle musique accompagne quel moment ; les morceaux n'ont été vérifiés que par leurs mesures (crête, niveau moyen), personne ne les a écoutés.
- Choix appliqué (affichage seulement) : combat tant qu'un incident ou un raid fait tourner sa boucle, ou qu'une quête est suivie à l'écran (même en trajet ou en dialogue) ; à confirmer à l'écoute.

## Q-352 — Publication sur un magasin

- Statut : open
- Posée par : R.62
- Contexte : un envoi sur Google Play demande des éléments que seul le porteur du projet peut fournir ou décider.
- À fournir : politique de confidentialité à une adresse publique (le jeu n'envoie rien, les sauvegardes restent sur l'appareil) ; adresse de contact ; réponses au questionnaire de classification (combats, morts, grossesses à l'écran) ; catégorie (proposée : Simulation) ; export en AAB signé (`gradle_build/export_format` vaut 0, APK).
- Choix appliqué : descriptions, images et notes en brouillon dans `store/` ; ni signature ni format d'export changés.
- Réponse du porteur du projet : aucune donnée collectée, tout reste local (politique dans `store/privacy_fr.md` et `store/privacy_en.md`) ; contact : contact@ggestin.com ; classification : proposition dans `store/content_rating.md` ; signature : plus tard, à la fin du projet. Restent : adresse publique de la politique, questionnaire dans la console, AAB signé.

## Q-370 — `rules.infestation` absent du pack `base`

- Statut : open
- Posée par : R.65
- Contexte : `GAME_RULES.md` § 13.3 dit que `base` a `infestation` (1 500 s, chance 0,12), mais `packs/base/pack.json` ne l'a pas : `base:borers` et `base:leeches`, et tout incident `spawn` d'un mod, n'apparaissent jamais.
- Choix appliqué : rien de changé (hors tâche) ; le guide du modding signale le défaut.

## Q-371 — Installer un mod dans un jeu exporté

- Statut : open
- Posée par : R.65
- Contexte : sur ordinateur, un mod copié dans `user://packs` est effacé dès qu'une mise à jour change les packs (`PackInstaller` remplace le dossier) ; sur Android, aucun mod ne peut être ajouté ; retirer ou mettre à jour un mod rend la partie illisible (Q-017). Faut-il un dossier de mods séparé (`user://mods`), un import en jeu, une tolérance au chargement ?
- Choix appliqué : rien de changé ; le guide décrit le comportement actuel.
