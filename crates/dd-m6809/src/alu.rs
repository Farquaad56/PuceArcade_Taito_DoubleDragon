//! Drapeaux et opérations ALU de base.

use crate::regs::M6809;
use crate::regs::{CC_N, CC_V, CC_Z};

/// Met à jour N et Z pour un résultat 8 bits (ne touche pas les autres drapeaux).
pub fn set_nz8(c: &mut M6809, val: u8) {
    c.cc = (c.cc & !(CC_N | CC_Z))
        | if val == 0 { CC_Z } else { 0 }
        | if val & 0x80 != 0 { CC_N } else { 0 };
}

/// Efface N, Z et V (comme CLR_NZV dans MAME).
pub fn clr_nzv(c: &mut M6809) {
    c.cc &= !(CC_N | CC_Z | CC_V);
}

/// Met à jour N et Z pour un résultat 16 bits.
#[allow(dead_code)]
pub fn set_nz16(c: &mut M6809, val: u16) {
    c.cc = (c.cc & !(CC_N | CC_Z))
        | if val == 0 { CC_Z } else { 0 }
        | if val & 0x8000 != 0 { CC_N } else { 0 };
}

/// Efface le drapeau V.
#[allow(dead_code)]
pub fn clear_v(c: &mut M6809) {
    c.cc &= !CC_V;
}
