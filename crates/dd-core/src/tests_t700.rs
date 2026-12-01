//! Tests T700 : Machine::new, reset, accesseurs, testutil.

use crate::{testutil, Machine};
use dd_common::{Dips, InputPorts};

#[test]
fn synthetic_game_resets_cpus_to_program_start() {
    // Programme minimal : LDA #1 (A9 01) puis NOP (4F) en boucle
    let prog = [0xA9u8, 0x01, 0x4F];
    let game = testutil::synthetic_game(&prog, &prog, &prog);

    let m = Machine::new(game);

    // Main CPU reset vector -> 0x8000 (where program is copied)
    assert_eq!(m.main.pc, 0x8000);
    // Sound CPU same layout
    assert_eq!(m.sound.pc, 0x8000);
    // Sub CPU: program at offset 0 in sub ROM, mapped to 0xC000 by bus
    assert_eq!(m.mcu.core.pc, 0xC000);
}

#[test]
fn reset_restores_state_but_keeps_dips() {
    let prog = [0xA9u8, 0x01, 0x4F];
    let game = testutil::synthetic_game(&prog, &prog, &prog);
    let mut m = Machine::new(game);

    // Modify state
    m.hw.ram[0] = 0xFF;
    m.main.pc = 0xBEEF;
    m.sound.pc = 0xCAFE;
    m.mcu.core.pc = 0xFACE;
    m.t_main = 1000;

    // Set custom dips
    let custom_dips = Dips {
        dsw0: 0x55,
        dsw1: 0xAA,
    };
    m.set_dips(custom_dips);

    // Reset
    m.reset();

    // State restored to power-on values
    assert_eq!(m.hw.ram[0], 0);
    assert_eq!(m.main.pc, 0x8000);
    assert_eq!(m.sound.pc, 0x8000);
    assert_eq!(m.mcu.core.pc, 0xC000);
    assert_eq!(m.t_main, 0);

    // Dips preserved
    let dips = m.dips();
    assert_eq!(dips.dsw0, 0x55);
    assert_eq!(dips.dsw1, 0xAA);
}

#[test]
fn framebuffer_is_256x240() {
    let prog = [0xA9u8, 0x01, 0x4F];
    let game = testutil::synthetic_game(&prog, &prog, &prog);
    let m = Machine::new(game);

    let fb = m.framebuffer();
    assert_eq!(fb.pixels.len(), 256 * 240);
}

#[test]
fn frame_count_starts_at_zero() {
    let prog = [0xA9u8, 0x01, 0x4F];
    let game = testutil::synthetic_game(&prog, &prog, &prog);
    let m = Machine::new(game);

    assert_eq!(m.frame_count(), 0);
}

#[test]
fn set_inputs_and_dips() {
    let prog = [0xA9u8, 0x01, 0x4F];
    let game = testutil::synthetic_game(&prog, &prog, &prog);
    let mut m = Machine::new(game);

    let inputs = InputPorts {
        p1: 0x12,
        p2: 0x34,
        extra: 0,
    };
    m.set_inputs(inputs);
    assert_eq!(m.hw.inputs.p1, 0x12);
    assert_eq!(m.hw.inputs.p2, 0x34);

    let dips = Dips {
        dsw0: 0xAB,
        dsw1: 0xCD,
    };
    m.set_dips(dips);
    assert_eq!(m.dips().dsw0, 0xAB);
    assert_eq!(m.dips().dsw1, 0xCD);
}

#[test]
fn take_audio_returns_empty_on_new_machine() {
    let prog = [0xA9u8, 0x01, 0x4F];
    let game = testutil::synthetic_game(&prog, &prog, &prog);
    let mut m = Machine::new(game);

    let mut out = Vec::new();
    let n = m.take_audio(&mut out);
    assert_eq!(n, 0);
    assert!(out.is_empty());
}
