//! Modes d'adressage : Immédiat, Direct, Indexé (X + décalage non signé), Étendu.

use crate::exec::{fetch16, fetch8};
use crate::regs::Core;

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
pub fn ea<B: crate::Bus>(c: &mut Core, bus: &mut B, mode: Mode, size: u16) -> (u16, u32) {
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
            (u16::from(byte), 0)
        }
        Mode::Extended => (fetch16(c, bus), 0),
        Mode::Indexed => indexed_ea(c, bus),
    }
}

/// Mode indexé : X + décalage non signé sur un octet.
fn indexed_ea<B: crate::Bus>(c: &mut Core, bus: &mut B) -> (u16, u32) {
    let offset = fetch8(c, bus);
    let addr = c.x.wrapping_add(offset as u16);
    (addr, 0)
}
