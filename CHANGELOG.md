# Changelog

Toutes les évolutions notables du projet. Format inspiré de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versionnement sémantique.

Chaque PR ajoute une ligne dans « Non publié », dans la bonne catégorie : Ajouté, Modifié, Corrigé, Supprimé, Données, Format (changement de `schema_version` ou de `save_version`).

## [Non publié]

### Combats
- Pendant un incident ou un raid, les résidents font face et frappent avec leur arme ou à mains nues (seau d'eau contre le feu) ; pillards, rats, insectes, sangsues, feu et fumée ont leurs poses ; coups avec éclat et recul, chiffres de dégâts, barres de vie ; les pillards cognent la porte, qui montre sa santé, puis entrent et passent de salle en salle ; un résident tombé s'allonge et se relève à la réanimation ; la victoire est fêtée. « Réduire les effets » retire éclats et chiffres. Affichage seulement (R.58, R.59).

### Préparation du magasin
- Dossier `store/` : icône, images de présentation, captures fr et en prises dans le jeu (`tools/store_shots.gd`), descriptions et brouillon des notes de version (R.62).

### Musique et ambiance
- Thème du titre, ambiance de l'abri (secteur, ventilation, gouttes) et musique de combat (incidents, raids, quêtes suivies), originaux et générés par `tools/make_music.py` ; fondus enchaînés de l'un à l'autre, réglés par le volume de la musique (R.61).

### Démarrage et écran titre
- Image de démarrage au nom du jeu à la place de celle du moteur ; écran titre animé : ruines de 1987 au crépuscule, coupe d'un petit abri où des résidents travaillent et marchent, poussière, mot-symbole au pochoir, numéro de version (0.1.0) ; fondu vers la partie (R.60).
- Nouvelle icône de l'application (un abri éclairé sous les ruines), avec couche monochrome pour les icônes à thème (R.60).

### Panneaux et fenêtres
- L'aperçu d'une amélioration montre les salles avant et après en grandes images (R.63).
- Les messages restent visibles au-dessus des écrans, à côté du panneau ouvert ou en bandeau, sans couvrir un bouton (R.63).
- Vignettes du menu de construction plus grandes (R.63).
- Les listes vides le disent avec un dessin et un conseil ; les montants de piles, d'accélérateurs et de récompenses portent leur icône ; le compte rendu d'absence sépare le produit (vert) du consommé (rouge) ; la liste des résidents ne coupe les noms sur deux lignes que si la place manque (R.63, R.64).

### Modding
- Guide du modding (`docs/MODDING.md`, traduction `docs/MODDING.en.md`) : empilement des packs, tutoriel, erreurs de `validate`, installation, équilibrage, images, limites, référence des fichiers (R.65).
- Packs d'exemple `examples/mods/brasserie/` et `examples/mods/dusk_colors/`, validés par les tests (R.66).
- `docs/DATA_FORMAT.md` : correction de la liste des schémas et des règles sur les identifiants et les noms de fichiers.

### Résidents : retours de revue
- L'arme ne se voit qu'à la sortie et au retour, pendant un incident ou un raid et sur les portraits ; le reste du temps les mains sont libres ou tiennent l'outil de la salle (R.52).
- Les dormeurs montent se coucher sur les lits superposés du dortoir ; le dortoir suit la même horloge d'affichage que le ciel, plus celle de l'appareil (R.52).
- Les résidents à l'arrêt s'écartent les uns des autres, une foule se range sur deux rangs et ceux qui attendent une cabine font la queue (R.52).
- La serre et la culture hydroponique s'arrosent au lieu de se « remuer » ; les coiffures hautes ne sont plus coupées sur les portraits (R.52).
- Données : champ facultatif `work_gesture` des salles (`schema_version` inchangé) (R.52).

### Interface
- Le compteur de la barre du haut monte quand les icônes d'une collecte arrivent, et non avant ; les fenêtres s'ouvrent et se ferment en fondu (les panneaux latéraux glissent) ; les boutons s'enfoncent et ont un son de confirmation ou d'annulation ; les messages glissent et s'empilent sans saut ; les jauges et les chiffres des fiches bougent en douceur. Avec « Réduire les effets » ou « Animations réduites », tout est immédiat (R.54).

### Art des salles
- Chaque salle change d'aspect à chaque niveau : abri de fortune (blocs nus, ampoule, matériel récupéré), puis réparé et rangé, puis bien équipé (panneaux, tubes lumineux, carrelage, plus de machines) ; une salle de trois modules a une annexe au milieu et un conduit qui la traverse. L'aperçu d'une amélioration montre ce qu'on obtient (R.56).
- La nuit, le dortoir passe en veilleuse ; les autres salles restent allumées.
- Les thèmes décorent le mur derrière l'équipement au lieu de le couvrir (R.57).

### Personnages et animations
- Les résidents ont des silhouettes nettes (tête, torse, bras, jambes, bottes, contour), des coiffures et des barbes lisibles, des yeux qui clignent, un visage selon leur moral et une ombre ; de loin, la figure est simplifiée (R.46).
- La marche suit la distance parcourue, avec demi-tour ; à l'arrêt on regarde autour, on s'étire, on bâille, on discute ; chaque genre de salle a son geste (manivelle, vanne, marteau, marmite, micro, haltères…) ; la nuit le dortoir dort ; un résident porté pend puis atterrit ; en cabine il attend face au joueur. Affichage seulement (R.47, R.48).

### Effets et ambiance
- Les ressources collectées volent jusqu'à la barre du haut ; un incendie a flammes, braises et fumée, et fume encore une fois éteint ; les travaux et démolitions soulèvent de la poussière ; un incident ou un raid secoue la caméra et allume une lampe d'urgence rouge ; une production prête luit (R.49).
- Les salles ont des halos chauds ou froids ; sans énergie elles clignotent et crachent des étincelles. En surface, le jour et la nuit se suivent (étoiles, lune, ruines, lampadaires), d'après le temps de jeu affiché (R.50).
- Option « Réduire les effets et les secousses » ; l'option « Animations réduites » et l'économie d'énergie les calment aussi.
- Corrigé : un pack sans `hud_groups` qui alertent signale de nouveau ses ressources limitées à 0 (réserves exceptées).

### Barre des ressources
- Les ressources du haut de l'écran sont rangées par type : abri, crédits (mis en avant), réserves, matériaux, puis la population ; toucher un cadre le nomme. Seules les ressources de l'abri clignotent à 0 (la ferraille vide n'est plus une pénurie). La barre se resserre si elle ne tient pas, et ne cache plus le sas (R.42, R.43).
- Données : `hud_groups` et, par ressource, `hud_group` et `hud_order` dans `resources.json` (facultatifs, `schema_version` inchangé).

### Aperçu des améliorations
- « Améliorer » ouvre d'abord un aperçu : la salle maintenant et au niveau suivant, ses chiffres « maintenant → après » (gains en vert, coût en rouge), le prix. Rien n'est payé sans confirmation ; trop cher, la raison est donnée (R.44).
- L'aperçu tient en très grand texte sans défiler, et un écart de durée de moins d'une minute s'écrit en secondes (R.45).

### Retours de playtest
- Le temps de jeu est masqué par défaut ; option « Afficher le temps de jeu ». Le cadre du tutoriel va sur une salle que l'affichage et les messages laissent libre (R.37).
- Tutoriel, étape 5 : une personne se présente tout de suite à la porte ; abri plein ou arrivée déjà faite, la bulle le dit (R.38). Format : `save_version` 8.
- Mode construction : les messages passent au-dessus du carrousel et de la barre de placement. Le choix d'un explorateur donne la vraie raison quand personne ne peut partir. La liste des résidents tient en largeur en très grand texte. Le panneau du bureau dit à quoi il sert, les équipes dehors et les quêtes proposées (R.39).
- Le sas débouche dehors : une falaise à gauche de la grille, avec sa porte et un terrain à ciel ouvert par lequel les explorateurs sortent et les arrivants entrent ; les pillards se tiennent devant la porte tant qu'elle tient ; la caméra défile jusque-là (R.41). Affichage seulement.

### Android
- L'APK s'installe dès Android 9 et sur les émulateurs x86_64 comme BlueStacks (`arm64-v8a` et `x86_64`) ; les notifications suivent la version d'Android (R.36, Q-250).

### Notifications
- Sur Android, le jeu en arrière-plan prévient (production prête, explorateur rentré, naissance…) ; réglages en tout et par genre dans les options, permission demandée après la première sortie du jeu (R.35, T5.19).

### Licence
- OpenShelter est libre à copyleft : code sous GPL-3.0-or-later, contenu du pack de base sous CC-BY-SA 4.0 ; textes dans `LICENSE` et `packs/base/LICENSE`, écran Crédits à jour (R.34).

### Parité
- Nom de l'abri : proposé et modifiable à la nouvelle partie, montré et changé depuis le menu de pause (R.25).
- Apparence des résidents (coiffure, couleurs, barbe) dans la partie, et salon de coiffure qui la change, avec aperçu (R.26).
- Quêtes de la semaine : huit quêtes longues et mieux récompensées, deux par semaine, marquées sur la carte (R.27).
- Très grands textes : les actions de l'inventaire passent sous le texte quand la place manque, et le panneau d'une salle à deux ressources montre ses résidents sans défiler (R.28).
- Équilibrage : le joueur automatique n'envoie dehors que des résidents de niveau 10 ou plus, avec 15 trousses et anti-rad ; morts au jour 30 en `sessions` de 36 à 10 en médiane (R.29).
- Salon de coiffure : le panneau de la salle dit ce qu'elle fait, le prix d'un changement (et le prochain prix après amélioration) et qui peut en profiter (R.30).
- Carte des quêtes : le badge « Semaine » a sa propre place, sans mordre sur le lieu ni sur les noms voisins (R.31).
- Très grands textes : les actions d'un combat de quête restent visibles, les noms d'ennemis ne sont plus coupés au milieu d'un mot, et les messages passent sous la bulle du tutoriel (R.32).
- Avertissement avant une expédition ou une quête risquée (niveau, santé, trousses, anti-rad, arme, équipe incomplète), avec confirmation quand le risque est élevé ; il n'empêche rien (R.33). Seuils facultatifs `rules.risk` dans `pack.json`.
- Format : `save_version` 7.
- Vente d'objets contre des piles, selon la rareté : bouton « Vendre » (et « Tout vendre ») dans l'inventaire et sur la fiche d'un objet, confirmation pour les objets rares et plus (R.17).
- Quêtes du jour : chaque jour, le bureau en propose trois parmi celles débloquées ; vingt quêtes de plus et cinq lieux de plus (R.18).
- Menaces : les rafleurs de vivres attaquent la porte et volent de la nourriture ; les scarabées foreurs apparaissent plutôt au bord de l'abri, les sangsues dans les salles les plus profondes (R.19).
- Résidents légendaires : dix personnages nommés, uniques, trouvés dans les caisses rares ou promis par des quêtes (R.20).
- Jardin hydroponique : une salle qui produit à la fois de la nourriture et de l'eau (R.21).
- Format : `save_version` 6 (date des réussites de quêtes ; résidents légendaires).

### Préparation de la sortie
- Contrôle visuel des nouveautés : les trois nouvelles menaces ont leur dessin (au lieu d'un rectangle portant leur nom en anglais), et une carte du menu de construction s'élargit au lieu de couper un mot en grand texte (R.24).
- Carte des quêtes lisible : noms des lieux sans chevauchement, icônes plus grandes (dessins pour les cinq lieux qui n'en avaient pas), carte plus large, qui défile quand les lieux ne tiennent pas (R.23).
- Rattrapage de 24 h : 153 millions d'instructions contre 179, mêmes résultats ; `tools/bench_instructions.sh` pour les compter (R.22).
- Les résidents ne se téléportent plus : ils marchent d'une salle à l'autre et prennent le monte-charge, dont la cabine monte et descend ; ils entrent et sortent par la porte du sas. Option « Animations réduites » (R.16).
- Menu de construction : bandeau en bas de l'écran qu'on fait glisser (ou molette, flèches), avec le visuel de chaque salle, les salles débloquées d'abord ; au-dessus, son explication et le bouton « Construire ». Annuler le placement ramène au carrousel (R.15).
- Femmes et hommes se distinguent : silhouettes différentes dans l'abri, symbole dans la fiche, la liste des résidents (avec un filtre), « Qui prend ? », l'affectation, la carte d'arrivée et la salle (R.14).
- Dortoir : le panneau montre le rapprochement et son avancement, les couples, les naissances attendues, et dit pourquoi rien ne se passe ; les deux résidents se rejoignent, des cœurs montent, sons du couple, de la grossesse et de la naissance (R.14).
- Rattrapage de 24 h : de 20,3 ms à 15,6 ms (78 % du budget), mêmes résultats (R.01).
- Interface : les objectifs ne sont plus recalculés ni renvoyés à chaque image, les écrans Objectifs et Robots ne se mettent à jour que sur changement (ou une fois par seconde pour les décomptes), et l'inventaire comme « Qui prend ? » construisent leurs cartes dans un budget de temps par image.
- Nombres écrits selon la langue : virgule décimale et milliers groupés en français (espace insécable), point et virgules en anglais (R.03).
- Cibles tactiles de 48 px au moins ; le compte rendu d'absence défile quand il est plus long que l'écran (R.04).
- Tutoriel d'accueil à la première nouvelle partie : cinq étapes guidées et sautables, qui avancent sur les événements du jeu ; « Revoir le tutoriel » dans les options (R.05).
- Sauvegarde abîmée : le jeu propose la copie de secours et garde le fichier abîmé, mode Survie compris (R.06).
- Ouverture de « Qui prend ? », de l'inventaire et des objets d'un résident : les cartes sont construites à partir de l'image suivante (R.07).
- Tailles de texte grande et très grande : plus de texte ni de bouton hors de l'écran sur les écrans passés en revue (R.08).
- Export Linux et Windows par `tools/export_desktop.sh`, qui démarre le jeu exporté ; job CI `desktop` (R.09).
- Équilibrage : joueur automatique (`openshelter-cli simulate --player`, `tools/balance.sh`) et rapport `docs/BALANCE.md` (R.10).
- Corrigé : une pénurie d'énergie pouvait désactiver les générateurs pour toujours ; les salles d'énergie ne sont plus désactivées (R.10, Q-180).
- Mentions et licences des composants tiers : `THIRD_PARTY_NOTICES.md` et écran Crédits (R.11).
- Équilibrage du pack `base` : cycles des salles d'énergie, d'eau et de nourriture × 10, coûts d'amélioration × 5, piles bonus `[2, 3, 5]`, plafond de 200 habitants, déblocages étalés jusqu'à 95 habitants (R.12).
- Format : `rules.max_population`, facultatif ; erreur de commande `population_limit` ; `schema_version` et `save_version` inchangés (R.12).
- Audit de parité : statut et preuve de chaque mécanique dans `docs/PARITY.md`, et liste de ce qui reste (R.13).

### Phase 5
- Interface des objectifs et succès, visiteur à toucher, décorations des saisons, santé de la porte dans le panneau du sas, choix du mode à la nouvelle partie, date locale envoyée au core (T5.18).
- Pont de la phase 5 : mode à la nouvelle partie, robots, caisses, objectifs, succès, visiteur, calendrier et saisons dans l'instantané, les définitions et les requêtes (T5.16).
- Interface des animaux (emplacement sur la fiche, filtre d'inventaire, animal à côté de son résident), des robots (étage, envoi, rappel, réparation) et des caisses (ouverture carte par carte) ; aucun achat (T5.17).
- Abri de référence avec animaux, robots, objectifs et saison ; tous les budgets tenus (rattrapage de 24 h : 19,8 ms pour 20 ms) (T5.20).
- Sauvegarde en `save_version` 5 : migration 4 → 5 (mode par défaut, compteurs à 0), fixture v5 (T5.15).
- Pack `base` : 13 animaux, robot de service, deux caisses, 29 objectifs et succès, modes Normal et Survie, trois saisons, thème Lanternes, porte du sas (T5.14).
- Prévision des notifications (`notification_forecast`) : ce qui arrivera si rien ne change, par délai, sans effet sur la partie (T5.13).
- Calendrier (commande `set_calendar_date`, le core n'a pas d'horloge) et saisons : début, fin, cadeau une fois par occurrence, thèmes, objectifs de saison (T5.12).
- Porte du sas : amélioration permise si le sas a une porte (refusée pendant un raid), santé de la porte selon le niveau (T5.11).
- Visiteur rare : arrivée en jeu seulement, départ à l'échéance, commande `catch_visitor`, monnaie selon la fortune, le mode et la saison, caisse possible (T5.10).
- Modes de jeu : choix à la nouvelle partie, modificateurs (mort définitive, chances et dégâts, consommation, accélération, accélérateur, récompenses) (T5.09).
- Succès : obtenus une fois, avec leur récompense, y compris pendant le rattrapage hors ligne (T5.08).
- Compteurs lus des événements, objectifs quotidiens (tirage, récompense, nouveau tirage avec délai) ; événement `exploration_round_played` (T5.07).
- Caisses : réception, ouverture avec garantie de rang, entrées de butin résident, robot et caisse, récompenses de quête `crates` (T5.06).
- Robots : exploration (un ramassage par tour, retour à la durée maximale ou au rappel, hors ligne compris) (T5.05).
- Robots de service : placement (un par étage), collecte périodique, combat contre les incidents, panne et réparation, limite convertie en monnaie (T5.04).
- Animaux : emplacement `pet`, valeur tirée à la réception, douze bonus appliqués à l'expérience, la santé, la production, les chantiers, l'entraînement, les combats, l'exploration, la radiation et la rareté des enfants (T5.03).
- Format : objectifs (`files.objectives`), modes (`files.modes`), saisons (`files.seasons`), `rules.objectives` et `rules.visitor`, noms de compteurs vérifiés (T5.02).
- Format : animaux (`kind: pet`), robots (`files.robots`), caisses (`files.crates`), entrées de butin `resident`, `robot`, `crate`, récompenses `rewards.crates`, `door` du sas, `rules.robots` et `rules.crates` (T5.01).

### Données
- Pack `base` : exploration plus douce (poids combat 12, calme 58 ; chien 1, pilleur 1 à 2, fouisseur 1 à 3) : un explorateur de départ sans trousse tient 111 min en médiane (Q-140).

### Modifié
- Inventaire : les objets identiques tiennent sur une carte « ×N » ; seules les cartes qui changent sont reconstruites, les longues listes sont construites par pages (T1.50).
- « Qui prend cet objet ? » : une seule requête groupée du pont (`equip_candidates`), les résidents par gain décroissant, les 20 meilleurs puis « Voir tout » (T1.51).
- Icônes des recettes de thèmes dans l'atelier et la liste des plans (T1.52).
- Atelier plus lisible : coûts et ingrédients « possédés / requis » en vert ou en rouge, raison du refus sous chaque recette (T1.53).
- Glisser-déposer d'un objet de l'inventaire sur un résident de l'abri ou sur sa fiche, avec l'aperçu du gain ; bouton « Inventaire » sur la fiche (T1.54).
- Passe anglais : les noms de salles trop longs s'écrivent plus petits au lieu d'être coupés, les écrans en liste tiennent dans l'écran, la carte du glisser garde sa hauteur (T1.55).
- Tactile et petit écran : listes défilables au doigt, cibles de 44 px au moins (rangées de la liste des résidents comprises), résidents plus faciles à toucher, nom des ressources au toucher, 30 images/s après 30 s sans entrée sur mobile (T1.56).
- Rattrapage de 24 h environ trois fois plus rapide, mêmes résultats (T2.17b).

### Ajouté
- Interface des quêtes : carte des lieux, choix de l'équipe, combats (ciblage, trousses, coup critique), dialogues, récompenses (T4.16).
- Interface de l'exploration : départ avec trousses et anti-rad (fiche, liste ou glisser vers la surface), explorateurs, journal, rappel, accélération, butin au retour, résumé hors ligne (T4.15).
- Pont de la phase 4 : explorateurs, équipes de quête, journal, requêtes et définitions de l'extérieur (T4.14).
- Benchmarks de l'extérieur : abri de référence avec explorateurs et équipes, `offline_outside` ; journal et tirages du butin allégés (T4.17).
- Sauvegarde version 4 et migration depuis la version 3 (T4.13).
- Réanimation dehors : retour d'un explorateur, membre qui rejoint son équipe ou rentre seul après une équipe décimée (T4.12).
- Pack `base` de l'extérieur : ennemis, butin, exploration, journal, lieux, quêtes, bureau du responsable et accélérateur ; `simulate --explorers` (T4.11).
- Accélérateur : fin immédiate d'un retour, d'un trajet, d'une marche ou d'un chantier (T4.10).
- Combat de quête attaque par attaque, cible choisie et coup critique (T4.09).
- Équipes de quête : départ, trajets, salles, dialogues, récompenses, abandon et trousses (T4.08).
- Bureau des quêtes : limite de salles, quêtes disponibles et places d'équipe (T4.07).
- Journal d'exploration : entrées en clés de localisation et valeurs, variantes tirées, taille maximale (T4.06).
- Retour d'exploration : rappel, arrivée avec butin et soins, rapport à fermer, explorateurs dans le rapport hors ligne (T4.05).
- Exploration en solitaire : départ, tours, combats, soins automatiques et chute, résidents dehors (T4.04).
- Tirage des tables de butin et livraison du butin, poids rares ajustés par la fortune (T4.03).
- Format des lieux, quêtes, bureau des quêtes, `max_count` et règles de l'extérieur (T4.02).
- Format des ennemis, tables de butin, exploration et journal (T4.01).
- Ateliers, plans et thèmes à l'écran (T3.12) : recettes avec coût, ingrédients et cause du refus, avancement, collecte et annulation, liste des plans, choix du décor d'une salle avec aperçu.
- Inventaire et équipement à l'écran (T3.11) : écran d'inventaire filtrable, choix de l'arme et de la tenue avec aptitudes avant / après, recyclage, arme visible dans l'abri.
- Pont phase 3 (T3.10) : objets, inventaire, équipement, chantiers, plans et thèmes dans l'instantané, les requêtes et les définitions ; les fabrications prêtes sont listées au retour d'une absence.
- Thèmes de salles (T3.07) : commande `SetRoomTheme`, sans effet sur les règles.
- Plans (T3.06) : `grant_plan`, événements `PlanLearned` et `PlanDuplicated` (doublon converti en ferraille).
- Ateliers (T3.05) : commandes `StartCraft`, `CancelCraft` et collecte d'un chantier, durée selon les résidents, chantiers hors ligne, rapport `crafts_ready`.
- Recyclage (T3.04) : commande `ScrapItem`, ferraille plafonnée au stockage.
- Équiper (T3.03) : commandes `EquipItem` et `UnequipItem`, bonus de tenue plafonné sur les aptitudes, dégâts des armes au combat.
- Objets et inventaire (T3.02) : capacité selon les entrepôts, recyclage automatique quand l'inventaire est plein, événements `ItemReceived` et `ItemScrapped`.
- Documentation initiale : CLAUDE.md, vision, architecture, conventions, format des packs, règles de jeu, plan de développement, matrice de parité, qualité, performance, décisions, glossaire, questions ouvertes, prompts de passation.
- Workspace Cargo (`openshelter-core`, `openshelter-cli`, `openshelter-godot`), Rust 1.100.1 figé dans `rust-toolchain.toml`, profil release, `.gitignore`, `.gitattributes`, `LICENSE` provisoire (T0.01).
- `rustfmt.toml`, `clippy.toml` (types et méthodes interdits pour le déterminisme), lints du core, `deny.toml` (licences, sources, avis de sécurité), `tools/check.sh` (T0.02).
- CI GitHub Actions, partie Rust (`.github/workflows/ci.yml`) : formatage, clippy, `cargo deny`, schémas et packs (dès qu'ils existent), tests, documentation, avec cache de compilation (T0.03).
- Types de base du core : `Milli`, `Ms`, `Bp` (opérations saturantes, `scale_bp`, lecture des décimaux depuis le texte), `ContentId`, erreurs `DecimalError` et `IdError`, `constants::TICK` (T0.04).
- `SimRng` : générateur ChaCha8 déterministe, état sérialisable (graine et position), `range`, `roll_bp`, `pick`, `pick_weighted`, valeurs de référence figées (T0.05).
- `openshelter-cli` (clap) avec la sous-commande `forbidden` : recherche des termes interdits de `tools/forbidden_terms.txt` dans le contenu et les noms des fichiers, hors documentation ; étape ajoutée à `tools/check.sh` et à la CI (T0.06).
- Structures `Raw*` du format des packs (`crates/core/src/data/raw.rs`, champs inconnus refusés, décimaux gardés sous forme de texte), sous-commande `openshelter-cli schema` (et `--check`), schémas JSON générés dans `schemas/` (T0.07).
- Chargement des packs (`data::load_packs`) : lecture, tri par dépendances, conversion en définitions (`Milli`, `Ms`, `Bp`, identifiants complétés), validation croisée avec erreurs regroupées (`DataError`), avertissements de traduction, `Registry` immuable ; sous-commande `openshelter-cli validate` ; fixtures `valid_*` et `invalid_*` (une par règle) (T0.08).
- `GameState` (temps, identifiants croissants, stocks, hash FNV-1a de la sérialisation JSON canonique), `Simulation` (`new_game`, `advance` par pas de 100 ms, `apply`, `drain_events`, `state`), `Command` et `SimEvent` sérialisés avec `type` en `snake_case`, `CommandError::code()`, systèmes (`TickContext`, système `time`), utilitaires de test (fonction `test-support`) (T0.09).
- Sous-commande `openshelter-cli simulate` (résumé de l'état après N heures), `tools/make_placeholders.py` (sprites placeholders générés depuis les données du pack, bibliothèque standard Python uniquement), pack de test `test_minimal`, test de déterminisme sur 1 heure (T0.10).
- Projet Godot 4.8 (`godot/`, warnings de typage en erreur), pont GDExtension `SimulationBridge` (godot-rust 0.5.6) avec `load_packs`, `new_game`, `advance`, `apply`, `drain_events`, `get_snapshot`, panics rattrapés à chaque méthode, `tools/build.sh`, `tools/test_godot.sh` (import headless et tests GUT 9.7.1), test de fumée du pont, gdtoolkit 4.8.0 (`requirements-dev.txt`, `gdlintrc`, `gdformatrc`) ; `check.sh` lance les étapes Godot (variable `GODOT`) (T0.11).
- CI complète : compilation du pont en release sur Linux, Windows et macOS (artefacts gardés 7 jours), lint GDScript, import headless du projet et tests GUT avec le Godot de `.godot-version` (T0.12).
- Scène principale (`godot/main.tscn`, `main.gd`) : chargement des packs au lancement, écran d'erreurs de données (`ui/data_error_screen`), sinon partie avancée à chaque frame avec le temps de jeu affiché ; bus de signaux `GameEvents` (autoload) ; textes de l'interface en et fr (`godot/localization/ui.csv`) ; test GUT de la scène (T0.13).
- Modèle de la partie : grille (`Grid`, index des cellules occupées dans le cache non sauvegardé), salles (`Room`), monte-charges (`Elevator`), identifiants `RoomId`, `ElevatorId`, `ResidentId` ; `new_game` place le sas et le premier monte-charge ; requêtes `is_cell_free`, `room_at`, `neighbors` ; validation de la taille minimale de la grille (T1.01).
- Commandes `BuildRoom` et `BuildElevator` (placement, adjacence, coût croissant, déblocage), erreurs `unknown_room_type`, `not_buildable`, `room_locked`, `out_of_grid`, `cell_occupied`, `not_adjacent`, `not_enough_currency`, événements `RoomBuilt` et `ElevatorBuilt`, requêtes `queries::build_cost`, `elevator_cost`, `room_placements`, `elevator_placements`, population maximale atteinte dans l'état (T1.02).
- Fusion automatique des salles adjacentes du même type et du même niveau (jusqu'à 3 modules) après une construction, événement `RoomMerged`, fixture `test_unmergeable` (T1.03).
- Commandes `UpgradeRoom` (coût par module, niveau 3 au plus, sas non améliorable, fusion après amélioration) et `DestroyRoom` (remboursement, refus si résidents, si le type est indestructible ou si l'abri serait coupé en deux), erreurs `unknown_room`, `not_upgradable`, `max_level`, `not_destructible`, `room_not_empty`, `would_disconnect`, événements `RoomUpgraded` et `RoomDestroyed`, requêtes `queries::upgrade_cost` et `destroy_refund` (T1.04).
- Résidents (`Resident` : nom, sexe, niveau, expérience, aptitudes, moral, santé, radiation, salle), génération avec `SimRng` (`systems/resident_factory.rs`), population de départ créée par `new_game` dans le sas, capacité de population en cache (base + dortoirs), requête `queries::effective_aptitude` (T1.05).
- Commande `AssignResident` (affectation dans la limite de la capacité, désaffectation avec `room: null`), erreurs `unknown_resident` et `room_full`, événement `ResidentAssigned`, requête `queries::room_capacity` ; les résidents d'une salle absorbée par une fusion suivent la salle conservée (T1.06).
- Cycle de production (`systems/production.rs`) : durée selon les aptitudes et le moral des résidents, en entiers, progression gardée en proportion quand les résidents changent, pause sans résident, état `ready` et événement `RoomReady` ; commande `Collect` (stock plafonné, piles bonus selon la fortune, expérience), erreur `not_ready`, événements `ProductionCollected` et `StorageFull` ; capacité de stockage en cache (T1.07).
- Consommation de nourriture, d'eau et d'énergie répartie à chaque pas (`systems/consumption.rs`), pénurie d'énergie (salles désactivées par distance au générateur, réactivées au-dessus de 5 %, événements `RoomDisabled` et `RoomEnabled`), plafonnement des stocks (`systems/storage.rs`), premiers tests de propriété (`crates/core/tests/prop_invariants.rs`, dépendance de test `proptest`) (T1.08).
- Moral des résidents (`systems/morale.rs`) : cible selon l'affectation, la meilleure aptitude et les pénuries, évolution d'un point par minute de jeu, facteur de moral utilisé par la production (T1.09).
- Santé et radiation (`systems/health.rs`) : perte de santé pendant la faim, radiation pendant la soif (qui baisse la santé maximale), régénération des résidents affectés, mort à 0 avec l'événement `ResidentDied` et retrait de l'abri (T1.10).
- Commande `Rush` (accélération) : risque selon la chaleur des 10 dernières minutes et la fortune, borné à 5 %…95 %, réussite (salle prête, piles, expérience) ou échec (incident tiré dans la table de la salle), erreurs `not_rushable` et `not_producing`, événements `RushSucceeded` et `RushFailed`, requêtes `queries::rush_heat`, `rush_fail_chance` et `rush_fail_percent` (T1.11).
- Incidents de salle (incendie, rats) : tirage aléatoire après le délai de grâce (un seul d'origine aléatoire à la fois), démarrage à l'échec d'une accélération, extension aux salles voisines, combat une fois par seconde (dégâts selon l'aptitude, expérience à la résolution, morts), production en pause, malus de moral, pas de régénération dans la salle, affectation au-delà de la capacité, destruction et accélération refusées (`incident_in_progress`), événements `IncidentStarted`, `IncidentSpread`, `IncidentResolved`, commande de test `TestStartIncident` (T1.12).
- Pillards : tirage toutes les 30 minutes au-delà de la population minimale, porte du sas avec santé, combat, vol de monnaie dans les salles de production, passage de salle en salle, événements `DoorDestroyed`, `RaidersMoved` et `CurrencyStolen` (T1.13).
- Déblocages par population maximale atteinte (`systems/unlocks.rs`) : événement `RoomUnlocked` annoncé une fois par type, pas pour les salles débloquées au départ, requête `queries::is_room_unlocked` (T1.14).
- Sauvegarde et chargement : `Simulation::to_save` / `from_save`, texte JSON vérifié (version, packs), migrations, méthodes `save` et `load_save` du pont, écriture atomique avec copie de secours côté Godot (`platform/save_storage.gd`) (T1.15).
- Progression hors ligne : `Simulation::catch_up` plafonné à `max_offline_hours`, pas de 60 s, collectes automatiques, sans incident, pillards ni combat, rapport `OfflineReport` (produit, consommé, morts) (T1.16).
- Pont complet : `catch_up`, `get_changes` (instantané incrémental), `get_room`, `query` (requêtes du core par nom, codes `unknown_query` et `invalid_argument`), `get_definitions` ; `get_snapshot` décrit les salles, monte-charges, résidents, incidents et raids, stocks et capacités, population et progression des cycles ; tests de conversion de chaque commande et de chaque événement, test GUT de chaque méthode ; `main.gd` lit l'instantané incrémental à chaque frame (signaux `snapshot_received` et `changes_received`) (T1.17).
- Requêtes pour l'interface (`queries/display.rs`) : salle constructible, options de construction (coût, déblocage, moyens, cellules valides), santé maximale des résidents, des incidents et de la porte, prochaine collecte et chance de bonus, état du cycle (en cours, prête, en pause et pourquoi), durée de cycle prévue avec un résident de plus, textes d'une langue ; dossier du pack (`PackDef::dir`) ; requêtes du pont correspondantes, nouveaux champs de l'instantané, du détail de salle et des définitions (T1.17b).
- Vue en coupe de l'abri (`godot/shelter/`) : salles dessinées avec le sprite de leur niveau et de leur largeur, monte-charges, barres de cycle, production prête (clic : collecte), salles désactivées ; contenu des packs (`Content` : textures, textes traduits) et miroir des instantanés (`SnapshotStore`) (T1.18).
- Caméra de l'abri : déplacement au glisser, zoom à la molette et au pincement, bornée à la grille ; mise à l'échelle de la fenêtre (`canvas_items`, `expand`) (T1.19).
- Résidents dessinés dans leur salle (le sas sans affectation), qui marchent d'un bout à l'autre ; vues réutilisées (pool) (T1.20).
- Barre de ressources : stock, capacité et jauge des ressources affichées, population, alerte clignotante en pénurie (T1.21).
- Menu de construction : types débloqués avec coût, raison d'indisponibilité, emplacements valides affichés, construction au clic ; messages d'erreur traduits (`error.<code>`) (T1.22).
- Panneau de salle : état du cycle, production et bonus, incident, résidents, boutons collecter, améliorer, accélérer (risque affiché), détruire (avec confirmation) ; gestionnaire d'écrans (`ScreenManager`) (T1.23).
- Glisser-déposer des résidents vers une salle (souris et tactile), retour à leur place en cas de refus ; liste des résidents triable par colonne (T1.24).
- Affichage des incidents (effet, barre de santé, santé de la porte) avec un crochet sonore ; notifications : incident, mort, déblocage, stockage plein, panne d'énergie (T1.25).
- Rapport d'absence au retour, sauvegarde automatique (toutes les 60 s de jeu, en arrière-plan, à la fermeture), menu pause (reprendre, sauvegarder, quitter) (T1.26).
- Benchmarks `criterion` sur l'abri de référence (`crates/core/benches/`, fixture `reference_save.json` générée par `tests/reference_save.rs`) : pas, frame, rattrapage de 24 h, chargement des packs, sauvegarde et chargement ; `tools/bench.sh` (échec au-delà du budget PC) et job CI `bench` bloquant ; dépendance de développement `criterion` (ADR-011) (T1.27).
- APK Android 64 bits de test (T1.28) : `arm64-v8a`, Android 14 minimum (API 34, défaut de `ANDROID_API`), cible API 36, build Gradle, nom « OpenShelter », paysage, icône placeholder (`godot/icons/`) ; packs embarqués dans le jeu exporté (ADR-012 accepté) : `tools/stage_packs.sh` les copie dans `godot/packs/` avant l'export, `PackInstaller` les recopie dans `user://packs` au lancement quand leur empreinte change ; préréglage d'export `Linux` ; job CI `android` aligné (copie des packs, build Gradle, packs vérifiés dans l'APK).
- Aptitudes compatibles visibles : aptitude utilisée par la salle et valeur du résident dans le panneau de salle, la liste des résidents (mise en évidence, colonne « Poste » triable), la carte du résident et la salle survolée pendant un glisser-déposer ; requête `queries::aptitude_fit` et requête `aptitude_fit` du pont (T1.30).
- Réaffectation depuis la liste des résidents : choix de la salle (salles avec une place libre, triées par compatibilité) ou désaffectation ; requête `queries::assignment_options` et requête du pont (T1.31).
- Échange par glisser-déposer : lâché sur une salle pleine, un résident prend la place du résident le moins compatible, qui part vers la salle d'origine (ou le sas) ; commande `SwapResident`, erreurs `same_room` et `room_not_full`, événement `ResidentsSwapped`, requête `queries::swap_preview` (qui serait évincé, affiché pendant le survol) et requêtes du pont ; échanges proposés aussi par le choix de salle de la liste (T1.32).
- Mode construction séparé : le bouton « Construire » ouvre un tiroir avec les salles par catégorie (coût, aptitude, déblocage), puis les emplacements valides avec une barre « Autre salle » / « Annuler » ; Échap ou retour quitte le mode ; HUD réduit aux ressources, à la population et aux boutons Construire, Résidents et Menu (T1.33).
- Clic ou toucher sur une salle : la caméra centre et zoome la salle à côté de son panneau (animation courte), puis revient à la vue d'avant à la fermeture du panneau (T1.34).
- Format des données de la phase 2 : `rarities.json`, champs de salle `training` et `recruitment`, objets `progression`, `family`, `recruitment`, `healing` et `revive` de `rules`, tous facultatifs, avec leurs règles de validation (T2.01).
- Expérience et niveaux : chaque niveau augmente la santé maximale selon l'endurance et soigne le résident ; événement `resident_leveled_up`, requête `xp_progress` (T2.02).
- Rareté des résidents (`rarities.json`) : aptitudes tirées dans la plage de la rareté, événement `resident_arrived`, requête `resident_rarity` ; la population de départ a la rareté par défaut sans tirage (T2.03).
- Salles d'entraînement : l'aptitude de base monte avec le temps passé dans la salle, événement `aptitude_trained`, requête `training_status` (T2.04).
- Couples : dans un dortoir, une femme et un homme non apparentés se rapprochent selon leur charme et forment un lien (+ 10 de moral), événement `couple_formed` ; les enfants ne travaillent pas, ne combattent pas et ne meurent ni de faim ni de radiation (erreur `resident_is_child`) (T2.05).
- Grossesses et enfants : un couple attend un enfant s'il reste de la place ; l'enfant naît, grandit puis devient adulte, hors ligne compris ; événements `pregnancy_started` et `resident_grew_up`, arrivées dans le rapport hors ligne (T2.06).
- Radio : une salle de radio recrute des résidents au bout de son cycle (hors ligne compris) et les radios actives montent le moral de tous ; erreur `not_collectable` (T2.07).
- Résidents errants : de temps en temps un nouveau résident frappe à la porte s'il reste de la place, hors ligne compris (T2.08).
- Soins : trousses de soin et anti-rad utilisables sur un résident (commandes `use_medkit` et `use_antirad`) (T2.09).
- Réanimation : un résident à 0 de santé tombe et peut être réanimé contre de la monnaie ou retiré définitivement (T2.10).
- Expulsion et renommage des résidents (commandes `evict_resident` et `rename_resident`) (T2.11).
- Pack `base` : treize salles (infirmerie, laboratoire, radio, sept salles d'entraînement, trois grandes salles de production), raretés, trousses et anti-rad, familles, errants et réanimation (T2.12).
- Format : `storage_bonus.extra_amounts`, quantités propres à une ressource (T2.12).
- Pont de la phase 2 : instantané des résidents (rareté, expérience, étape de vie, grossesse, lien, entraînement), tombés, rapprochements, définitions et requêtes de la phase 2, rapport hors ligne avec les arrivées, textes des nouvelles erreurs (T2.14).
- Fiche du résident : niveau, expérience, rareté, aptitudes, santé et radiation, trousse et anti-rad avec leur effet, renommage, expulsion confirmée ; on l'ouvre depuis la liste ou en touchant un résident ; liste avec colonne de rareté (T2.15).
- Vie de l'abri à l'écran : progression de l'entraînement, couples, grossesses et enfants, radio, carte des nouvelles arrivées, messages, effets et sons, tombés visibles avec réanimation ou retrait, arrivées dans le rapport hors ligne, barre de ressources plus compacte (T2.16).
- Abri de référence des benchmarks avec salles d'entraînement, radio, couples, enfants et grossesses ; mesures de la phase 2 (T2.17).

### Corrigé
- Erreur de format à la destruction de la porte ; tableaux typés acceptés par le pont (T4.16).
- Android : le bouton retour ferme l'écran du dessus ou ouvre la pause au lieu de quitter le jeu (T1.45).

### Données
- Pack `base`, phase 3 (T3.08) : 11 armes, 11 tenues, 8 débris, 25 recettes, 3 thèmes, 3 ateliers, ressource ferraille, places d'inventaire de l'entrepôt, textes `fr` et `en`, sprites originaux.
- `rules.fortune_aptitude` (facultatif) : aptitude de la chance, `"fortune"` dans le pack `base` et `test_minimal` (T1.07).
- Pack `base` de la phase 1 (`packs/base/`) : manifeste et `rules`, 4 ressources, 7 aptitudes, 6 salles et 3 incidents selon `docs/GAME_RULES.md` § 5 et § 6, noms (58 prénoms par liste, 105 noms de famille), localisation fr/en, sprites placeholders (T0.10).

### Supprimé
- `crates/core/tests/offline_budget.rs`, remplacé par le benchmark `bench_offline` (T1.27).
- `rules.raid_steal_per_second` : le vol des pillards est `steal_per_second` de leur incident (T1.13).

### Format
- `save_version` 3 (T3.09) : objets, chantiers, plans, thèmes et emplacements d'équipement ; `migrate_v2_to_v3` reprend les sauvegardes des versions 1 et 2.
- Phase 3 (T3.01) : dossiers facultatifs `items/`, `recipes/`, `themes/` (entrées `files.items`, `files.recipes`, `files.themes`), champs de salle `crafting` et `inventory_bonus`, `rules.equipment`, nouveaux schémas `item`, `recipe`, `theme` ; `schema_version` reste 2.
- `save_version` 1 : premier format de sauvegarde (`SaveFile { save_version, packs, rng, state }`) (T1.15).
- `save_version` 2 : état de la phase 2 (résidents, rapprochements, tombés) ; les sauvegardes de version 1 sont migrées au chargement (T2.13).
- Rattrapage hors ligne : environ 18 % d'instructions en moins, sans changement de résultat (T2.13b).
- `schema_version` 2 : suppression de `rules.raid_steal_per_second` ; tous les packs du dépôt passent à la version 2 (T1.13).
- Build Android (T1.28, à valider sur la CI) : `tools/build.sh android [debug|release]` (`cargo-ndk`, ABI par `ANDROID_ABIS`), entrées Android de `godot/openshelter.gdextension`, préréglages d'export `godot/export_presets.cfg` (sans secret), compression ETC2/ASTC activée, job CI `android` (SDK et NDK, taille de la bibliothèque, APK debug en artefact, émulateur sur lancement manuel), ADR-012 proposé (packs d'un jeu exporté).

- Les tests Godot échouent sur un script de test qui ne se charge pas ou sur une erreur de script ; auto-test `tools/test_godot_selftest.sh` (T1.40).
- Thème graphique unique de l'interface (bords arrondis, ombres, cibles tactiles), décor de l'abri redessiné, icônes de ressources et intérieurs de salles originaux générés par `tools/art.py` (T1.41).
- Animations de l'interface : transitions d'écrans, chantier à la construction et à l'amélioration, résidents animés (marche, travail, réaction au lâcher), compteurs de ressources et chiffres flottants à la collecte (T1.42).
- Effets visuels : particules d'incendie et de fumée, rats, impacts des pillards, étincelles sans énergie, scintillement de collecte, salle prête qui bat, alerte de pénurie encadrée (T1.43).
- Sons et musique d'ambiance originaux, générés par `tools/make_sounds.py`, joués par l'autoload `Audio` (T1.44).
- Écran titre, écran des crédits et retour à l'écran titre depuis le menu pause ; confirmation avant de remplacer un abri (T1.45).
- Options : volume de la musique et des effets, langue (français, anglais) changée sans relancer, taille du texte, vibrations, économie d'énergie, plein écran (T1.46).

### Modifié
- `openshelter-cli forbidden` ignore aussi `godot/android/` (modèle de build Android de Godot et sortie de Gradle) et `build/` (exports) (T1.28).
- Rattrapage hors ligne de 24 h sur l'abri de référence environ 5 fois plus rapide (de 95 ms à 18 ms sur PC), résultats identiques : collectes d'un pas grossier groupées, expérience hors ligne donnée à la fin, aptitudes des résidents en `Vec` trié (`AptitudeValues`), identifiants partagés avec le registre, comparaison rapide des `ContentId` (T1.27).
- `openshelter-cli forbidden` ignore aussi `godot/.godot/` (généré) et le texte de licence `godot/addons/gut/fonts/OFL.txt` (T0.11).
- Architecture : simulation en Rust (`openshelter-core`) et affichage en Godot 4 via GDExtension (godot-rust), à la place du tout GDScript. Conventions, qualité, performance, décisions (ADR-001, 008, 010, 011) et phase 0 du plan de dev mis à jour.
