//! Drapeaux et opérations ALU de base.

use crate::regs::{CC_C, CC_H, CC_N, CC_V, CC_Z};

/// Met à jour N et Z pour un résultat 8 bits (ne touche pas les autres drapeaux).
pub fn set_nz8(cc: &mut u8, val: u8) {
    *cc = (*cc & !(CC_N | CC_Z))
        | if val == 0 { CC_Z } else { 0 }
        | if val & 0x80 != 0 { CC_N } else { 0 };
}

/// Efface N, Z et V (comme CLR_NZV dans MAME).
#[allow(dead_code)]
pub fn clr_nzv(cc: &mut u8) {
    *cc &= !(CC_N | CC_Z | CC_V);
}

/// Met à jour N et Z pour un résultat 16 bits.
#[allow(dead_code)]
pub fn set_nz16(cc: &mut u8, val: u16) {
    *cc = (*cc & !(CC_N | CC_Z))
        | if val == 0 { CC_Z } else { 0 }
        | if val & 0x8000 != 0 { CC_N } else { 0 };
}

/// Efface le drapeau V.
#[allow(dead_code)]
pub fn clear_v(cc: &mut u8) {
    *cc &= !CC_V;
}

/// Addition 8 bits avec carry-in. Met à jour H N Z V C. Retourne le résultat tronqué.
pub fn add8(cc: &mut u8, a: u8, b: u8, carry_in: bool) -> u8 {
    let r = (a as u32) + (b as u32) + if carry_in { 1 } else { 0 };
    *cc &= !(CC_H | CC_N | CC_Z | CC_V | CC_C);
    // H: bit 4 of a ^ b ^ r
    if (a ^ b ^ (r as u8)) & 0x10 != 0 {
        *cc |= CC_H;
    }
    // N: bit 7 of result
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    // Z: truncated result == 0
    if (r as u8) == 0 {
        *cc |= CC_Z;
    }
    // V: bit 7 of a ^ b ^ r ^ (r >> 1)
    let v_expr = a ^ b ^ (r as u8) ^ ((r >> 1) as u8);
    if v_expr & 0x80 != 0 {
        *cc |= CC_V;
    }
    // C: bit 8 of result
    if (r >> 8) & 1 != 0 {
        *cc |= CC_C;
    }
    r as u8
}

/// Soustraction 8 bits avec borrow. Met à jour N Z V C (H inchangé). Retourne le résultat tronqué.
pub fn sub8(cc: &mut u8, a: u8, b: u8, borrow: bool) -> u8 {
    let r = (a as u32)
        .wrapping_sub(b as u32)
        .wrapping_sub(if borrow { 1 } else { 0 });
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    // N: bit 7 of result
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    // Z: truncated result == 0
    if (r as u8) == 0 {
        *cc |= CC_Z;
    }
    // V: bit 7 of a ^ b ^ r ^ (r >> 1)
    let v_expr = a ^ b ^ (r as u8) ^ ((r >> 1) as u8);
    if v_expr & 0x80 != 0 {
        *cc |= CC_V;
    }
    // C: bit 8 of result (borrow out)
    if (r >> 8) & 1 != 0 {
        *cc |= CC_C;
    }
    r as u8
}

/// Opération logique 8 bits. Met à jour N Z, efface V. Retourne le résultat.
pub fn logic8(cc: &mut u8, r: u8) -> u8 {
    *cc &= !(CC_N | CC_Z | CC_V);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    r
}

/// Addition 16 bits. Met à jour N Z V C (H inchangé). Retourne le résultat.
pub fn add16(cc: &mut u8, a: u16, b: u16) -> u16 {
    let r = (a as u32) + (b as u32);
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    // N: bit 15 of result
    if (r >> 15) & 1 != 0 {
        *cc |= CC_N;
    }
    // Z: truncated result == 0
    if (r as u16) == 0 {
        *cc |= CC_Z;
    }
    // V: bit 15 of a ^ b ^ r ^ (r >> 1)
    let v_expr = a ^ b ^ (r as u16) ^ ((r >> 1) as u16);
    if v_expr & 0x8000 != 0 {
        *cc |= CC_V;
    }
    // C: bit 16 of result
    if (r >> 16) & 1 != 0 {
        *cc |= CC_C;
    }
    r as u16
}

