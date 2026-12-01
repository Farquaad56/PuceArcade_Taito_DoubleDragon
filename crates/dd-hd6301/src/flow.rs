//! Branchements, sauts, pile et appels système : 0x20-0x3F, BSR 0x8D, JSR/JMP, SLP 0x1A.

use crate::addressing::{ea, Mode};
use crate::bus::Bus;
use crate::exec::{fetch8, pull16, pull8, push16, push8};
use crate::regs::{Core, Wait, CC_C, CC_N, CC_V, CC_Z};

/// Évalue la condition de branchement à partir du code d'opcode (bits 0-3).
fn branch_condition(c: &Core, op: u8) -> bool {
    match op & 0x0F {
        0x0 => true,                                                               // BRA
        0x1 => false,                                                              // BRN
        0x2 => (c.cc & CC_C) == 0 && (c.cc & CC_Z) == 0,                           // BHI
        0x3 => (c.cc & CC_C) != 0 || (c.cc & CC_Z) != 0,                           // BLS
        0x4 => (c.cc & CC_C) == 0,                                                 // BCC/BHS
        0x5 => (c.cc & CC_C) != 0,                                                 // BCS/BLO
        0x6 => (c.cc & CC_Z) == 0,                                                 // BNE
        0x7 => (c.cc & CC_Z) != 0,                                                 // BEQ
        0x8 => (c.cc & CC_V) == 0,                                                 // BVC
        0x9 => (c.cc & CC_V) != 0,                                                 // BVS
        0xA => (c.cc & CC_N) == 0,                                                 // BPL
        0xB => (c.cc & CC_N) != 0,                                                 // BMI
        0xC => ((c.cc & CC_N) != 0) == ((c.cc & CC_V) != 0), // BGE: !(N xor V)
        0xD => ((c.cc & CC_N) != 0) != ((c.cc & CC_V) != 0), // BLT: N xor V
        0xE => (c.cc & CC_Z) == 0 && ((c.cc & CC_N) != 0) == ((c.cc & CC_V) != 0), // BGT: !Z && !(N xor V)
        0xF => (c.cc & CC_Z) != 0 || ((c.cc & CC_N) != 0) != ((c.cc & CC_V) != 0), // BLE: Z || (N xor V)
        _ => false,
    }
}

pub(crate) fn try_op<B: Bus>(c: &mut Core, bus: &mut B, op: u8) -> bool {
    match op {
        // Branches conditionnelles relatives (0x20-0x2F)
        0x20..=0x2F => {
            let offset = fetch8(c, bus) as i8;
            if branch_condition(c, op) {
                c.pc = c.pc.wrapping_add(offset as u16);
            }
        }
        // TSX (0x30): X = S + 1
        0x30 => {
            c.x = c.s.wrapping_add(1);
        }
        // INS (0x31): S++
        0x31 => {
            c.s = c.s.wrapping_add(1);
        }
        // PULA (0x32)
        0x32 => {
            c.a = pull8(c, bus);
        }
        // PULB (0x33)
        0x33 => {
            c.b = pull8(c, bus);
        }
        // DES (0x34): S--
        0x34 => {
            c.s = c.s.wrapping_sub(1);
        }
        // TXS (0x35): S = X - 1
        0x35 => {
            c.s = c.x.wrapping_sub(1);
        }
        // PSHA (0x36)
        0x36 => {
            push8(c, bus, c.a);
        }
        // PSHB (0x37)
        0x37 => {
            push8(c, bus, c.b);
        }
        // PULX (0x38)
        0x38 => {
            c.x = pull16(c, bus);
        }
        // RTS (0x39): return from subroutine
        0x39 => {
            c.pc = pull16(c, bus);
        }
        // ABX (0x3A): X += B
        0x3A => {
            c.x = c.x.wrapping_add(c.b as u16);
        }
        // RTI (0x3B): return from interrupt
        0x3B => {
            crate::interrupt::rti(c, bus);
        }
        // PSHX (0x3C)
        0x3C => {
            push16(c, bus, c.x);
        }
        // MUL (0x3D): D = A * B, C = bit 7 of result
        0x3D => {
            let product = (c.a as u16) * (c.b as u16);
            if (product & 0x80) != 0 {
                c.cc |= CC_C;
            } else {
                c.cc &= !CC_C;
            }
            c.set_d(product);
        }
        // WAI (0x3E): wait for interrupt
        0x3E => {
            crate::interrupt::stack_all(c, bus);
            c.wait = Wait::Wai;
        }
        // SWI (0x3F): software interrupt
        0x3F => {
            crate::interrupt::swi(c, bus);
        }
        // SLP (0x1A): sleep
        0x1A => {
            c.wait = Wait::Slp;
        }
        // BSR (branch to subroutine) - relative call
        0x8D => {
            let offset = fetch8(c, bus) as i8;
            push16(c, bus, c.pc);
            c.pc = c.pc.wrapping_add(offset as u16);
        }
        // JSR direct, indexé, étendu
        0x9D => jsr(c, bus, Mode::Direct),
        0xAD => jsr(c, bus, Mode::Indexed),
        0xBD => jsr(c, bus, Mode::Extended),
        // JMP indexé, étendu
        0x6E => c.pc = ea(c, bus, Mode::Indexed, 2).0,
        0x7E => c.pc = ea(c, bus, Mode::Extended, 2).0,
        _ => return false,
    }
    true
}

/// JSR : l'adresse de retour empilée suit l'opérande.
fn jsr<B: Bus>(c: &mut Core, bus: &mut B, mode: Mode) {
    let (target, _) = ea(c, bus, mode, 2);
    push16(c, bus, c.pc);
    c.pc = target;
}
