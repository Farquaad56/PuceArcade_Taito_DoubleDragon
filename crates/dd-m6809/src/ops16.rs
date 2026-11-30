//! Instructions à opérande 16 bits : ADDD, SUBD, CMPX/Y/D/U/S, LDX/Y/D/U/S, STX/Y/D/U/S.

use crate::addressing::{ea, mode_of};
use crate::alu::{add16, logic16, sub16};
use crate::regs::M6809;

/// ADDD : additionne l'opérande à D (page 0).
fn addd<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    let d = c.d();
    let result = add16(&mut c.cc, d, val);
    c.set_d(result);
    Some(extra)
}

/// SUBD : soustrait l'opérande de D (page 0).
fn subd<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    let d = c.d();
    let result = sub16(&mut c.cc, d, val);
    c.set_d(result);
    Some(extra)
}

/// CMPX : compare X avec l'opérande (page 0).
fn cmpx<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    sub16(&mut c.cc, c.x, val); // result discarded, flags only
    Some(extra)
}

/// LDX : charge X depuis l'opérande (page 0).
fn ldx<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    c.x = crate::exec::read16(bus, addr);
    logic16(&mut c.cc, c.x);
    Some(extra)
}

/// STX : stocke X vers l'opérande (page 0).
fn stx<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    logic16(&mut c.cc, c.x);
    crate::exec::write16(bus, addr, c.x);
    Some(extra)
}

/// LDD : charge D depuis l'opérande (page 0).
fn ldd<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    c.set_d(crate::exec::read16(bus, addr));
    let d = c.d();
    logic16(&mut c.cc, d);
    Some(extra)
}

/// STD : stocke D vers l'opérande (page 0).
fn std<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let d = c.d();
    logic16(&mut c.cc, d);
    crate::exec::write16(bus, addr, d);
    Some(extra)
}

/// LDU : charge U depuis l'opérande (page 0).
fn ldu<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    c.u = crate::exec::read16(bus, addr);
    logic16(&mut c.cc, c.u);
    Some(extra)
}

/// STU : stocke U vers l'opérande (page 0).
fn stu<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    logic16(&mut c.cc, c.u);
    crate::exec::write16(bus, addr, c.u);
    Some(extra)
}

/// CMPD : compare D avec l'opérande immédiat (page 0x10).
fn cmpd<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    let d = c.d();
    sub16(&mut c.cc, d, val); // result discarded, flags only
    Some(extra)
}

/// CMPY : compare Y avec l'opérande (page 0x10).
fn cmpy<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    sub16(&mut c.cc, c.y, val); // result discarded, flags only
    Some(extra)
}

/// LDY : charge Y depuis l'opérande (page 0x10).
fn ldy<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    c.y = crate::exec::read16(bus, addr);
    logic16(&mut c.cc, c.y);
    Some(extra)
}

/// STY : stocke Y vers l'opérande (page 0x10).
fn sty<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    logic16(&mut c.cc, c.y);
    crate::exec::write16(bus, addr, c.y);
    Some(extra)
}

/// LDS : charge S depuis l'opérande et arme la NMI (page 0x10).
fn lds<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    c.s = crate::exec::read16(bus, addr);
    logic16(&mut c.cc, c.s);
    c.nmi_armed = true;
    Some(extra)
}

/// STS : stocke S vers l'opérande (page 0x10).
fn sts<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    logic16(&mut c.cc, c.s);
    crate::exec::write16(bus, addr, c.s);
    Some(extra)
}

/// CMPU : compare U avec l'opérande immédiat (page 0x11).
fn cmpu<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    sub16(&mut c.cc, c.u, val); // result discarded, flags only
    Some(extra)
}

