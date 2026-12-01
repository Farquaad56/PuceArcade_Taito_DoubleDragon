//! Conversion JAMMA (actif haut) vers les ports de la carte (actifs bas). spec: docs/spec/06-inputs-dips.md

use dd_common::InputPorts;
use puce_jamma::inputs::{JammaInputs, PlayerControls};

/// Octet de joueur : droite, gauche, haut, bas, bouton 1, bouton 2 (bits 0 à 5), actifs bas.
fn player_bits(p: &PlayerControls) -> u8 {
    let pressed = [p.right, p.left, p.up, p.down, p.buttons[0], p.buttons[1]];
    pressed.iter().enumerate().fold(
        0xFF,
        |acc, (bit, &on)| if on { acc & !(1 << bit) } else { acc },
    )
}

fn clear(byte: u8, bit: u8, on: bool) -> u8 {
    if on {
        byte & !(1 << bit)
    } else {
        byte
    }
}

/// `JammaInputs` (vrai = appuyé) vers `InputPorts` (0 = appuyé).
pub fn map_inputs(j: &JammaInputs) -> InputPorts {
    let p1 = clear(player_bits(&j.players[0]), 6, j.players[0].start);
    let p1 = clear(p1, 7, j.players[1].start);
    let p2 = clear(player_bits(&j.players[1]), 6, j.coins[0]);
    let p2 = clear(p2, 7, j.coins[1]);
    let extra = clear(0x07, 0, j.service);
    let extra = clear(extra, 1, j.players[0].buttons[2]);
    let extra = clear(extra, 2, j.players[1].buttons[2]);
    InputPorts { p1, p2, extra }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports(f: impl FnOnce(&mut JammaInputs)) -> (u8, u8, u8) {
        let mut j = JammaInputs::default();
        f(&mut j);
        let p = map_inputs(&j);
        (p.p1, p.p2, p.extra)
    }

    #[test]
    fn au_repos() {
        assert_eq!(ports(|_| {}), (0xFF, 0xFF, 0x07));
    }

    #[test]
    fn j1_droite_et_bouton_1() {
        let (p1, p2, extra) = ports(|j| {
            j.players[0].right = true;
            j.players[0].buttons[0] = true;
        });
        assert_eq!((p1, p2, extra), (0xEE, 0xFF, 0x07));
    }

    #[test]
    fn start_j2_pieces_boutons_3_service() {
        assert_eq!(ports(|j| j.players[1].start = true).0, 0x7F);
        assert_eq!(ports(|j| j.players[0].start = true).0, 0xBF);
        assert_eq!(ports(|j| j.coins[0] = true).1, 0xBF);
        assert_eq!(ports(|j| j.coins[1] = true).1, 0x7F);
        assert_eq!(ports(|j| j.players[0].buttons[2] = true).2, 0x05);
        assert_eq!(ports(|j| j.players[1].buttons[2] = true).2, 0x03);
        assert_eq!(ports(|j| j.service = true).2, 0x06);
    }

    #[test]
    fn directions_du_joueur_2_sur_p2() {
        let (p1, p2, _) = ports(|j| {
            j.players[1].up = true;
            j.players[1].buttons[1] = true;
        });
        assert_eq!((p1, p2), (0xFF, 0xDB));
    }
}
