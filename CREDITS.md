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
| `godot/icons/` (icône placeholder de l'application : `icon.png`, `icon_foreground.png`, `icon_background.png`) | Contributeurs OpenShelter | CC0 1.0 | Dessin original généré par un script Python ponctuel (bibliothèque standard, fonction `png` de `tools/make_placeholders.py`) |
