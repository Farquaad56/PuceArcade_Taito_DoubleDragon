//! Images de débogage : palette de 512 couleurs (32 x 16 cases de 8 pixels) et noms des couches.

use dd_core::Machine;
use puce_jamma::debug::DebugImage;

/// Bits de `set_layer_mask` : LAYER_BG, LAYER_SPRITES, LAYER_FG.
pub const LAYER_NAMES: [&str; 3] = ["Fond", "Sprites", "Texte"];

const CELL: usize = 8;
const COLS: usize = 32;
const ROWS: usize = 16;

/// Palette : couleur `i` dans la case (i % 32, i / 32).
pub fn palette_image(m: &Machine) -> DebugImage {
    let (w, h) = (COLS * CELL, ROWS * CELL);
    let mut pixels = vec![0u32; w * h];
    for i in 0..COLS * ROWS {
        let c = m.palette_rgb(i);
        let (x0, y0) = ((i % COLS) * CELL, (i / COLS) * CELL);
        for y in 0..CELL {
            pixels[(y0 + y) * w + x0..(y0 + y) * w + x0 + CELL].fill(c);
        }
    }
    DebugImage {
        name: "Palette".into(),
        width: w as u32,
        height: h as u32,
        pixels,
    }
}
