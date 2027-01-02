# Crédits

Tout asset du dépôt (image, son, musique, police) est listé ici. Un asset absent de cette liste est retiré.

Les bibliothèques et le moteur livrés avec le jeu, avec leurs licences, sont dans `THIRD_PARTY_NOTICES.md` (généré par `tools/make_notices.py`) et dans l'écran Crédits.

Le code est sous GPL-3.0-or-later (`LICENSE`) et le contenu du pack de base sous CC-BY-SA 4.0 (`packs/base/LICENSE`) ; les assets du tableau gardent la licence indiquée ici.

Licences acceptées : CC0, CC-BY, CC-BY-SA, OFL (polices). Voir `docs/CONVENTIONS.md` § 7.

| Fichier ou dossier | Auteur | Licence | Source |
|---|---|---|---|
| `godot/addons/gut/` (addon de test GUT 9.7.1, outil de développement, hors jeu) | Tom « Butch » Wesley et contributeurs | MIT (`godot/addons/gut/LICENSE.md`) | https://github.com/bitwes/Gut, tag `v9.7.1` |
| `godot/addons/gut/fonts/` (polices AnonymousPro, CourierPrime, LobsterTwo, livrées avec GUT) | Mark Simonson (Anonymous Pro), Alan Dague-Greene (Courier Prime), Pablo Impallari et Igino Marini (Lobster Two) | OFL 1.1 (`godot/addons/gut/fonts/OFL.txt`) | Livrées avec GUT 9.7.1 |
| `packs/base/assets/` (intérieurs de salles (ateliers et thèmes compris), icônes de ressources (trousses, anti-rad et ferraille compris), icônes d'objets (animaux compris, avec leurs silhouettes de marche), robot, caisses, badges d'incidents, ennemis et lieux de la carte originaux (trousses et accélérateur compris) ; icônes d'aptitudes placeholders) | Contributeurs OpenShelter | CC0 1.0 | Générés par `tools/make_placeholders.py`, `tools/art.py` et `tools/room_art.py` (formes dessinées par le code, aucune source externe) ; police du moteur Godot pour les textes |
| `godot/android/plugins/notifications/src/main/res/drawable/ic_openshelter_notification.xml` (petite icône des notifications) | Contributeurs OpenShelter | CC0 1.0 | Dessin vectoriel original écrit à la main |
| `examples/mods/brasserie/assets/` (images du pack d'exemple) | Contributeurs OpenShelter | CC0 1.0 | Dessins originaux écrits par `examples/mods/brasserie/make_art.py` |
| `godot/icons/themes/` (icônes des thèmes de salles, atelier et plans) | Contributeurs OpenShelter | CC0 1.0 | Dessins originaux de `tools/art.py`, écrits par `tools/make_placeholders.py` |
| `godot/audio/` (sons de l'interface, dont confirmation et annulation, boucles d'incidents et musique d'ambiance `music.wav`) | Contributeurs OpenShelter | CC0 1.0 | Synthétisés par `tools/make_sounds.py` (aucun échantillon externe) |
| `godot/audio/title.wav`, `ambience.wav`, `combat.wav` (thème du titre, ambiance de l'abri, musique de combat) | Contributeurs OpenShelter | CC0 1.0 | Compositions et synthèse originales de `tools/make_music.py` (aucun échantillon externe) |
| `godot/icons/` (icône de l'application et ses couches adaptative et monochrome, mot-symbole au pochoir, image de démarrage : `icon*.png`, `wordmark.png`, `splash.png`) et `store/icon_512.png` | Contributeurs OpenShelter | CC0 1.0 | Dessins originaux (emblème et alphabet au pochoir, aucune police) écrits par `tools/make_brand.py` avec le tracé de `tools/art.py` (bibliothèque standard) |
| `store/screenshots/`, `store/feature_graphic_*.png` (captures du jeu et image de présentation) | Contributeurs OpenShelter | CC0 1.0 pour les dessins montrés ; textes du pack `base` sous CC-BY-SA 4.0 | Prises dans le jeu par `tools/store_shots.gd` |
