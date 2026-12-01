//! Rendu des couches de tuiles : fond (opaque) et premier plan (pen 0 transparent).
//! spec: docs/spec/04-video.md §Fond, §Premier plan

use crate::decode::GfxSet;
use crate::palette::color;
use crate::view::LineView;

/// Index de tuile du fond : case (col,row) -> m.
fn bg_tile_index(col: usize, row: usize) -> usize {
    (col & 15) | ((row & 15) << 4) | ((col & 16) << 4) | ((row & 16) << 5)
}

/// Rend une ligne du fond (opaque).
pub fn bg_line(gfx: &GfxSet, v: &LineView<'_>, y: usize, out: &mut [u32]) {
    assert_eq!(out.len(), 256);

    for (x, pixel) in out.iter_mut().enumerate() {
        // Coordonnées dans le monde (avec défilement)
        let sx = ((x as u16).wrapping_add(v.scroll_x)) & 511;
        let sy = ((y as u16).wrapping_add(8).wrapping_add(v.scroll_y)) & 511;

        // Position de la tuile et du pixel dans la tuile
        let col = (sx >> 4) as usize;
        let row = (sy >> 4) as usize;
        let tile_x = (sx & 15) as usize;
        let tile_y = (sy & 15) as usize;

        // Index dans bg_ram et lecture des attributs
        let m = bg_tile_index(col, row);
        let attr = v.bg_ram[2 * m];
        let code = (v.bg_ram[2 * m + 1] as u16) | (((attr & 7) as u16) << 8);
        let color_idx = ((attr >> 3) & 7) as usize;

        // Flips
        let flip_x = attr & 0x40 != 0;
        let flip_y = attr & 0x80 != 0;

        let tx = if flip_x { 15 - tile_x } else { tile_x };
        let ty = if flip_y { 15 - tile_y } else { tile_y };

        // Lecture du pen dans la tuile décodée
        let pen = gfx.tiles[(code as usize) * 256 + ty * 16 + tx];

        // Index de palette : base fond = 256
        let pal_idx = 256 + color_idx * 16 + (pen as usize);
        *pixel = color(v, pal_idx);
    }
}

/// Rend une ligne du premier plan (pen 0 transparent).
pub fn fg_line(gfx: &GfxSet, v: &LineView<'_>, y: usize, out: &mut [u32]) {
    assert_eq!(out.len(), 256);

    for (x, pixel) in out.iter_mut().enumerate() {
        // Pas de défilement pour le premier plan
        let sx = x as u16;
        let sy = ((y as u16).wrapping_add(8)) & 255;

        // Position de la tuile et du pixel dans la tuile (caractères 8x8)
        let col = (sx >> 3) as usize;
        let row = (sy >> 3) as usize;
        let tile_x = (sx & 7) as usize;
        let tile_y = (sy & 7) as usize;

        // Index dans fg_ram : rangées d'abord, m = row * 32 + col
        let m = row * 32 + col;
        let attr = v.fg_ram[2 * m];
        let code = ((v.fg_ram[2 * m + 1] as u16) | (((attr & 7) as u16) << 8)) % 1024;
        let color_idx = (attr >> 5) as usize;

        // Lecture du pen dans le caractère décodé
        let pen = gfx.chars[(code as usize) * 64 + tile_y * 8 + tile_x];

        // Pen 0 transparent : ne pas écraser out[x]
        if pen != 0 {
            let pal_idx = color_idx * 16 + (pen as usize);
            *pixel = color(v, pal_idx);
        }
    }
}
