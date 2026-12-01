# ROMs
Aucune ROM n'est fournie ni commitée. Utiliser le set MAME 0.287 `ddragon.zip` (parent, avec le MCU `21jm-0.ic55`).
Les clones se trouvent dans leur zip ou dans un `ddragon.zip` fusionné.
Copier `dd.example.toml` en `dd.toml` et régler `paths.roms_dir` (par exemple `X:/Mame_0287/roms`).
Sets pris en charge : voir docs/spec/05-romsets.md.

## État des sets pris en charge (T902, 2026-12-02)
600 trames sans instruction illégale ni piège MCU ; captures dans `saves/clone_<set>.png`. Commande : `cargo test -p dd-core --release --test clones -- --ignored --nocapture`.

| Set | État |
|---|---|
| ddragon | OK |
| ddragona | OK |
| ddragonu | OK |
| ddragonua | OK |
| ddragonub | OK |
| ddragonj | OK |
| ddragonja | OK |
| ddragonbl2 | OK |

Seul `ddragon` est comparé pixel par pixel à MAME (T900 : 0 écart aux trames 120 à 1200). Les clones démarrent sans erreur ; leur image n'est pas comparée à MAME.

Écran retourné (DSW0 = 0x7F) : `saves/flip_600.png` montre l'image entière tournée de 180° (fond, texte et sprites). À comparer à MAME par l'utilisateur ; aucune capture MAME de référence n'existe pour ce cas.