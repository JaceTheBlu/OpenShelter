# Prompts de passation

Prompts prêts à copier pour confier le travail à un agent IA. Remplacer `<ID>` par l'identifiant de la tâche.

## 1. Tâche d'implémentation

```
Tu travailles sur le dépôt OpenShelter.

1. Lis CLAUDE.md en entier et respecte-le strictement.
2. Ta tâche est <ID> dans docs/ROADMAP.md. Ne fais rien d'autre.
3. Vérifie que ses dépendances sont "done". Sinon, arrête-toi et dis-le.
4. Lis les documents cités par la tâche, plus docs/CONVENTIONS.md et docs/ARCHITECTURE.md.
5. Écris d'abord les tests à partir des critères d'acceptation, puis le code.
6. Lance ./tools/check.sh jusqu'à ce que tout passe.
7. Mets à jour la documentation selon CLAUDE.md § 6, dont la section "État actuel".
8. Si une règle de jeu n'est pas spécifiée, n'invente rien : ajoute une entrée
   dans docs/QUESTIONS.md et arrête-toi sur cette partie.

À la fin, donne : la liste des fichiers modifiés, les tests ajoutés, le résultat
de ./tools/check.sh, et les questions ouvertes éventuelles.
```

## 2. Revue d'une PR

```
Tu relis la PR de la tâche <ID> du dépôt OpenShelter.

1. Lis CLAUDE.md, docs/QUALITY.md (§ 1 et § 4) et la tâche <ID> dans docs/ROADMAP.md.
2. Vérifie chaque point de la grille de revue de docs/QUALITY.md § 4.
3. Compare chaque formule du code à docs/GAME_RULES.md, au caractère près.
4. Vérifie que les tests couvrent tous les critères d'acceptation et les cas limites.
5. Vérifie la mise à jour de la documentation (CLAUDE.md § 6).

Rends : "approuvé" ou "changements demandés", avec la liste précise des problèmes
(fichier, ligne, règle enfreinte, correction attendue).
```

## 3. Tâche de conception [CONCEPTION]

```
Tu es concepteur sur OpenShelter, un moteur open source de gestion d'abri
qui vise la parité de gameplay avec Fallout Shelter, avec un contenu 100 % original.

1. Lis CLAUDE.md, docs/VISION.md, docs/GAME_RULES.md, docs/DATA_FORMAT.md
   et docs/PARITY.md.
2. Ta tâche est <ID> dans docs/ROADMAP.md : écrire la spécification, pas le code.
3. Pour chaque mécanique de la phase, écris dans docs/GAME_RULES.md les règles
   et formules complètes, avec nos propres valeurs (jamais celles de Fallout Shelter),
   au même niveau de précision que les sections déjà marquées SPÉCIFIÉ.
4. Écris dans docs/DATA_FORMAT.md le format des nouveaux fichiers de pack.
5. Découpe la phase en tâches d'implémentation dans docs/ROADMAP.md, chacune avec
   fichiers et critères d'acceptation vérifiables, de moins de 400 lignes de code.
6. Réponds aux entrées de docs/QUESTIONS.md liées à cette phase.
```

## 4. Reprise après interruption

```
Tu reprends le travail sur OpenShelter.
Lis CLAUDE.md (en particulier § 9 "État actuel"), puis git log -20 et git status.
Résume où en est le projet, la tâche en cours et ce qu'il reste à faire, puis
continue la tâche en cours en suivant CLAUDE.md § 4.
```
