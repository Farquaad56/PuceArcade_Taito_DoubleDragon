//! Démarrage sur les vraies ROM (`#[ignore]`, nécessite `dd.toml`). spec: tasks/T705.md

use std::path::{Path, PathBuf};

use dd_cart::config::Config;
use dd_cart::game::load_game;
use dd_core::Machine;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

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

fn distinct(px: &[u32]) -> usize {
    let mut v = px.to_vec();
    v.sort_unstable();
    v.dedup();
    v.len()
}

#[test]
#[ignore]
fn boot_1200_trames() {
    let root = root();
    let saves = root.join("saves");
    std::fs::create_dir_all(&saves).unwrap();
    let cfg = Config::load(&root.join("dd.toml")).expect("dd.toml");
    let game = load_game(&cfg, &cfg.game).expect("ROM ddragon");
    let mut m = Machine::new(game);
    m.set_trace(true);
    let mut colors600 = 0;
    for frame in 1..=1200 {
        m.run_frame();
        if let Some(f) = m.fault() {
            std::fs::write(saves.join("trace.txt"), m.trace_dump()).unwrap();
            write_png(&saves.join("boot_fail.png"), &m.framebuffer().pixels);
            panic!("trame {frame} : {f}");
        }
        if frame == 600 {
            colors600 = distinct(&m.framebuffer().pixels);
            write_png(&saves.join("boot_600.png"), &m.framebuffer().pixels);
        }
    }
    write_png(&saves.join("boot_1200.png"), &m.framebuffer().pixels);
    println!("unknown_regs = {:#x}", m.mcu_unknown_regs());
    println!("couleurs a la trame 600 : {colors600}");
    assert!(colors600 >= 8, "image trop uniforme : {colors600} couleurs");
}