/// Soustraction 16 bits. Met à jour N Z V C (H inchangé). Retourne le résultat.
pub fn sub16(cc: &mut u8, a: u16, b: u16) -> u16 {
    let r = (a as u32).wrapping_sub(b as u32);
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    // N: bit 15 of result
    if (r >> 15) & 1 != 0 {
        *cc |= CC_N;
    }
    // Z: truncated result == 0
    if (r as u16) == 0 {
        *cc |= CC_Z;
    }
    // V: bit 15 of a ^ b ^ r ^ (r >> 1)
    let v_expr = a ^ b ^ (r as u16) ^ ((r >> 1) as u16);
    if v_expr & 0x8000 != 0 {
        *cc |= CC_V;
    }
    // C: bit 16 of result (borrow out)
    if (r >> 16) & 1 != 0 {
        *cc |= CC_C;
    }
    r as u16
}

/// Opération logique 16 bits. Met à jour N Z, efface V. Retourne le résultat.
pub fn logic16(cc: &mut u8, r: u16) -> u16 {
    *cc &= !(CC_N | CC_Z | CC_V);
    if (r >> 15) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_cc() -> u8 {
        0x00
    }

    #[test]
    fn add8_no_carry() {
        let mut cc = make_cc();
        let r = add8(&mut cc, 0x10, 0x20, false);
        assert_eq!(r, 0x30);
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), 0);
    }

    #[test]
    fn add8_carry() {
        let mut cc = make_cc();
        let r = add8(&mut cc, 0xFF, 0x01, false);
        assert_eq!(r, 0x00);
        assert_eq!(cc & (CC_Z | CC_C), CC_Z | CC_C);
    }

    #[test]
    fn add8_overflow() {
        let mut cc = make_cc();
        let r = add8(&mut cc, 0x7F, 0x01, false);
        assert_eq!(r, 0x80);
        assert_eq!(cc & (CC_N | CC_V), CC_N | CC_V);
    }

    #[test]
    fn add8_half_carry() {
        let mut cc = make_cc();
        let r = add8(&mut cc, 0x0F, 0x01, false);
        assert_eq!(r, 0x10);
        assert_eq!(cc & CC_H, CC_H);
    }

    #[test]
    fn sub8_no_borrow() {
        let mut cc = make_cc();
        let r = sub8(&mut cc, 0x30, 0x20, false);
        assert_eq!(r, 0x10);
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), 0);
    }

    #[test]
    fn sub8_borrow() {
        let mut cc = make_cc();
        let r = sub8(&mut cc, 0x00, 0x01, false);
        assert_eq!(r, 0xFF);
        assert_eq!(cc & (CC_N | CC_C), CC_N | CC_C);
    }

    #[test]
    fn sub8_overflow() {
        let mut cc = make_cc();
        let r = sub8(&mut cc, 0x80, 0x01, false);
        assert_eq!(r, 0x7F);
        assert_eq!(cc & CC_V, CC_V);
    }

    #[test]
    fn logic8_zero() {
        let mut cc = make_cc();
        let r = logic8(&mut cc, 0x00);
        assert_eq!(r, 0x00);
        assert_eq!(cc & (CC_N | CC_Z | CC_V), CC_Z);
    }

    #[test]
    fn logic8_negative() {
        let mut cc = make_cc();
        let r = logic8(&mut cc, 0x80);
        assert_eq!(r, 0x80);
        assert_eq!(cc & (CC_N | CC_Z | CC_V), CC_N);
    }

    #[test]
    fn add8_with_carry_in() {
        let mut cc = make_cc();
        let r = add8(&mut cc, 0x00, 0x00, true);
        assert_eq!(r, 0x01);
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), 0);
    }

    #[test]
    fn sub8_with_borrow() {
        let mut cc = make_cc();
        let r = sub8(&mut cc, 0x00, 0x00, true);
        assert_eq!(r, 0xFF);
        assert_eq!(cc & (CC_N | CC_C), CC_N | CC_C);
    }
}
