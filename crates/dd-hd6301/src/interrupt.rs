//! Gestion des interruptions : NMI, IRQ1, interruptions internes, SWI, RTI, TRAP.

use crate::bus::Bus;
use crate::exec::{pull16, pull8, push16, push8, read16};
use crate::regs::{Core, Wait, CC_I, VEC_IRQ1, VEC_NMI, VEC_SWI, VEC_TRAP};

impl Core {
    /// Ligne NMI : un front montant arme l'interruption.
    pub fn set_nmi(&mut self, asserted: bool) {
        if asserted && !self.nmi_line {
            self.nmi_pending = true;
        }
        self.nmi_line = asserted;
    }

    /// Ligne IRQ1 (niveau).
    pub fn set_irq(&mut self, asserted: bool) {
        self.irq_line = asserted;
    }
}

/// Service des interruptions au début d'un `step`.
/// Retourne Some(cycles) si une interruption a été servie. Une demande, même masquée, sort de SLP.
pub fn service<B: Bus>(c: &mut Core, bus: &mut B) -> Option<u32> {
    let vector = if c.nmi_pending {
        c.nmi_pending = false;
        VEC_NMI
    } else {
        let vector = if c.irq_line {
            Some(VEC_IRQ1)
        } else {
            bus.internal_irq()
        }?;
        if c.wait == Wait::Slp {
            c.wait = Wait::None;
        }
        if c.cc & CC_I != 0 {
            return None;
        }
        vector
    };
    Some(enter(c, bus, vector))
}

/// Entrée dans une interruption. Après WAI, l'état est déjà empilé.
fn enter<B: Bus>(c: &mut Core, bus: &mut B, vector: u16) -> u32 {
    let cycles = if c.wait == Wait::Wai {
        4
    } else {
        stack_all(c, bus);
        12
    };
    c.wait = Wait::None;
    c.cc |= CC_I;
    c.pc = read16(bus, vector);
    cycles
}

/// Empile PC, X, A, B, CC (dans cet ordre).
pub fn stack_all<B: Bus>(c: &mut Core, bus: &mut B) {
    push16(c, bus, c.pc);
    push16(c, bus, c.x);
    push8(c, bus, c.a);
    push8(c, bus, c.b);
    push8(c, bus, c.cc);
}

/// RTI : dépile CC, B, A, X, PC.
pub fn rti<B: Bus>(c: &mut Core, bus: &mut B) {
    c.cc = pull8(c, bus);
    c.b = pull8(c, bus);
    c.a = pull8(c, bus);
    c.x = pull16(c, bus);
    c.pc = pull16(c, bus);
}

/// SWI : empile tout et saute au vecteur SWI (durée donnée par la table).
pub fn swi<B: Bus>(c: &mut Core, bus: &mut B) {
    stack_all(c, bus);
    c.cc |= CC_I;
    c.pc = read16(bus, VEC_SWI);
}

/// TRAP : code non défini. PC reste sur l'opcode ; retourne la durée de l'entrée.
pub fn trap<B: Bus>(c: &mut Core, bus: &mut B, opcode_pc: u16) -> u32 {
    c.trapped = Some(opcode_pc);
    c.pc = opcode_pc;
    enter(c, bus, VEC_TRAP)
}
