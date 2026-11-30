# Revue de fin de phase (session Claude, pas le codeur)
Dire à Claude : « revue de la phase Px du projet Double Dragon ».
1. Relire les diffs de la phase (`git log --oneline`, `git diff <début>..<fin>`).
2. Vérifier : specs respectées, tests non affaiblis, fichiers gelés intacts, limites de taille, pas de `unwrap`.
3. Rejouer la gate. Comparer aux sources de `ref/mame/` les points à risque :
   - P2/P3 : drapeaux, durées, ordre des empilements, interruptions ;
   - P4 : règle de la RAM partagée, bit 4 d'EXTRA, bankswitch ;
   - P7 : ordre des événements, reset du MCU, ordre pilote ADPCM puis puce.
4. Corriger par de nouvelles cartes (`Txxxb`), répondre à QUESTIONS.md.
