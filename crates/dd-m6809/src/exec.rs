//! Cœur d'exécution : reset, step, lecture opcode/operandes.

use crate::regs::{Illegal, CC_F, CC_I, M6809, VEC_RESET};
use crate::tables;

pub fn fetch8<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> u8 {
    let v = bus.read(c.pc);
    c.pc += 1;
    v
}

pub fn fetch16<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> u16 {
    let hi = fetch8(c, bus);
    let lo = fetch8(c, bus);
    ((hi as u16) << 8) | (lo as u16)
}

pub fn read16<B: crate::Bus>(bus: &mut B, addr: u16) -> u16 {
    let hi = bus.read(addr);
    let lo = bus.read(addr + 1);
    ((hi as u16) << 8) | (lo as u16)
}

/// Écrit un mot 16 bits (gros-boutiste).
#[allow(dead_code)]
pub fn write16<B: crate::Bus>(bus: &mut B, addr: u16, val: u16) {
    bus.write(addr, (val >> 8) as u8);
    bus.write(addr + 1, val as u8);
}

pub fn reset<B: crate::Bus>(c: &mut M6809, bus: &mut B) {
    c.dp = 0;
    c.cc |= CC_I | CC_F;
    c.nmi_armed = false;
    c.nmi_pending = false;
    c.wait = crate::regs::Wait::None;
    c.illegal = None;
    c.pc = read16(bus, VEC_RESET);
}

pub fn step<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> u32 {
    // Check for pending interrupts at start of each step
    if let Some(cycles) = crate::interrupt::service(c, bus) {
        return cycles;
    }

    let pc_at_opcode = c.pc;
    let first_byte = fetch8(c, bus);

    // Determine page and opcode
    let (page, actual_op) = match first_byte {
        0x10 => (1, fetch8(c, bus)),
        0x11 => (2, fetch8(c, bus)),
        _ => (0, first_byte),
    };

    // Look up base cycle count from tables
    let table = match page {
        0 => &tables::PAGE1,
        1 => &tables::PAGE2,
        2 => &tables::PAGE3,
        _ => unreachable!(),
    };
    let base_cycles = table[actual_op as usize];

    // Check for illegal opcode (base_cycles == 0) or page 2/3 undefined
    if base_cycles == 0 {
        if c.illegal.is_none() {
            // Store as 0x00xx, 0x10xx, or 0x11xx per spec
            let illegal_code = match first_byte {
                0x10 | 0x11 => ((first_byte as u16) << 8) | (actual_op as u16),
                _ => actual_op as u16,
            };
            c.illegal = Some(Illegal {
                pc: pc_at_opcode,
                opcode: illegal_code,
            });
        }
        return 2;
    }

    // Try to execute the instruction through module dispatchers
    let mut cycles = base_cycles as u32;

    if page == 0 {
        if let Some(extra) = crate::interrupt::try_op(c, bus, page, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::ops8::try_op(c, bus, 0, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::rmw::try_op(c, bus, 0, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::branch::try_op(c, bus, page, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::stack::try_op(c, bus, page, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::ops16::try_op(c, bus, 0, actual_op) {
            cycles += extra;
        } else {
            // Not handled by any module - treat as illegal
            if c.illegal.is_none() {
                c.illegal = Some(Illegal {
                    pc: pc_at_opcode,
                    opcode: actual_op as u16,
                });
            }
            return 2;
        }
    } else {
        // Page 2/3 (0x10/0x11 prefix) - ops16 and branch handle these
        if let Some(extra) = crate::interrupt::try_op(c, bus, page, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::branch::try_op(c, bus, page, actual_op) {
            cycles += extra;
        } else if let Some(extra) = crate::ops16::try_op(c, bus, page, actual_op) {
            cycles += extra;
        } else {
            // Not handled - treat as illegal (page 2/3 undefined opcodes)
            if c.illegal.is_none() {
                let illegal_code = ((first_byte as u16) << 8) | (actual_op as u16);
                c.illegal = Some(Illegal {
                    pc: pc_at_opcode,
                    opcode: illegal_code,
                });
            }
            return 2;
        }
    }

    cycles
}
