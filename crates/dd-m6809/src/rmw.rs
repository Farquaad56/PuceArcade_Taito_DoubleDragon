//! Lecture-modification-écriture et instructions inhérentes 8 bits.
//! NEG COM LSR ROR ASR ASL ROL DEC INC TST CLR + JMP + DAA SEX MUL ABX ORCC ANDCC

use crate::addressing::ea;
use crate::alu::{logic8, set_nz8};
use crate::regs::{CC_C, CC_N, CC_V, CC_Z, M6809};

/// Opérations RMW pures (retournent le résultat et les drapeaux modifiés).
pub fn neg8(cc: &mut u8, m: u8) -> u8 {
    // NEG = 0 - m ; N Z V C avec a=0, b=m, r=0-m
    let r = (0u8).wrapping_sub(m);
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    // V: overflow when m was 0x80 (-128 -> +128 which wraps to -128, no change)
    if m == 0x80 {
        *cc |= CC_V;
    }
    // C: borrow occurred (m != 0)
    if m != 0 {
        *cc |= CC_C;
    }
    r
}

pub fn com8(cc: &mut u8, m: u8) -> u8 {
    // COM = ~m ; N Z ; V=0 ; C=1
    let r = !m;
    *cc &= !(CC_N | CC_Z | CC_V);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    *cc |= CC_C;
    r
}

pub fn lsr8(cc: &mut u8, m: u8) -> u8 {
    // LSR = m >> 1 ; N=0 Z ; C=ancien bit 0 ; V inchangé
    let old_bit0 = m & 1;
    let r = m >> 1;
    *cc &= !(CC_N | CC_Z | CC_C);
    if r == 0 {
        *cc |= CC_Z;
    }
    if old_bit0 != 0 {
        *cc |= CC_C;
    }
    // N is always 0 for LSR (bit 7 becomes 0)
    r
}

pub fn ror8(cc: &mut u8, m: u8) -> u8 {
    // ROR : entre l'ancien C en bit 7 ; C = ancien bit 0 ; N Z ; V inchangé
    let old_bit0 = m & 1;
    let carry_in = if (*cc & CC_C) != 0 { 0x80 } else { 0 };
    let r = (m >> 1) | carry_in;
    *cc &= !(CC_N | CC_Z | CC_C);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    if old_bit0 != 0 {
        *cc |= CC_C;
    }
    r
}

pub fn asr8(cc: &mut u8, m: u8) -> u8 {
    // ASR = sign-extend right shift ; N Z ; C=ancien bit 0 ; V inchangé
    let old_bit0 = m & 1;
    let sign = if (m >> 7) & 1 != 0 { 0x80 } else { 0 };
    let r = (m >> 1) | sign;
    *cc &= !(CC_N | CC_Z | CC_C);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    if old_bit0 != 0 {
        *cc |= CC_C;
    }
    r
}

pub fn asl8(cc: &mut u8, m: u8) -> u8 {
    // ASL/LSL = m << 1 ; N Z V C avec a=b=m, r=m<<1 (H inchangé)
    let r = (m as u32) << 1;
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if (r as u8) == 0 {
        *cc |= CC_Z;
    }
    // V: bit 7 of a ^ b ^ r ^ (r>>1) = m ^ m ^ r ^ (r>>1) = r ^ (r>>1)
    let v_expr = (r as u8) ^ ((r >> 1) as u8);
    if v_expr & 0x80 != 0 {
        *cc |= CC_V;
    }
    // C: bit 8 of result
    if (r >> 8) & 1 != 0 {
        *cc |= CC_C;
    }
    r as u8
}

