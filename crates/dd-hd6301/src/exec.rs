//! Cœur d'exécution : reset, step, lecture opcode/operandes, pile.

use crate::bus::Bus;
use crate::regs::{Core, Wait, VEC_RESET};
use crate::tables;

/// Lit un octet au PC et incrémente le PC.
pub fn fetch8<B: Bus>(c: &mut Core, bus: &mut B) -> u8 {
    let v = bus.read(c.pc);
    c.pc = c.pc.wrapping_add(1);
    v
}

/// Lit un mot 16 bits au PC (gros-boutiste) et incrémente le PC de 2.
pub fn fetch16<B: Bus>(c: &mut Core, bus: &mut B) -> u16 {
    let hi = fetch8(c, bus);
    let lo = fetch8(c, bus);
    ((hi as u16) << 8) | (lo as u16)
}

/// Lit un mot 16 bits à l'adresse donnée (gros-boutiste).
pub fn read16<B: Bus>(bus: &mut B, addr: u16) -> u16 {
    let hi = bus.read(addr);
    let lo = bus.read(addr.wrapping_add(1));
    ((hi as u16) << 8) | (lo as u16)
}

/// Écrit un mot 16 bits à l'adresse donnée (gros-boutiste).
pub fn write16<B: Bus>(bus: &mut B, addr: u16, val: u16) {
    bus.write(addr, (val >> 8) as u8);
    bus.write(addr.wrapping_add(1), val as u8);
}

/// Empile un octet : écrit à S puis décrémente S.
pub fn push8<B: Bus>(c: &mut Core, bus: &mut B, v: u8) {
    bus.write(c.s, v);
    c.s = c.s.wrapping_sub(1);
}

/// Empile un mot 16 bits : octet bas d'abord (à l'adresse la plus haute).
pub fn push16<B: Bus>(c: &mut Core, bus: &mut B, v: u16) {
    push8(c, bus, v as u8);
    push8(c, bus, (v >> 8) as u8);
}

/// Dépile un octet : incrémente S puis lit.
pub fn pull8<B: Bus>(c: &mut Core, bus: &mut B) -> u8 {
    c.s = c.s.wrapping_add(1);
    bus.read(c.s)
}

/// Dépile un mot 16 bits : octet haut d'abord (à l'adresse la plus basse).
pub fn pull16<B: Bus>(c: &mut Core, bus: &mut B) -> u16 {
    let hi = pull8(c, bus);
    let lo = pull8(c, bus);
    ((hi as u16) << 8) | (lo as u16)
}

/// Reset : charge le PC depuis VEC_RESET, initialise CC.
pub fn reset<B: Bus>(c: &mut Core, bus: &mut B) {
    c.cc = 0xC0 | crate::regs::CC_I; // bits 7 et 6 à 1 (H et I), I=1 au reset
    c.wait = crate::regs::Wait::None;
    c.nmi_pending = false;
    c.nmi_line = false;
    c.irq_inhibit = false;
    c.trapped = None;
    c.pc = read16(bus, VEC_RESET);
}

/// Exécute une instruction et retourne le nombre de cycles.
pub fn step<B: Bus>(c: &mut Core, bus: &mut B) -> u32 {
    // Check for pending interrupts at start of each step (T303)
    if c.irq_inhibit {
        c.irq_inhibit = false;
    } else if let Some(cycles) = crate::interrupt::service(c, bus) {
        return cycles;
    }

    // En attente (WAI ou SLP) sans réveil : 1 cycle
    if c.wait != Wait::None {
        return 1;
    }

    let pc_at_opcode = c.pc;
    let op = fetch8(c, bus);

    // Look up cycle count from tables
    let base_cycles = tables::CYCLES[op as usize];

    // Try to execute the instruction through module dispatchers
    if crate::ops_alu::try_op(c, bus, op) {
        return base_cycles as u32;
    }
    if crate::ops_load::try_op(c, bus, op) {
        return base_cycles as u32;
    }
    if crate::ops_bit::try_op(c, bus, op) {
        return base_cycles as u32;
    }
    if crate::ops_inherent::try_op(c, bus, op) {
        return base_cycles as u32;
    }
    if crate::ops_unary::try_op(c, bus, op) {
        return base_cycles as u32;
    }
    if crate::flow::try_op(c, bus, op) {
        return base_cycles as u32;
    }

    // Code non défini : durée de la table puis entrée TRAP (comme MAME)
    u32::from(base_cycles) + crate::interrupt::trap(c, bus, pc_at_opcode)
}

impl Core {
    /// Reset du cœur.
    pub fn reset<B: Bus>(&mut self, bus: &mut B) {
        reset(self, bus);
    }

    /// Exécute une instruction, une entrée d'interruption ou un cycle d'attente ; rend sa durée.
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> u32 {
        step(self, bus)
    }
}
