# PuceArcade Taito Double Dragon
Émulateur arcade **Double Dragon** (Technos Japan, 1987, distribué par Taito) en Rust. Référence : MAME 0.287.
Matériel : HD6309E, MC6809, HD63701Y0, YM2151, 2 x MSM5205, 256 x 240 à 57,44 Hz.
Frontal : [PuceArcade_JammaGui_Crates](https://github.com/Farquaad56/PuceArcade_JammaGui_Crates). Aucune ROM n'est fournie.

## État
Squelette prêt ; le développement suit les cartes de `tasks/` (voir tasks/INDEX.md).

## Démarrer
1. `Copy-Item dd.example.toml dd.toml` puis régler `paths.roms_dir` (docs/ROMS.md).
2. `powershell scripts/gate.ps1` (Python 3 requis).
3. Cartes dans Hermes : `powershell scripts/kanban_import.ps1`, puis débloquer T000.

## Licence
Voir LICENSE. `ref/mame/` : extraits de MAME sous licence BSD-3-Clause (en-têtes conservés).
`tests-data/m6809/`, `tests-data/hd6301/` et `tools/oracle/` dérivent des coeurs CPU de MAME (BSD-3-Clause).
`crates/dd-hd6301/src/tables.rs` et `crates/dd-cart/src/romsets_data.rs` reprennent des données de MAME.
