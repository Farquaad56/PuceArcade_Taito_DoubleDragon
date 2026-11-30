# Tests et oracles
| Bloc | Oracle | Force |
|---|---|---|
| YM2151 | vecteurs ymfm (`tests-data/ym2151`, copiés en T400) | forte, échantillon par échantillon |
| MSM5205 | valeurs calculées depuis l'algorithme de msm5205.cpp (carte T401) | forte |
| Décodage GFX, bus, ADPCM | valeurs exactes tirées de ddragon.cpp (cartes) | bonne |
| CPU 6809 et HD63701 | `tests-data/m6809` (6650 cas) et `tests-data/hd6301` (9280 cas) produits par les coeurs de MAME : registres, octets écrits, durée ; balayage ; ROM réelle sans code non défini | forte face à MAME, instruction par instruction |
| Image | captures PNG de MAME 0.287 sur la machine de l'utilisateur (T706) | forte, bout en bout |

## Limites des oracles CPU
- La référence est MAME, pas une puce réelle.
- Cas tirés au hasard : 25 par code 6809, 40 par code HD63701 ; ils ne couvrent pas toutes les combinaisons.
- Non couverts : interruptions, SYNC, CWAI, réveils (valeurs écrites à la main dans les cartes). Les lectures du bus
  ne sont pas comparées.
Les vecteurs sont reproductibles avec `tools/oracle/` (outil amont, non nécessaire au développement).
Un écart trouvé avec la ROM (T705 : journal des dernières instructions, T706 : images) devient un test unitaire AVANT
la correction.

## Tests avec ROM
Marqués `#[ignore]`, lancés à la main : `cargo test --workspace -- --ignored` (nécessite `dd.toml`).
Ils ne font jamais partie de la gate.

## Mesures
Une suite à score écrit `metrics/<suite>.json` = `{"pass":n,"fail":m,"total":t}` ;
`tools/check_metrics.ps1` refuse toute baisse.

## Vérification manuelle du frontal (utilisateur, fin de P8)
Démarrage, démonstration, pièce, start, 2 joueurs, les 3 boutons, DIP, sauvegarde/chargement d'état,
son (musique, bruitages, voix), pause, plein écran, manette.
