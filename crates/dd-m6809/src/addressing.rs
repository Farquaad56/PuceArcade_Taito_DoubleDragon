//! Modes d'adressage : Immédiat, Direct, Étendu, Indexé.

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
        Mode::Indexed => indexed_ea(c, bus),
    }
}

/// Mode indexé : décode le post-octet et calcule l'adresse effective.
/// Rend (adresse, cycles supplémentaires).
fn indexed_ea<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> (u16, u32) {
    let pb = fetch8(c, bus);

    // bit 7 = 0 : décalage signé sur 5 bits
    if (pb & 0x80) == 0 {
        let offset: i8 = ((pb & 0x1F) as i8).wrapping_sub(if pb & 0x10 != 0 { 32 } else { 0 });
        let base = reg_value(c, (pb >> 5) & 0x03);
        let addr = (base as i32 + offset as i32) as u16;
        return (addr, 1);
    }

    // bit 7 = 1 : mode byte
    let indirect = (pb & 0x10) != 0;
    let reg_sel = (pb >> 5) & 0x03;
    let mode_byte = pb & 0x0F;

    let base = reg_value(c, reg_sel);

    // Compute the effective address based on mode byte
    let (addr, extra_cycles) = match mode_byte {
        // ,R+ (old value, then R += 1)
        0x00 => {
            c.set_reg(reg_sel, base.wrapping_add(1));
            (base, 2)
        }
        // ,R++ (then R += 2)
        0x01 => {
            c.set_reg(reg_sel, base.wrapping_add(2));
            (base, 3)
        }
        // ,-R (R -= 1 first)
        0x02 => {
            let new_val = base.wrapping_sub(1);
            c.set_reg(reg_sel, new_val);
            (new_val, 2)
        }
        // ,--R
        0x03 => {
            let new_val = base.wrapping_sub(2);
            c.set_reg(reg_sel, new_val);
            (new_val, 3)
        }
        // ,R
        0x04 => (base, 0),
        // B,R (B signed)
        0x05 => {
            let offset: i8 = c.b as i8;
            ((base as i32 + offset as i32) as u16, 1)
        }
        // A,R (A signed)
        0x06 => {
            let offset: i8 = c.a as i8;
            ((base as i32 + offset as i32) as u16, 1)
        }
        // n8,R (signed byte offset)
        0x08 => {
            let offset_byte = fetch8(c, bus);
            let offset: i8 = offset_byte as i8;
            ((base as i32 + offset as i32) as u16, 1)
        }
        // n16,R (word offset)
        0x09 => {
            let offset = fetch16(c, bus);
            ((base as u32 + offset as u32) as u16, 4)
        }
        // D,R
        0x0B => {
            let d = c.d();
            ((base as u32 + d as u32) as u16, 4)
        }
        // n8,PCR (PC after the n8 byte)
        0x0C => {
            let offset_byte = fetch8(c, bus);
            let pc_after = c.pc; // PC already incremented past the offset byte
            let offset: i8 = offset_byte as i8;
            ((pc_after as i32 + offset as i32) as u16, 1)
        }
        // n16,PCR (PC after the word)
        0x0D => {
            let offset = fetch16(c, bus);
            let pc_after = c.pc; // PC already incremented past the word
            ((pc_after as u32 + offset as u32) as u16, 5)
        }
        // n16 extended (for indirect only: [n16])
        0x0F => {
            let addr = fetch16(c, bus);
            if indirect {
                let target = crate::exec::read16(bus, addr);
                return (target, 5); // 2 for extended + 3 for indirect
            } else {
                // Not valid without indirect - signal illegal via address 0
                return (addr, 2);
            }
        }
        // Modes 7, A, E: undocumented/illegal
        _ => {
            // Signal illegal by returning address 0 with no extra cycles
            return (0, 0);
        }
    };

    // Apply indirect addressing if bit 4 is set
    if indirect {
        let target = crate::exec::read16(bus, addr);
        (target, extra_cycles + 3)
    } else {
        (addr, extra_cycles)
    }
}

/// Valeur du registre indexé sélectionné.
fn reg_value(c: &M6809, sel: u8) -> u16 {
    match sel {
        0 => c.x,
        1 => c.y,
        2 => c.u,
        3 => c.s,
        _ => unreachable!(),
    }
}

/// Écrit la valeur dans le registre indexé sélectionné.
fn set_reg_value(c: &mut M6809, sel: u8, val: u16) {
    match sel {
        0 => c.x = val,
        1 => c.y = val,
        2 => c.u = val,
        3 => c.s = val,
        _ => unreachable!(),
    }
}

impl M6809 {
    /// Accès interne pour le mode indexé.
    pub(crate) fn set_reg(&mut self, sel: u8, val: u16) {
        set_reg_value(self, sel, val);
    }
}
