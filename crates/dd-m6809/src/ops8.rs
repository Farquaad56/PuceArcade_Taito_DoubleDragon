//! Instructions à opérande 8 bits : NOP, LDA/LDB/STA/STB immédiat/direct/étendu.

use crate::addressing::{ea, mode_of};
use crate::alu::{clr_nzv, set_nz8};
use crate::regs::M6809;

pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, _page: u8, op: u8) -> Option<u32> {
    match op {
        // NOP
        0x12 => Some(0),

        // LDA immediate/direct/extended
        0x86 | 0x96 | 0xB6 => {
            let (addr, _) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = val;
            clr_nzv(c);
            set_nz8(c, val);
            Some(0)
        }

        // LDB immediate/direct/extended
        0xC6 | 0xD6 | 0xF6 => {
            let (addr, _) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = val;
            clr_nzv(c);
            set_nz8(c, val);
            Some(0)
        }

        // STA direct/extended (no immediate form for store)
        0x97 | 0xB7 => {
            let (addr, _) = ea(c, bus, mode_of(op), 1);
            clr_nzv(c);
            set_nz8(c, c.a);
            bus.write(addr, c.a);
            Some(0)
        }

        // STB direct/extended
        0xD7 | 0xF7 => {
            let (addr, _) = ea(c, bus, mode_of(op), 1);
            clr_nzv(c);
            set_nz8(c, c.b);
            bus.write(addr, c.b);
            Some(0)
        }

        _ => None,
    }
}
