//! Interruptions : NMI, FIRQ, IRQ, SWI/SWI2/SWI3, RTI, CWAI, SYNC.
//! spec: docs/spec/10-m6809.md lignes 91-111.

use crate::regs::{Wait, CC_E, CC_F, CC_I};
use crate::stack::{
    pull_regs, push_regs, MASK_A, MASK_B, MASK_CC, MASK_DP, MASK_PC, MASK_US, MASK_X, MASK_Y,
};
use crate::M6809;

/// Vecteurs d'interruption (définis dans regs.rs).
use crate::regs::{VEC_FIRQ, VEC_IRQ, VEC_NMI, VEC_SWI, VEC_SWI2, VEC_SWI3};

/// Applique un changement de niveau sur une ligne d'interruption.
/// Pour NMI : détection du front montant (false -> true) quand nmi_armed est vrai.
pub fn set_line<B: crate::Bus>(c: &mut M6809, _bus: &mut B, line: crate::Line, level: bool) {
    match line {
        crate::Line::Nmi => {
            // Front montant : nmi_line était false et devient true
            if !c.nmi_line && level && c.nmi_armed {
                c.nmi_pending = true;
            }
            c.nmi_line = level;
        }
        crate::Line::Firq => {
            c.firq_line = level;
        }
        crate::Line::Irq => {
            c.irq_line = level;
        }
    }
}

/// Vérifie les interruptions en attente au début de step().
/// Rend Some(cycles) si une interruption est servie (pas d'instruction exécutée).
/// Gère aussi les états Sync et Cwai.
pub fn service<B: crate::Bus>(c: &mut M6809, bus: &mut B) -> Option<u32> {
    // État Sync : attendre qu'une ligne soit active (même masquée)
    if c.wait == Wait::Sync {
        if c.nmi_pending || c.firq_line || c.irq_line {
            c.wait = Wait::None;
            // Si l'interruption est autorisée, elle sera servie par la suite de service()
            // Sinon, on continue à l'instruction suivante (retour None)
        } else {
            return Some(1); // Pas d'interruption : 1 cycle d'attente
        }
    }

    // État Cwai : attendre une interruption autorisée
    if c.wait == Wait::Cwai {
        // Vérifier si une interruption autorisée est présente
        let nmi_ok = c.nmi_pending;
        let firq_ok = c.firq_line && (c.cc & CC_F) == 0;
        let irq_ok = c.irq_line && (c.cc & CC_I) == 0;

        if nmi_ok || firq_ok || irq_ok {
            // Interruption autorisée : sortir de l'attente et la servir
            c.wait = Wait::None;
            // Continuer vers le traitement ci-dessous
        } else {
            return Some(1); // Pas d'interruption autorisée : 1 cycle d'attente
        }
    }

    // Priorité : NMI > FIRQ > IRQ
    if c.nmi_pending {
        c.nmi_pending = false;
        do_nmi(c, bus);
        return Some(19);
    }

    if c.firq_line && (c.cc & CC_F) == 0 {
        do_firq(c, bus);
        return Some(10);
    }

    if c.irq_line && (c.cc & CC_I) == 0 {
        do_irq(c, bus);
        return Some(19);
    }

    None
}

/// Servir une interruption NMI : empiler E=1 puis tous les registres, vecteur VEC_NMI.
fn do_nmi<B: crate::Bus>(c: &mut M6809, bus: &mut B) {
    c.cc |= CC_E; // Positionner E AVANT d'empiler CC
    push_regs(c, bus, 0xFF, false); // Empiler tout sur S
    c.cc |= CC_I | CC_F; // Masquer IRQ et FIRQ
    let vec = read_vector(bus, VEC_NMI);
    c.pc = vec;
}

