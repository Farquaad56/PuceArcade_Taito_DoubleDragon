//! DIP switches (communs à tous les sets pris en charge). Données de ddragon.cpp, INPUT_PORTS(ddragon).

#[derive(Debug, Clone, Copy)]
pub struct DipSwitchDef {
    /// 0 = DSW0 (monnayeurs, meuble), 1 = DSW1 (jeu).
    pub bank: usize,
    pub mask: u8,
    pub name: &'static str,
    /// (valeur des bits sous le masque, libellé).
    pub options: &'static [(u8, &'static str)],
}

pub const BANK_NAMES: [&str; 2] = ["DSW0", "DSW1"];

pub const DIP_SWITCHES: &[DipSwitchDef] = &[
    DipSwitchDef {
        bank: 0,
        mask: 0x07,
        name: "Coin A",
        options: &[
            (0x00, "4 pièces / 1 crédit"),
            (0x01, "3 pièces / 1 crédit"),
            (0x02, "2 pièces / 1 crédit"),
            (0x07, "1 pièce / 1 crédit"),
            (0x06, "1 pièce / 2 crédits"),
            (0x05, "1 pièce / 3 crédits"),
            (0x04, "1 pièce / 4 crédits"),
            (0x03, "1 pièce / 5 crédits"),
        ],
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x38,
        name: "Coin B",
        options: &[
            (0x00, "4 pièces / 1 crédit"),
            (0x08, "3 pièces / 1 crédit"),
            (0x10, "2 pièces / 1 crédit"),
            (0x38, "1 pièce / 1 crédit"),
            (0x30, "1 pièce / 2 crédits"),
            (0x28, "1 pièce / 3 crédits"),
            (0x20, "1 pièce / 4 crédits"),
            (0x18, "1 pièce / 5 crédits"),
        ],
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x40,
        name: "Meuble",
        options: &[(0x40, "Droit"), (0x00, "Cocktail")],
    },
    DipSwitchDef {
        bank: 0,
        mask: 0x80,
        name: "Écran retourné",
        options: &[(0x80, "Non"), (0x00, "Oui")],
    },
    DipSwitchDef {
        bank: 1,
        mask: 0x03,
        name: "Difficulté",
        options: &[
            (0x01, "Facile"),
            (0x03, "Moyen"),
            (0x02, "Difficile"),
            (0x00, "Très difficile"),
        ],
    },
    DipSwitchDef {
        bank: 1,
        mask: 0x04,
        name: "Son en démonstration",
        options: &[(0x00, "Non"), (0x04, "Oui")],
    },
    DipSwitchDef {
        bank: 1,
        mask: 0x30,
        name: "Vie bonus",
        options: &[
            (0x10, "20k"),
            (0x00, "40k"),
            (0x30, "30k puis tous les 60k"),
            (0x20, "40k puis tous les 80k"),
        ],
    },
    DipSwitchDef {
        bank: 1,
        mask: 0xC0,
        name: "Vies",
        options: &[
            (0xC0, "2"),
            (0x80, "3"),
            (0x40, "4"),
            (0x00, "Infinies (triche)"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use dd_common::Dips;

    #[test]
    fn defaults_are_valid_options() {
        let d = Dips::default();
        for s in DIP_SWITCHES {
            let bank = [d.dsw0, d.dsw1][s.bank];
            assert!(s.options.iter().any(|o| o.0 == bank & s.mask), "{}", s.name);
            assert!(s.options.iter().all(|o| o.0 & !s.mask == 0), "{}", s.name);
        }
    }
}
