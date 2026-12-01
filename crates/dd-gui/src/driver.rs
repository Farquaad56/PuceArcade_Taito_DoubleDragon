//! `DdDriver` : catalogue et chargement des jeux Double Dragon pour le frontal JAMMA. spec: tasks/T802.md

use std::path::PathBuf;
use std::sync::OnceLock;

use dd_cart::config::Config;
use dd_cart::game::{load_game, rom_present};
use dd_cart::romset::RomSet;
use dd_cart::romsets_data::SETS;
use puce_jamma::board::JammaBoard;
use puce_jamma::driver::{BoardDriver, GameEntry, GameKind};

use crate::board::DdBoard;

pub struct DdDriver {
    cfg: Config,
    /// Catalogue calculé une seule fois : vérifier les CRC relit toutes les ROM.
    catalogue: OnceLock<Vec<GameEntry>>,
}

impl DdDriver {
    pub fn new(cfg: Config) -> DdDriver {
        DdDriver {
            cfg,
            catalogue: OnceLock::new(),
        }
    }

    /// Jeu jouable : disponible quand toutes ses ROM sont trouvées et passent le CRC.
    /// Autre jeu : disponible quand son archive est là.
    fn entry(&self, set: &RomSet) -> GameEntry {
        let supported = set.supported();
        let parent = set.parent.unwrap_or_default();
        let available = if supported {
            load_game(&self.cfg, set.name).is_ok()
        } else {
            rom_present(&self.cfg, set.name)
        };
        GameEntry {
            name: set.name.into(),
            title: set.title.into(),
            parent: parent.into(),
            available,
            supported,
            kind: GameKind::from_mame(parent, set.maker, set.title),
            system: String::new(),
        }
    }
}

impl BoardDriver for DdDriver {
    fn system_name(&self) -> &str {
        "Taito Double Dragon"
    }

    fn games(&self) -> Vec<GameEntry> {
        self.catalogue
            .get_or_init(|| SETS.iter().map(|s| self.entry(s)).collect())
            .clone()
    }

    fn default_game(&self) -> Option<String> {
        Some(self.cfg.game.clone()).filter(|g| !g.is_empty())
    }

    fn load(&self, name: &str) -> Result<Box<dyn JammaBoard>, String> {
        let game = load_game(&self.cfg, name).map_err(|e| format!("{name} : {e}"))?;
        Ok(Box::new(DdBoard::new(game)))
    }

    fn saves_dir(&self) -> PathBuf {
        self.cfg.saves_dir.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::tests::synthetic_board;

    /// Dossier de ROM vide, propre au test.
    fn driver(tag: &str) -> (DdDriver, PathBuf) {
        let dir = std::env::temp_dir().join(format!("dd_driver_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = |p: PathBuf| p.display().to_string().replace('\\', "/");
        let cfg = Config::parse(&format!(
            "[paths]\nroms_dir = \"{}\"\nsaves_dir = \"{}\"\n[system]\ngame = \"ddragon\"\n",
            path(dir.clone()),
            path(dir.join("saves"))
        ))
        .unwrap();
        (DdDriver::new(cfg), dir)
    }

    #[test]
    fn catalogue_13_entrees_8_prises_en_charge() {
        let (d, dir) = driver("cat");
        let g = d.games();
        assert_eq!(g.len(), 13);
        assert_eq!(g.iter().filter(|e| e.supported).count(), 8);
        assert!(g.iter().all(|e| !e.available && e.system.is_empty()));
        let by = |n: &str| g.iter().find(|e| e.name == n).unwrap().clone();
        assert!(!by("ddragonbl").supported);
        assert_eq!(by("ddragonj").parent, "ddragon");
        assert_eq!(by("ddragon").kind, GameKind::Original);
        assert_eq!(d.default_game().as_deref(), Some("ddragon"));
        assert_eq!(d.system_name(), "Taito Double Dragon");
        assert_eq!(d.saves_dir(), dir.join("saves"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn erreurs_de_chargement_lisibles() {
        let (d, dir) = driver("err");
        for name in ["ddragon", "ddragonbl", "zzz"] {
            let err = d.load(name).err().unwrap();
            assert!(err.starts_with(name) && err.len() > name.len() + 3, "{err}");
        }
        std::fs::write(dir.join("ddragon.zip"), b"pas un zip").unwrap();
        let _ = std::fs::remove_file(dir.join("unused"));
        assert!(d.load("ddragon").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn etat_sauve_par_le_contrat() {
        let mut b: Box<dyn JammaBoard> = Box::new(synthetic_board());
        b.set_dips(&[0xF0, 0x7C]);
        b.run_frame();
        let state = b.save_state();
        b.run_frame();
        b.set_dips(&[0xFF, 0xFF]);
        b.load_state(&state).unwrap();
        assert_eq!(b.frame_count(), 1);
        assert_eq!(b.dips(), vec![0xF0, 0x7C]);
        assert_eq!(b.save_state(), state);
    }

    #[test]
    fn le_driver_est_send_et_sync() {
        fn check<T: Send + Sync>() {}
        check::<DdDriver>();
    }
}
