//! Opérations unaires : NEG COM LSR ROR ASR ASL ROL DEC INC TST CLR.
//! Sur A (0x4x), B (0x5x), indexé (0x6x), étendu (0x7x).

use crate::addressing::{ea, mode_of};
use crate::regs::{Core, CC_C, CC_N, CC_V, CC_Z};

/// Efface N Z V C et pose les nouveaux drapeaux.
fn set_flags(c: &mut Core, flags: u8) {
    c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
    c.cc |= flags;
}

/// Efface N Z V et pose les nouveaux drapeaux (pour logiques).
fn set_flags_nz(c: &mut Core, flags: u8) {
    c.cc &= !(CC_N | CC_Z | CC_V);
    c.cc |= flags;
}

/// Calcule les drapeaux pour une opération de décalage/dérotation.
/// V = N xor C (après l'opération), comme spécifié dans la spec 11 §Particularités.
fn shift_flags(c: &mut Core, result: u8) {
    let n = if (result & 0x80) != 0 { CC_N } else { 0 };
    let z = if result == 0 { CC_Z } else { 0 };
    // C est déjà posé par l'appelant avant d'appeler cette fonction
    let c_bit = c.cc & CC_C;
    let v = if ((n >> 3) ^ c_bit) != 0 { CC_V } else { 0 };
    set_flags_nz(c, n | z);
    c.cc |= v;
}

