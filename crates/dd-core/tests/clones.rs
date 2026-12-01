//! Démarrage de tous les sets pris en charge et écran retourné (`#[ignore]`, nécessite `dd.toml`). spec: tasks/T902.md

use std::path::Path;

use dd_cart::config::Config;
use dd_cart::game::load_game;
use dd_cart::romsets_data::SETS;
use dd_common::Dips;
use dd_core::Machine;

fn write_png(path: &Path, pixels: &[u32]) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), 256, 240);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    let data: Vec<u8> = pixels
        .iter()
        .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
        .collect();
    w.write_image_data(&data).unwrap();
}

fn config() -> (Config, std::path::PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let saves = root.join("saves");
    std::fs::create_dir_all(&saves).unwrap();
    (Config::load(&root.join("dd.toml")).expect("dd.toml"), saves)
}

#[test]
#[ignore]
fn clones_600_trames() {
    let (cfg, saves) = config();
    let mut echecs = Vec::new();
    println!("{:<14} etat", "set");
    for set in SETS.iter().filter(|s| s.supported()) {
        let game = match load_game(&cfg, set.name) {
            Ok(g) => g,
            Err(e) => {
                println!("{:<14} ROM absentes ou invalides ({e})", set.name);
                continue;
            }
        };
        let mut m = Machine::new(game);
        let mut etat = "OK".to_string();
        for frame in 1..=600 {
            m.run_frame();
            if let Some(f) = m.fault() {
                etat = format!("ECHEC trame {frame} : {f}");
                break;
            }
        }
        write_png(
            &saves.join(format!("clone_{}.png", set.name)),
            &m.framebuffer().pixels,
        );
        println!("{:<14} {etat}", set.name);
        if etat != "OK" {
            echecs.push(set.name);
        }
    }
    assert!(echecs.is_empty(), "sets en échec : {echecs:?}");
}

#[test]
#[ignore]
fn ecran_retourne_600_trames() {
    let (cfg, saves) = config();
    let mut m = Machine::new(load_game(&cfg, "ddragon").expect("ROM ddragon"));
    // DSW0 bit 7 à 0 : « Écran retourné : Oui » (dips.rs).
    m.set_dips(Dips {
        dsw0: 0x7F,
        dsw1: 0xFF,
    });
    m.reset();
    for _ in 0..600 {
        m.run_frame();
    }
    assert!(m.fault().is_none(), "{:?}", m.fault());
    write_png(&saves.join("flip_600.png"), &m.framebuffer().pixels);
}
