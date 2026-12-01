//! Tests T702 : événements de ligne, interruptions vidéo, run_frame.
//! spec: docs/spec/00-clock-timing.md §Événements de ligne et Trame

use crate::{machine::Machine, testutil::synthetic_game};
use dd_common::clock;

const LOOP: &[u8] = &[0x20, 0xFE];
const FRAME_TICKS: u64 = 272 * 768;

fn in_window(t: u64, start: u64) -> bool {
    t >= start && t < start + 100
}

#[test]
fn premier_run_frame_leve_vblank_nmi_firq() {
    let mut m = Machine::new(synthetic_game(LOOP, LOOP, LOOP));
    m.run_frame();
    assert_eq!(m.frame_count(), 1);
    assert!(m.hw.vblank && m.hw.main_nmi && m.hw.main_firq);
    assert!(
        in_window(m.t_main, 240 * clock::LINE),
        "t_main={}",
        m.t_main
    );
}

#[test]
fn deuxieme_run_frame_avance_d_une_trame() {
    let mut m = Machine::new(synthetic_game(LOOP, LOOP, LOOP));
    m.run_frame();
    m.run_frame();
    assert_eq!(m.frame_count(), 2);
    assert!(
        in_window(m.t_main, 240 * clock::LINE + FRAME_TICKS),
        "t_main={}",
        m.t_main
    );
}

#[test]
fn fond_pen_zero_rendu_avec_la_couleur_zero() {
    let mut m = Machine::new(synthetic_game(LOOP, LOOP, LOOP));
    m.hw.palette[256] = 0x0F;
    m.run_frame();
    let fb = m.framebuffer();
    assert_eq!(fb.pixels.len(), 256 * 240);
    assert!(fb.pixels.iter().all(|&p| p == 0x00FF_0000));
}

/// LDS #$0F00 ; ANDCC #$BF (FIRQ autorisée) ; BRA *. Gestionnaire en 0x9000 :
/// INC $0010 ; STA $380C (acquittement) ; RTI.
fn firq_counter() -> Machine {
    let main = [0x10, 0xCE, 0x0F, 0x00, 0x1C, 0xBF, 0x20, 0xFE];
    let handler = [0x7C, 0x00, 0x10, 0xB7, 0x38, 0x0C, 0x3B];
    let mut game = synthetic_game(&main, LOOP, LOOP);
    game.maincpu[0x9000..0x9000 + handler.len()].copy_from_slice(&handler);
    game.maincpu[0xFFF6] = 0x90;
    game.maincpu[0xFFF7] = 0x00;
    Machine::new(game)
}

#[test]
fn firq_comptee_par_le_gestionnaire() {
    let mut m = firq_counter();
    m.run_frame();
    assert_eq!(m.hw.ram[0x10], 14);
    m.run_frame();
    assert_eq!(m.hw.ram[0x10], 30);
}
