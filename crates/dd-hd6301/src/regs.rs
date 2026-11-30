//! État du cœur (sérialisable tel quel).

use serde::{Deserialize, Serialize};

pub const CC_C: u8 = 0x01;
pub const CC_V: u8 = 0x02;
pub const CC_Z: u8 = 0x04;
pub const CC_N: u8 = 0x08;
pub const CC_I: u8 = 0x10;
pub const CC_H: u8 = 0x20;

pub const VEC_TRAP: u16 = 0xFFEE;
pub const VEC_TOI: u16 = 0xFFF2;
pub const VEC_OCI: u16 = 0xFFF4;
pub const VEC_IRQ1: u16 = 0xFFF8;
pub const VEC_SWI: u16 = 0xFFFA;
pub const VEC_NMI: u16 = 0xFFFC;
pub const VEC_RESET: u16 = 0xFFFE;

/// Attente en cours (instructions WAI et SLP).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wait {
    #[default]
    None,
    Wai,
    Slp,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Core {
    pub a: u8,
    pub b: u8,
    /// Bits 6 et 7 toujours à 1 après un reset.
    pub cc: u8,
    pub x: u16,
    pub s: u16,
    pub pc: u16,
    pub nmi_line: bool,
    pub nmi_pending: bool,
    pub irq_line: bool,
    pub wait: Wait,
    /// Posé par TAP et CLI : pas de test d'interruption au début du `step` suivant.
    pub irq_inhibit: bool,
    /// Adresse du dernier TRAP (code non défini) ; jamais attendu avec la ROM du jeu.
    pub trapped: Option<u16>,
}

impl Core {
    pub fn new() -> Self {
        Self::default()
    }
    /// D = A:B.
    pub fn d(&self) -> u16 {
        u16::from_be_bytes([self.a, self.b])
    }
    pub fn set_d(&mut self, v: u16) {
        [self.a, self.b] = v.to_be_bytes();
    }
}
