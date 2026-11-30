//! Branchements courts et longs, JSR, BSR, RTS.

use crate::regs::{CC_C, CC_N, CC_V, CC_Z};
use crate::M6809;

/// Évalue la condition de branchement (nibble bas = code condition).
pub fn condition(cc: u8, low_nibble: u8) -> bool {
    match low_nibble {
        0x0 => true,                                     // BRA - always taken
        0x1 => false,                                    // BRN - never taken
        0x2 => (cc & CC_C) == 0 && (cc & CC_Z) == 0,     // BHI - unsigned >
        0x3 => (cc & CC_C) != 0 || (cc & CC_Z) != 0,     // BLS - unsigned <=
        0x4 => (cc & CC_C) == 0,                         // BCC/BPL? No, BCC = carry clear
        0x5 => (cc & CC_C) != 0,                         // BCS
        0x6 => (cc & CC_Z) == 0,                         // BNE
        0x7 => (cc & CC_Z) != 0,                         // BEQ
        0x8 => (cc & CC_V) == 0,                         // BVC
        0x9 => (cc & CC_V) != 0,                         // BVS
        0xA => (cc & CC_N) == 0,                         // BPL
        0xB => (cc & CC_N) != 0,                         // BMI
        0xC => ((cc & CC_N) != 0) == ((cc & CC_V) != 0), // BGE - signed >=
        0xD => ((cc & CC_N) != 0) != ((cc & CC_V) != 0), // BLT - signed <
        0xE => ((cc & CC_N) != 0) == ((cc & CC_V) != 0) && (cc & CC_Z) == 0, // BGT - signed >
        0xF => ((cc & CC_N) != 0) != ((cc & CC_V) != 0) || (cc & CC_Z) != 0, // BLE - signed <=
        _ => false,
    }
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, page: u8, op: u8) -> Option<u32> {
    match (page, op) {
        // Short branches 0x20-0x2F - base cycles include all (no extra)
        (0, 0x20..=0x2f) => {
            let offset = crate::exec::fetch8(c, bus) as i8;
            if condition(c.cc, op & 0xF) {
                c.pc = wrap_add_i8(c.pc, offset);
            }
            Some(0) // Base table includes all cycles for short branches
        }

        // Long branches page 1 (0x10 prefix): 0x1021-0x102F
        (1, 0x21..=0x2f) => {
            let offset = crate::exec::fetch16(c, bus) as i16;
            if condition(c.cc, op & 0xF) {
                c.pc = wrap_add_i16(c.pc, offset);
                Some(1) // +1 cycle if taken (emulation mode)
            } else {
                Some(0)
            }
        }

        // LBRA 0x16 - unconditional long branch
        (0, 0x16) => {
            let offset = crate::exec::fetch16(c, bus) as i16;
            c.pc = wrap_add_i16(c.pc, offset);
            Some(0) // base table already includes all cycles
        }

        // LBSR 0x17 - long branch to subroutine
        (0, 0x17) => {
            let offset = crate::exec::fetch16(c, bus) as i16;
            let target = wrap_add_i16(c.pc, offset);
            push16_s(c, bus, c.pc);
            c.pc = target;
            Some(0) // base table already includes all cycles
        }

        // BSR 0x8D - short branch to subroutine
        (0, 0x8d) => {
            let offset = crate::exec::fetch8(c, bus) as i8;
            let target = wrap_add_i8(c.pc, offset);
            push16_s(c, bus, c.pc);
            c.pc = target;
            Some(0) // Base table includes all cycles for BSR
        }

        // JSR direct 0x9D
        (0, 0x9d) => {
            let addr = crate::exec::fetch8(c, bus) as u16 | ((c.dp as u16) << 8);
            push16_s(c, bus, c.pc);
            c.pc = addr;
            Some(0) // Base table includes all cycles for JSR direct
        }

        // JSR indexed 0xAD - base table + indexed addressing extra cycles
        (0, 0xad) => {
            let (addr, extra) = crate::addressing::ea(c, bus, crate::addressing::Mode::Indexed, 2);
            push16_s(c, bus, c.pc);
            c.pc = addr;
            Some(extra) // Indexed addressing adds cycles beyond base table
        }

        // JSR extended 0xBD
        (0, 0xbd) => {
            let addr = crate::exec::fetch16(c, bus);
            push16_s(c, bus, c.pc);
            c.pc = addr;
            Some(0) // Base table includes all cycles for JSR extended
        }

        // RTS 0x39 - return from subroutine
        (0, 0x39) => {
            let pc = pull16_s(c, bus);
            c.pc = pc;
            Some(0) // Base table includes all cycles for RTS
        }

        _ => None,
    }
}