/// Servir une interruption FIRQ : empiler E=0 puis PC+CC, vecteur VEC_FIRQ.
fn do_firq<B: crate::Bus>(c: &mut M6809, bus: &mut B) {
    c.cc &= !CC_E; // E = 0 pour FIRQ (pas d'empilement complet)
    push_regs(c, bus, MASK_PC | MASK_CC, false); // Empiler PC et CC seulement
    c.cc |= CC_I | CC_F; // Masquer IRQ et FIRQ
    let vec = read_vector(bus, VEC_FIRQ);
    c.pc = vec;
}

/// Servir une interruption IRQ : empiler E=1 puis tous les registres, vecteur VEC_IRQ.
fn do_irq<B: crate::Bus>(c: &mut M6809, bus: &mut B) {
    c.cc |= CC_E; // Positionner E AVANT d'empiler CC
    push_regs(c, bus, 0xFF, false); // Empiler tout sur S
    c.cc |= CC_I; // Masquer IRQ (F inchangé)
    let vec = read_vector(bus, VEC_IRQ);
    c.pc = vec;
}

/// Lire un vecteur d'interruption depuis la mémoire.
fn read_vector<B: crate::Bus>(bus: &mut B, addr: u16) -> u16 {
    let hi = bus.read(addr);
    let lo = bus.read(addr + 1);
    ((hi as u16) << 8) | (lo as u16)
}

