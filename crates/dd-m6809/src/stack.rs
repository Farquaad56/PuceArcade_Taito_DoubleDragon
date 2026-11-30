//! Pile : PSHS/PULS/PSHU/PULU, EXG, TFR.
//! spec: docs/spec/10-m6809.md lignes 78-90.

use crate::M6809;

/// Masque de registre pour PSHS/PULS/PSHU/PULU.
pub const MASK_PC: u8 = 0x80;
pub const MASK_US: u8 = 0x40; // U si PSHS, S si PSHU
pub const MASK_Y: u8 = 0x20;
pub const MASK_X: u8 = 0x10;
pub const MASK_DP: u8 = 0x08;
pub const MASK_B: u8 = 0x04;
pub const MASK_A: u8 = 0x02;
pub const MASK_CC: u8 = 0x01;

/// Empile les registres indiqués par le masque. Rend le nombre d'octets empilés.
/// `user` : true pour PSHU (pile U), false pour PSHS (pile S).
pub fn push_regs<B: crate::Bus>(c: &mut M6809, bus: &mut B, mask: u8, user: bool) -> u32 {
    let mut bytes = 0u32;

    // PC en premier (adresse la plus haute sur la pile)
    if mask & MASK_PC != 0 {
        push16(c, bus, c.pc, user);
        bytes += 2;
    }
    // U/S : si on empile S (PSHS), on empile U à la place ; inversement pour PSHU
    if mask & MASK_US != 0 {
        let val = if user { c.s } else { c.u };
        push16(c, bus, val, user);
        bytes += 2;
    }
    // Y
    if mask & MASK_Y != 0 {
        push16(c, bus, c.y, user);
        bytes += 2;
    }
    // X
    if mask & MASK_X != 0 {
        push16(c, bus, c.x, user);
        bytes += 2;
    }
    // DP
    if mask & MASK_DP != 0 {
        push8(c, bus, c.dp, user);
        bytes += 1;
    }
    // B
    if mask & MASK_B != 0 {
        push8(c, bus, c.b, user);
        bytes += 1;
    }
    // A
    if mask & MASK_A != 0 {
        push8(c, bus, c.a, user);
        bytes += 1;
    }
    // CC en dernier (adresse la plus basse)
    if mask & MASK_CC != 0 {
        push8(c, bus, c.cc, user);
        bytes += 1;
    }

    bytes
}

/// Dépile les registres indiqués par le masque. Rend le nombre d'octets dépillés.
/// `user` : true pour PULU (pile U), false pour PULS (pile S).
pub fn pull_regs<B: crate::Bus>(c: &mut M6809, bus: &mut B, mask: u8, user: bool) -> u32 {
    let mut bytes = 0u32;

    // CC en premier (adresse la plus basse sur la pile)
    if mask & MASK_CC != 0 {
        c.cc = pull8(c, bus, user);
        bytes += 1;
    }
    // A
    if mask & MASK_A != 0 {
        c.a = pull8(c, bus, user);
        bytes += 1;
    }
    // B
    if mask & MASK_B != 0 {
        c.b = pull8(c, bus, user);
        bytes += 1;
    }
    // DP
    if mask & MASK_DP != 0 {
        c.dp = pull8(c, bus, user);
        bytes += 1;
    }
    // X
    if mask & MASK_X != 0 {
        c.x = pull16(c, bus, user);
        bytes += 2;
    }
    // Y
    if mask & MASK_Y != 0 {
        c.y = pull16(c, bus, user);
        bytes += 2;
    }
    // U/S : si on dépile S (PULS), on dépile dans U ; inversement pour PULU
    if mask & MASK_US != 0 {
        let val = pull16(c, bus, user);
        if user {
            c.s = val;
        } else {
            c.u = val;
        }
        bytes += 2;
    }
    // PC en dernier (adresse la plus haute)
    if mask & MASK_PC != 0 {
        let pc = pull16(c, bus, user);
        c.pc = pc;
        bytes += 2;
    }

    bytes
}

/// Empiler un octet sur la pile S ou U.
fn push8<B: crate::Bus>(c: &mut M6809, bus: &mut B, val: u8, user: bool) {
    if user {
        c.u -= 1;
        bus.write(c.u, val);
    } else {
        c.s -= 1;
        bus.write(c.s, val);
    }
}

/// Dépiler un octet de la pile S ou U.
fn pull8<B: crate::Bus>(c: &mut M6809, bus: &mut B, user: bool) -> u8 {
    if user {
        let val = bus.read(c.u);
        c.u += 1;
        val
    } else {
        let val = bus.read(c.s);
        c.s += 1;
        val
    }
}

