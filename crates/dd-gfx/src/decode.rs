//! Décodage des tuiles, caractères et sprites (spec 04-video.md §Décodage graphique).
//!
//! Numérotation MAME : le bit d'offset `o` est `rom[o / 8] & (0x80 >> (o % 8)) != 0`.
//! Pour une tuile `n`, pixel (x, y) : `base = n * TAILLE_BITS` ; le plan p (p = 0 est le bit de POIDS FORT du pen 4 bits)
//! lit le bit `base + PLAN[p] + XOFF[x] + YOFF[y]`.

/// Ensemble de jeux graphiques décodés.
pub struct GfxSet {
    /// Caractères 8x8 : 1024 tuiles, 64 octets chacune (un octet par pixel).
    pub chars: Vec<u8>,
    /// Tuiles 16x16 (fond) : 2048 tuiles, 256 octets chacune.
    pub tiles: Vec<u8>,
    /// Sprites 16x16 : 4096 tuiles, 256 octets chacune.
    pub sprites: Vec<u8>,
}

impl GfxSet {
    /// Décode les trois jeux graphiques à partir des ROM brutes.
    ///
    /// - `chars_rom` : région `chars`, 0x8000 octets (1024 tuiles de 32 octets).
    /// - `tiles_rom` : région `tiles`, 0x40000 octets (2048 tuiles de 64 octets).
    /// - `sprites_rom` : région `sprites`, 0x80000 octets (4096 tuiles de 64 octets).
    pub fn decode(chars_rom: &[u8], tiles_rom: &[u8], sprites_rom: &[u8]) -> Self {
        assert_eq!(chars_rom.len(), 0x8000, "chars ROM must be 0x8000 bytes");
        assert_eq!(tiles_rom.len(), 0x40000, "tiles ROM must be 0x40000 bytes");
        assert_eq!(
            sprites_rom.len(),
            0x80000,
            "sprites ROM must be 0x80000 bytes"
        );

        let chars = Self::decode_chars(chars_rom, 1024);
        let tiles = Self::decode_tiles(tiles_rom, 2048);
        let sprites = Self::decode_tiles(sprites_rom, 4096);

        GfxSet {
            chars,
            tiles,
            sprites,
        }
    }

    /// Décode les caractères 8x8.
    fn decode_chars(rom: &[u8], tile_count: usize) -> Vec<u8> {
        let tile_bits = 256; // 32 bytes per tile in bits
        let mut pixels = vec![0u8; tile_count * 64];

        for n in 0..tile_count {
            let base = n * tile_bits;
            for y in 0..8 {
                for x in 0..8 {
                    let value = Self::decode_pixel(rom, base, x, y, &CHAR_PLANES, &CHAR_XOFF);
                    pixels[n * 64 + y * 8 + x] = value;
                }
            }
        }

        pixels
    }

    /// Décode les tuiles/sprites 16x16.
    fn decode_tiles(rom: &[u8], tile_count: usize) -> Vec<u8> {
        let tile_bits = 512; // bits par tuile dans chaque moitié de la région
        let h = rom.len() * 8 / 2; // H = moitié de la région en bits

        let mut pixels = vec![0u8; tile_count * 256];

        for n in 0..tile_count {
            let base = n * tile_bits;
            for y in 0..16 {
                for x in 0..16 {
                    // PLAN offsets: {H, H+4, 0, 4}
                    let plan_offsets = [h, h + 4, 0, 4];
                    let value = Self::decode_pixel(rom, base, x, y, &plan_offsets, &TILE_XOFF);
                    pixels[n * 256 + y * 16 + x] = value;
                }
            }
        }

        pixels
    }

    /// Décode un pixel individuel à partir des plans.
    fn decode_pixel(
        rom: &[u8],
        base: usize,
        x: usize,
        y: usize,
        planes: &[usize],
        xoff: &[usize],
    ) -> u8 {
        let mut value = 0u8;
        for (p, &plane_offset) in planes.iter().enumerate() {
            // Formula from spec: offset = base + PLAN[p] + XOFF[x] + YOFF[y]
            let offset = base + plane_offset + xoff[x] + y * 8;
            if Self::bit_at(rom, offset) {
                // Plane 0 is MSB (bit 3), plane 3 is LSB (bit 0)
                value |= 1 << (3 - p);
            }
        }
        value
    }

    /// Lit un bit à l'offset donné (numérotation MAME).
    fn bit_at(rom: &[u8], offset: usize) -> bool {
        let byte_idx = offset / 8;
        let bit_idx = 7 - (offset % 8);
        (rom[byte_idx] >> bit_idx) & 1 != 0
    }
}

// Constantes de layout pour les caractères 8x8.
const CHAR_PLANES: [usize; 4] = [0, 2, 4, 6];
const CHAR_XOFF: [usize; 8] = [1, 0, 65, 64, 129, 128, 193, 192];

