//! Modes d'adressage : Immédiat, Direct, Étendu (Indexé en T201).

use crate::exec::{fetch16, fetch8};
use crate::regs::M6809;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Imm,
    Direct,
    Indexed,
    Extended,
}

/// Bits 5-4 de l'opcode (pour op >= 0x80).
pub fn mode_of(op: u8) -> Mode {
    match (op >> 4) & 0x03 {
        0 => Mode::Imm,
        1 => Mode::Direct,
        2 => Mode::Indexed,
        3 => Mode::Extended,
        _ => unreachable!(),
    }
}

/// Adresse effective et supplément de cycles.
/// Immédiat : adresse = PC (avant incrémentation), puis PC += size.
pub fn ea<B: crate::Bus>(c: &mut M6809, bus: &mut B, mode: Mode, size: u16) -> (u16, u32) {
    match mode {
        Mode::Imm => {
            let addr = c.pc;
            if size == 1 {
                fetch8(c, bus);
            } else {
                fetch16(c, bus);
            }
            (addr, 0)
        }
        Mode::Direct => {
            let byte = fetch8(c, bus);
            ((u16::from(c.dp) << 8) | u16::from(byte), 0)
        }
        Mode::Extended => (fetch16(c, bus), 0),
        Mode::Indexed => {
            // Pas implémenté dans cette carte (T201)
            (0, 0)
        }
    }
}
