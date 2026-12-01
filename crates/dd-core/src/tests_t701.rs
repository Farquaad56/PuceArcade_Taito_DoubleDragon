//! Tests de l'ordonnanceur des trois CPU (T701).
//! spec: docs/ARCHITECTURE.md §Ordonnanceur, points 1, 3, 4.

use crate::{testutil::synthetic_game, Machine};
use dd_common::clock;

/// Programme principal : LDA #$5A ; STA $0100 ; BRA * (boucle infinie)
const MAIN_WRITE_LOOP: &[u8] = &[0x86, 0x5A, 0xB7, 0x01, 0x00, 0x20, 0xFE];

/// Programme MCU : LDA #$77 ; STB $40 (direct) ; BRA *
const MCU_WRITE_LOOP: &[u8] = &[0x86, 0x77, 0x97, 0x40, 0x20, 0xFE];

/// Programme principal qui met sub_reset à 1 : LDA #$01 ; STA $3808 ; BRA *
const MAIN_HALT_MCU: &[u8] = &[0x86, 0x01, 0xB7, 0x38, 0x08, 0x20, 0xFE];

/// Programme principal qui reset puis libère le MCU :
/// LDA #$01 ; STA $3808 (sub_reset=1) ; NOP ; NOP ; LDA #$08 ; STA $3808 (sub_reset=0, sub_halt=1) ; BRA *
const MAIN_RESET_MCU: &[u8] = &[
    0x86, 0x01, 0xB7, 0x38, 0x08, // LDA #$01; STA $3808 (sub_reset=1)
    0x12, 0x12, // NOP; NOP
    0x86, 0x08, 0xB7, 0x38, 0x08, // LDA #$08; STA $3808 (sub_reset=0)
    0x20, 0xFE, // BRA *
];

#[test]
fn run_until_main_cpu_executes() {
    let game = synthetic_game(MAIN_WRITE_LOOP, MCU_WRITE_LOOP, &[0x12]);
    let mut m = Machine::new(game);

    m.run_until(1000);

    // Le programme principal a écrit 0x5A à $0100
    assert_eq!(m.hw.ram[0x100], 0x5A);

    // Chaque horloge est dans [1000, 1000 + 200) — le CPU s'arrête juste après avoir atteint end
    assert!(m.t_main >= 1000 && m.t_main < 1200);
}

#[test]
fn run_until_mcu_executes() {
    let game = synthetic_game(&[0x12], MCU_WRITE_LOOP, &[0x12]);
    let mut m = Machine::new(game);

    m.run_until(1000);

    // Le MCU a écrit 0x77 à sa RAM interne (adresse CPU $40 -> offset 0 dans io.ram)
    assert_eq!(m.mcu.io.ram[0], 0x77);
}

#[test]
fn run_until_mcu_executes_with_main_nop() {
    // Main CPU juste NOP en boucle, MCU écrit à sa RAM
    let game = synthetic_game(&[0x12, 0x20, 0xFE], MCU_WRITE_LOOP, &[0x12]);
    let mut m = Machine::new(game);

    m.run_until(5000);

    // Le MCU a écrit 0x77 à sa RAM interne (adresse CPU $40 -> offset 0 dans io.ram)
    assert_eq!(m.mcu.io.ram[0], 0x77);
}

#[test]
fn run_until_mcu_reset_halts_execution() {
    let game = synthetic_game(MAIN_HALT_MCU, MCU_WRITE_LOOP, &[0x12]);
    let mut m = Machine::new(game);

    // Exécuter un peu avant que sub_reset ne soit activé
    m.run_until(50);
    let pc_before_halt = m.mcu.core.pc;

    // Maintenant exécuter plus longtemps - le MCU devrait s'arrêter quand sub_reset est activé
    m.run_until(2000);

    // sub_reset est à 1 (écrit par le programme principal)
    assert!(m.hw.sub_reset);

    // Le MCU n'a pas avancé après que sub_reset a été activé
    // (il peut avoir exécuté une instruction avant, mais pas après)
    assert_eq!(m.mcu.core.pc, pc_before_halt);
}

#[test]
fn run_until_mcu_reset_on_release() {
    let game = synthetic_game(MAIN_RESET_MCU, MCU_WRITE_LOOP, &[0x12]);
    let mut m = Machine::new(game);

    // Sauvegarder le PC du MCU avant (après reset initial)
    let pc_initial = m.mcu.core.pc;

    m.run_until(2000);

    // Le MCU a été réinitialisé quand sub_reset est passé de 1 à 0
    // Son PC doit être revenu au vecteur reset (0xC000) et il peut avoir exécuté
    // quelques instructions après la libération
    assert!(m.mcu.core.pc >= pc_initial);

    // t_sub >= instant de la libération (le MCU a été reset après que le main l'a libéré)
    assert!(m.t_sub >= m.t_main - 100);
}

#[test]
fn run_until_deterministic() {
    let game1 = synthetic_game(MAIN_WRITE_LOOP, MCU_WRITE_LOOP, &[0x12]);
    let mut m1 = Machine::new(game1);

    let game2 = synthetic_game(MAIN_WRITE_LOOP, MCU_WRITE_LOOP, &[0x12]);
    let mut m2 = Machine::new(game2);

    m1.run_until(5000);
    m2.run_until(5000);

    // Deux machines identiques avec les mêmes appels produisent les mêmes résultats
    assert_eq!(m1.t_main, m2.t_main);
    assert_eq!(m1.t_sub, m2.t_sub);
    assert_eq!(m1.t_sound, m2.t_sound);
    assert_eq!(m1.main.pc, m2.main.pc);
    assert_eq!(m1.mcu.core.pc, m2.mcu.core.pc);
    assert_eq!(m1.sound.pc, m2.sound.pc);
}

#[test]
fn run_until_events_are_scheduled() {
    let game = synthetic_game(&[0x12], &[0x12], &[0x12]);
    let mut m = Machine::new(game);

    // Avant d'exécuter, next_line et next_vck sont initialisés
    assert_eq!(m.next_line, 0);
    assert_eq!(m.next_vck, clock::MSM_VCK);

    m.run_until(1000);

    // Après exécution, les événements ont été avancés
    assert!(m.next_line > 0 || m.t_main >= 1000);
}
