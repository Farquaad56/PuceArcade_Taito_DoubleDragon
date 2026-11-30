# État du projet (le codeur ajoute à la fin : fait / piège / suite)
## Fait
- Amont (Claude) : squelette du workspace qui compile, `dd-common`, données des romsets et des DIP, tables de cycles,
  structures gelées des CPU et du bus, specs, références, scripts, cartes.
- Essai fait en amont : la copie de `ref/cps1/crates/cps-ym2151` avec renommage `cps_common`/`cps_ym2151` -> `dd_*`
  passe tous ses tests (T400).
- Amont : bancs CPU tirés de MAME (`tests-data/m6809`, `tests-data/hd6301`, `tests/common/`), intégrés aux cartes.
## Fait (suite)
- T000 : gate verte, squelette compile sur la machine hôte, dd.toml créé (non commité).
- T100 : sources de fichiers implémentées (DirSource, ZipSource, ChainSource) avec nouvelle règle CRC spec 05.
- T101 : build_region implémentée (vérification taille, CRC, bornes ; allow_bad_crc ; set dans MissingFile).
## Piège
- Aucun.
## Suite
- T100.