pub fn rol8(cc: &mut u8, m: u8) -> u8 {
    // ROL : N Z V avec a=b=m, r=(m<<1)|C ; C=ancien bit 7 (H inchangé)
    let old_bit7 = (m >> 7) & 1;
    let carry_in = if (*cc & CC_C) != 0 { 1 } else { 0 };
    let r = ((m as u32) << 1) | carry_in as u32;
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if (r as u8) == 0 {
        *cc |= CC_Z;
    }
    // V: bit 7 of a ^ b ^ r ^ (r>>1) = m ^ m ^ r ^ (r>>1) = r ^ (r>>1)
    let v_expr = (r as u8) ^ ((r >> 1) as u8);
    if v_expr & 0x80 != 0 {
        *cc |= CC_V;
    }
    // C: old bit 7
    if old_bit7 != 0 {
        *cc |= CC_C;
    }
    r as u8
}

pub fn dec8(cc: &mut u8, m: u8) -> u8 {
    // DEC = m - 1 ; N Z ; V si m valait 0x80 ; C inchangé
    let r = (m as i8).wrapping_sub(1) as u8;
    *cc &= !(CC_N | CC_Z | CC_V);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    // V: overflow when m was 0x80 (-128 -> +127)
    if m == 0x80 {
        *cc |= CC_V;
    }
    r
}

pub fn inc8(cc: &mut u8, m: u8) -> u8 {
    // INC = m + 1 ; N Z ; V si m valait 0x7F ; C inchangé
    let r = (m as i8).wrapping_add(1) as u8;
    *cc &= !(CC_N | CC_Z | CC_V);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    // V: overflow when m was 0x7F (+127 -> -128)
    if m == 0x7F {
        *cc |= CC_V;
    }
    r
}

pub fn tst8(cc: &mut u8, m: u8) {
    // TST = AND with itself ; N Z V=0 (ne modifie pas C ni H)
    logic8(cc, m);
}

pub fn clr8(cc: &mut u8) -> u8 {
    // CLR : N=0 Z=1 V=0 C=0
    *cc &= !(CC_N | CC_Z | CC_V | CC_C);
    *cc |= CC_Z;
    0
}

/// DAA (Decimal Adjust Accumulator A).
pub fn daa(cc: &mut u8, a: u8) -> u8 {
    // From MAME m6809inl.h - correct algorithm
    let mut result = a as i32;
    let carry = if (*cc & CC_C) != 0 { 1 } else { 0 };
    let half_carry = if (*cc & crate::regs::CC_H) != 0 { 1 } else { 0 };

    // Adjust low nibble first
    let mut c_out_low = false;
    if (a & 0x0F) > 9 || half_carry == 1 {
        result += 6;
        if result >= 256 {
            c_out_low = true;
        }
    }

    // Now check high nibble AFTER low nibble adjustment
    let adjusted_low = (result & 0xFF) as u8;
    let mut c_out = carry == 1;
    if ((adjusted_low >> 4) & 0x0F) > 9 || carry == 1 || c_out_low {
        result += 0x60;
        c_out = true;
    }

    let r = (result & 0xFF) as u8;
    *cc &= !(CC_N | CC_Z | CC_V);
    if (r >> 7) & 1 != 0 {
        *cc |= CC_N;
    }
    if r == 0 {
        *cc |= CC_Z;
    }
    // C is set if high nibble addition caused overflow
    if c_out {
        *cc |= CC_C;
    } else {
        *cc &= !CC_C;
    }
    r
}

/// SEX (Sign Extend B to D).
pub fn sex(cc: &mut u8, b: u8) -> u16 {
    let d = if (b >> 7) & 1 != 0 {
        ((b as i8) as i16) as u16
    } else {
        b as u16
    };
    set_nz8(cc, b); // N Z from B value
    d
}

/// MUL (unsigned multiply A * B -> D).
pub fn mul(cc: &mut u8, a: u8, b: u8) -> u16 {
    let result = (a as u16) * (b as u16);
    // MUL sets Z and C only; N and V are unchanged
    if result == 0 {
        *cc |= CC_Z;
    } else {
        *cc &= !CC_Z;
    }
    // C = bit 7 of low byte (bit 15 of full result)
    if (result & 0x0080) != 0 {
        *cc |= CC_C;
    } else {
        *cc &= !CC_C;
    }
    result
}

/// ABX (Add B to X, unsigned).
pub fn abx(x: u16, b: u8) -> u16 {
    x.wrapping_add(b as u16)
}