// Constantes de layout pour les tuiles/sprites 16x16.
const TILE_XOFF: [usize; 16] = [
    3, 2, 1, 0, 131, 130, 129, 128, 259, 258, 257, 256, 387, 386, 385, 384,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_decode_pixel_values() {
        // Test individual pixel decoding for characters
        let mut rom = vec![0u8; 32]; // One character tile

        // rom[0]=0x80 : (1,0)=8 — plane 0 set at bit offset 7
        rom[0] = 0x80;
        let pixels = GfxSet::decode_chars(&rom, 1);
        assert_eq!(pixels[1], 8, "pixel (1,0) should be 8");

        // Reset and test rom[0]=0x02 : (1,0)=1 — plane 3 set at bit offset 1
        rom = vec![0u8; 32];
        rom[0] = 0x02;
        let pixels = GfxSet::decode_chars(&rom, 1);
        assert_eq!(pixels[1], 1, "pixel (1,0) should be 1");

        // Reset and test rom[8]=0x80 : (3,0)=8 — plane 0 set at byte 8, bit 7
        rom = vec![0u8; 32];
        rom[8] = 0x80;
        let pixels = GfxSet::decode_chars(&rom, 1);
        assert_eq!(pixels[3], 8, "pixel (3,0) should be 8");

        // Reset and test rom[1]=0xAA : (1,1)=15 — all planes set at byte 1
        rom = vec![0u8; 32];
        rom[1] = 0xAA;
        let pixels = GfxSet::decode_chars(&rom, 1);
        assert_eq!(pixels[9], 15, "pixel (1,1) should be 15");
    }

    #[test]
    fn test_tile_decode_pixel_values() {
        // Test individual pixel decoding for tiles/sprites
        let mut rom = vec![0u8; 128]; // One full tile (two halves)

        // rom[0]=0x80 : (3,0)=2 — plane 2 set at bit offset 7
        rom[0] = 0x80;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[3], 2, "pixel (3,0) should be 2");

        // Reset and test rom[0]=0x08 : (3,0)=1 — plane 3 set at bit offset 3
        rom = vec![0u8; 128];
        rom[0] = 0x08;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[3], 1, "pixel (3,0) should be 1");

        // Reset and test rom[64]=0x80 : (3,0)=8 — plane 0 set at byte 64, bit 7
        rom = vec![0u8; 128];
        rom[64] = 0x80;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[3], 8, "pixel (3,0) should be 8");

        // Reset and test rom[64]=0x08 : (3,0)=4 — plane 1 set at byte 64, bit 3
        rom = vec![0u8; 128];
        rom[64] = 0x08;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[3], 4, "pixel (3,0) should be 4");

        // Reset and test rom[0]=0x88 et rom[64]=0x88 : (3,0)=15 — all planes set
        rom = vec![0u8; 128];
        rom[0] = 0x88;
        rom[64] = 0x88;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[3], 15, "pixel (3,0) should be 15");

        // Reset and test rom[0]=0x10 : (0,0)=2 — plane 2 set at bit offset 4
        rom = vec![0u8; 128];
        rom[0] = 0x10;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[0], 2, "pixel (0,0) should be 2");

        // Reset and test rom[16]=0x80 : (7,0)=2 — plane 2 set at byte 16, bit 7
        rom = vec![0u8; 128];
        rom[16] = 0x80;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[7], 2, "pixel (7,0) should be 2");

        // Reset and test rom[48]=0x80 : (15,0)=2 — plane 2 set at byte 48, bit 7
        rom = vec![0u8; 128];
        rom[48] = 0x80;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[15], 2, "pixel (15,0) should be 2");

        // Reset and test rom[49]=0x80 : (15,1)=2 — plane 2 set at byte 49, bit 7
        rom = vec![0u8; 128];
        rom[49] = 0x80;
        let pixels = GfxSet::decode_tiles(&rom, 1);
        assert_eq!(pixels[16 + 15], 2, "pixel (15,1) should be 2");
    }

    /// Plusieurs tuiles : tuile n lit à n*512 bits, moitié haute à H = bits de la région / 2 (spec 04).
    #[test]
    fn tuiles_multiples_h_est_la_moitie_de_la_region() {
        let mut rom = vec![0u8; 256]; // 2 tuiles : H = 1024 bits
        rom[192] = 0x80; // moitié haute (H = 1024 bits), tuile 1 : plan 0, pixel (3,0) => 8
        rom[64] = 0x80; // tuile 1 (base 512 bits), plan 2 (offset 0+3) => 2
        let px = GfxSet::decode_tiles(&rom, 2);
        assert_eq!(px[3], 0, "tuile 0 vide");
        assert_eq!(px[256 + 3], 10, "tuile 1 : plans 0 et 2");
    }
    #[test]
    fn test_decode_sizes() {
        // Test that decoding produces the correct number of pixels
        let chars_rom = vec![0u8; 0x8000];
        let tiles_rom = vec![0u8; 0x40000];
        let sprites_rom = vec![0u8; 0x80000];

        let gfx = GfxSet::decode(&chars_rom, &tiles_rom, &sprites_rom);

        // Characters: 1024 tiles * 64 pixels each = 65536
        assert_eq!(gfx.chars.len(), 65536, "chars should have 65536 pixels");

        // Tiles: 2048 tiles * 256 pixels each = 524288
        assert_eq!(gfx.tiles.len(), 524288, "tiles should have 524288 pixels");

        // Sprites: 4096 tiles * 256 pixels each = 1048576
        assert_eq!(
            gfx.sprites.len(),
            1048576,
            "sprites should have 1048576 pixels"
        );
    }
}
