//! Palette : conversion d'un index de couleur en pixel ARGB 32 bits.
//! spec: docs/spec/04-video.md §Palette

use crate::view::LineView;

/// Convertit un index de palette (0..511) en pixel 0x00RRGGBB.
///
/// Formule MAME : lo = palette[i], hi = palette_ext[i] ;
/// R = lo & 15, G = lo >> 4, B = hi & 15 ; chaque composante * 0x11.
pub fn color(v: &LineView<'_>, index: usize) -> u32 {
    let i = index % 512;
    let lo = v.palette[i];
    let hi = v.palette_ext[i];

    let r = (lo & 0x0F) as u32 * 0x11;
    let g = ((lo >> 4) & 0x0F) as u32 * 0x11;
    let b = (hi & 0x0F) as u32 * 0x11;

    (r << 16) | (g << 8) | b
}
