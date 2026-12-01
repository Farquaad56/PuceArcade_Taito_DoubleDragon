//! Instructions de chargement et rangement : LDA/LDB/STA/STB, LDD/STD, LDX/STX, LDS/STS.

use crate::addressing::{ea, mode_of};
use crate::regs::{Core, CC_N, CC_V, CC_Z};

/// Efface N, Z, V et les rétablit selon la valeur 8 bits.
fn set_nz8(c: &mut Core, val: u8) {
    c.cc &= !(CC_N | CC_Z | CC_V);
    if (val & 0x80) != 0 {
        c.cc |= CC_N;
    }
    if val == 0 {
        c.cc |= CC_Z;
    }
}

/// Efface N, Z, V et les rétablit selon la valeur 16 bits.
fn set_nz16(c: &mut Core, val: u16) {
    c.cc &= !(CC_N | CC_Z | CC_V);
    if (val & 0x8000) != 0 {
        c.cc |= CC_N;
    }
    if val == 0 {
        c.cc |= CC_Z;
    }
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut Core, bus: &mut B, op: u8) -> bool {
    match op {
        // LDA immediate/direct/extended/indexed
        0x86 | 0x96 | 0xB6 | 0xA6 => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.a = val;
            set_nz8(c, val);
            true
        }

        // LDB immediate/direct/extended/indexed
        0xC6 | 0xD6 | 0xF6 | 0xE6 => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 1);
            let val = bus.read(addr);
            c.b = val;
            set_nz8(c, val);
            true
        }

        // STA direct/extended/indexed (no immediate form)
        0x97 | 0xB7 | 0xA7 => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 1);
            set_nz8(c, c.a);
            bus.write(addr, c.a);
            true
        }

        // STB direct/extended/indexed
        0xD7 | 0xF7 | 0xE7 => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 1);
            set_nz8(c, c.b);
            bus.write(addr, c.b);
            true
        }

        // LDD immediate/direct/extended/indexed
        0xCC | 0xDC | 0xFC | 0xEC => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 2);
            let val = crate::exec::read16(bus, addr);
            c.set_d(val);
            set_nz16(c, val);
            true
        }

        // STD direct/extended/indexed (no immediate form)
        0xDD | 0xED | 0xFD => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 2);
            set_nz16(c, c.d());
            crate::exec::write16(bus, addr, c.d());
            true
        }

        // LDX immediate/direct/extended/indexed
        0xCE | 0xDE | 0xFE | 0xEE => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 2);
            let val = crate::exec::read16(bus, addr);
            c.x = val;
            set_nz16(c, val);
            true
        }

        // STX direct/extended/indexed (no immediate form)
        0xDF | 0xEF | 0xFF => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 2);
            set_nz16(c, c.x);
            crate::exec::write16(bus, addr, c.x);
            true
        }

        // LDS immediate/direct/extended/indexed
        0x8E | 0x9E | 0xBE | 0xAE => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 2);
            let val = crate::exec::read16(bus, addr);
            c.s = val;
            set_nz16(c, val);
            true
        }

        // STS direct/extended/indexed (no immediate form)
        0x9F | 0xAF | 0xBF => {
            let (addr, _extra) = ea(c, bus, mode_of(op), 2);
            set_nz16(c, c.s);
            crate::exec::write16(bus, addr, c.s);
            true
        }

        _ => false,
    }
}
