//! Chargement d'un jeu complet (toutes les régions).
//! spec: docs/spec/05-romsets.md §Jeu chargé

use crate::config::Config;
use crate::error::CartError;
use crate::regions::build_region;
use crate::romset::{find_set, RomSet};
use crate::source::sources_for;
use dd_common::Dips;

/// Jeu chargé en mémoire (toutes les régions construites).
#[derive(Debug)]
pub struct Game {
    pub set: &'static RomSet,
    pub maincpu: Vec<u8>,    // 0x30000
    pub sub: Vec<u8>,        // 0x4000
    pub soundcpu: Vec<u8>,   // 0x10000
    pub chars: Vec<u8>,      // 0x8000
    pub tiles: Vec<u8>,      // 0x40000
    pub sprites: Vec<u8>,    // 0x80000
    pub adpcm: [Vec<u8>; 2], // 0x10000 chacune
    pub dips: Dips,
}

/// Charge un jeu complet à partir de la configuration.
pub fn load_game(cfg: &Config, name: &str) -> Result<Game, CartError> {
    let set = find_set(name).ok_or_else(|| CartError::UnknownGame(name.to_string()))?;

    if !set.supported() {
        return Err(CartError::UnknownGame(name.to_string()));
    }

    let src = sources_for(cfg, set);

    // Construire chaque région
    fn build(
        set: &str,
        region_name: &str,
        cfg: &Config,
        src: &crate::source::ChainSource,
    ) -> Result<Vec<u8>, CartError> {
        let s = find_set(set).unwrap();
        let region = s
            .region(region_name)
            .ok_or_else(|| CartError::MissingFile {
                set: set.to_string(),
                file: region_name.to_string(),
                crc: 0,
            })?;
        build_region(set, region, src, cfg.allow_bad_crc)
    }

    let maincpu = build(name, "maincpu", cfg, &src)?;
    let sub = build(name, "sub", cfg, &src)?;
    let soundcpu = build(name, "soundcpu", cfg, &src)?;
    let chars = build(name, "chars", cfg, &src)?;
    let tiles = build(name, "tiles", cfg, &src)?;
    let sprites = build(name, "sprites", cfg, &src)?;

    // adpcm1 -> adpcm[0], adpcm2 -> adpcm[1]
    let adpcm0 = build(name, "adpcm1", cfg, &src)?;
    let adpcm1 = build(name, "adpcm2", cfg, &src)?;

    // DIPs : ceux de la config pour ce set, sinon défaut
    let dips = cfg.dips.get(name).copied().unwrap_or(Dips::default());

    Ok(Game {
        set,
        maincpu,
        sub,
        soundcpu,
        chars,
        tiles,
        sprites,
        adpcm: [adpcm0, adpcm1],
        dips,
    })
}

/// Vérifie si les fichiers ROM pour un jeu sont présents (zip ou dossier).
pub fn rom_present(cfg: &Config, name: &str) -> bool {
    let zip_path = cfg.roms_dir.join(format!("{}.zip", name));
    if zip_path.exists() {
        return true;
    }

    let dir_path = cfg.roms_dir.join(name);
    if dir_path.is_dir() {
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;

    fn make_config(roms_dir: PathBuf) -> Config {
        Config {
            roms_dir,
            saves_dir: PathBuf::from("saves"),
            mame: None,
            game: "ddragon".to_string(),
            allow_bad_crc: false,
            dips: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn load_game_unknown_name() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        let result = load_game(&cfg, "zzz");
        assert!(matches!(result, Err(CartError::UnknownGame(_))));
    }

    #[test]
    fn load_game_unsupported_set() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        // ddragonbl est listé mais non pris en charge (regions vides)
        let result = load_game(&cfg, "ddragonbl");
        assert!(matches!(result, Err(CartError::UnknownGame(_))));
    }

    #[test]
    fn rom_present_zip() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("ddragon.zip"), []).unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        assert!(rom_present(&cfg, "ddragon"));
        assert!(!rom_present(&cfg, "other"));
    }

    #[test]
    fn rom_present_dir() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join("ddragon")).unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        assert!(rom_present(&cfg, "ddragon"));
    }

    #[test]
    fn rom_not_present() {
        let tmp = TempDir::new().unwrap();
        let cfg = make_config(tmp.path().to_path_buf());

        assert!(!rom_present(&cfg, "ddragon"));
    }

    // Test avec ROM réelle (nécessite dd.toml et fichiers ROM)
    #[test]
    #[ignore]
    fn load_game_with_real_roms() {
        let cfg = Config::load(Path::new("dd.toml")).expect("dd.toml doit exister");
        let game = load_game(&cfg, "ddragon").expect("chargement ddragon doit réussir");

        assert_eq!(game.maincpu.len(), 0x30000);
        assert_eq!(game.sub.len(), 0x4000);
    }
}
