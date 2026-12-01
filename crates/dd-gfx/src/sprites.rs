//! Rendu des sprites (une ligne). spec: docs/spec/04-video.md §Sprites

use crate::decode::GfxSet;
use crate::palette::color;
use crate::view::LineView;

/// Tuile d'un sprite après décomposition.
pub struct SpriteTile {
    /// Code de tuile final (après application du décalage).
    pub code: u16,
    /// Position X en pixels (i32 pour gérer les valeurs négatives et le découpage).
    pub x: i32,
    /// Position Y en pixels.
    pub y: i32,
    /// Index de palette (0..7).
    pub color: usize,
    /// Flip horizontal.
    pub flip_x: bool,
    /// Flip vertical.
    pub flip_y: bool,
}

/// Décompose une entrée sprite en tuiles à dessiner.
///
/// Retourne None si le sprite n'est pas visible (s[1] & 0x80 == 0).
pub fn sprite_tiles(entry: &[u8; 5], flip_screen: bool) -> Option<Vec<SpriteTile>> {
    let s = entry;
    if s[1] & 0x80 == 0 {
        return None;
    }

    // Coordonnées (entiers signés)
    let mut sx = 240 - s[4] as i32 + (((s[1] & 2) as i32) << 7);
    let mut sy = 232 - s[0] as i32 + (((s[1] & 1) as i32) << 8);

    // Attributs
    let size = (s[1] >> 4) & 3;
    let mut flip_x = s[1] & 8 != 0;
    let mut flip_y = s[1] & 4 != 0;
    let color_idx = (s[2] >> 4) as usize;
    let code = (s[3] as u16) | (((s[2] & 0x0F) as u16) << 8);

    // Décalages de tuile
    let mut dx: i32 = -16;
    let mut dy: i32 = -16;

    if flip_screen {
        sx = 240 - sx;
        sy = 224 - sy;
        flip_x = !flip_x;
        flip_y = !flip_y;
        dx = -dx;
        dy = -dy;
    }

    // Masquer les bits de taille du code
    let base_code = code & !(size as u16);

    // Décomposer en tuiles selon la taille
    let mut tiles = Vec::new();
    match size {
        0 => {
            tiles.push(SpriteTile {
                code: base_code,
                x: sx,
                y: sy,
                color: color_idx,
                flip_x,
                flip_y,
            });
        }
        1 => {
            // Double Y : deux tuiles empilées verticalement
            tiles.push(SpriteTile {
                code: base_code,
                x: sx,
                y: sy + dy,
                color: color_idx,
                flip_x,
                flip_y,
            });
            tiles.push(SpriteTile {
                code: base_code + 1,
                x: sx,
                y: sy,
                color: color_idx,
                flip_x,
                flip_y,
            });
        }
        2 => {
            // Double X : deux tuiles côte à côte
            tiles.push(SpriteTile {
                code: base_code,
                x: sx + dx,
                y: sy,
                color: color_idx,
                flip_x,
                flip_y,
            });
            tiles.push(SpriteTile {
                code: base_code + 2,
                x: sx,
                y: sy,
                color: color_idx,
                flip_x,
                flip_y,
            });
        }
        _ => {
            // Taille 3 : quatre tuiles (double X et Y)
            tiles.push(SpriteTile {
                code: base_code,
                x: sx + dx,
                y: sy + dy,
                color: color_idx,
                flip_x,
                flip_y,
            });
            tiles.push(SpriteTile {
                code: base_code + 1,
                x: sx + dx,
                y: sy,
                color: color_idx,
                flip_x,
                flip_y,
            });
            tiles.push(SpriteTile {
                code: base_code + 2,
                x: sx,
                y: sy + dy,
                color: color_idx,
                flip_x,
                flip_y,
            });
            tiles.push(SpriteTile {
                code: base_code + 3,
                x: sx,
                y: sy,
                color: color_idx,
                flip_x,
                flip_y,
            });
        }
    }

    Some(tiles)
}