/// Gérer les opcodes d'interruption : SWI, SWI2, SWI3, RTI, CWAI, SYNC.
pub fn try_op<B: crate::Bus>(c: &mut M6809, bus: &mut B, page: u8, op: u8) -> Option<u32> {
    match (page, op) {
        // SWI 0x3F : E=1, empiler tout, I=F=1, vecteur VEC_SWI (base=19, pas d'extra)
        (0, 0x3f) => {
            c.cc |= CC_E;
            push_regs(c, bus, 0xFF, false);
            c.cc |= CC_I | CC_F;
            let vec = read_vector(bus, VEC_SWI);
            c.pc = vec;
            Some(0)
        }
        // SWI2 0x103F : E=1, empiler tout, I et F inchangés, vecteur VEC_SWI2 (base=20)
        (1, 0x3f) => {
            c.cc |= CC_E;
            push_regs(c, bus, 0xFF, false);
            // I et F inchangés pour SWI2
            let vec = read_vector(bus, VEC_SWI2);
            c.pc = vec;
            Some(0)
        }
        // SWI3 0x113F : E=1, empiler tout, I et F inchangés, vecteur VEC_SWI3 (base=20)
        (2, 0x3f) => {
            c.cc |= CC_E;
            push_regs(c, bus, 0xFF, false);
            // I et F inchangés pour SWI3
            let vec = read_vector(bus, VEC_SWI3);
            c.pc = vec;
            Some(0)
        }
        // RTI 0x3B : dépiler CC ; si E bit set : dépiler A B DP X Y U PC (15 cycles), sinon juste PC (6 cycles)
        (0, 0x3b) => {
            pull_regs(c, bus, MASK_CC, false); // Dépiler CC d'abord
            if c.cc & CC_E != 0 {
                // E bit set : dépiler tout le reste (15 cycles total, base=6, ajouter 9)
                pull_regs(
                    c,
                    bus,
                    MASK_A | MASK_B | MASK_DP | MASK_X | MASK_Y | MASK_US | MASK_PC,
                    false,
                );
                Some(9)
            } else {
                // E bit not set : juste PC (6 cycles total, base=6)
                pull_regs(c, bus, MASK_PC, false);
                Some(0)
            }
        }
        // CWAI imm 0x3C : cc &= imm, E=1, empiler tout, wait=Cwai, 20 cycles (base=20)
        (0, 0x3c) => {
            let mask = crate::exec::fetch8(c, bus);
            c.cc &= mask;
            c.cc |= CC_E;
            push_regs(c, bus, 0xFF, false);
            c.wait = Wait::Cwai;
            Some(0)
        }
        // SYNC 0x13 : wait=Sync, 4 cycles (base=4)
        (0, 0x13) => {
            c.wait = Wait::Sync;
            Some(0)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::Bus;
    use crate::testutil::Ram;

    fn make_cpu() -> M6809 {
        M6809 {
            pc: 0x1000,
            s: 0x2000,
            u: 0x3000,
            x: 0x4000,
            y: 0x5000,
            dp: 0x60,
            b: 0x70,
            a: 0x80,
            cc: 0x90,
            nmi_armed: true,
            ..Default::default()
        }
    }

    fn setup_vectors(bus: &mut Ram) {
        // Set up distinct vectors at FFF2..FFFD
        bus.write(VEC_SWI3, 0xA1);
        bus.write(VEC_SWI3 + 1, 0xB1);
        bus.write(VEC_SWI2, 0xA2);
        bus.write(VEC_SWI2 + 1, 0xB2);
        bus.write(VEC_FIRQ, 0xA3);
        bus.write(VEC_FIRQ + 1, 0xB3);
        bus.write(VEC_IRQ, 0xA4);
        bus.write(VEC_IRQ + 1, 0xB4);
        bus.write(VEC_SWI, 0xA5);
        bus.write(VEC_SWI + 1, 0xB5);
        bus.write(VEC_NMI, 0xA6);
        bus.write(VEC_NMI + 1, 0xB6);
    }

    #[test]
    fn irq_with_i_clear() {
        let mut cpu = make_cpu();
        cpu.cc &= !CC_I; // I=0, IRQ enabled
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Irq, true);
        let cycles = service(&mut cpu, &mut bus).unwrap();
        assert_eq!(cycles, 19);
        assert_eq!(cpu.s, 0x1FF4); // Pushed all registers (12 bytes)
        assert_eq!(cpu.pc, 0xA4B4); // IRQ vector
        assert_eq!(cpu.cc & CC_I, CC_I); // I set after interrupt
    }

    #[test]
    fn irq_masked_by_i_bit() {
        let mut cpu = make_cpu();
        cpu.cc |= CC_I; // IRQ masked
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Irq, true);
        assert!(service(&mut cpu, &mut bus).is_none()); // Masked, no service
    }

    #[test]
    fn firq_with_f_clear() {
        let mut cpu = make_cpu();
        cpu.cc &= !CC_F; // F=0, FIRQ enabled
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Firq, true);
        let cycles = service(&mut cpu, &mut bus).unwrap();
        assert_eq!(cycles, 10);
        assert_eq!(cpu.s, 0x1FFD); // Pushed PC+CC only (3 bytes)
        assert_eq!(cpu.pc, 0xA3B3); // FIRQ vector
        assert_eq!(cpu.cc & CC_I, CC_I); // I set after interrupt
        assert_eq!(cpu.cc & CC_F, CC_F); // F set after interrupt
    }

    #[test]
    fn firq_masked_by_f_bit() {
        let mut cpu = make_cpu();
        cpu.cc |= CC_F; // FIRQ masked
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Firq, true);
        assert!(service(&mut cpu, &mut bus).is_none()); // Masked, no service
    }

    #[test]
    fn nmi_edge_detection() {
        let mut cpu = make_cpu();
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        // NMI line goes high while armed -> pending set via set_line
        set_line(&mut cpu, &mut bus, crate::Line::Nmi, true);
        assert!(cpu.nmi_pending);

        // Service the NMI
        let cycles = service(&mut cpu, &mut bus).unwrap();
        assert_eq!(cycles, 19);
        assert_eq!(cpu.pc, 0xA6B6); // NMI vector
    }

    #[test]
    fn nmi_not_armed_ignores_edge() {
        let mut cpu = make_cpu();
        cpu.nmi_armed = false;
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Nmi, true);
        assert!(!cpu.nmi_pending); // Not armed, so no pending
    }

    #[test]
    fn nmi_edge_lost_if_not_armed() {
        let mut cpu = make_cpu();
        cpu.nmi_armed = false;
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        // Edge happens while not armed
        set_line(&mut cpu, &mut bus, crate::Line::Nmi, true);
        assert!(!cpu.nmi_pending);

        // Now arm it - edge is lost
        cpu.nmi_armed = true;
        assert!(!cpu.nmi_pending);
    }

    #[test]
    fn nmi_line_held_high_only_triggers_once() {
        let mut cpu = make_cpu();
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Nmi, true);
        service(&mut cpu, &mut bus).unwrap(); // First NMI serviced

        // Line still high - no new pending (edge-triggered)
        assert!(!cpu.nmi_pending);
    }

    #[test]
    fn priority_nmi_over_firq_over_irq() {
        let mut cpu = make_cpu();
        cpu.cc &= !(CC_I | CC_F); // Both IRQ and FIRQ enabled
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        // Set up all three interrupt lines
        set_line(&mut cpu, &mut bus, crate::Line::Nmi, true);
        set_line(&mut cpu, &mut bus, crate::Line::Firq, true);
        set_line(&mut cpu, &mut bus, crate::Line::Irq, true);

        // NMI should be serviced first (highest priority)
        let cycles = service(&mut cpu, &mut bus).unwrap();
        assert_eq!(cycles, 19);
        assert_eq!(cpu.pc, 0xA6B6); // NMI vector
    }

    #[test]
    fn priority_firq_over_irq() {
        let mut cpu = make_cpu();
        cpu.cc &= !(CC_I | CC_F); // Both IRQ and FIRQ enabled
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        set_line(&mut cpu, &mut bus, crate::Line::Firq, true);
        set_line(&mut cpu, &mut bus, crate::Line::Irq, true);

        // FIRQ should be serviced first
        let cycles = service(&mut cpu, &mut bus).unwrap();
        assert_eq!(cycles, 10);
        assert_eq!(cpu.pc, 0xA3B3); // FIRQ vector
    }

    #[test]
    fn rti_after_firq() {
        let mut cpu = make_cpu();
        cpu.cc &= !CC_F;
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        // Trigger FIRQ
        set_line(&mut cpu, &mut bus, crate::Line::Firq, true);
        service(&mut cpu, &mut bus).unwrap();

        // Now execute RTI (0x3B) - should restore PC only (E=0 for FIRQ)
        let rti_cycles = try_op(&mut cpu, &mut bus, 0, 0x3b).unwrap();
        assert_eq!(rti_cycles, 0); // Base cycles already counted
    }

    #[test]
    fn swi_sets_i_and_f() {
        let mut cpu = make_cpu();
        cpu.cc &= !(CC_I | CC_F); // Start with I=F=0
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        try_op(&mut cpu, &mut bus, 0, 0x3f).unwrap();
        assert_eq!(cpu.pc, 0xA5B5); // SWI vector
        assert_eq!(cpu.cc & CC_I, CC_I); // I set
        assert_eq!(cpu.cc & CC_F, CC_F); // F set
    }

    #[test]
    fn swi2_does_not_change_i_or_f() {
        let mut cpu = make_cpu();
        cpu.cc &= !(CC_I | CC_F); // Start with I=F=0
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        try_op(&mut cpu, &mut bus, 1, 0x3f).unwrap();
        assert_eq!(cpu.pc, 0xA2B2); // SWI2 vector
        assert_eq!(cpu.cc & CC_I, 0); // I unchanged
        assert_eq!(cpu.cc & CC_F, 0); // F unchanged
    }

    #[test]
    fn cwai_enters_wait_state() {
        let mut cpu = make_cpu();
        let mut bus = Ram::default();
        setup_vectors(&mut bus);

        // CWAI 0xEF (allows IRQ)
        try_op(&mut cpu, &mut bus, 0, 0x3c).unwrap();
        assert_eq!(cpu.wait, Wait::Cwai);
    }

    #[test]
    fn sync_enters_wait_state() {
        let mut cpu = make_cpu();
        let mut bus = Ram::default();

        try_op(&mut cpu, &mut bus, 0, 0x13).unwrap();
        assert_eq!(cpu.wait, Wait::Sync);
    }
}