/// Opération unaire sur registre A.
fn unary_a<B: crate::Bus>(c: &mut Core, _bus: &mut B, op: u8) -> bool {
    match op {
        0x40 => {
            // NEGA: -A avec drapeaux comme SUB (0 - A)
            let r = c.a.wrapping_neg();
            set_flags(c, crate::alu::sub8(0, c.a).1);
            c.a = r;
        }
        0x43 => {
            // COMA: ~A, C=1, V=0
            c.a = !c.a;
            let n = if (c.a & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.a == 0 { CC_Z } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= CC_C;
        }
        0x44 => {
            // LSRA: décalage logique à droite, C = bit 0 ancien
            let old_c = c.a & 1;
            c.a >>= 1;
            c.cc &= !CC_C;
            c.cc |= old_c;
            shift_flags(c, c.a);
        }
        0x46 => {
            // RORA: rotation à droite par C
            let carry_in = if (c.cc & CC_C) != 0 { 1u8 } else { 0 };
            let bit0 = c.a & 1;
            c.a >>= 1;
            if carry_in != 0 {
                c.a |= 0x80;
            }
            c.cc &= !CC_C;
            c.cc |= bit0;
            shift_flags(c, c.a);
        }
        0x47 => {
            // ASRA: décalage arithmétique à droite, signe préservé
            let sign = (c.a & 0x80) >> 7;
            let bit0 = c.a & 1;
            c.a >>= 1;
            if sign != 0 {
                c.a |= 0x80;
            }
            c.cc &= !CC_C;
            c.cc |= bit0;
            shift_flags(c, c.a);
        }
        0x48 => {
            // ASLA: décalage logique à gauche, comme ADD A+A mais sans H
            let r = (c.a as u16) << 1;
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            if (r & 0x80) != 0 {
                c.cc |= CC_N;
            }
            if (r as u8) == 0 {
                c.cc |= CC_Z;
            }
            // V: overflow for signed left shift (bit 7 changed)
            if ((c.a ^ (r as u8)) & 0x80) != 0 {
                c.cc |= CC_V;
            }
            // C: carry out of bit 7
            if (r & 0x100) != 0 {
                c.cc |= CC_C;
            }
            c.a = r as u8;
        }
        0x49 => {
            // ROLA: rotation à gauche par C
            let carry_in = if (c.cc & CC_C) != 0 { 1u8 } else { 0 };
            let t = c.a;
            let r = ((t as u16) << 1) | carry_in as u16;
            // Flags: N/Z de r, V=((t^r)&0x80)!=0, C=ancien bit 7 de t
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            if (r & 0x80) != 0 {
                c.cc |= CC_N;
            }
            if r as u8 == 0 {
                c.cc |= CC_Z;
            }
            if ((t ^ (r as u8)) & 0x80) != 0 {
                c.cc |= CC_V;
            }
            if (t & 0x80) != 0 {
                c.cc |= CC_C;
            }
            c.a = r as u8;
        }
        0x4A => {
            // DECA: --A, V si résultat 0x7F (débordement signé)
            let old = c.a;
            c.a = old.wrapping_sub(1);
            let n = if (c.a & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.a == 0 { CC_Z } else { 0 };
            // V si on passe de 0x80 à 0x7F (débordement signé négatif -> positif)
            let v = if old == 0x80 && c.a == 0x7F { CC_V } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= v;
        }
        0x4C => {
            // INCA: ++A, V si résultat 0x80 (débordement signé)
            let old = c.a;
            c.a = old.wrapping_add(1);
            let n = if (c.a & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.a == 0 { CC_Z } else { 0 };
            // V si on passe de 0x7F à 0x80 (débordement signé positif -> négatif)
            let v = if old == 0x7F && c.a == 0x80 { CC_V } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= v;
        }
        0x4D => {
            // TSTA: N Z de A, V=C=0
            let n = if (c.a & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.a == 0 { CC_Z } else { 0 };
            set_flags(c, n | z);
        }
        0x4F => {
            // CLRA: A=0, Z=1, N=V=C=0
            c.a = 0;
            set_flags(c, CC_Z);
        }
        _ => return false,
    }
    true
}

/// Opération unaire sur registre B.
fn unary_b<B: crate::Bus>(c: &mut Core, _bus: &mut B, op: u8) -> bool {
    match op {
        0x50 => {
            let r = c.b.wrapping_neg();
            set_flags(c, crate::alu::sub8(0, c.b).1);
            c.b = r;
        }
        0x53 => {
            c.b = !c.b;
            let n = if (c.b & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.b == 0 { CC_Z } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= CC_C;
        }
        0x54 => {
            let old_c = c.b & 1;
            c.b >>= 1;
            c.cc &= !CC_C;
            c.cc |= old_c;
            shift_flags(c, c.b);
        }
        0x56 => {
            let carry_in = if (c.cc & CC_C) != 0 { 1u8 } else { 0 };
            let bit0 = c.b & 1;
            c.b >>= 1;
            if carry_in != 0 {
                c.b |= 0x80;
            }
            c.cc &= !CC_C;
            c.cc |= bit0;
            shift_flags(c, c.b);
        }
        0x57 => {
            let sign = (c.b & 0x80) >> 7;
            let bit0 = c.b & 1;
            c.b >>= 1;
            if sign != 0 {
                c.b |= 0x80;
            }
            c.cc &= !CC_C;
            c.cc |= bit0;
            shift_flags(c, c.b);
        }
        0x58 => {
            // ASLB: décalage logique à gauche, comme ADD B+B mais sans H
            let r = (c.b as u16) << 1;
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            if (r & 0x80) != 0 {
                c.cc |= CC_N;
            }
            if (r as u8) == 0 {
                c.cc |= CC_Z;
            }
            // V: overflow for signed left shift (bit 7 changed)
            if ((c.b ^ (r as u8)) & 0x80) != 0 {
                c.cc |= CC_V;
            }
            // C: carry out of bit 7
            if (r & 0x100) != 0 {
                c.cc |= CC_C;
            }
            c.b = r as u8;
        }
        0x59 => {
            // ROLB: rotation à gauche par C
            let carry_in = if (c.cc & CC_C) != 0 { 1u8 } else { 0 };
            let t = c.b;
            let r = ((t as u16) << 1) | carry_in as u16;
            // Flags: N/Z de r, V=((t^r)&0x80)!=0, C=ancien bit 7 de t
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            if (r & 0x80) != 0 {
                c.cc |= CC_N;
            }
            if r as u8 == 0 {
                c.cc |= CC_Z;
            }
            if ((t ^ (r as u8)) & 0x80) != 0 {
                c.cc |= CC_V;
            }
            if (t & 0x80) != 0 {
                c.cc |= CC_C;
            }
            c.b = r as u8;
        }
        0x5A => {
            let old = c.b;
            c.b = old.wrapping_sub(1);
            let n = if (c.b & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.b == 0 { CC_Z } else { 0 };
            let v = if old == 0x80 && c.b == 0x7F { CC_V } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= v;
        }
        0x5C => {
            let old = c.b;
            c.b = old.wrapping_add(1);
            let n = if (c.b & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.b == 0 { CC_Z } else { 0 };
            let v = if old == 0x7F && c.b == 0x80 { CC_V } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= v;
        }
        0x5D => {
            let n = if (c.b & 0x80) != 0 { CC_N } else { 0 };
            let z = if c.b == 0 { CC_Z } else { 0 };
            set_flags(c, n | z);
        }
        0x5F => {
            c.b = 0;
            set_flags(c, CC_Z);
        }
        _ => return false,
    }
    true
}

/// Opération unaire sur mémoire (indexé ou étendu).
fn unary_mem<B: crate::Bus>(c: &mut Core, bus: &mut B, op: u8) -> bool {
    let mode = mode_of(op);
    let col = op & 0x0F;
    // Colonnes d'une autre famille (JMP, AIM...) : ne consommer aucun opérande
    if !matches!(col, 0x0 | 0x3 | 0x4 | 0x6..=0xA | 0xC | 0xD | 0xF) {
        return false;
    }

    // Lire l'adresse effective et la valeur mémoire
    let (addr, _extra) = ea(c, bus, mode, 1);
    let val = bus.read(addr);

    match col {
        0x0 => {
            // NEG
            let r = val.wrapping_neg();
            set_flags(c, crate::alu::sub8(0, val).1);
            bus.write(addr, r);
        }
        0x3 => {
            // COM
            let r = !val;
            let n = if (r & 0x80) != 0 { CC_N } else { 0 };
            let z = if r == 0 { CC_Z } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= CC_C;
            bus.write(addr, r);
        }
        0x4 => {
            // LSR
            let old_c = val & 1;
            let r = val >> 1;
            c.cc &= !CC_C;
            c.cc |= old_c;
            shift_flags(c, r);
            bus.write(addr, r);
        }
        0x6 => {
            // ROR
            let carry_in = c.cc & CC_C;
            let bit0 = val & 1;
            let mut r = val >> 1;
            if carry_in != 0 {
                r |= 0x80;
            }
            c.cc &= !CC_C;
            c.cc |= bit0;
            shift_flags(c, r);
            bus.write(addr, r);
        }
        0x7 => {
            // ASR
            let sign = (val & 0x80) >> 7;
            let bit0 = val & 1;
            let mut r = val >> 1;
            if sign != 0 {
                r |= 0x80;
            }
            c.cc &= !CC_C;
            c.cc |= bit0;
            shift_flags(c, r);
            bus.write(addr, r);
        }
        0x8 => {
            // ASL (memory)
            let r = (val as u16) << 1;
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            if (r & 0x80) != 0 {
                c.cc |= CC_N;
            }
            if (r as u8) == 0 {
                c.cc |= CC_Z;
            }
            // V: overflow for signed left shift (bit 7 changed)
            if ((val ^ (r as u8)) & 0x80) != 0 {
                c.cc |= CC_V;
            }
            // C: carry out of bit 7
            if (r & 0x100) != 0 {
                c.cc |= CC_C;
            }
            bus.write(addr, r as u8);
        }
        0x9 => {
            // ROL (memory)
            let carry_in = if (c.cc & CC_C) != 0 { 1u8 } else { 0 };
            let t = val;
            let r = ((t as u16) << 1) | carry_in as u16;
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            if (r & 0x80) != 0 {
                c.cc |= CC_N;
            }
            if r as u8 == 0 {
                c.cc |= CC_Z;
            }
            if ((t ^ (r as u8)) & 0x80) != 0 {
                c.cc |= CC_V;
            }
            if (t & 0x80) != 0 {
                c.cc |= CC_C;
            }
            bus.write(addr, r as u8);
        }
        0xA => {
            // DEC
            let old = val;
            let r = old.wrapping_sub(1);
            let n = if (r & 0x80) != 0 { CC_N } else { 0 };
            let z = if r == 0 { CC_Z } else { 0 };
            let v = if old == 0x80 && r == 0x7F { CC_V } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= v;
            bus.write(addr, r);
        }
        0xC => {
            // INC
            let old = val;
            let r = old.wrapping_add(1);
            let n = if (r & 0x80) != 0 { CC_N } else { 0 };
            let z = if r == 0 { CC_Z } else { 0 };
            let v = if old == 0x7F && r == 0x80 { CC_V } else { 0 };
            set_flags_nz(c, n | z);
            c.cc |= v;
            bus.write(addr, r);
        }
        0xD => {
            // TST
            let n = if (val & 0x80) != 0 { CC_N } else { 0 };
            let z = if val == 0 { CC_Z } else { 0 };
            set_flags(c, n | z);
        }
        0xF => {
            // CLR: write 0, set Z=1, clear N,V,C
            bus.write(addr, 0);
            c.cc &= !(CC_N | CC_Z | CC_V | CC_C);
            c.cc |= CC_Z;
        }
        _ => return false,
    }
    true
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut Core, bus: &mut B, op: u8) -> bool {
    let row = op >> 4;
    match row {
        0x4 => unary_a(c, bus, op),
        0x5 => unary_b(c, bus, op),
        0x6 | 0x7 => unary_mem(c, bus, op),
        _ => false,
    }
}