fn wrap_add_i8(pc: u16, offset: i8) -> u16 {
    ((pc as i32) + (offset as i32)) as u16
}

fn wrap_add_i16(pc: u16, offset: i16) -> u16 {
    ((pc as i32) + (offset as i32)) as u16
}

/// Push 16-bit value onto S stack (low byte first, then high byte).
pub fn push16_s<B: crate::Bus>(c: &mut M6809, bus: &mut B, val: u16) {
    c.s -= 1;
    bus.write(c.s, val as u8); // low byte first
    c.s -= 1;
    bus.write(c.s, (val >> 8) as u8); // high byte second
}

/// Pull 16-bit value from S stack.
pub fn pull16_s<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> u16 {
    let hi = bus.read(c.s); // high byte at higher address
    c.s += 1;
    let lo = bus.read(c.s); // low byte at lower address
    c.s += 1;
    ((hi as u16) << 8) | (lo as u16)
}

/// Push 8-bit value onto S stack.
#[allow(dead_code)]
pub fn push8_s<B: crate::Bus>(c: &mut M6809, bus: &mut B, val: u8) {
    c.s -= 1;
    bus.write(c.s, val);
}

/// Pull 8-bit value from S stack.
#[allow(dead_code)]
pub fn pull8_s<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> u8 {
    let val = bus.read(c.s);
    c.s += 1;
    val
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regs::{CC_C, CC_N, CC_V, CC_Z};
    use crate::Bus;
    use crate::M6809;

    #[test]
    fn condition_table() {
        // Test all 16 conditions against all 16 flag combinations
        for cc in 0..16u8 {
            let c = (cc & CC_C) != 0; // Carry - bit 0
            let z = (cc & CC_Z) != 0; // Zero - bit 2
            let v = (cc & CC_V) != 0; // Overflow - bit 1
            let n = (cc & CC_N) != 0; // Negative - bit 3

            assert!(condition(cc, 0x0)); // BRA always taken
            assert!(!condition(cc, 0x1)); // BRN never taken
            assert_eq!(condition(cc, 0x2), !c && !z); // BHI - unsigned >
            assert_eq!(condition(cc, 0x3), c || z); // BLS - unsigned <=
            assert_eq!(condition(cc, 0x4), !c); // BCC - carry clear
            assert_eq!(condition(cc, 0x5), c); // BCS - carry set
            assert_eq!(condition(cc, 0x6), !z); // BNE - not equal
            assert_eq!(condition(cc, 0x7), z); // BEQ - equal
            assert_eq!(condition(cc, 0x8), !v); // BVC - overflow clear
            assert_eq!(condition(cc, 0x9), v); // BVS - overflow set
            assert_eq!(condition(cc, 0xA), !n); // BPL - positive
            assert_eq!(condition(cc, 0xB), n); // BMI - negative
            assert_eq!(condition(cc, 0xC), n == v); // BGE - signed >=
            assert_eq!(condition(cc, 0xD), n != v); // BLT - signed <
            assert_eq!(condition(cc, 0xE), n == v && !z); // BGT - signed >
            assert_eq!(condition(cc, 0xF), n != v || z); // BLE - signed <=
        }
    }

    #[test]
    fn short_branch_not_taken() {
        let mut cpu = M6809 {
            pc: 0x0401,
            cc: CC_Z,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0401, 0xFE); // Offset -2

        let cycles = try_op(&mut cpu, &mut bus, 0, 0x26).unwrap();
        assert_eq!(cpu.pc, 0x0402); // PC advanced past instruction (not taken)
        assert_eq!(cycles, 0); // Base table includes all cycles for short branches
    }

    #[test]
    fn long_branch_taken() {
        let mut cpu = M6809 {
            pc: 0x0402,
            cc: CC_Z,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0402, 0x01); // Offset high byte
        bus.write(0x0403, 0x00); // Offset low byte (+256)

        let cycles = try_op(&mut cpu, &mut bus, 1, 0x27).unwrap();
        assert_eq!(cpu.pc, 0x0504); // 0x0404 + 256 (taken)
        assert_eq!(cycles, 1); // +1 cycle for taken long branch
    }

    #[test]
    fn short_branch_taken() {
        let mut cpu = M6809 {
            pc: 0x0401,
            cc: CC_Z,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0401, 0x10); // Offset +16

        let cycles = try_op(&mut cpu, &mut bus, 0, 0x27).unwrap();
        assert_eq!(cpu.pc, 0x0412); // 0x0402 + 16 (taken)
        assert_eq!(cycles, 0); // Base table includes all cycles for short branches
    }

    #[test]
    fn jsr_extended() {
        let mut cpu = M6809 {
            pc: 0x0401,
            s: 0x1000,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0401, 0x12); // Address high byte
        bus.write(0x0402, 0x34); // Address low byte

        let cycles = try_op(&mut cpu, &mut bus, 0, 0xBD).unwrap();
        assert_eq!(cpu.pc, 0x1234);
        assert_eq!(cpu.s, 0x0FFE);
        // PC pushed: after fetch, pc=0x0403. Push writes low at 0x0FFF, high at 0x0FFE.
        assert_eq!(bus.read(0x0FFE), 0x04); // High byte of return address (0x0403)
        assert_eq!(bus.read(0x0FFF), 0x03); // Low byte of return address
        assert_eq!(cycles, 0); // Base table includes all cycles for JSR extended
    }

    #[test]
    fn rts() {
        let mut cpu = M6809 {
            s: 0x0FFE,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        // Return address on stack as if pushed by JSR: high at lower addr, low at higher
        bus.write(0x0FFE, 0x04); // High byte of return address (0x0403)
        bus.write(0x0FFF, 0x03); // Low byte

        let cycles = try_op(&mut cpu, &mut bus, 0, 0x39).unwrap();
        assert_eq!(cpu.pc, 0x0403);
        assert_eq!(cpu.s, 0x1000);
        assert_eq!(cycles, 0); // No extra cycles
    }

    #[test]
    fn bsr() {
        let mut cpu = M6809 {
            pc: 0x0401,
            s: 0x1000,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0401, 0x02); // Offset +2

        let cycles = try_op(&mut cpu, &mut bus, 0, 0x8D).unwrap();
        assert_eq!(cpu.pc, 0x0404); // 0x0402 + 2 (taken)
        assert_eq!(cpu.s, 0x0FFE);
        assert_eq!(cycles, 0); // Base table includes all cycles for BSR
    }

    #[test]
    fn lbsr() {
        let mut cpu = M6809 {
            pc: 0x0401,
            s: 0x1000,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0401, 0x00); // Offset high byte
        bus.write(0x0402, 0x10); // Offset low byte (+16)

        let cycles = try_op(&mut cpu, &mut bus, 0, 0x17).unwrap();
        assert_eq!(cpu.pc, 0x0413); // 0x0403 + 16 (taken)
        assert_eq!(cpu.s, 0x0FFE);
        assert_eq!(cycles, 0); // No extra cycles (base table includes all)
    }

    #[test]
    fn lbra() {
        let mut cpu = M6809 {
            pc: 0x0401,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();
        bus.write(0x0401, 0x00); // Offset high byte
        bus.write(0x0402, 0x10); // Offset low byte (+16)

        let cycles = try_op(&mut cpu, &mut bus, 0, 0x16).unwrap();
        assert_eq!(cpu.pc, 0x0413); // 0x0403 + 16 (taken)
        assert_eq!(cycles, 0); // No extra cycles
    }
}
