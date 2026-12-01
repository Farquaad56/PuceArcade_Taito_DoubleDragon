//! Son : mixage YM2151 + MSM5205, rattrapage temporel. spec: docs/spec/03-audio.md §Mixage

use dd_bus::adpcm::adpcm_vck;
use dd_common::clock;

use crate::machine::Machine;

/// Mixage mono d'un échantillon YM (gauche + droite) et des deux MSM5205.
/// Formule : s = 0.35 * (ym_g + ym_d) / 32768.0 + msm0/4096.0 + msm1/4096.0, clampé à [-1, 1].
pub fn mix(ym_l: i32, ym_r: i32, m0: i16, m1: i16) -> f32 {
    let s = 0.35 * (ym_l as f32 + ym_r as f32) / 32768.0 + m0 as f32 / 4096.0 + m1 as f32 / 4096.0;
    s.clamp(-1.0, 1.0)
}

impl Machine {
    /// Avance le YM jusqu'à l'instant `t`, mélange les échantillons produits avec les MSM5205
    /// et ajoute le résultat au tampon audio de la machine.
    pub(crate) fn sound_catch_up(&mut self, t: clock::Tick) {
        let ym_clocks = clock::ym_clocks_at(t);
        self.snd.ym.advance_to(ym_clocks);

        let samples = self.snd.ym.take_samples();
        for s in samples {
            // s[0] = gauche, s[1] = droite (i16)
            let m0 = self.snd.msm[0].output();
            let m1 = self.snd.msm[1].output();
            let mixed = mix(s[0], s[1], m0, m1);
            self.audio.push(mixed);
        }
    }

    /// Événement VCK des MSM5205 : piloter les puces ADPCM. spec: docs/spec/03-audio.md §Événement VCK
    pub(crate) fn vck_event(&mut self, t: clock::Tick) {
        // Rattraper le son avant de piloter l'ADPCM (spec 03 §Mixage)
        self.sound_catch_up(t);

        // Piloter les deux puces ADPCM
        adpcm_vck(&mut self.snd, [&self.game.adpcm[0], &self.game.adpcm[1]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::synthetic_game;

    const LOOP: &[u8] = &[0x20, 0xFE];

    #[test]
    fn mix_valeurs_exactes() {
        assert_eq!(mix(0, 0, 0, 0), 0.0);
        assert_eq!(mix(0, 0, 2044, 0), 2044.0 / 4096.0);
        assert_eq!(mix(32767, 32767, 2044, 2044), 1.0);
        assert_eq!(mix(0, 0, -2048, -2048), -1.0);
    }

    #[test]
    fn programmes_muets_donnent_des_echantillons_nuls() {
        let mut m = Machine::new(synthetic_game(LOOP, LOOP, LOOP));
        m.run_frame();
        let mut first = Vec::new();
        m.take_audio(&mut first);
        m.run_frame();
        let mut out = Vec::new();
        let n = m.take_audio(&mut out);
        assert!((970..=977).contains(&n), "n={n}");
        assert!(out.iter().all(|&s| s == 0.0));
    }

    /// Son : fin = 1 << 9, pos = 0, démarrage de la puce 0, puis boucle.
    const SOUND_PLAY: &[u8] = &[
        0x86, 0x01, 0xB7, 0x38, 0x02, 0x86, 0x00, 0xB7, 0x38, 0x04, 0xB7, 0x38, 0x00, 0x20, 0xFE,
    ];

    #[test]
    fn adpcm_audible() {
        let mut game = synthetic_game(LOOP, LOOP, SOUND_PLAY);
        game.adpcm[0].fill(0x77);
        let mut m = Machine::new(game);
        let mut all = Vec::new();
        for _ in 0..4 {
            m.run_frame();
            m.take_audio(&mut all);
        }
        assert!(
            all.iter().any(|&s| s > 0.1),
            "max={:?}",
            all.iter().cloned().fold(0.0, f32::max)
        );
    }

    #[test]
    fn irq_du_cpu_son() {
        // CPU son : ANDCC #$EF (I démasqué) ; boucle. Gestionnaire en 0x9000 : INC $0010 ; RTI.
        let mut game = synthetic_game(LOOP, LOOP, &[0x1C, 0xEF, 0x20, 0xFE]);
        game.soundcpu[0x9000..0x9004].copy_from_slice(&[0x7C, 0x00, 0x10, 0x3B]);
        game.soundcpu[0xFFF8] = 0x90;
        game.soundcpu[0xFFF9] = 0x00;
        let mut m = Machine::new(game);
        m.sound.s = 0x0F00;
        m.run_until(40 * 768);
        assert_eq!(m.snd.ram[0x10], 0, "pas d'IRQ sans demande");
        m.hw.sound_pending = true;
        m.run_until(80 * 768);
        assert!(m.snd.ram[0x10] > 0, "l'IRQ doit être prise");
    }
}
