//! Instructions à opérande 8 bits : NOP, LDA/LDB/STA/STB immédiat/direct/étendu/indexé, LEA.

use crate::addressing::{ea, mode_of};
use crate::alu::{clr_nzv, set_nz8};
use crate::regs::{CC_Z, M6809};

pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, _page: u8, op: u8) -> Option<u32> {
    match op {
        // NOP
        0x12 => Some(0),

        // LDA immediate/direct/extended/indexed
        0x86 | 0x96 | 0xB6 | 0xA6 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = val;
            clr_nzv(c);
            set_nz8(c, val);
            Some(extra)
        }

        // LDB immediate/direct/extended/indexed
        0xC6 | 0xD6 | 0xF6 | 0xE6 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = val;
            clr_nzv(c);
            set_nz8(c, val);
            Some(extra)
        }

        // STA direct/extended/indexed (no immediate form for store)
        0x97 | 0xB7 | 0xA7 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            clr_nzv(c);
            set_nz8(c, c.a);
            bus.write(addr, c.a);
            Some(extra)
        }

        // STB direct/extended/indexed
        0xD7 | 0xF7 | 0xE7 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            clr_nzv(c);
            set_nz8(c, c.b);
            bus.write(addr, c.b);
            Some(extra)
        }

        // LEAX indexed (0x30) - sets Z flag only
        0x30 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 2);
            if addr == 0 {
                c.cc |= CC_Z;
            } else {
                c.cc &= !CC_Z;
            }
            c.x = addr;
            Some(extra)
        }

        // LEAY indexed (0x31) - sets Z flag only
        0x31 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 2);
            if addr == 0 {
                c.cc |= CC_Z;
            } else {
                c.cc &= !CC_Z;
            }
            c.y = addr;
            Some(extra)
        }

        // LEAS indexed (0x32) - no flags, arms NMI
        0x32 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 2);
            c.s = addr;
            c.nmi_armed = true;
            Some(extra)
        }

        // LEAU indexed (0x33) - no flags
        0x33 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 2);
            c.u = addr;
            Some(extra)
        }

        _ => None,
    }
}
