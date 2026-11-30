//! Ports d'entrée au format matériel (actifs à l'état BAS).
//! spec: docs/spec/06-inputs-dips.md

use serde::{Deserialize, Serialize};

/// P1 : b0 droite, b1 gauche, b2 haut, b3 bas, b4 bouton 1, b5 bouton 2, b6 start 1, b7 start 2.
/// P2 : mêmes directions et boutons, b6 pièce 1, b7 pièce 2.
/// EXTRA (bits 0..2 seulement) : b0 service 1, b1 bouton 3 J1, b2 bouton 3 J2.
/// Les bits 3 (VBLANK) et 4 (bus sub libre) d'EXTRA sont calculés par le bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputPorts {
    pub p1: u8,
    pub p2: u8,
    pub extra: u8,
}

impl Default for InputPorts {
    fn default() -> Self {
        Self {
            p1: 0xFF,
            p2: 0xFF,
            extra: 0x07,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dips {
    pub dsw0: u8,
    pub dsw1: u8,
}

impl Default for Dips {
    fn default() -> Self {
        Self {
            dsw0: 0xFF,
            dsw1: 0xFF,
        }
    }
}
