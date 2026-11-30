//! Instructions à opérande 8 bits : NOP, LDA/LDB/STA/STB immédiat/direct/étendu/indexé, LEA, ALU.

use crate::addressing::{ea, mode_of};
use crate::alu::{add8, clr_nzv, logic8, set_nz8, sub8};
use crate::regs::{CC_C, CC_Z, M6809};

pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, _page: u8, op: u8) -> Option<u32> {
    match op {
        // NOP
        0x12 => Some(0),

        // LDA immediate/direct/extended/indexed
        0x86 | 0x96 | 0xB6 | 0xA6 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = val;
            clr_nzv(&mut c.cc);
            set_nz8(&mut c.cc, val);
            Some(extra)
        }

        // LDB immediate/direct/extended/indexed
        0xC6 | 0xD6 | 0xF6 | 0xE6 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = val;
            clr_nzv(&mut c.cc);
            set_nz8(&mut c.cc, val);
            Some(extra)
        }

        // STA direct/extended/indexed (no immediate form for store)
        0x97 | 0xB7 | 0xA7 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            clr_nzv(&mut c.cc);
            set_nz8(&mut c.cc, c.a);
            bus.write(addr, c.a);
            Some(extra)
        }

        // STB direct/extended/indexed
        0xD7 | 0xF7 | 0xE7 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            clr_nzv(&mut c.cc);
            set_nz8(&mut c.cc, c.b);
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

        // ADDA immediate/direct/extended/indexed
        0x8B | 0x9B | 0xBB | 0xAB => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = add8(&mut c.cc, c.a, val, false);
            Some(extra)
        }

        // ADCA immediate/direct/extended/indexed
        0x89 | 0x99 | 0xB9 | 0xA9 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            let carry_in = (c.cc & CC_C) != 0;
            c.a = add8(&mut c.cc, c.a, val, carry_in);
            Some(extra)
        }

        // SUBA immediate/direct/extended/indexed
        0x80 | 0x90 | 0xB0 | 0xA0 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = sub8(&mut c.cc, c.a, val, false);
            Some(extra)
        }

        // SBCA immediate/direct/extended/indexed
        0x82 | 0x92 | 0xB2 | 0xA2 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            let borrow = (c.cc & CC_C) != 0;
            c.a = sub8(&mut c.cc, c.a, val, borrow);
            Some(extra)
        }

        // CMPA immediate/direct/extended/indexed
        0x81 | 0x91 | 0xB1 | 0xA1 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            sub8(&mut c.cc, c.a, val, false); // result discarded, flags only
            Some(extra)
        }

        // ANDA immediate/direct/extended/indexed
        0x84 | 0x94 | 0xB4 | 0xA4 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = logic8(&mut c.cc, c.a & val);
            Some(extra)
        }

        // BITA immediate/direct/extended/indexed
        0x85 | 0x95 | 0xB5 | 0xA5 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            logic8(&mut c.cc, c.a & val); // result discarded, flags only
            Some(extra)
        }

        // EORA immediate/direct/extended/indexed
        0x88 | 0x98 | 0xB8 | 0xA8 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = logic8(&mut c.cc, c.a ^ val);
            Some(extra)
        }

        // ORA immediate/direct/extended/indexed
        0x8A | 0x9A | 0xBA | 0xAA => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = logic8(&mut c.cc, c.a | val);
            Some(extra)
        }

        // ADDB immediate/direct/extended/indexed
        0xCB | 0xDB | 0xFB | 0xEB => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = add8(&mut c.cc, c.b, val, false);
            Some(extra)
        }

        // ADCB immediate/direct/extended/indexed
        0xC9 | 0xD9 | 0xF9 | 0xE9 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            let carry_in = (c.cc & CC_C) != 0;
            c.b = add8(&mut c.cc, c.b, val, carry_in);
            Some(extra)
        }

        // SUBB immediate/direct/extended/indexed
        0xC0 | 0xD0 | 0xF0 | 0xE0 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = sub8(&mut c.cc, c.b, val, false);
            Some(extra)
        }

        // SBCB immediate/direct/extended/indexed
        0xC2 | 0xD2 | 0xF2 | 0xE2 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            let borrow = (c.cc & CC_C) != 0;
            c.b = sub8(&mut c.cc, c.b, val, borrow);
            Some(extra)
        }

        // CMPB immediate/direct/extended/indexed
        0xC1 | 0xD1 | 0xF1 | 0xE1 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            sub8(&mut c.cc, c.b, val, false); // result discarded, flags only
            Some(extra)
        }

        // ANDB immediate/direct/extended/indexed
        0xC4 | 0xD4 | 0xF4 | 0xE4 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = logic8(&mut c.cc, c.b & val);
            Some(extra)
        }

        // BITB immediate/direct/extended/indexed
        0xC5 | 0xD5 | 0xF5 | 0xE5 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            logic8(&mut c.cc, c.b & val); // result discarded, flags only
            Some(extra)
        }

        // EORB immediate/direct/extended/indexed
        0xC8 | 0xD8 | 0xF8 | 0xE8 => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = logic8(&mut c.cc, c.b ^ val);
            Some(extra)
        }

        // ORB immediate/direct/extended/indexed
        0xCA | 0xDA | 0xFA | 0xEA => {
            let (addr, extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = logic8(&mut c.cc, c.b | val);
            Some(extra)
        }

        _ => None,
    }
}
