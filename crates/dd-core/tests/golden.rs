//! Comparaison avec les captures MAME (`#[ignore]`, nécessite `dd.toml` et `tests-data/golden/ddragon`).

use dd_cart::config::Config;
use dd_cart::game::load_game;
use dd_core::Machine;
use dd_testkit::golden::{diff_frame, golden_dir, load_png_rgb, write_diff_ppm};

const SEUIL: f64 = 0.01;
const DECALAGES: [i64; 5] = [-2, -1, 0, 1, 2];

#[test]
#[ignore]
fn golden_ddragon() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let saves = root.join("saves");
    std::fs::create_dir_all(&saves).unwrap();
    let cfg = Config::load(&root.join("dd.toml")).expect("dd.toml");

    let mut cibles: Vec<(u64, std::path::PathBuf)> = std::fs::read_dir(golden_dir("ddragon"))
        .expect("dossier golden (voir tools/mame_golden.ps1)")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter_map(|p| {
            let n = p
                .file_stem()?
                .to_str()?
                .strip_prefix('f')?
                .parse::<u64>()
                .ok()?;
            (p.extension()? == "png").then_some((n, p))
        })
        .collect();
    cibles.sort();
    assert!(!cibles.is_empty(), "aucune capture fNNNNNN.png");

    println!(
        "{:>7} {:>8} {:>10} {:>8}",
        "trame", "decalage", "differents", "ratio"
    );
    let mut pire: f64 = 0.0;
    for (n, path) in cibles {
        let (w, h, golden) = load_png_rgb(&path).unwrap();
        let mut best: Option<(i64, usize, f64, Machine)> = None;
        for d in DECALAGES {
            let cible = n as i64 + d;
            if cible < 1 {
                continue;
            }
            let mut m = Machine::new(load_game(&cfg, &cfg.game).expect("ROM ddragon"));
            for _ in 0..cible {
                m.run_frame();
            }
            let diff = diff_frame(m.framebuffer(), &golden, w, h).unwrap();
            if best.as_ref().is_none_or(|b| diff.different < b.1) {
                best = Some((d, diff.different, diff.ratio(), m));
            }
        }
        let (d, different, ratio, m) = best.unwrap();
        println!("{n:>7} {d:>+8} {different:>10} {:>7.3}%", ratio * 100.0);
        write_diff_ppm(
            m.framebuffer(),
            &golden,
            &saves.join(format!("diff_{n:06}.ppm")),
        )
        .unwrap();
        pire = pire.max(ratio);
    }
    assert!(pire <= SEUIL, "ecart maximal {:.2}% > 1%", pire * 100.0);
}
