//! Types des romsets (GELÉS, utilisés par le fichier généré `romsets_data.rs`).

/// ROM_LOAD : le fichier entier (`len` octets) à `offset` dans la région.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rom {
    pub file: &'static str,
    pub offset: u32,
    pub len: u32,
    pub crc: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// "maincpu", "sub", "soundcpu", "chars", "sprites", "tiles", "adpcm1", "adpcm2".
    /// La région "proms" de MAME n'est pas utilisée : elle n'est pas listée.
    pub name: &'static str,
    /// Taille de la région ; les octets non chargés valent 0.
    pub size: u32,
    pub roms: &'static [Rom],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomSet {
    pub name: &'static str,
    /// None pour le jeu parent.
    pub parent: Option<&'static str>,
    pub title: &'static str,
    pub maker: &'static str,
    /// Vide pour les jeux listés mais non pris en charge.
    pub regions: &'static [Region],
}

impl RomSet {
    pub fn supported(&self) -> bool {
        !self.regions.is_empty()
    }
    pub fn region(&self, name: &str) -> Option<&'static Region> {
        self.regions.iter().find(|r| r.name == name)
    }
}

/// Jeu connu, pris en charge ou non. Ordre de `SETS` : ordre d'affichage.
pub fn find_set(name: &str) -> Option<&'static RomSet> {
    crate::romsets_data::SETS.iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_set_regions() {
        let s = find_set("ddragon").unwrap();
        assert!(s.supported() && s.parent.is_none());
        let main = s.region("maincpu").unwrap();
        assert_eq!((main.size, main.roms.len()), (0x30000, 4));
        assert_eq!(main.roms[0].offset, 0x08000);
        assert_eq!(main.roms[0].crc, 0xAE71_4964);
        assert_eq!(s.region("sub").unwrap().roms[0].crc, 0xF523_2D03);
        assert_eq!(s.region("sprites").unwrap().roms.len(), 8);
    }

    #[test]
    fn every_rom_fits_in_its_region() {
        for s in crate::romsets_data::SETS {
            for r in s.regions {
                for rom in r.roms {
                    assert!(rom.offset + rom.len <= r.size, "{} {}", s.name, rom.file);
                }
            }
        }
    }

    #[test]
    fn supported_and_unsupported_counts() {
        let all = crate::romsets_data::SETS;
        assert_eq!(all.len(), 13);
        assert_eq!(all.iter().filter(|s| s.supported()).count(), 8);
        assert!(!find_set("ddragonbl").unwrap().supported());
        assert!(find_set("ddragon2").is_none());
    }
}
