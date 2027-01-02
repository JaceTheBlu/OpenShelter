# Magasin

| Fichier | Contenu | Produit par |
|---|---|---|
| `icon_512.png` | Icône 512 × 512 | `python3 tools/make_brand.py` |
| `feature_graphic_<fr\|en>.png` | Image de présentation 1024 × 500 | `tools/store_shots.gd` |
| `screenshots/<fr\|en>/` | Huit captures 1280 × 720 du jeu réel | `tools/store_shots.gd` |
| `listing_fr.md`, `listing_en.md` | Titre et descriptions | écrits à la main |
| `release_notes.md` | Notes de version (brouillon) | écrites à la main |

Captures, après `./tools/build.sh debug` et l'import du projet (un écran est requis ; `xvfb-run` sur un serveur) :

```sh
godot --path godot --resolution 1280x720 -s "$PWD/tools/store_shots.gd"
```

Elles partent de l'abri de référence des benchmarks (partie avancée). À refaire après tout changement visible de l'interface ou du dessin, et avant l'envoi.

Manquent avant un envoi (voir `docs/QUESTIONS.md`, Q-352) : politique de confidentialité en ligne, adresse de contact, questionnaire de classification, lot signé (AAB).
