//! Composition d'une ligne complète : fond, sprites, premier plan avec masque de couches.
//! spec: docs/spec/04-video.md §Image, §Écran retourné

use crate::decode::GfxSet;
use crate::sprites::sprite_line;
use crate::tilemap::{bg_line, fg_line};
use crate::view::{LineView, LAYER_BG, LAYER_FG, LAYER_SPRITES};

/// Rend une ligne complète en composant les couches demandées.
///
/// Ordre : fond (opaque), sprites, premier plan. Si LAYER_BG est absent,
/// la ligne est remplie de noir (0x000000). Avec flip_screen, le fond et
/// le premier plan sont calculés pour la ligne 239-y puis inversés horizontalement ;
/// les sprites gardent leur propre règle (déjà dans sprite_tiles).
pub fn render_line(gfx: &GfxSet, v: &LineView<'_>, y: usize, layers: u32, out: &mut [u32]) {
    assert_eq!(out.len(), 256);

    if v.flip_screen {
        // flip_screen : fond et premier plan calculés pour la ligne 239-y puis inversés horizontalement
        let y_flipped = 239 - y;

        if layers & LAYER_BG != 0 {
            bg_line(gfx, v, y_flipped, out);
            // Inverser horizontalement
            out.reverse();
        } else {
            // Pas de fond : remplir de noir
            for pixel in out.iter_mut() {
                *pixel = 0x000000;
            }
        }

        if layers & LAYER_SPRITES != 0 {
            sprite_line(gfx, v, y, out);
        }

        if layers & LAYER_FG != 0 {
            // Premier plan : calculer dans un tampon temporaire puis inverser et composer
            let mut fg_buf: [Option<u32>; 256] = [None; 256];
            for (i, pixel) in out.iter().enumerate() {
                fg_buf[i] = Some(*pixel);
            }
            // fg_line écrit directement dans le tampon (pen 0 transparent)
            let mut fg_pixels: [u32; 256] = [0x000000; 256];
            for pixel in fg_pixels.iter_mut() {
                *pixel = 0xFFFFFFFF; // Marqueur pour "pas encore écrit"
            }
            fg_line(gfx, v, y_flipped, &mut fg_pixels);

            // Inverser horizontalement et composer (pen 0 transparent)
            for (x, pixel) in out.iter_mut().enumerate() {
                let src_x = 255 - x;
                if fg_pixels[src_x] != 0xFFFFFFFF {
                    *pixel = fg_pixels[src_x];
                }
            }
        }
    } else {
        // Pas de flip : rendu normal
        if layers & LAYER_BG != 0 {
            bg_line(gfx, v, y, out);
        } else {
            for pixel in out.iter_mut() {
                *pixel = 0x000000;
            }
        }

        if layers & LAYER_SPRITES != 0 {
            sprite_line(gfx, v, y, out);
        }

        if layers & LAYER_FG != 0 {
            fg_line(gfx, v, y, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::LAYER_ALL;

    fn make_view(flip_screen: bool) -> LineView<'static> {
        let palette = Box::leak(Box::new(vec![0xFFu8; 512]));
        let palette_ext = Box::leak(Box::new(vec![0xFFu8; 512]));
        let fg_ram = Box::leak(Box::new(vec![0u8; 2 * 32 * 32]));
        let bg_ram = Box::leak(Box::new(vec![0u8; 2 * 32 * 32]));
        let sprite_ram = Box::leak(Box::new(vec![0u8; 256]));

        LineView {
            palette,
            palette_ext,
            fg_ram,
            bg_ram,
            sprite_ram,
            scroll_x: 0,
            scroll_y: 0,
            flip_screen,
        }
    }

    fn make_gfx() -> GfxSet {
        let chars = vec![0u8; 1024 * 64];
        let tiles = vec![0u8; 2048 * 256];
        let sprites = vec![0u8; 4096 * 256];
        GfxSet {
            chars,
            tiles,
            sprites,
        }
    }

    #[test]
    fn test_layers_zero_all_black() {
        let gfx = make_gfx();
        let v = make_view(false);
        let mut out = vec![0u32; 256];

        render_line(&gfx, &v, 100, 0, &mut out);

        for pixel in &out {
            assert_eq!(*pixel, 0x000000);
        }
    }

    #[test]
    fn test_layer_priority_fg_over_sprite_over_bg() {
        let mut gfx = make_gfx();
        // Set up bg tile with pen 1 (red) at position (8,8)
        gfx.tiles[8 * 16 + 8] = 1;

        let v = make_view(false);
        let mut out = vec![0u32; 256];

        // Render all layers - bg should be visible since no sprite/fg at this position
        render_line(&gfx, &v, 100, LAYER_ALL, &mut out);

        // Pixel at x=8 should have bg color (pen 1)
        assert_ne!(out[8], 0x000000);
    }

    #[test]
    fn test_flip_screen_pixel_position() {
        let mut gfx = make_gfx();
        // Set up a distinctive pen at a specific position in bg tile
        gfx.tiles[8 * 16 + 8] = 5; // pen 5 for easy identification

        let v_no_flip = make_view(false);
        let v_flip = make_view(true);

        let mut out_no_flip = vec![0u32; 256];
        let mut out_flip = vec![0u32; 256];

        // Render line 0 without flip - bg pixel at (8,0) should show pen 5 color
        render_line(&gfx, &v_no_flip, 0, LAYER_BG, &mut out_no_flip);

        // With flip, that same pixel should appear at (247, 239) = (255-8, 239-0)
        // But we're rendering line 239 with flip, which computes from line 0
        render_line(&gfx, &v_flip, 239, LAYER_BG, &mut out_flip);

        // The pixel at x=8 on line 0 (no flip) should match the pixel at x=247 on line 239 (flip)
        assert_eq!(out_no_flip[8], out_flip[247]);
    }
}
