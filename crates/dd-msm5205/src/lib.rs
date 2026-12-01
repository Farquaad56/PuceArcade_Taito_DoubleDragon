//! OKI MSM5205 (ADPCM 4 bits). spec: docs/spec/03-audio.md §MSM5205
//! Types GELÉS ; les méthodes sont à écrire (carte T401).
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Msm5205 {
    /// Quartet en attente (4 bits).
    pub data: u8,
    /// Broche RESET.
    pub reset: bool,
    /// Signal 12 bits signé, -2048..=2047.
    pub signal: i16,
    /// Index de pas, 0..=48.
    pub step: u8,
}

/// Valeur du pas pour un index donné : floor(16 * (11/10)^step).
fn stepval(step: u8) -> i32 {
    (16.0 * 1.1f64.powi(step as i32)).floor() as i32
}

/// Différence ADPCM pour un quartet donné à l'index de pas courant.
pub fn diff(step: u8, nibble: u8) -> i32 {
    let sv = stepval(step);
    let b2 = ((nibble >> 2) & 1) as i32;
    let b1 = ((nibble >> 1) & 1) as i32;
    let b0 = (nibble & 1) as i32;
    let sign = if nibble & 8 != 0 { -1 } else { 1 };
    sign * (sv * b2 + sv / 2 * b1 + sv / 4 * b0 + sv / 8)
}

impl Msm5205 {
    /// Horloge : décode le quartet en attente et met à jour signal/step.
    pub fn clock(&mut self) {
        if self.reset {
            self.signal = 0;
            self.step = 0;
        } else {
            let d = diff(self.step, self.data);
            self.signal = (self.signal as i32 + d).clamp(-2048, 2047) as i16;
            let shift = [-1i8, -1, -1, -1, 2, 4, 6, 8][(self.data & 7) as usize];
            self.step = (self.step as i32 + shift as i32).clamp(0, 48) as u8;
        }
    }

    /// Sortie convertisseur 10 bits : signal tronqué aux 2 bits de poids faible.
    pub fn output(&self) -> i16 {
        self.signal & !3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepval_values() {
        let expected = [16, 17, 19, 21, 23, 25, 28, 31];
        for (i, &e) in expected.iter().enumerate() {
            assert_eq!(stepval(i as u8), e);
        }
        assert_eq!(stepval(6), 28);
        assert_eq!(stepval(12), 50);
        assert_eq!(stepval(48), 1552);
    }

    #[test]
    fn diff_values() {
        assert_eq!(diff(0, 0), 2);
        assert_eq!(diff(0, 4), 18);
        assert_eq!(diff(0, 7), 30);
        assert_eq!(diff(0, 0xF), -30);
    }

    #[test]
    fn clock_positive_quartets() {
        let mut m = Msm5205::default();
        for _ in 0..3 {
            m.data = 7;
            m.clock();
        }
        assert_eq!(m.signal, 229);
        assert_eq!(m.step, 24);
        assert_eq!(m.output(), 228);

        let mut m2 = Msm5205 {
            data: 7,
            ..Default::default()
        };
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (30, 8, 28));
        m2.data = 7;
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (93, 16, 92));
    }

    #[test]
    fn clock_negative_quartets() {
        let mut m = Msm5205::default();
        for _ in 0..3 {
            m.data = 15;
            m.clock();
        }
        assert_eq!(m.signal, -229);
        assert_eq!(m.step, 24);
        assert_eq!(m.output(), -232);

        let mut m2 = Msm5205 {
            data: 15,
            ..Default::default()
        };
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (-30, 8, -32));
        m2.data = 15;
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (-93, 16, -96));
    }

    #[test]
    fn clock_clamp_to_max() {
        let mut m = Msm5205::default();
        for _ in 0..12 {
            m.data = 7;
            m.clock();
        }
        assert_eq!(m.signal, 2047);
        assert_eq!(m.step, 48);
        assert_eq!(m.output(), 2044);
    }

    #[test]
    fn clock_step_down() {
        let mut m = Msm5205::default();
        for &q in &[7u8, 7, 0, 8] {
            m.data = q;
            m.clock();
        }
        assert_eq!(m.signal, 94);
        assert_eq!(m.step, 14);
        assert_eq!(m.output(), 92);

        let mut m2 = Msm5205 {
            data: 7,
            ..Default::default()
        };
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (30, 8, 28));
        m2.data = 7;
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (93, 16, 92));
        m2.data = 0;
        m2.clock();
        assert_eq!((m2.signal, m2.step, m2.output()), (102, 15, 100));
    }

    #[test]
    fn clock_reset() {
        let mut m = Msm5205 {
            data: 7,
            ..Default::default()
        };
        m.clock();
        assert_ne!(m.signal, 0);
        m.reset = true;
        m.clock();
        assert_eq!(m.signal, 0);
        assert_eq!(m.step, 0);
    }
}
