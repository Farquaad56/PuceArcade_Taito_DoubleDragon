//! Instructions ALU 8 et 16 bits : SUB/CMP/SBC, AND/BIT/EOR/ADC/OR/ADD, SUBD/ADDD/CPX.

use crate::addressing::{ea, mode_of};
use crate::alu;
use crate::regs::{Core, CC_C, CC_H, CC_N, CC_V, CC_Z};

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
    // Opérations 8 bits sur A : lignes 0x80-0xBf (bits 7-4 = 10xx ou 11xx pour les colonnes ALU)
    // Colonne 0 (x8): SUBA, colonne 1 (x9): CMPA, colonne 2 (xA): SBCA
    // Colonne 4 (xC): ANDA, colonne 5 (xD): BITA, colonne 8 (x0 de la ligne suivante... non)
    // En fait : x8=SUB, x9=CMP, xA=SBC, xB=SUBD/ADDD, xC=AND, xD=BIT, xE=LDA/LDB, xF=STA/STB
    // Puis x0=EOR, x1=ADC, x2=OR, x3=ADD (dans la même ligne)

    let row = op >> 4;
    let col = op & 0x0F;
    let mode = mode_of(op);

    match row {
        // Lignes A : 0x80-0xBF
        0x8..=0xB => {
            match col {
                // SUBA / CMPA / SBCA
                0x0..=0x2 => {
                    let (addr, _extra) = ea(c, bus, mode, 1);
                    let operand = bus.read(addr);
                    if col == 0x0 {
                        // SUBA
                        let (r, flags) = alu::sub8(c.a, operand);
                        c.a = r;
                        set_flags(c, flags);
                    } else if col == 0x1 {
                        // CMPA
                        let (_, flags) = alu::sub8(c.a, operand);
                        set_flags(c, flags);
                    } else {
                        // SBCA
                        let carry = (c.cc & CC_C) != 0;
                        let (r, flags) = alu::sbc8(c.a, operand, carry);
                        c.a = r;
                        set_flags(c, flags);
                    }
                    true
                }
                // SUBD
                0x3 => {
                    let (addr, _extra) = ea(c, bus, mode, 2);
                    let operand = crate::exec::read16(bus, addr);
                    let (r, flags) = alu::sub16(c.d(), operand);
                    c.set_d(r);
                    set_flags(c, flags);
                    true
                }
                // ANDA / BITA
                0x4 | 0x5 => {
                    let (addr, _extra) = ea(c, bus, mode, 1);
                    let operand = bus.read(addr);
                    if col == 0x4 {
                        // ANDA
                        let (r, flags) = alu::logic8(c.a, operand, 0);
                        c.a = r;
                        set_flags_nz(c, flags);
                    } else {
                        // BITA
                        let flags = alu::bit8(c.a, operand);
                        set_flags_nz(c, flags);
                    }
                    true
                }
                // LDA / STA (déjà dans ops_load.rs)
                0x6 | 0x7 => false,
                // EORA / ADCA / ORA / ADDA
                0x8..=0xB => {
                    let (addr, _extra) = ea(c, bus, mode, 1);
                    let operand = bus.read(addr);
                    if col == 0x8 {
                        // EORA
                        let (r, flags) = alu::logic8(c.a, operand, 2);
                        c.a = r;
                        set_flags_nz(c, flags);
                    } else if col == 0x9 {
                        // ADCA
                        let carry = (c.cc & CC_C) != 0;
                        let (r, flags) = alu::adc8(c.a, operand, carry);
                        c.a = r;
                        set_flags_h(c, flags);
                    } else if col == 0xA {
                        // ORA
                        let (r, flags) = alu::logic8(c.a, operand, 1);
                        c.a = r;
                        set_flags_nz(c, flags);
                    } else {
                        // ADDA
                        let (r, flags) = alu::add8(c.a, operand);
                        c.a = r;
                        set_flags_h(c, flags);
                    }
                    true
                }
                // CPX
                0xC => {
                    let (addr, _extra) = ea(c, bus, mode, 2);
                    let operand = crate::exec::read16(bus, addr);
                    let flags = alu::cpx(c.x, operand);
                    set_flags(c, flags);
                    true
                }
                // JSR (pas dans cette carte)
                0xD => false,
                // LDS / STS (déjà dans ops_load.rs)
                0xE | 0xF => false,
                _ => false,
            }
        }
        // Lignes B : 0xC0-0xFF
        0xC..=0xF => {
            match col {
                // SUBB / CMPB / SBCB
                0x0..=0x2 => {
                    let (addr, _extra) = ea(c, bus, mode, 1);
                    let operand = bus.read(addr);
                    if col == 0x0 {
                        // SUBB
                        let (r, flags) = alu::sub8(c.b, operand);
                        c.b = r;
                        set_flags(c, flags);
                    } else if col == 0x1 {
                        // CMPB
                        let (_, flags) = alu::sub8(c.b, operand);
                        set_flags(c, flags);
                    } else {
                        // SBCB
                        let carry = (c.cc & CC_C) != 0;
                        let (r, flags) = alu::sbc8(c.b, operand, carry);
                        c.b = r;
                        set_flags(c, flags);
                    }
                    true
                }
                // ADDD
                0x3 => {
                    let (addr, _extra) = ea(c, bus, mode, 2);
                    let operand = crate::exec::read16(bus, addr);
                    let (r, flags) = alu::add16(c.d(), operand);
                    c.set_d(r);
                    set_flags(c, flags);
                    true
                }
                // ANDB / BITB
                0x4 | 0x5 => {
                    let (addr, _extra) = ea(c, bus, mode, 1);
                    let operand = bus.read(addr);
                    if col == 0x4 {
                        // ANDB
                        let (r, flags) = alu::logic8(c.b, operand, 0);
                        c.b = r;
                        set_flags_nz(c, flags);
                    } else {
                        // BITB
                        let flags = alu::bit8(c.b, operand);
                        set_flags_nz(c, flags);
                    }
                    true
                }
                // LDB / STB (déjà dans ops_load.rs)
                0x6 | 0x7 => false,
                // EORB / ADCB / ORB / ADDB
                0x8..=0xB => {
                    let (addr, _extra) = ea(c, bus, mode, 1);
                    let operand = bus.read(addr);
                    if col == 0x8 {
                        // EORB
                        let (r, flags) = alu::logic8(c.b, operand, 2);
                        c.b = r;
                        set_flags_nz(c, flags);
                    } else if col == 0x9 {
                        // ADCB
                        let carry = (c.cc & CC_C) != 0;
                        let (r, flags) = alu::adc8(c.b, operand, carry);
                        c.b = r;
                        set_flags_h(c, flags);
                    } else if col == 0xA {
                        // ORB
                        let (r, flags) = alu::logic8(c.b, operand, 1);
                        c.b = r;
                        set_flags_nz(c, flags);
                    } else {
                        // ADDB
                        let (r, flags) = alu::add8(c.b, operand);
                        c.b = r;
                        set_flags_h(c, flags);
                    }
                    true
                }
                // LDD / STD (déjà dans ops_load.rs)
                0xC | 0xD => false,
                // LDX / STX (déjà dans ops_load.rs)
                0xE | 0xF => false,
                _ => false,
            }
        }
        _ => false,
    }
}
