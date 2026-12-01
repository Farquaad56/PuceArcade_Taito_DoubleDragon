//! Fonctions pures de l'ALU HD63701 (calculs et drapeaux).
//!
//! Chaque fonction retourne le résultat et les bits de CC à poser.
//! Les bits non pertinents pour l'opération sont à 0 ; l'appelant doit
//! effacer les anciens drapeaux avant d'appliquer ceux-ci.

use crate::regs::{CC_C, CC_H, CC_N, CC_V, CC_Z};

/// Addition 8 bits avec calcul du half-carry H.
pub fn add8(a: u8, b: u8) -> (u8, u8) {
    let r = a.wrapping_add(b);
    let mut flags = 0;
    if (r & 0x80) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed addition (both operands same sign, result different)
    if ((a ^ b) & 0x80) == 0 && ((a ^ r) & 0x80) != 0 {
        flags |= CC_V;
    }
    // C: carry out of bit 7
    if (a as u16 + b as u16) > 0xFF {
        flags |= CC_C;
    }
    // H: half-carry from bit 3 to 4
    if ((a ^ b ^ r) & 0x10) != 0 {
        flags |= CC_H;
    }
    (r, flags)
}

/// Addition avec retenue 8 bits.
pub fn adc8(a: u8, b: u8, carry: bool) -> (u8, u8) {
    let c = if carry { 1u8 } else { 0 };
    let r = a.wrapping_add(b).wrapping_add(c);
    let mut flags = 0;
    if (r & 0x80) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed addition with carry
    if ((a ^ b) & 0x80) == 0 && ((a ^ r) & 0x80) != 0 {
        flags |= CC_V;
    }
    // C: carry out of bit 7 (including input carry)
    if (a as u16 + b as u16 + c as u16) > 0xFF {
        flags |= CC_C;
    }
    // H: half-carry from bit 3 to 4
    if ((a ^ b ^ r) & 0x10) != 0 {
        flags |= CC_H;
    }
    (r, flags)
}

/// Soustraction 8 bits (pas de H).
pub fn sub8(a: u8, b: u8) -> (u8, u8) {
    let r = a.wrapping_sub(b);
    let mut flags = 0;
    if (r & 0x80) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed subtraction
    if ((a ^ b) & 0x80) != 0 && ((a ^ r) & 0x80) != 0 {
        flags |= CC_V;
    }
    // C: borrow out of bit 7
    if a < b {
        flags |= CC_C;
    }
    (r, flags)
}

/// Soustraction avec retenue 8 bits.
pub fn sbc8(a: u8, b: u8, carry: bool) -> (u8, u8) {
    let c = if carry { 1u8 } else { 0 };
    let r = a.wrapping_sub(b).wrapping_sub(c);
    let mut flags = 0;
    if (r & 0x80) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed subtraction with borrow
    if ((a ^ b) & 0x80) != 0 && ((a ^ r) & 0x80) != 0 {
        flags |= CC_V;
    }
    // C: borrow out of bit 7 (including input borrow)
    if a < b || (a == b && carry) {
        flags |= CC_C;
    }
    (r, flags)
}

/// Opérations logiques 8 bits (AND=0, OR=1, EOR=2).
pub fn logic8(a: u8, b: u8, op: u8) -> (u8, u8) {
    let r = match op {
        0 => a & b, // AND
        1 => a | b, // OR
        2 => a ^ b, // EOR
        _ => unreachable!(),
    };
    let mut flags = 0;
    if (r & 0x80) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    (r, flags)
}

/// BIT: teste les bits, ne modifie pas l'opérande. Retourne seulement les drapeaux.
pub fn bit8(a: u8, b: u8) -> u8 {
    let r = a & b;
    let mut flags = 0;
    if (r & 0x80) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    flags
}

/// Addition 16 bits.
pub fn add16(a: u16, b: u16) -> (u16, u8) {
    let r = a.wrapping_add(b);
    let mut flags = 0;
    if (r & 0x8000) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed addition
    if ((a ^ b) & 0x8000) == 0 && ((a ^ r) & 0x8000) != 0 {
        flags |= CC_V;
    }
    // C: carry out of bit 15
    if (a as u32 + b as u32) > 0xFFFF {
        flags |= CC_C;
    }
    (r, flags)
}

/// Soustraction 16 bits.
pub fn sub16(a: u16, b: u16) -> (u16, u8) {
    let r = a.wrapping_sub(b);
    let mut flags = 0;
    if (r & 0x8000) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed subtraction
    if ((a ^ b) & 0x8000) != 0 && ((a ^ r) & 0x8000) != 0 {
        flags |= CC_V;
    }
    // C: borrow out of bit 15
    if a < b {
        flags |= CC_C;
    }
    (r, flags)
}

/// CPX: compare X avec une valeur 16 bits. Retourne seulement les drapeaux.
pub fn cpx(x: u16, val: u16) -> u8 {
    let r = x.wrapping_sub(val);
    let mut flags = 0;
    if (r & 0x8000) != 0 {
        flags |= CC_N;
    }
    if r == 0 {
        flags |= CC_Z;
    }
    // V: overflow for signed subtraction
    if ((x ^ val) & 0x8000) != 0 && ((x ^ r) & 0x8000) != 0 {
        flags |= CC_V;
    }
    // C: borrow out of bit 15
    if x < val {
        flags |= CC_C;
    }
    flags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add8_flags() {
        let (r, f) = add8(0x7F, 0x01);
        assert_eq!(r, 0x80);
        // N=1, Z=0, V=1, C=0, H=1 -> bits 0x2A
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C | CC_H), CC_N | CC_V | CC_H);

        let (r, f) = add8(0xFF, 0x01);
        assert_eq!(r, 0);
        // N=0, Z=1, V=0, C=1, H=1 -> bits 0x25
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C | CC_H), CC_Z | CC_C | CC_H);

        let (r, f) = sub8(0, 1);
        assert_eq!(r, 0xFF);
        // N=1, Z=0, V=0, C=1 -> bits 0x09
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_C);

        let (r, f) = sub8(0x80, 1);
        assert_eq!(r, 0x7F);
        // N=0, Z=0, V=1 -> bits 0x02
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C), CC_V);

        let (r, f) = add16(0x7FFF, 1);
        assert_eq!(r, 0x8000);
        // N=1, Z=0, V=1 -> bits 0x0A
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_V);

        let (r, f) = sub16(0, 1);
        assert_eq!(r, 0xFFFF);
        // N=1, Z=0, C=1 -> bits 0x09
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_C);

        let f = cpx(0x1000, 0x1000);
        // Z only
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C), CC_Z);

        let f = cpx(0, 1);
        // N and C
        assert_eq!(f & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_C);
    }
}
