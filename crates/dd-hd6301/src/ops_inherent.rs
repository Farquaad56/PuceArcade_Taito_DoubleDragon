//! Instructions inhérentes : NOP LSRD ASLD TAP TPA INX DEX CLV SEV CLC SEC CLI SEI
//! SBA CBA TAB TBA XGDX DAA ABA.

use crate::regs::{Core, CC_C, CC_H, CC_I, CC_N, CC_V, CC_Z};

/// Efface N Z V C et pose les nouveaux drapeaux.
fn set_flags(c: &mut Core, flags: u8) {
    c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
    c.cc |= flags;
}

/// Efface H N Z V C et pose les nouveaux drapeaux (pour ADD/ADC).
fn set_flags_h(c: &mut Core, flags: u8) {
    c.cc &= !(CC_H | CC_N | CC_Z | CC_V | CC_C);
    c.cc |= flags;
}

/// Efface N Z V et pose les nouveaux drapeaux (pour logiques).
fn set_flags_nz(c: &mut Core, flags: u8) {
    c.cc &= !(CC_N | CC_Z | CC_V);
    c.cc |= flags;
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut Core, bus: &mut B, op: u8) -> bool {
    match op {
        0x01 => {
            // NOP
        }
        0x04 => {
            // LSRD: décalage logique à droite sur D (16 bits)
            let old_c = c.d() & 1;
            let r = c.d() >> 1;
            set_flags(c, 0);
            if old_c != 0 {
                c.cc |= CC_C;
            }
            if r == 0 {
                c.cc |= CC_Z;
            }
            // V = N xor C (après l'opération)
            let n_bit = ((r & 0x8000) >> 15) as u8;
            let c_bit = old_c as u8;
            if n_bit ^ c_bit != 0 {
                c.cc |= CC_V;
            }
            c.set_d(r);
        }
        0x05 => {
            // ASLD: décalage logique à gauche sur D (16 bits)
            let r = (c.d() as u32) << 1;
            set_flags(c, crate::alu::add16(c.d(), c.d()).1);
            c.set_d(r as u16);
        }
        0x06 => {
            // TAP: A -> CC (avec blocage IRQ pour l'instruction suivante)
            c.cc = c.a;
            c.irq_inhibit = true;
        }
        0x07 => {
            // TPA: CC -> A
            c.a = c.cc;
        }
        0x08 => {
            // INX: X++, Z seulement (N et V inchangés)
            c.x = c.x.wrapping_add(1);
            if c.x == 0 {
                c.cc |= CC_Z;
            } else {
                c.cc &= !CC_Z;
            }
        }
        0x09 => {
            // DEX: X--, Z seulement (N et V inchangés)
            c.x = c.x.wrapping_sub(1);
            if c.x == 0 {
                c.cc |= CC_Z;
            } else {
                c.cc &= !CC_Z;
            }
        }
        0x0A => {
            // CLV: clear V
            c.cc &= !CC_V;
        }
        0x0B => {
            // SEV: set V
            c.cc |= CC_V;
        }
        0x0C => {
            // CLC: clear C
            c.cc &= !CC_C;
        }
        0x0D => {
            // SEC: set C
            c.cc |= CC_C;
        }
        0x0E => {
            // CLI: clear I (avec blocage IRQ pour l'instruction suivante si I valait 1)
            let was_set = (c.cc & CC_I) != 0;
            c.cc &= !CC_I;
            if was_set {
                c.irq_inhibit = true;
            }
        }
        0x0F => {
            // SEI: set I
            c.cc |= CC_I;
        }
        0x10 => {
            // SBA: A = A - B avec drapeaux (comme SUBA mais sans opérande)
            let (_, flags) = crate::alu::sub8(c.a, c.b);
            set_flags(c, flags);
            c.a = c.a.wrapping_sub(c.b);
        }
        0x11 => {
            // CBA: compare A et B (comme CMPA mais sans opérande)
            let (_, flags) = crate::alu::sub8(c.a, c.b);
            set_flags(c, flags);
        }
        0x12 => {
            // undoc1: X += RM(S + 1) (undocumented instruction)
            let val = bus.read(c.s.wrapping_add(1));
            c.x = c.x.wrapping_add(val as u16);
        }
        0x13 => {
            // undoc2: X += RM(S + 1) (undocumented instruction, same as undoc1)
            let val = bus.read(c.s.wrapping_add(1));
            c.x = c.x.wrapping_add(val as u16);
        }
        0x16 => {
            // TAB: B = A avec drapeaux N Z
            c.b = c.a;
            set_flags_nz(c, if (c.a & 0x80) != 0 { CC_N } else { 0 });
            if c.a == 0 {
                c.cc |= CC_Z;
            }
        }
        0x17 => {
            // TBA: A = B avec drapeaux N Z
            c.a = c.b;
            set_flags_nz(c, if (c.b & 0x80) != 0 { CC_N } else { 0 });
            if c.b == 0 {
                c.cc |= CC_Z;
            }
        }
        0x18 => {
            // XGDX: échange D et X, pas de drapeaux
            let t = c.x;
            c.x = c.d();
            c.set_d(t);
        }
        0x19 => {
            // DAA: ajustement décimal binaire sur A
            let msn = c.a & 0xF0;
            let lsn = c.a & 0x0F;
            let mut cf = 0u8;
            if lsn > 0x09 || (c.cc & CC_H) != 0 {
                cf |= 0x06;
            }
            if msn > 0x80 && lsn > 0x09 {
                cf |= 0x60;
            }
            if msn > 0x90 || (c.cc & CC_C) != 0 {
                cf |= 0x60;
            }
            let t = c.a as u16 + cf as u16;
            set_flags_nz(c, if (t & 0x80) != 0 { CC_N } else { 0 });
            if t as u8 == 0 {
                c.cc |= CC_Z;
            }
            // Keep carry from previous operation, add new carry
            let old_c = c.cc & CC_C;
            let new_c = ((t > 0xFF) as u8) | old_c;
            c.cc &= !CC_C;
            if new_c != 0 {
                c.cc |= CC_C;
            }
            c.a = t as u8;
        }
        0x1B => {
            // ABA: A = A + B avec tous les drapeaux (y compris H)
            let (_, flags) = crate::alu::add8(c.a, c.b);
            set_flags_h(c, flags);
            c.a = c.a.wrapping_add(c.b);
        }
        _ => return false,
    }
    true
}
