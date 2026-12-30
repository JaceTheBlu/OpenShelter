# Vision

## Pourquoi OpenShelter

Fallout Shelter a popularisé un genre : la gestion d'un abri souterrain en vue en coupe. Le jeu n'évolue plus et n'est pas moddable. OpenShelter veut faire pour ce genre ce qu'OpenTTD a fait pour Transport Tycoon : un moteur libre, durable, que la communauté peut étendre.

## Les trois étapes

| Étape | Livrable | Critère de fin |
|---|---|---|
| 1. Parité | OpenShelter 1.0 : toutes les mécaniques de Fallout Shelter, contenu neutre provisoire | Toutes les lignes de `docs/PARITY.md` au statut `verified` |
| 2. Modding | API publique, gestionnaire de mods, scripts Lua, documentation moddeurs | Un mod tiers ajoute une salle, un incident et une règle sans toucher au moteur |
| 3. Pack de base | « Europe 1987 » : survie après une guerre nucléaire, graphismes et textes définitifs | Le pack remplace entièrement le contenu provisoire |

Seule l'étape 1 est planifiée en détail dans `docs/ROADMAP.md`. Les étapes 2 et 3 y sont esquissées.

## Le principe de parité

**Parité de gameplay, pas copie.**

- Chaque mécanique de Fallout Shelter a un équivalent fonctionnel dans OpenShelter.
- Un joueur de Fallout Shelter retrouve ses repères : mêmes boucles, mêmes types de décisions.
- **Rien de l'univers n'est repris** : noms, textes, graphismes, sons, musique, interface et valeurs d'équilibrage sont originaux.
- Les mécaniques peuvent être reprises. Leur habillage et leurs valeurs, non.

### Ce qui est autorisé
- Une grille de salles en vue en coupe, des salles qui fusionnent et s'améliorent.
- Sept aptitudes qui déterminent l'efficacité dans les salles.
- Des incidents, des explorations, des quêtes, de l'artisanat, des animaux, des robots.
- Des formules au comportement comparable, avec nos propres valeurs.

### Ce qui est interdit
- Tout nom, terme ou élément visuel propre à Fallout (liste complète : `CLAUDE.md` § 2).
- L'esthétique rétro-futuriste années 50 associée à la licence, une mascotte souriante en combinaison bleue et jaune.
- Les valeurs exactes d'équilibrage de Fallout Shelter (tableaux de wiki, datamining).
- Les captures, sprites, sons ou polices du jeu, même comme placeholders.

## Le contenu pendant la parité

Le pack `packs/base/` contient un **univers neutre provisoire** : post-apocalyptique générique, noms simples, graphismes géométriques (formes colorées) ou assets CC0. Son seul rôle est de rendre le jeu jouable et testable. Il sera remplacé à l'étape 3.

## Hors périmètre de la version 1.0
- Achats intégrés, publicités, monétisation. Tout ce qui s'achetait dans Fallout Shelter se gagne en jouant.
- Multijoueur.
- Scripts Lua (étape 2). En 1.0, le comportement est piloté par les données JSON uniquement.
- Plateformes autres que Windows, Linux, macOS et Android (iOS à évaluer après la 1.0).

## Public cible
- Les joueurs de jeux de gestion casual et mid-core.
- Les moddeurs.
- Les contributeurs open source.
