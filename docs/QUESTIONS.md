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

## Q-002 — Collecte manuelle ou automatique en jeu actif
- Statut : open
- Posée par : initialisation (2026-12-30)
- Contexte : `GAME_RULES.md` § 4.3 impose la collecte manuelle (parité). Faut-il une option d'accessibilité de collecte automatique dès la phase 1 ?
- Options envisagées : A. Manuelle uniquement (parité stricte) / B. Option dans les paramètres, désactivée par défaut
- Réponse :
- Reporté dans :
