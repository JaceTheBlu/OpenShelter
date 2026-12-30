# Questions ouvertes

Quand une règle de jeu, un format ou un comportement n'est pas spécifié, **on ne l'invente pas** : on ajoute une entrée ici et on s'arrête sur cette partie de la tâche. Un humain ou un modèle de conception répond, puis reporte la réponse dans le document concerné (`GAME_RULES.md`, `DATA_FORMAT.md`…) et passe l'entrée en `answered`.

Format :

```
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
- Statut : open
- Posée par : initialisation (2026-12-30)
- Contexte : ADR-005 propose GPL-3.0-or-later, alternative MIT.
- Options envisagées : A. GPL-3.0-or-later / B. GPL-2.0-or-later (comme OpenTTD) / C. MIT
- Réponse :
- Reporté dans :

## Q-003 — Longueur et premier caractère de la partie `thing_id` d'un identifiant
- Statut : open
- Posée par : T0.04 (2026-12-30)
- Contexte : `docs/CONVENTIONS.md` § 2.4 fixe 3 à 32 caractères `[a-z][a-z0-9_]*` pour `pack_id`, mais pour `thing_id` seulement « `snake_case` ASCII ». T0.04 applique `[a-z][a-z0-9_]*` (commence par une lettre), sans longueur maximale.
- Options envisagées : A. Garder `[a-z][a-z0-9_]*` sans maximum / B. Même borne que `pack_id` (32) / C. Autre borne (64…)
- Réponse :
- Reporté dans :

## Q-002 — Collecte manuelle ou automatique en jeu actif
- Statut : open
- Posée par : initialisation (2026-12-30)
- Contexte : `GAME_RULES.md` § 4.3 impose la collecte manuelle (parité). Faut-il une option d'accessibilité de collecte automatique dès la phase 1 ?
- Options envisagées : A. Manuelle uniquement (parité stricte) / B. Option dans les paramètres, désactivée par défaut
- Réponse :
- Reporté dans :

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
