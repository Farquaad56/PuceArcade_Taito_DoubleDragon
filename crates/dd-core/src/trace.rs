//! Journal des 256 dernières instructions (cpu, pc). Non sauvegardé, désactivé par défaut.

use std::collections::VecDeque;
use std::fmt::Write;

use crate::machine::Machine;

pub(crate) const RING: usize = 256;

#[derive(Default)]
pub(crate) struct Trace {
    pub(crate) on: bool,
    pub(crate) ring: VecDeque<(u8, u16)>,
}

impl Trace {
    #[inline]
    pub(crate) fn record(&mut self, cpu: u8, pc: u16) {
        if self.on {
            if self.ring.len() == RING {
                self.ring.pop_front();
            }
            self.ring.push_back((cpu, pc));
        }
    }
}

impl Machine {
    /// Active ou désactive le journal (le désactiver le vide).
    pub fn set_trace(&mut self, on: bool) {
        self.trace.on = on;
        if !on {
            self.trace.ring.clear();
        }
    }

    /// Les dernières instructions, la plus ancienne d'abord : `main 8000`, `mcu C000`, `snd 8000`.
    pub fn trace_dump(&self) -> String {
        let mut s = String::new();
        for &(cpu, pc) in &self.trace.ring {
            let name = match cpu {
                0 => "main",
                1 => "mcu",
                _ => "snd",
            };
            let _ = writeln!(s, "{name} {pc:04X}");
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use crate::testutil::synthetic_game;
    use crate::Machine;

    #[test]
    fn anneau_garde_les_256_dernieres_entrees_dans_l_ordre() {
        let mut m = Machine::new(synthetic_game(
            &[0x12, 0x20, 0xFD],
            &[0x20, 0xFE],
            &[0x20, 0xFE],
        ));
        assert_eq!(m.trace_dump(), "");
        m.set_trace(true);
        m.run_frame();
        let d = m.trace_dump();
        let lines: Vec<&str> = d.lines().collect();
        assert_eq!(lines.len(), 256);
        // Le CPU principal alterne NOP (8000) et BRA (8001) : les entrées consécutives suivent ce motif.
        let mains: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|l| l.starts_with("main"))
            .collect();
        assert!(mains.len() > 10);
        for w in mains.windows(2) {
            assert_ne!(w[0], w[1]);
        }
        m.set_trace(false);
        assert_eq!(m.trace_dump(), "");
    }
}
