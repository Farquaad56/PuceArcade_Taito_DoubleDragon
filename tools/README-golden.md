# Captures de référence MAME (non commitées)
`powershell tools/mame_golden.ps1 -Game ddragon -Frames 120,300,600,900,1200 -Out tests-data/golden/ddragon`
- MAME 0.287 (`-Mame` pour un autre chemin). Une exécution par capture, configuration vierge.
- Résultat : `fNNNNNN.png`, 256x240. Captures vides avec `-video none` : relancer avec `-Show`.
- Comparaison : `cargo test -p dd-core --release --test golden -- --ignored --nocapture` (carte T706).
