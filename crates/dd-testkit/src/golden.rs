//! Comparateur d'images golden : PNG de MAME contre trame émulateur.
//!
//! Les snapshots MAME de Double Dragon font 256x240 (zone visible).

use std::io::{BufReader, Write};
use std::path::Path;

use dd_common::video::{Framebuffer, HEIGHT, WIDTH};

/// Résultat d'une comparaison de frames.
#[derive(Debug)]
pub struct Diff {
    /// Nombre de pixels différents.
    pub different: usize,
    /// Nombre total de pixels comparés.
    pub total: usize,
    /// Position (x,y) du premier pixel différent, ou None si identiques.
    pub first: Option<(usize, usize)>,
}

impl Diff {
    /// Ratio de pixels différents (0.0 = identique, 1.0 = tout différent).
    pub fn ratio(&self) -> f64 {
        self.different as f64 / self.total as f64
    }
}

/// Charge un PNG et retourne (largeur, hauteur, pixels en 0x00RRGGBB).
pub fn load_png_rgb(path: &Path) -> Result<(usize, usize, Vec<u32>), String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("ouverture de {} : {}", path.display(), e))?;
    let buf_reader = BufReader::new(file);
    let decoder = png::Decoder::new(buf_reader);

    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("lecture PNG de {} : {}", path.display(), e))?;
    let info = reader.info();
    let width = info.width as usize;
    let height = info.height as usize;

    // Déterminer le nombre d'octets par pixel selon le type de couleur
    let bytes_per_pixel = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => return Err(format!("type de couleur PNG non supporté : {:?}", other)),
    };

    let row_bytes = width * bytes_per_pixel;
    let mut pixels = Vec::with_capacity(width * height);
    let mut row_buf = vec![0u8; row_bytes];

    for _ in 0..height {
        reader
            .read_row(&mut row_buf)
            .map_err(|e| format!("lecture ligne PNG : {}", e))?;
        for x in 0..width {
            let offset = x * bytes_per_pixel;
            let r = row_buf[offset] as u32;
            let g = row_buf[offset + 1] as u32;
            let b = row_buf[offset + 2] as u32;
            // Alpha ignoré (offset+3 pour RGBA)
            pixels.push((r << 16) | (g << 8) | b);
        }
    }

    Ok((width, height, pixels))
}

/// Compare une trame émulateur avec un golden. Retourne Err si taille incorrecte.
pub fn diff_frame(fb: &Framebuffer, golden: &[u32], w: usize, h: usize) -> Result<Diff, String> {
    if w != WIDTH || h != HEIGHT {
        return Err(format!("taille golden {}x{}, attendu 256x240", w, h));
    }

    let total = w * h;
    if fb.pixels.len() != total || golden.len() != total {
        return Err("longueur de pixels incorrecte".to_string());
    }

    let mut different = 0usize;
    let mut first: Option<(usize, usize)> = None;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if fb.pixels[idx] != golden[idx] {
                different += 1;
                if first.is_none() {
                    first = Some((x, y));
                }
            }
        }
    }

    Ok(Diff {
        different,
        total,
        first,
    })
}

/// Écrit une image de différence au format PPM : pixels identiques en gris, différents en rouge.
pub fn write_diff_ppm(fb: &Framebuffer, golden: &[u32], path: &Path) -> std::io::Result<()> {
    let w = WIDTH;
    let h = HEIGHT;

    let mut f = std::fs::File::create(path)?;
    writeln!(f, "P6")?;
    writeln!(f, "{} {}", w, h)?;
    writeln!(f, "255")?;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if fb.pixels[idx] == golden[idx] {
                // Identique : gris (128,128,128)
                f.write_all(&[128u8, 128, 128])?;
            } else {
                // Différent : rouge (255,0,0)
                f.write_all(&[255u8, 0, 0])?;
            }
        }
    }

    Ok(())
}

/// Chemin du répertoire golden pour un jeu donné.
pub fn golden_dir(game: &str) -> std::path::PathBuf {
    // env!("CARGO_MANIFEST_DIR") = crates/dd-testkit/
    // ../.. = racine du dépôt
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .join("../..")
        .join("tests-data/golden")
        .join(game)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Framebuffer, Vec<u32>) {
        let mut fb = Framebuffer::new();
        for (i, p) in fb.pixels.iter_mut().enumerate() {
            *p = (i as u32).wrapping_mul(2654435761) & 0x00FF_FFFF;
        }
        let golden = fb.pixels.clone();
        (fb, golden)
    }

    #[test]
    fn image_identique_zero_ecart() {
        let (fb, golden) = sample();
        let d = diff_frame(&fb, &golden, WIDTH, HEIGHT).unwrap();
        assert_eq!((d.different, d.first), (0, None));
        assert_eq!(d.total, WIDTH * HEIGHT);
    }

    #[test]
    fn un_pixel_change_en_5_7() {
        let (mut fb, golden) = sample();
        fb.pixels[7 * WIDTH + 5] ^= 1;
        let d = diff_frame(&fb, &golden, WIDTH, HEIGHT).unwrap();
        assert_eq!((d.different, d.first), (1, Some((5, 7))));
        assert!((d.ratio() - 1.0 / (WIDTH * HEIGHT) as f64).abs() < 1e-12);
    }

    #[test]
    fn mauvaise_taille_refusee() {
        let (fb, _) = sample();
        let e = diff_frame(&fb, &vec![0; 320 * 224], 320, 224).unwrap_err();
        assert!(e.contains("256x240"), "{e}");
    }

    #[test]
    fn png_aller_retour_et_ppm() {
        let (fb, golden) = sample();
        let dir = std::env::temp_dir().join("dd_testkit_golden_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.png");
        let file = std::fs::File::create(&path).unwrap();
        let mut enc = png::Encoder::new(file, WIDTH as u32, HEIGHT as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        let raw: Vec<u8> = fb
            .pixels
            .iter()
            .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
            .collect();
        w.write_image_data(&raw).unwrap();
        drop(w);
        let (pw, ph, px) = load_png_rgb(&path).unwrap();
        assert_eq!((pw, ph), (WIDTH, HEIGHT));
        assert_eq!(px, golden);
        let ppm = dir.join("a.ppm");
        write_diff_ppm(&fb, &golden, &ppm).unwrap();
        assert_eq!(
            std::fs::metadata(&ppm).unwrap().len() as usize,
            "P6\n256 240\n255\n".len() + WIDTH * HEIGHT * 3
        );
    }

    #[test]
    fn dossier_golden() {
        let d = golden_dir("ddragon");
        assert!(d.ends_with("tests-data/golden/ddragon"));
    }
}
