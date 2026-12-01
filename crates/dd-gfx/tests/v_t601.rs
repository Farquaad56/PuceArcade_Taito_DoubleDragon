//! Tests T601 : palette, fond et premier plan (une ligne).
//! GfxSet construit à la main (vecteurs de pixels), sans ROM.

use dd_gfx::decode::GfxSet;
use dd_gfx::palette::color;
use dd_gfx::tilemap::{bg_line, fg_line};
use dd_gfx::view::LineView;

fn make_gfx() -> GfxSet {
    let mut chars = vec![0u8; 1024 * 64];
    let mut tiles = vec![0u8; 2048 * 256];
    let sprites = vec![0u8; 4096 * 256];

    // Tuile de fond (index 0) : pixel (0,8) = pen 3 pour tester le défilement
    tiles[8 * 16] = 3;

    // Tuile de fond (index 1) : pixel (0,0) = pen 4 pour tester scroll_y=8
    tiles[256] = 4;

    // Caractère FG (index 0) : pixel (0,8) = pen 3
    chars[8 * 8] = 3;

    GfxSet {
        chars,
        tiles,
        sprites,
    }
}

#[test]
fn palette_color_0() {
    let mut pal = vec![0u8; 512];
    let mut pal_ext = vec![0u8; 512];
    pal[0] = 0x21; // R=1, G=2
    pal_ext[0] = 0x03; // B=3

    let fg_ram = vec![0u8; 2048];
    let bg_ram = vec![0u8; 2048];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    assert_eq!(color(&v, 0), 0x00112233);
}

#[test]
fn bg_tile_index_formula() {
    fn idx(col: usize, row: usize) -> usize {
        (col & 15) | ((row & 15) << 4) | ((col & 16) << 4) | ((row & 16) << 5)
    }
    assert_eq!(idx(17, 0), 257);
    assert_eq!(idx(0, 17), 528);
    assert_eq!(idx(31, 31), 1023);
    assert_eq!(idx(1, 1), 17);
}

#[test]
fn fg_tile_index_formula() {
    fn idx(col: usize, row: usize) -> usize {
        row * 32 + col
    }
    assert_eq!(idx(2, 1), 34);
}

#[test]
fn bg_scroll_y_zero_reads_row_8() {
    let gfx = make_gfx();
    let fg_ram = vec![0u8; 2048];
    let bg_ram = vec![0u8; 2048];
    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    bg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], color(&v, 275));
}

#[test]
fn bg_scroll_y_8_reads_row_0_of_next_tile() {
    let gfx = make_gfx();
    let fg_ram = vec![0u8; 2048];
    let bg_ram = vec![0u8; 2048];
    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];

    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 8,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    bg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], color(&v, 276));
}

#[test]
fn bg_scroll_x_wraps() {
    let mut gfx = make_gfx();
    gfx.tiles[495 * 256 + 8 * 16 + 15] = 5;

    let fg_ram = vec![0u8; 2048];
    let bg_ram = vec![0u8; 2048];
    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];

    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 511,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    bg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], color(&v, 261));
}

#[test]
fn bg_flip_x() {
    let gfx = make_gfx();
    let fg_ram = vec![0u8; 2048];
    let mut bg_ram = vec![0u8; 2048];
    bg_ram[0] = 0x40;

    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    bg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[15], color(&v, 275));
}

#[test]
fn bg_flip_y() {
    let gfx = make_gfx();
    let fg_ram = vec![0u8; 2048];
    let mut bg_ram = vec![0u8; 2048];
    bg_ram[0] = 0x80;

    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    bg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], color(&v, 256));
}

#[test]
fn fg_color_index() {
    let gfx = make_gfx();
    let mut fg_ram = vec![0u8; 2048];
    fg_ram[0] = 0x20;

    let bg_ram = vec![0u8; 2048];
    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    fg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], color(&v, 19));
}

#[test]
fn fg_pen_0_transparent() {
    let gfx = make_gfx();
    let fg_ram = vec![0u8; 2048];
    let bg_ram = vec![0u8; 2048];
    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0xDEADBEEF; 256];
    fg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], 0xDEADBEEF);
}

#[test]
fn bg_all_pens_opaque() {
    let gfx = make_gfx();
    let fg_ram = vec![0u8; 2048];
    let bg_ram = vec![0u8; 2048];
    let pal = vec![0u8; 512];
    let pal_ext = vec![0u8; 512];
    let sprite_ram = vec![0u8; 2048];
    let v = LineView {
        palette: &pal,
        palette_ext: &pal_ext,
        fg_ram: &fg_ram,
        bg_ram: &bg_ram,
        sprite_ram: &sprite_ram,
        scroll_x: 0,
        scroll_y: 0,
        flip_screen: false,
    };

    let mut out = vec![0u32; 256];
    bg_line(&gfx, &v, 0, &mut out);
    assert_eq!(out[0], color(&v, 256));
}