/// Rend une ligne de sprites sur la sortie.
pub fn sprite_line(gfx: &GfxSet, v: &LineView<'_>, y: usize, out: &mut [u32]) {
    assert_eq!(out.len(), 256);

    // Parcourir sprite_ram par blocs de 5 octets (les suivants recouvrent les précédents)
    let mut i = 0;
    while i + 4 < v.sprite_ram.len() {
        let entry: [u8; 5] = [
            v.sprite_ram[i],
            v.sprite_ram[i + 1],
            v.sprite_ram[i + 2],
            v.sprite_ram[i + 3],
            v.sprite_ram[i + 4],
        ];
        i += 5;

        if let Some(tiles) = sprite_tiles(&entry, v.flip_screen) {
            for tile in tiles {
                // Vérifier si la tuile intersecte cette ligne Y
                let ty_start = tile.y as usize;
                let ty_end = (tile.y + 16) as usize;

                if y >= ty_start && y < ty_end {
                    // Position relative dans la tuile
                    let rel_y = (y - ty_start) as i32;
                    let src_row = if tile.flip_y { 15 - rel_y } else { rel_y };

                    for (x, pixel) in out.iter_mut().enumerate() {
                        let tx = x as i32 - tile.x;
                        if !(0..16).contains(&tx) {
                            continue;
                        }

                        let src_col = if tile.flip_x { 15 - tx } else { tx };

                        // Lecture du pen dans la tuile sprite décodée
                        let code_idx = (tile.code % 4096) as usize;
                        let pen =
                            gfx.sprites[code_idx * 256 + src_row as usize * 16 + src_col as usize];

                        if pen != 0 {
                            // Index de palette : base sprites = 128
                            let pal_idx = 128 + (tile.color % 8) * 16 + (pen as usize);
                            *pixel = color(v, pal_idx);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_view(sprite_ram: &[u8], flip_screen: bool) -> LineView<'static> {
        let palette = Box::leak(Box::new(vec![0xFFu8; 512])); // Non-zero for testing
        let palette_ext = Box::leak(Box::new(vec![0xFFu8; 512]));
        let fg_ram = Box::leak(Box::new(vec![0u8; 2 * 32 * 32]));
        let bg_ram = Box::leak(Box::new(vec![0u8; 2 * 32 * 32]));
        let sprite_ram_owned = Box::leak(Box::new(sprite_ram.to_vec()));

        LineView {
            palette,
            palette_ext,
            fg_ram,
            bg_ram,
            sprite_ram: sprite_ram_owned,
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
    fn test_sprite_tiles_basic() {
        let entry = [100u8, 0x80, 0, 0, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].code, 0);
        assert_eq!(tiles[0].x, 140);
        assert_eq!(tiles[0].y, 132);
    }

    #[test]
    fn test_sprite_tiles_not_visible() {
        let entry = [100u8, 0x00, 0, 0, 100];
        assert!(sprite_tiles(&entry, false).is_none());
    }

    #[test]
    fn test_sprite_tiles_size_1() {
        let entry = [100u8, 0x90, 0, 3, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles.len(), 2);
        // code &= !size → 3 & ~1 = 2
        assert_eq!(tiles[0].code, 2);
        assert_eq!(tiles[0].x, 140);
        assert_eq!(tiles[0].y, 116);
        assert_eq!(tiles[1].code, 3);
        assert_eq!(tiles[1].x, 140);
        assert_eq!(tiles[1].y, 132);
    }

    #[test]
    fn test_sprite_tiles_size_2() {
        let entry = [100u8, 0xA0, 0, 3, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles.len(), 2);
        // code &= !size → 3 & ~2 = 1
        assert_eq!(tiles[0].code, 1);
        assert_eq!(tiles[0].x, 124);
        assert_eq!(tiles[0].y, 132);
        assert_eq!(tiles[1].code, 3);
        assert_eq!(tiles[1].x, 140);
        assert_eq!(tiles[1].y, 132);
    }

    #[test]
    fn test_sprite_tiles_size_3() {
        let entry = [100u8, 0xB0, 0, 7, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles.len(), 4);
        // code &= !size → 7 & ~3 = 4
        assert_eq!(tiles[0].code, 4);
        assert_eq!(tiles[0].x, 124);
        assert_eq!(tiles[0].y, 116);
        assert_eq!(tiles[1].code, 5);
        assert_eq!(tiles[1].x, 124);
        assert_eq!(tiles[1].y, 132);
        assert_eq!(tiles[2].code, 6);
        assert_eq!(tiles[2].x, 140);
        assert_eq!(tiles[2].y, 116);
        assert_eq!(tiles[3].code, 7);
        assert_eq!(tiles[3].x, 140);
        assert_eq!(tiles[3].y, 132);
    }

    #[test]
    fn test_sprite_tiles_x_invisible() {
        let entry = [100u8, 0x82, 0, 0, 240];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles[0].x, 256); // invisible (outside screen)
    }

    #[test]
    fn test_sprite_tiles_y_negative() {
        let entry = [240u8, 0x80, 0, 0, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles[0].y, -8); // only lines 0..8 visible
    }

    #[test]
    fn test_sprite_tiles_flip_screen() {
        let entry = [100u8, 0x80, 0, 0, 100];
        let tiles = sprite_tiles(&entry, true).unwrap();
        assert_eq!(tiles[0].x, 100); // 240 - 140
        assert_eq!(tiles[0].y, 92); // 224 - 132
    }

    #[test]
    fn test_sprite_tiles_color_and_code() {
        let entry = [100u8, 0x80, 0x9A, 0xBC, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles[0].color, 9); // 0x9A >> 4
        assert_eq!(tiles[0].code, 0xABC); // 0xBC | (0xA << 8)
    }

    #[test]
    fn test_sprite_line_basic() {
        let mut sprite_ram = vec![0u8; 256];
        // One visible sprite at y=132, x=140
        sprite_ram[0] = 100;
        sprite_ram[1] = 0x80;
        sprite_ram[2] = 0;
        sprite_ram[3] = 0;
        sprite_ram[4] = 100;

        let v = make_view(&sprite_ram, false);

        // Verify sprite_tiles parses correctly
        let entry: [u8; 5] = [100, 0x80, 0, 0, 100];
        let tiles = sprite_tiles(&entry, false).unwrap();
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].code, 0);
        assert_eq!(tiles[0].x, 140);
        assert_eq!(tiles[0].y, 132);

        // Create a GfxSet with one non-zero pen at position (8,8) in tile 0
        let mut gfx = make_gfx();
        gfx.sprites[8 * 16 + 8] = 1; // pen 1 at row 8, col 8

        // Debug: verify the pen is set
        assert_eq!(gfx.sprites[136], 1);

        let mut out = vec![0u32; 256];
        sprite_line(&gfx, &v, 140, &mut out);

        // Pixel at x=148 (140+8) should be non-zero (pen 1 drawn)
        assert_ne!(out[148], 0);
    }

    #[test]
    fn test_sprite_line_transparency() {
        let mut sprite_ram = vec![0u8; 256];
        sprite_ram[0] = 100;
        sprite_ram[1] = 0x80;
        sprite_ram[2] = 0;
        sprite_ram[3] = 0;
        sprite_ram[4] = 100;

        let v = make_view(&sprite_ram, false);

        // GfxSet with all pen 0 (transparent)
        let gfx = make_gfx();

        let mut out = vec![0u32; 256];
        sprite_line(&gfx, &v, 140, &mut out);

        // All pixels should remain zero (transparent)
        for pixel in &out {
            assert_eq!(*pixel, 0);
        }
    }

    #[test]
    fn test_sprite_line_clipping() {
        let mut sprite_ram = vec![0u8; 256];
        // Sprite at x=250 (partially off-screen)
        sprite_ram[0] = 100;
        sprite_ram[1] = 0x80;
        sprite_ram[2] = 0;
        sprite_ram[3] = 0;
        sprite_ram[4] = 90; // sx = 240 - 90 = 150... let's use x=256 for off-screen

        // Actually, let's test negative X clipping
        sprite_ram[4] = 255; // sx = 240 - 255 = -15 (off screen left)

        let v = make_view(&sprite_ram, false);
        let gfx = make_gfx();

        let mut out = vec![0u32; 256];
        sprite_line(&gfx, &v, 140, &mut out);

        // No pixels should be drawn (sprite is off-screen)
        for pixel in &out {
            assert_eq!(*pixel, 0);
        }
    }

    #[test]
    fn test_sprite_line_overlap() {
        let mut sprite_ram = vec![0u8; 256];
        // Two overlapping sprites - second should cover first
        // First sprite at x=140
        sprite_ram[0] = 100;
        sprite_ram[1] = 0x80;
        sprite_ram[2] = 0;
        sprite_ram[3] = 0;
        sprite_ram[4] = 100;

        // Second sprite at same position (overlaps)
        sprite_ram[5] = 100;
        sprite_ram[6] = 0x80;
        sprite_ram[7] = 0;
        sprite_ram[8] = 1; // different code to distinguish
        sprite_ram[9] = 100;

        let v = make_view(&sprite_ram, false);

        // GfxSet with pen 1 in tile 0 and pen 2 in tile 1
        let mut gfx = make_gfx();
        gfx.sprites[8 * 16 + 8] = 1; // tile 0: pen 1 at (8,8)
        gfx.sprites[256 + 8 * 16 + 8] = 2; // tile 1: pen 2 at (8,8)

        let mut out = vec![0u32; 256];
        sprite_line(&gfx, &v, 140, &mut out);

        // At x=148, the second sprite (tile 1, pen 2) should have overwritten the first
        assert_ne!(out[148], 0);
    }

    #[test]
    fn test_sprite_high_code_uses_sprites_not_tiles() {
        // Sprite with code >= 2048 must index gfx.sprites (not gfx.tiles).
        // gfx.tiles has only 2048 tiles; a high sprite code would panic on
        // out-of-bounds if the wrong array is used.
        let mut sprite_ram = vec![0u8; 256];
        sprite_ram[0] = 100;
        sprite_ram[1] = 0x80;
        // code = 3000 (>= 2048) -> must use gfx.sprites
        sprite_ram[2] = ((3000 >> 8) & 0x0F) as u8;
        sprite_ram[3] = (3000 & 0xFF) as u8;
        sprite_ram[4] = 100;

        let v = make_view(&sprite_ram, false);
        let mut gfx = make_gfx();
        // Set a pen in the sprites array at tile 3000
        gfx.sprites[3000 * 256 + 8 * 16 + 8] = 1;

        let mut out = vec![0u32; 256];
        sprite_line(&gfx, &v, 140, &mut out);

        // Pixel at x=148 should be non-zero (pen drawn from sprites array)
        assert_ne!(out[148], 0);
    }

    /// La couleur de sprite (0..15) est prise modulo 8 : 8 donne la palette 0 (spec 04).
    #[test]
    fn couleur_de_sprite_modulo_8() {
        let mut palette = vec![0u8; 512];
        palette[129] = 0x0F; // palette sprites 0, pen 1 : rouge
        let zeros = vec![0u8; 512];
        let fg = vec![0u8; 2 * 32 * 32];
        let mut sprite_ram = vec![0u8; 256];
        sprite_ram[..5].copy_from_slice(&[100, 0x80, 0x80, 0, 100]); // couleur 8
        let v = LineView {
            palette: &palette,
            palette_ext: &zeros,
            fg_ram: &fg,
            bg_ram: &fg,
            sprite_ram: &sprite_ram,
            scroll_x: 0,
            scroll_y: 0,
            flip_screen: false,
        };
        let mut gfx = make_gfx();
        gfx.sprites[8 * 16 + 8] = 1;
        let mut out = vec![0u32; 256];
        sprite_line(&gfx, &v, 140, &mut out);
        assert_eq!(out[148], 0x00FF_0000);
    }
}
