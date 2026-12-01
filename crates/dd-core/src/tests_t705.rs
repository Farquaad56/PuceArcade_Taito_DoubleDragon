//! Corrections trouvées au démarrage sur ROM réelle (T705).

use crate::testutil::synthetic_game;
use crate::Machine;

/// Une NMI du MCU (écriture 380F du CPU principal) doit être servie : front montant de `sub_nmi`.
#[test]
fn nmi_du_mcu_est_servie_sur_front_montant() {
    let mut game = synthetic_game(&[0x20, 0xFE], &[0x20, 0xFE], &[0x20, 0xFE]);
    game.sub[0x10] = 0x20; // C010 : BRA * (gestionnaire NMI)
    game.sub[0x11] = 0xFE;
    game.sub[0x3FFC] = 0xC0; // vecteur NMI -> C010
    game.sub[0x3FFD] = 0x10;
    let mut m = Machine::new(game);
    m.set_trace(true);
    m.hw.sub_nmi = true;
    m.run_frame();
    assert!(m.trace_dump().lines().any(|l| l == "mcu C010"));
}
