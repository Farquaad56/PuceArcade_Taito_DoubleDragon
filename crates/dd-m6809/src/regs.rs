//! État du CPU (sérialisable tel quel pour les sauvegardes d'état).

use crate::exec;
use serde::{Deserialize, Serialize};

pub const CC_C: u8 = 0x01;
pub const CC_V: u8 = 0x02;
pub const CC_Z: u8 = 0x04;
pub const CC_N: u8 = 0x08;
pub const CC_I: u8 = 0x10;
pub const CC_H: u8 = 0x20;
pub const CC_F: u8 = 0x40;
pub const CC_E: u8 = 0x80;

pub const VEC_SWI3: u16 = 0xFFF2;
pub const VEC_SWI2: u16 = 0xFFF4;
pub const VEC_FIRQ: u16 = 0xFFF6;
pub const VEC_IRQ: u16 = 0xFFF8;
pub const VEC_SWI: u16 = 0xFFFA;
pub const VEC_NMI: u16 = 0xFFFC;
pub const VEC_RESET: u16 = 0xFFFE;

/// Attente en cours (instructions SYNC et CWAI).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wait {
    #[default]
    None,
    Sync,
    Cwai,
}

/// Première instruction non documentée rencontrée (diagnostic : jamais attendue).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Illegal {
    /// Adresse du premier octet de l'instruction.
    pub pc: u16,
    /// Code opération, préfixe compris (0x0001, 0x1000, 0x11FF...).
    pub opcode: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct M6809 {
    pub a: u8,
    pub b: u8,
    pub dp: u8,
    pub cc: u8,
    pub x: u16,
    pub y: u16,
    pub u: u16,
    pub s: u16,
    pub pc: u16,
    /// Niveaux des broches d'interruption (true = active).
    pub nmi_line: bool,
    pub firq_line: bool,
    pub irq_line: bool,
    /// Front NMI mémorisé, pas encore servi.
    pub nmi_pending: bool,
    /// NMI autorisée : S a été chargé depuis le reset.
    pub nmi_armed: bool,
    pub wait: Wait,
    pub illegal: Option<Illegal>,
}

impl M6809 {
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

    /// Reset : dp=0, cc |= I|F, nmi_armed=false, pc = mot en VEC_RESET.
    pub fn reset<B: crate::Bus>(&mut self, bus: &mut B) {
        exec::reset(self, bus);
    }

    /// Exécute une instruction (ou interruption/attente). Rend les cycles E.
    pub fn step<B: crate::Bus>(&mut self, bus: &mut B) -> u32 {
        exec::step(self, bus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d_is_a_high_b_low() {
        let mut c = M6809::new();
        c.set_d(0x1234);
        assert_eq!((c.a, c.b, c.d()), (0x12, 0x34, 0x1234));
    }
}
