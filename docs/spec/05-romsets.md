# 05 — Romsets et configuration
Données déjà écrites : `dd_cart::romset` (types) et `dd_cart::romsets_data` (généré depuis ref/mame/ddragon.cpp).
13 sets connus, 8 pris en charge (MCU HD63701Y0). Les bootlegs `ddragonbl` (second HD6309), `ddragonbla` (M6803)
et `ddragon6809*` sont listés mais non pris en charge.

## Recherche des fichiers (comme System 16)
Ordre : `<roms>/<set>.zip`, `<roms>/<set>/`, puis le parent (`ddragon.zip`, `ddragon/`).
Dans une source : nom exact sans tenir compte de la casse, sinon repli sur CRC32 sur toutes les entrées, sous-dossiers compris
(un `ddragon.zip` fusionné range les clones dans des sous-dossiers).
Attention : plusieurs sets ont des fichiers de MÊME NOM et de contenu différent. Quand le nom correspond mais que le CRC
ne correspond pas, continuer la recherche par CRC (dans toutes les sources) avant d'échouer.

## Construction d'une région
`vec![0; size]`, puis copier chaque ROM à son `offset`. Vérifier la longueur (`len`) et le CRC32 (`dd_common::crc::crc32`),
sauf si `allow_bad_crc`.

## Configuration `dd.toml` (modèle : dd.example.toml)
`[paths] roms_dir` (obligatoire), `saves_dir` (défaut "saves"), `mame` (facultatif) ;
`[system] game` (défaut "ddragon"), `allow_bad_crc` (défaut false) ;
`[dips] <set> = { dsw0 = 0xFF, dsw1 = 0xFF }` (facultatif).

## Jeu chargé
```rust
pub struct Game {
    pub set: &'static RomSet,
    pub maincpu: Vec<u8>,  // 0x30000
    pub sub: Vec<u8>,      // 0x4000
    pub soundcpu: Vec<u8>, // 0x10000
    pub chars: Vec<u8>,    // 0x8000
    pub tiles: Vec<u8>,    // 0x40000
    pub sprites: Vec<u8>,  // 0x80000
    pub adpcm: [Vec<u8>; 2], // 0x10000 chacune
    pub dips: dd_common::Dips,
}
```