/// ORCC (OR Condition Code with immediate).
pub fn orcc(cc: &mut u8, m: u8) {
    *cc |= m;
}

/// ANDCC (AND Condition Code with immediate).
pub fn andcc(cc: &mut u8, m: u8) {
    *cc &= m;
}

/// Décodage des instructions RMW et inhérentes.
pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, _page: u8, op: u8) -> Option<u32> {
    match op {
        // NEG direct (0x00) - uses Direct addressing
        0x00 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = neg8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // NEG A (0x40)
        0x40 => {
            c.a = neg8(&mut c.cc, c.a);
            Some(0)
        }
        // NEG B (0x50)
        0x50 => {
            c.b = neg8(&mut c.cc, c.b);
            Some(0)
        }
        // NEG indexed (0x60)
        0x60 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = neg8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // NEG extended (0x70)
        0x70 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = neg8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // COM direct (0x03)
        0x03 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = com8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // COM A (0x43)
        0x43 => {
            c.a = com8(&mut c.cc, c.a);
            Some(0)
        }
        // COM B (0x53)
        0x53 => {
            c.b = com8(&mut c.cc, c.b);
            Some(0)
        }
        // COM indexed (0x63)
        0x63 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = com8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // COM extended (0x73)
        0x73 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = com8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // LSR direct (0x04)
        0x04 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = lsr8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // LSR A (0x44)
        0x44 => {
            c.a = lsr8(&mut c.cc, c.a);
            Some(0)
        }
        // LSR B (0x54)
        0x54 => {
            c.b = lsr8(&mut c.cc, c.b);
            Some(0)
        }
        // LSR indexed (0x64)
        0x64 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = lsr8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // LSR extended (0x74)
        0x74 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = lsr8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // ROR direct (0x06)
        0x06 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = ror8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // ROR A (0x46)
        0x46 => {
            c.a = ror8(&mut c.cc, c.a);
            Some(0)
        }
        // ROR B (0x56)
        0x56 => {
            c.b = ror8(&mut c.cc, c.b);
            Some(0)
        }
        // ROR indexed (0x66)
        0x66 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = ror8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // ROR extended (0x76)
        0x76 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = ror8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // ASR direct (0x07)
        0x07 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = asr8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // ASR A (0x47)
        0x47 => {
            c.a = asr8(&mut c.cc, c.a);
            Some(0)
        }
        // ASR B (0x57)
        0x57 => {
            c.b = asr8(&mut c.cc, c.b);
            Some(0)
        }
        // ASR indexed (0x67)
        0x67 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = asr8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // ASR extended (0x77)
        0x77 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = asr8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // ASL direct (0x08)
        0x08 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = asl8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // ASL A (0x48)
        0x48 => {
            c.a = asl8(&mut c.cc, c.a);
            Some(0)
        }
        // ASL B (0x58)
        0x58 => {
            c.b = asl8(&mut c.cc, c.b);
            Some(0)
        }
        // ASL indexed (0x68)
        0x68 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = asl8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // ASL extended (0x78)
        0x78 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = asl8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // ROL direct (0x09)
        0x09 => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = rol8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // ROL A (0x49)
        0x49 => {
            c.a = rol8(&mut c.cc, c.a);
            Some(0)
        }
        // ROL B (0x59)
        0x59 => {
            c.b = rol8(&mut c.cc, c.b);
            Some(0)
        }
        // ROL indexed (0x69)
        0x69 => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = rol8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // ROL extended (0x79)
        0x79 => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = rol8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // DEC direct (0x0A)
        0x0A => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = dec8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // DEC A (0x4A)
        0x4A => {
            c.a = dec8(&mut c.cc, c.a);
            Some(0)
        }
        // DEC B (0x5A)
        0x5A => {
            c.b = dec8(&mut c.cc, c.b);
            Some(0)
        }
        // DEC indexed (0x6A)
        0x6A => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = dec8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // DEC extended (0x7A)
        0x7A => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = dec8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // INC direct (0x0C)
        0x0C => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            let r = inc8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }
        // INC A (0x4C)
        0x4C => {
            c.a = inc8(&mut c.cc, c.a);
            Some(0)
        }
        // INC B (0x5C)
        0x5C => {
            c.b = inc8(&mut c.cc, c.b);
            Some(0)
        }
        // INC indexed (0x6C)
        0x6C => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            let r = inc8(&mut c.cc, val);
            bus.write(addr, r);
            Some(extra)
        }
        // INC extended (0x7C)
        0x7C => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            let r = inc8(&mut c.cc, val);
            bus.write(addr, r);
            Some(0)
        }

        // TST direct (0x0D)
        0x0D => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            let val = bus.read(addr);
            tst8(&mut c.cc, val);
            Some(0)
        }
        // TST A (0x4D)
        0x4D => {
            tst8(&mut c.cc, c.a);
            Some(0)
        }
        // TST B (0x5D)
        0x5D => {
            tst8(&mut c.cc, c.b);
            Some(0)
        }
        // TST indexed (0x6D)
        0x6D => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            let val = bus.read(addr);
            tst8(&mut c.cc, val);
            Some(extra)
        }
        // TST extended (0x7D)
        0x7D => {
            let addr = crate::exec::fetch16(c, bus);
            let val = bus.read(addr);
            tst8(&mut c.cc, val);
            Some(0)
        }

        // CLR direct (0x0F)
        0x0F => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            clr8(&mut c.cc);
            bus.write(addr, 0);
            Some(0)
        }
        // CLR A (0x4F)
        0x4F => {
            c.a = clr8(&mut c.cc);
            Some(0)
        }
        // CLR B (0x5F)
        0x5F => {
            c.b = clr8(&mut c.cc);
            Some(0)
        }
        // CLR indexed (0x6F)
        0x6F => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 1);
            clr8(&mut c.cc);
            bus.write(addr, 0);
            Some(extra)
        }
        // CLR extended (0x7F)
        0x7F => {
            let addr = crate::exec::fetch16(c, bus);
            clr8(&mut c.cc);
            bus.write(addr, 0);
            Some(0)
        }

        // JMP direct (0x0E)
        0x0E => {
            let byte = crate::exec::fetch8(c, bus);
            let addr = (u16::from(c.dp) << 8) | u16::from(byte);
            c.pc = addr;
            Some(0)
        }
        // JMP indexed (0x6E)
        0x6E => {
            let (addr, extra) = ea(c, bus, crate::addressing::Mode::Indexed, 2);
            c.pc = addr;
            Some(extra)
        }
        // JMP extended (0x7E)
        0x7E => {
            let addr = crate::exec::fetch16(c, bus);
            c.pc = addr;
            Some(0)
        }

        // DAA (0x19)
        0x19 => {
            c.a = daa(&mut c.cc, c.a);
            Some(0)
        }

        // SEX (0x1D)
        0x1D => {
            let d = sex(&mut c.cc, c.b);
            c.set_d(d);
            Some(0)
        }

        // MUL (0x3D)
        0x3D => {
            let result = mul(&mut c.cc, c.a, c.b);
            c.set_d(result);
            Some(0)
        }

        // ABX (0x3A)
        0x3A => {
            c.x = abx(c.x, c.b);
            Some(0)
        }

        // ORCC immediate (0x1A)
        0x1A => {
            let val = crate::exec::fetch8(c, bus);
            orcc(&mut c.cc, val);
            Some(0)
        }

        // ANDCC immediate (0x1C)
        0x1C => {
            let val = crate::exec::fetch8(c, bus);
            andcc(&mut c.cc, val);
            Some(0)
        }

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_cc() -> u8 {
        0x00
    }

    #[test]
    fn neg_0x80() {
        let mut cc = make_cc();
        let r = neg8(&mut cc, 0x80);
        assert_eq!(r, 0x80);
        // N=1 Z=0 V=1 C=1 -> 0x0B
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_V | CC_C);
    }

    #[test]
    fn neg_0x00() {
        let mut cc = make_cc();
        let r = neg8(&mut cc, 0x00);
        assert_eq!(r, 0x00);
        // Z=1 -> 0x04
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z);
    }

    #[test]
    fn com_0x00() {
        let mut cc = make_cc();
        let r = com8(&mut cc, 0x00);
        assert_eq!(r, 0xFF);
        // N=1 C=1 -> 0x09
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_C);
    }

    #[test]
    fn lsr_0x01() {
        let mut cc = make_cc();
        let r = lsr8(&mut cc, 0x01);
        assert_eq!(r, 0);
        // C=1 Z=1 -> 0x05
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z | CC_C);
    }

    #[test]
    fn ror_0x00_with_carry() {
        let mut cc = make_cc();
        cc |= CC_C;
        let r = ror8(&mut cc, 0x00);
        assert_eq!(r, 0x80);
        // N=1 -> 0x08
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N);
    }

    #[test]
    fn asr_0x81() {
        let mut cc = make_cc();
        let r = asr8(&mut cc, 0x81);
        assert_eq!(r, 0xC0);
        // N=1 C=1 -> 0x09
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_C);
    }

    #[test]
    fn asl_0x40() {
        let mut cc = make_cc();
        let r = asl8(&mut cc, 0x40);
        assert_eq!(r, 0x80);
        // N=1 V=1 -> 0x0A
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_V);
    }

    #[test]
    fn asl_0x80() {
        let mut cc = make_cc();
        let r = asl8(&mut cc, 0x80);
        assert_eq!(r, 0);
        // Z=1 C=1 V=1 -> 0x07
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z | CC_V | CC_C);
    }

    #[test]
    fn dec_0x80() {
        let mut cc = make_cc();
        let r = dec8(&mut cc, 0x80);
        assert_eq!(r, 0x7F);
        // Z=0 -> 0x02 (V set because m was 0x80)
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_V);
    }

    #[test]
    fn inc_0x7_f() {
        let mut cc = make_cc();
        let r = inc8(&mut cc, 0x7F);
        assert_eq!(r, 0x80);
        // N=1 V=1 -> 0x0A
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_N | CC_V);
    }

    #[test]
    fn clr_with_flags() {
        let mut cc = make_cc();
        cc |= CC_C | CC_V;
        let r = clr8(&mut cc);
        assert_eq!(r, 0);
        // N=0 Z=1 V=0 C=0 -> 0x04
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z);
    }

    #[test]
    fn daa_0x41_with_half_carry() {
        let mut cc = make_cc();
        cc |= crate::regs::CC_H;
        let r = daa(&mut cc, 0x41);
        assert_eq!(r, 0x47);
    }

    #[test]
    fn daa_0x9_a() {
        let mut cc = make_cc();
        let r = daa(&mut cc, 0x9A);
        assert_eq!(r, 0);
        // C=1 Z=1
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_Z | CC_C);
    }

    #[test]
    fn sex_0x80() {
        let mut cc = make_cc();
        let d = sex(&mut cc, 0x80);
        assert_eq!(d, 0xFF80);
        // N=1
        assert_eq!(cc & (CC_N | CC_Z), CC_N);
    }

    #[test]
    fn mul_0x0_c_0x64() {
        let mut cc = make_cc();
        let d = mul(&mut cc, 0x0C, 0x64);
        assert_eq!(d, 0x04B0);
        // C=1 Z=0
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), CC_C);
    }

    #[test]
    fn mul_0x_ff_0x_ff() {
        let mut cc = make_cc();
        let d = mul(&mut cc, 0xFF, 0xFF);
        assert_eq!(d, 0xFE01);
        // C=0 Z=0
        assert_eq!(cc & (CC_N | CC_Z | CC_V | CC_C), 0);
    }

    #[test]
    fn test_abx() {
        let x = super::abx(0x1000, 0xFF);
        assert_eq!(x, 0x10FF);
    }
}
