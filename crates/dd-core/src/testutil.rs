//! Utilitaires de test : jeu synthétique pour les bancs sans ROM réelle.
//! spec: docs/spec/05-romsets.md §Jeu chargé (tailles des régions)

use dd_cart::game::Game;
use dd_cart::romset::find_set;
use dd_common::Dips;

/// Crée un jeu "ddragon" synthétique avec les tailles de régions correctes.
/// Les programmes `main`, `sub` et `sound` sont copiés aux offsets appropriés :
/// - maincpu : offset 0x8000 (adresse 8000)
/// - sub     : offset 0      (adresse C000, mappé en 0xC000-0xFFFF par le bus MCU)
/// - soundcpu: offset 0x8000 (adresse 8000)
///
/// Le vecteur reset pointe vers le début du programme ; tous les autres vecteurs
/// pointent vers un RTI (0x3B) placé à l'adresse 0xFF00.
pub fn synthetic_game(main: &[u8], sub: &[u8], sound: &[u8]) -> Game {
    // Tailles des régions ddragon (spec 05)
    let maincpu_size = 0x30000;
    let sub_size = 0x4000;
    let soundcpu_size = 0x10000;
    let chars_size = 0x8000;
    let tiles_size = 0x40000;
    let sprites_size = 0x80000;
    let adpcm_size = 0x10000;

    // Régions à zéro
    let mut maincpu = vec![0u8; maincpu_size];
    let mut sub_rom = vec![0u8; sub_size];
    let mut soundcpu = vec![0u8; soundcpu_size];
    let chars = vec![0u8; chars_size];
    let tiles = vec![0u8; tiles_size];
    let sprites = vec![0u8; sprites_size];
    let adpcm0 = vec![0u8; adpcm_size];
    let adpcm1 = vec![0u8; adpcm_size];

    // Copier les programmes aux offsets appropriés
    maincpu[0x8000..0x8000 + main.len()].copy_from_slice(main);
    sub_rom[..sub.len()].copy_from_slice(sub);
    soundcpu[0x8000..0x8000 + sound.len()].copy_from_slice(sound);

    // Vecteur reset -> début du programme (offset 0x8000 pour main/sound, 0 pour sub)
    // M6809 : vecteurs en FFxx, gros-boutiste
    let rti = [0x3Bu8]; // RTI instruction

    // Main CPU vectors at 0xFFE0-0xFFFF (in the ROM region)
    maincpu[0xFFFE] = 0x80; // reset vector high byte -> 0x8000
    maincpu[0xFFFF] = 0x00; // reset vector low byte

    // All other vectors point to RTI at 0xFF00
    for i in (0xFFE0..0xFFFE).step_by(2) {
        maincpu[i] = 0xFF; // high byte -> 0xFF00
        maincpu[i + 1] = 0x00; // low byte
    }
    maincpu[0xFF00] = rti[0];

    // Sound CPU vectors (same layout)
    soundcpu[0xFFFE] = 0x80;
    soundcpu[0xFFFF] = 0x00;
    for i in (0xFFE0..0xFFFE).step_by(2) {
        soundcpu[i] = 0xFF;
        soundcpu[i + 1] = 0x00;
    }
    soundcpu[0xFF00] = rti[0];

    // Sub CPU (HD63701) vectors at 0xFFF0-0xFFFF in sub ROM region
    // HD63701 reset vector is at 0xFFFE -> offset 0x3FFE in the 16KB ROM
    // Vector value = address to jump to: 0xC000 (start of program)
    sub_rom[0x3FFE] = 0xC0; // reset vector high byte -> 0xC000
    sub_rom[0x3FFF] = 0x00; // reset vector low byte

    // All other vectors point to RTI at offset 0x3F00 (address 0xFF00)
    for i in (0x3FF0..0x3FFE).step_by(2) {
        sub_rom[i] = 0xFF; // high byte -> 0xFF00
        sub_rom[i + 1] = 0x00; // low byte
    }
    sub_rom[0x3F00] = rti[0];

    Game {
        set: find_set("ddragon").unwrap(),
        maincpu,
        sub: sub_rom,
        soundcpu,
        chars,
        tiles,
        sprites,
        adpcm: [adpcm0, adpcm1],
        dips: Dips::default(),
    }
}
