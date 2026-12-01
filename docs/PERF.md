# Performances
Cible : une trame en moins de 4 ms en `--release` sur la machine de l'utilisateur (budget temps réel : 17,4 ms).
Mesures ajoutées par la carte T901.

## Mesures (T901, 2026-12-02)
- ddragon, 3000 trames, `--release` : **1,38 ms par trame** (cible < 4 ms, budget 17,4 ms).
- Audio : 2 920 794 échantillons, 0 saturé ; sortie `saves/audio.wav` (mono 16 bits, AUDIO_HZ arrondi). Écoute à faire par l'utilisateur.
- Commande : `cargo test -p dd-core --release --test perf -- --ignored --nocapture`.