/// CMPS : compare S avec l'opérande immédiat (page 0x11).
fn cmps<B: crate::Bus>(c: &mut M6809, bus: &mut B, op: u8) -> Option<u32> {
    let (addr, extra) = ea(c, bus, mode_of(op), 2);
    let val = crate::exec::read16(bus, addr);
    sub16(&mut c.cc, c.s, val); // result discarded, flags only
    Some(extra)
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, page: u8, op: u8) -> Option<u32> {
    match (page, op) {
        // Page 0 : ADDD immediate/direct/extended/indexed
        (0, 0xC3 | 0xD3 | 0xF3 | 0xE3) => addd(c, bus, op),

        // Page 0 : SUBD immediate/direct/extended/indexed
        (0, 0x83 | 0x93 | 0xA3 | 0xB3) => subd(c, bus, op),

        // Page 0 : CMPX immediate/direct/extended/indexed
        (0, 0x8C | 0x9C | 0xAC | 0xBC) => cmpx(c, bus, op),

        // Page 0 : LDX immediate/direct/extended/indexed
        (0, 0x8E | 0x9E | 0xAE | 0xBE) => ldx(c, bus, op),

        // Page 0 : STX direct/extended/indexed
        (0, 0x9F | 0xAF | 0xBF) => stx(c, bus, op),

        // Page 0 : LDD immediate/direct/extended/indexed
        (0, 0xCC | 0xDC | 0xFC | 0xEC) => ldd(c, bus, op),

        // Page 0 : STD direct/extended/indexed
        (0, 0xDD | 0xED | 0xFD) => std(c, bus, op),

        // Page 0 : LDU immediate/direct/extended/indexed
        (0, 0xCE | 0xDE | 0xFE | 0xEE) => ldu(c, bus, op),

        // Page 0 : STU direct/extended/indexed
        (0, 0xDF | 0xEF | 0xFF) => stu(c, bus, op),

        // Page 0x10 : CMPD immediate/direct/extended/indexed
        (1, 0x83 | 0x93 | 0xA3 | 0xB3) => cmpd(c, bus, op),

        // Page 0x10 : CMPY immediate/direct/extended/indexed
        (1, 0x8C | 0x9C | 0xAC | 0xBC) => cmpy(c, bus, op),

        // Page 0x10 : LDY immediate/direct/extended/indexed
        (1, 0x8E | 0x9E | 0xAE | 0xBE) => ldy(c, bus, op),

        // Page 0x10 : STY direct/extended/indexed
        (1, 0x9F | 0xAF | 0xBF) => sty(c, bus, op),

        // Page 0x10 : LDS immediate/direct/extended/indexed
        (1, 0xCE | 0xDE | 0xEE | 0xFE) => lds(c, bus, op),

        // Page 0x10 : STS direct/extended/indexed
        (1, 0xDF | 0xEF | 0xFF) => sts(c, bus, op),

        // Page 0x11 : CMPU immediate/direct/extended/indexed
        (2, 0x83 | 0x93 | 0xA3 | 0xB3) => cmpu(c, bus, op),

        // Page 0x11 : CMPS immediate/direct/extended/indexed
        (2, 0x8C | 0x9C | 0xAC | 0xBC) => cmps(c, bus, op),

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regs::{CC_C, CC_N, CC_V, CC_Z};

    #[test]
    fn add16_basic() {
        let mut cc = 0x00;
        let r = add16(&mut cc, 0x7FFF, 1);
        assert_eq!(r, 0x8000);
        // N=1 (bit 15 set), Z=0, V=1 (signed overflow), C=0
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_V);
    }

    #[test]
    fn add16_carry() {
        let mut cc = 0x00;
        let r = add16(&mut cc, 0xFFFF, 1);
        assert_eq!(r, 0x0000);
        // N=0, Z=1, V=0, C=1
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z | CC_C);
    }

    #[test]
    fn sub16_basic() {
        let mut cc = 0x00;
        let r = sub16(&mut cc, 0x0000, 1);
        assert_eq!(r, 0xFFFF);
        // N=1 (bit 15 set), Z=0, V=0, C=1 (borrow)
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_C);
    }

    #[test]
    fn sub16_equal() {
        let mut cc = 0x00;
        let r = sub16(&mut cc, 0x1234, 0x1234);
        assert_eq!(r, 0x0000);
        // N=0, Z=1, V=0, C=0
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z);
    }

    #[test]
    fn logic16_zero() {
        let mut cc = 0x00;
        let r = logic16(&mut cc, 0x0000);
        assert_eq!(r, 0x0000);
        // N=0, Z=1, V cleared
        assert_eq!(cc & (CC_N | CC_Z | CC_V), CC_Z);
    }

    #[test]
    fn logic16_negative() {
        let mut cc = 0x00;
        let r = logic16(&mut cc, 0x8000);
        assert_eq!(r, 0x8000);
        // N=1, Z=0, V cleared
        assert_eq!(cc & (CC_N | CC_Z | CC_V), CC_N);
    }
}
