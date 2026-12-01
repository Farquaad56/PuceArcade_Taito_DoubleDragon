//! `DdBoard` : la machine Double Dragon derrière le connecteur JAMMA. spec: tasks/T801.md

use dd_cart::game::Game;
use dd_common::Dips;
use dd_core::Machine;
use puce_jamma::board::{BoardInfo, JammaBoard};
use puce_jamma::inputs::JammaInputs;
use puce_jamma::video::VideoOut;

use crate::info::board_info;
use crate::inputs::map_inputs;

pub struct DdBoard {
    pub machine: Machine,
    info: BoardInfo,
}

impl DdBoard {
    pub fn new(game: Game) -> DdBoard {
        let info = board_info(game.set, Dips::default());
        DdBoard {
            machine: Machine::new(game),
            info,
        }
    }
}

impl JammaBoard for DdBoard {
    fn info(&self) -> &BoardInfo {
        &self.info
    }

    /// Reset de la machine ; les DIP en cours sont conservés.
    fn reset(&mut self) {
        self.machine.reset();
    }

    fn run_frame(&mut self) {
        self.machine.run_frame();
    }

    fn frame_count(&self) -> u64 {
        self.machine.frame_count()
    }

    fn video(&self) -> VideoOut<'_> {
        VideoOut {
            info: self.info.video,
            pixels: &self.machine.framebuffer().pixels,
        }
    }

    fn take_audio(&mut self, out: &mut Vec<f32>) {
        self.machine.take_audio(out);
    }

    fn set_inputs(&mut self, inputs: &JammaInputs) {
        self.machine.set_inputs(map_inputs(inputs));
    }

    fn dips(&self) -> Vec<u8> {
        let d = self.machine.dips();
        vec![d.dsw0, d.dsw1]
    }

    /// Une tranche trop courte ne modifie que les banques fournies.
    fn set_dips(&mut self, banks: &[u8]) {
        let mut d = self.machine.dips();
        if let Some(&v) = banks.first() {
            d.dsw0 = v;
        }
        if let Some(&v) = banks.get(1) {
            d.dsw1 = v;
        }
        self.machine.set_dips(d);
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.machine.save_state()
    }

    fn load_state(&mut self, data: &[u8]) -> Result<(), String> {
        self.machine.load_state(data)
    }

    fn debug(&mut self) -> Option<&mut dyn puce_jamma::debug::BoardDebug> {
        Some(self)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dd_core::testutil::synthetic_game;

    pub(crate) fn synthetic_board() -> DdBoard {
        DdBoard::new(synthetic_game(&[0x20, 0xFE], &[0x20, 0xFE], &[0x20, 0xFE]))
    }

    #[test]
    fn une_trame_image_puis_audio() {
        let mut b = synthetic_board();
        b.run_frame();
        assert_eq!(b.frame_count(), 1);
        assert_eq!(b.video().pixels.len(), 256 * 240);
        b.run_frame();
        let mut a = vec![0.5];
        b.take_audio(&mut a);
        assert!(a.len() > 1000, "ajoute à la fin : {}", a.len());
        assert_eq!(a[0], 0.5);
    }

    #[test]
    fn les_entrees_atteignent_le_bus() {
        let mut b = synthetic_board();
        let mut j = JammaInputs::default();
        j.players[0].right = true;
        b.set_inputs(&j);
        assert_eq!(b.machine.inputs().p1, 0xFE);
    }

    #[test]
    fn dip_relus_et_conserves_apres_reset() {
        let mut b = synthetic_board();
        assert_eq!(b.dips(), vec![0xFF, 0xFF]);
        b.set_dips(&[0x7F, 0xFB]);
        assert_eq!(b.dips(), vec![0x7F, 0xFB]);
        b.set_dips(&[0x11]);
        assert_eq!(
            b.dips(),
            vec![0x11, 0xFB],
            "tranche courte : seule la banque 0"
        );
        b.set_dips(&[0x7F, 0xFB]);
        b.reset();
        assert_eq!(b.dips(), vec![0x7F, 0xFB]);
    }

    #[test]
    fn etats_par_la_carte() {
        let mut b = synthetic_board();
        b.run_frame();
        let s = b.save_state();
        assert!(!s.is_empty());
        b.run_frame();
        assert!(b.load_state(&s).is_ok());
        assert_eq!(b.frame_count(), 1);
        assert!(b.load_state(&[1, 2, 3]).is_err());
    }
}
