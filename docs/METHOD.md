# Méthode : « Claude pense, le codeur applique »
- Une carte = une session neuve du codeur = un résultat vérifiable par une commande.
- En-tête de carte : budget estimé (lecture, code, session). Cible ≤ 60k, arrêt propre à 90k, plafond 135k.
- Au plus environ 250 lignes de Rust écrites à la main par carte, 4 sous-tâches au plus, chacune compilable et testable.
- La section « À lire » est exhaustive : plages de lignes pour tout fichier de plus de 400 lignes.
- Les décisions sont dans les cartes et les specs. Une question ouverte arrête la carte (`blocked`).
- Les cartes sont chaînées : la dépendance doit être `done`.
- Fin de phase : revue par Claude (docs/REVIEW.md) avant de débloquer la phase suivante.

## Découper une carte trop grosse
Si une carte dépasse son budget : s'arrêter proprement, écrire dans STATE.md ce qui reste. L'utilisateur
fait créer par Claude une carte `Txxxb` pour le reste. Le codeur ne redécoupe pas lui-même.

## Vérifier les cartes
`python scripts/check_cards.py` : dépendances ordonnées, fichiers « À lire » existants (ou créés par une carte
précédente), plages valides, budgets ≤ 60k, fichiers de plus de 400 lignes lus par plages.