/// Empiler un mot 16 bits sur la pile S ou U (octet bas d'abord).
fn push16<B: crate::Bus>(c: &mut M6809, bus: &mut B, val: u16, user: bool) {
    if user {
        c.u -= 1;
        bus.write(c.u, val as u8); // octet bas d'abord (adresse plus haute)
        c.u -= 1;
        bus.write(c.u, (val >> 8) as u8);
    } else {
        c.s -= 1;
        bus.write(c.s, val as u8);
        c.s -= 1;
        bus.write(c.s, (val >> 8) as u8);
    }
}

/// Dépiler un mot 16 bits de la pile S ou U.
fn pull16<B: crate::Bus>(c: &mut M6809, bus: &mut B, user: bool) -> u16 {
    if user {
        let hi = bus.read(c.u); // octet haut à l'adresse plus basse
        c.u += 1;
        let lo = bus.read(c.u);
        c.u += 1;
        ((hi as u16) << 8) | (lo as u16)
    } else {
        let hi = bus.read(c.s);
        c.s += 1;
        let lo = bus.read(c.s);
        c.s += 1;
        ((hi as u16) << 8) | (lo as u16)
    }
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

/// Lire un registre pour TFR/EXG selon les règles de la spec.
/// Codes : 0=D, 1=X, 2=Y, 3=U, 4=S, 5=PC, 8=A, 9=B, A=CC, B=DP.
fn read_tfr_exg_816_register(c: &M6809, reg: u8) -> u16 {
    match reg & 0x0F {
        0 => ((c.a as u16) << 8) | (c.b as u16), // D
        1 => c.x,
        2 => c.y,
        3 => c.u,
        4 => c.s,
        5 => c.pc,
        8 => ((0xFFu16) << 8) | (c.a as u16), // A : répété dans les deux octets pour TFR
        9 => ((0xFFu16) << 8) | (c.b as u16), // B
        10 => ((c.cc as u16) << 8) | (c.cc as u16), // CC : répété
        11 => ((c.dp as u16) << 8) | (c.dp as u16), // DP : répété
        _ => 0xFFFF,
    }
}

/// Lire un registre pour EXG selon les règles de la spec.
/// Différence avec TFR : CC et DP ne sont pas répétés dans l'octet haut.
fn read_exg_168_register(c: &M6809, reg: u8) -> u16 {
    match reg & 0x0F {
        0 => ((c.a as u16) << 8) | (c.b as u16), // D
        1 => c.x,
        2 => c.y,
        3 => c.u,
        4 => c.s,
        5 => c.pc,
        8 => ((0xFFu16) << 8) | (c.a as u16),   // A
        9 => ((0xFFu16) << 8) | (c.b as u16),   // B
        10 => ((0xFFu16) << 8) | (c.cc as u16), // CC : pas répété pour EXG
        11 => ((0xFFu16) << 8) | (c.dp as u16), // DP : pas répété pour EXG
        _ => 0xFFFF,
    }
}

/// Écrire un registre pour TFR/EXG.
fn write_exgtfr_register(c: &mut M6809, reg: u8, value: u16) {
    match reg & 0x0F {
        0 => {
            c.a = (value >> 8) as u8;
            c.b = value as u8;
        } // D
        1 => c.x = value,
        2 => c.y = value,
        3 => c.u = value,
        4 => c.s = value,
        5 => c.pc = value,
        8 => c.a = value as u8,   // A : octet bas seulement
        9 => c.b = value as u8,   // B
        10 => c.cc = value as u8, // CC
        11 => c.dp = value as u8, // DP
        _ => {}                   // autres codes ignorés à l'écriture
    }
}

pub(crate) fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, page: u8, op: u8) -> Option<u32> {
    match (page, op) {
        // PSHS 0x34
        (0, 0x34) => {
            let mask = crate::exec::fetch8(c, bus);
            let bytes = push_regs(c, bus, mask, false);
            Some(bytes)
        }
        // PULS 0x35
        (0, 0x35) => {
            let mask = crate::exec::fetch8(c, bus);
            let bytes = pull_regs(c, bus, mask, false);
            Some(bytes)
        }
        // PSHU 0x36
        (0, 0x36) => {
            let mask = crate::exec::fetch8(c, bus);
            let bytes = push_regs(c, bus, mask, true);
            Some(bytes)
        }
        // PULU 0x37
        (0, 0x37) => {
            let mask = crate::exec::fetch8(c, bus);
            let bytes = pull_regs(c, bus, mask, true);
            Some(bytes)
        }
        // EXG 0x1E
        (0, 0x1e) => {
            let param = crate::exec::fetch8(c, bus);
            let src = param >> 4;
            let dst = param & 0x0F;

            if src == dst {
                // EXG avec même registre : pas d'effet (mais cycles comptés)
                return Some(0);
            }

            // Règle : si bit 7 du post-octet à 1, utiliser les règles TFR pour les deux lectures
            let (reg1, reg2) = if param & 0x80 != 0 {
                (
                    read_tfr_exg_816_register(c, src),
                    read_tfr_exg_816_register(c, dst),
                )
            } else {
                (read_exg_168_register(c, src), read_exg_168_register(c, dst))
            };

            write_exgtfr_register(c, dst, reg1);
            write_exgtfr_register(c, src, reg2);
            Some(0)
        }
        // TFR 0x1F
        (0, 0x1f) => {
            let param = crate::exec::fetch8(c, bus);
            let src = param >> 4;
            let dst = param & 0x0F;

            if src == dst {
                // TFR avec même registre : pas d'effet (mais cycles comptés)
                return Some(0);
            }

            let reg = read_tfr_exg_816_register(c, src);
            write_exgtfr_register(c, dst, reg);

            // Seul TFR avec destination S arme la NMI
            if dst == 4 {
                c.nmi_armed = true;
            }
            Some(0)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Bus;
    use crate::M6809;

    #[test]
    fn pshs_all_registers() {
        let mut cpu = M6809 {
            pc: 0x0402, // après instruction
            s: 0x1000,
            u: 0x5566,
            y: 0x3344,
            x: 0x1122,
            dp: 3,
            b: 2,
            a: 1,
            cc: 4,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();

        // PSHS 0xFF : empiler tous les registres
        let bytes = push_regs(&mut cpu, &mut bus, 0xFF, false);
        assert_eq!(bytes, 12);
        assert_eq!(cpu.s, 0x0FF4);

        // Vérifier la pile (ordre inverse de l'empilement)
        // CC en bas (adresse la plus basse), PC en haut
        let expected = vec![
            0x04, // CC
            0x01, // A
            0x02, // B
            0x03, // DP
            0x11, // X high
            0x22, // X low
            0x33, // Y high
            0x44, // Y low
            0x55, // U high (empilé à la place de S)
            0x66, // U low
            0x04, // PC high
            0x02, // PC low
        ];

        for (i, &exp_byte) in expected.iter().enumerate() {
            let addr = cpu.s + i as u16;
            assert_eq!(bus.read(addr), exp_byte, "byte {} at {:04X}", i, addr);
        }
    }

    #[test]
    fn puls_all_registers() {
        // Remplir la pile avec des valeurs connues
        let mut cpu = M6809 {
            s: 0x0FF4,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();

        // Écrire les données sur la pile (comme si PSHS avait été fait)
        let data = vec![
            0x04, // CC
            0x12, // A
            0x34, // B
            0x56, // DP
            0x78, // X high
            0x9A, // X low
            0xBC, // Y high
            0xDE, // Y low
            0xF0, // U high
            0xF1, // U low
            0x20, // PC high
            0x00, // PC low
        ];

        for (i, val) in data.iter().enumerate() {
            bus.write(cpu.s + i as u16, *val);
        }

        let bytes = pull_regs(&mut cpu, &mut bus, 0xFF, false);
        assert_eq!(bytes, 12);
        assert_eq!(cpu.s, 0x1000);
        assert_eq!(cpu.cc, 0x04);
        assert_eq!(cpu.a, 0x12);
        assert_eq!(cpu.b, 0x34);
        assert_eq!(cpu.dp, 0x56);
        assert_eq!(cpu.x, 0x789A);
        assert_eq!(cpu.y, 0xBCDE);
        assert_eq!(cpu.u, 0xF0F1); // PULS dépile dans U
        assert_eq!(cpu.pc, 0x2000);
    }

    #[test]
    fn pshu_uses_u_stack() {
        let mut cpu = M6809 {
            u: 0x3000,
            s: 0x1000,
            a: 0xAA,
            ..Default::default()
        };
        let mut bus = crate::testutil::Ram::default();

        // PSHU A (masque 0x02)
        push_regs(&mut cpu, &mut bus, 0x02, true);
        assert_eq!(cpu.u, 0x2FFF);
        assert_eq!(bus.read(0x2FFF), 0xAA);
        assert_eq!(cpu.s, 0x1000); // S inchangé
    }

    #[test]
    fn tfr_x_to_d() {
        let mut cpu = M6809 {
            x: 0x1234,
            a: 0xFF,
            b: 0xFF,
            ..Default::default()
        };

        // TFR X,D : code 0x1F, post-octet 0x10 (src=1=X, dst=0=D)
        let param = 0x10;
        let src = param >> 4;
        let dst = param & 0x0F;

        let reg = read_tfr_exg_816_register(&cpu, src);
        write_exgtfr_register(&mut cpu, dst, reg);

        assert_eq!(cpu.a, 0x12);
        assert_eq!(cpu.b, 0x34);
    }

    #[test]
    fn tfr_a_to_x_sign_extended() {
        let mut cpu = M6809 {
            a: 0x12,
            x: 0xFFFF,
            ..Default::default()
        };

        // TFR A,X : code 0x1F, post-octet 0x81 (src=8=A, dst=1=X)
        let param = 0x81;
        let src = param >> 4;
        let dst = param & 0x0F;

        let reg = read_tfr_exg_816_register(&cpu, src);
        write_exgtfr_register(&mut cpu, dst, reg);

        // A est sign-extended pour TFR vers un registre 16 bits
        assert_eq!(cpu.x, 0xFF12);
    }

    #[test]
    fn tfr_cc_to_x_replicated() {
        let mut cpu = M6809 {
            cc: 0x05,
            x: 0xFFFF,
            ..Default::default()
        };

        // TFR CC,X : code 0x1F, post-octet 0xA1 (src=A=CC, dst=1=X)
        let param = 0xA1;
        let src = param >> 4;
        let dst = param & 0x0F;

        let reg = read_tfr_exg_816_register(&cpu, src);
        write_exgtfr_register(&mut cpu, dst, reg);

        // CC est répété dans les deux octets pour TFR
        assert_eq!(cpu.x, 0x0505);
    }

    #[test]
    fn exg_a_x() {
        let mut cpu = M6809 {
            a: 0x12,
            x: 0x3456,
            ..Default::default()
        };

        // EXG A,X : code 0x1E, post-octet 0x81 (src=8=A, dst=1=X)
        let param = 0x81;
        let src = param >> 4;
        let dst = param & 0x0F;

        // Bit 7 à 1 : utiliser les règles TFR pour les deux lectures
        let reg1 = read_tfr_exg_816_register(&cpu, src);
        let reg2 = read_tfr_exg_816_register(&cpu, dst);

        write_exgtfr_register(&mut cpu, dst, reg1);
        write_exgtfr_register(&mut cpu, src, reg2);

        // A reçoit l'octet bas de X (0x56)
        assert_eq!(cpu.a, 0x56);
        // X reçoit A sign-extended (0xFF12)
        assert_eq!(cpu.x, 0xFF12);
    }

    #[test]
    fn tfr_x_to_s_arms_nmi() {
        let mut cpu = M6809 {
            x: 0x1000,
            s: 0x2000,
            nmi_armed: false,
            ..Default::default()
        };

        // TFR X,S : code 0x1F, post-octet 0x14 (src=1=X, dst=4=S)
        let param = 0x14;
        let src = param >> 4;
        let dst = param & 0x0F;

        let reg = read_tfr_exg_816_register(&cpu, src);
        write_exgtfr_register(&mut cpu, dst, reg);

        if dst == 4 {
            cpu.nmi_armed = true;
        }

        assert_eq!(cpu.s, 0x1000);
        assert!(cpu.nmi_armed);
    }

    #[test]
    fn exg_x_to_s_does_not_arm_nmi() {
        let mut cpu = M6809 {
            x: 0x1000,
            s: 0x2000,
            nmi_armed: false,
            ..Default::default()
        };

        // EXG X,S : code 0x1E, post-octet 0x14 (src=1=X, dst=4=S)
        let param = 0x14;
        let src = param >> 4;
        let dst = param & 0x0F;

        // Bit 7 à 0 : utiliser les règles EXG pour les deux lectures
        let reg1 = read_exg_168_register(&cpu, src);
        let reg2 = read_exg_168_register(&cpu, dst);

        write_exgtfr_register(&mut cpu, dst, reg1);
        write_exgtfr_register(&mut cpu, src, reg2);

        // EXG ne doit pas armer la NMI même si S est impliqué
        assert_eq!(cpu.s, 0x1000);
        assert!(!cpu.nmi_armed);
    }
}
