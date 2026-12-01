//! Opérations de bits mémoire : AIM OIM EIM TIM.
//! Indexé (0x61, 0x62, 0x65, 0x6B) et direct (0x71, 0x72, 0x75, 0x7B).

use crate::regs::{Core, CC_N, CC_V, CC_Z};

/// Efface N Z V et pose les nouveaux drapeaux.
fn set_flags_nz(c: &mut Core, flags: u8) {
    c.cc &= !(CC_N | CC_Z | CC_V);
    c.cc |= flags;
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut Core, bus: &mut B, op: u8) -> bool {
    let row = op >> 4;
    let col = op & 0x0F;

    // AIM(1) OIM(2) EIM(5) TIM(B) : indexé (0x6x) ou direct (0x7x)
    if row != 0x6 && row != 0x7 {
        return false;
    }

    match col {
        0x1 => {
            // AIM: AND immediate avec mémoire, écrit le résultat
            let mask = crate::exec::fetch8(c, bus);
            let addr = if row == 0x6 {
                indexed_addr(c, bus)
            } else {
                direct_addr(c, bus)
            };
            let val = bus.read(addr);
            let r = val & mask;
            set_flags_nz(c, flags_nz(r));
            bus.write(addr, r);
        }
        0x2 => {
            // OIM: OR immediate avec mémoire, écrit le résultat
            let mask = crate::exec::fetch8(c, bus);
            let addr = if row == 0x6 {
                indexed_addr(c, bus)
            } else {
                direct_addr(c, bus)
            };
            let val = bus.read(addr);
            let r = val | mask;
            set_flags_nz(c, flags_nz(r));
            bus.write(addr, r);
        }
        0x5 => {
            // EIM: XOR immediate avec mémoire, écrit le résultat
            let mask = crate::exec::fetch8(c, bus);
            let addr = if row == 0x6 {
                indexed_addr(c, bus)
            } else {
                direct_addr(c, bus)
            };
            let val = bus.read(addr);
            let r = val ^ mask;
            set_flags_nz(c, flags_nz(r));
            bus.write(addr, r);
        }
        0xB => {
            // TIM: Test immediate avec mémoire, ne modifie pas la mémoire
            let mask = crate::exec::fetch8(c, bus);
            let addr = if row == 0x6 {
                indexed_addr(c, bus)
            } else {
                direct_addr(c, bus)
            };
            let val = bus.read(addr);
            let r = val & mask;
            set_flags_nz(c, flags_nz(r));
        }
        _ => return false,
    }
    true
}

fn indexed_addr<B: crate::Bus>(c: &mut Core, bus: &mut B) -> u16 {
    let offset = crate::exec::fetch8(c, bus);
    c.x.wrapping_add(offset as u16)
}

fn direct_addr<B: crate::Bus>(_c: &mut Core, bus: &mut B) -> u16 {
    let byte = crate::exec::fetch8(_c, bus);
    u16::from(byte)
}

fn flags_nz(val: u8) -> u8 {
    let mut f = 0;
    if (val & 0x80) != 0 {
        f |= CC_N;
    }
    if val == 0 {
        f |= CC_Z;
    }
    f
}
