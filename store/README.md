# Magasin

| Fichier | Contenu | Produit par |
|---|---|---|
| `icon_512.png` | Icône 512 × 512 | `python3 tools/make_brand.py` |
| `feature_graphic_<fr\|en>.png` | Image de présentation 1024 × 500 | `tools/store_shots.gd` |
| `screenshots/<fr\|en>/` | Huit captures 1280 × 720 du jeu réel | `tools/store_shots.gd` |
| `listing_fr.md`, `listing_en.md` | Titre et descriptions | écrits à la main |
| `release_notes.md` | Notes de version (brouillon) | écrites à la main |
| `privacy_fr.md`, `privacy_en.md` | Politique de confidentialité (à publier à une adresse publique) | écrites à la main |
| `content_rating.md` | Réponses proposées au questionnaire de classification | écrites à la main |

Captures, après `./tools/build.sh debug` et l'import du projet (un écran est requis ; `xvfb-run` sur un serveur) :

```sh
godot --path godot --resolution 1280x720 -s "$PWD/tools/store_shots.gd"
```

Elles partent de l'abri de référence des benchmarks (partie avancée). À refaire après tout changement visible de l'interface ou du dessin, et avant l'envoi.

Contact : contact@ggestin.com.

Manquent avant un envoi (voir `docs/QUESTIONS.md`, Q-352) : mettre la politique de confidentialité à une adresse publique (par exemple le fichier sur GitHub si le dépôt est public), remplir le questionnaire dans la console Play avec `content_rating.md`, lot signé (AAB) : clé fournie par le propriétaire à la fin.
