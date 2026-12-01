//! Mesure de vitesse et sortie audio (`#[ignore]`, nécessite `dd.toml`). spec: tasks/T901.md

use std::time::Instant;

use dd_cart::config::Config;
use dd_cart::game::load_game;
use dd_common::clock::AUDIO_HZ;
use dd_core::Machine;

const FRAMES: u32 = 3000;
const CIBLE_MS: f64 = 4.0;

/// Fichier WAV mono 16 bits : en-tête de 44 octets puis les échantillons.
fn wav_bytes(samples: &[f32], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    v
}

#[test]
fn entete_wav_de_44_octets() {
    let w = wav_bytes(&[0.0, 1.0, -1.0], 55930);
    assert_eq!(w.len(), 44 + 6);
    assert_eq!(&w[0..4], b"RIFF");
    assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()), 36 + 6);
    assert_eq!(&w[8..16], b"WAVEfmt ");
    assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), 55930);
    assert_eq!(u32::from_le_bytes(w[28..32].try_into().unwrap()), 55930 * 2);
    assert_eq!(&w[36..40], b"data");
    assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()), 6);
    assert_eq!(i16::from_le_bytes([w[46], w[47]]), 32767);
    assert_eq!(i16::from_le_bytes([w[48], w[49]]), -32767);
}

#[test]
#[ignore]
fn vitesse_et_audio() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let saves = root.join("saves");
    std::fs::create_dir_all(&saves).unwrap();
    let cfg = Config::load(&root.join("dd.toml")).expect("dd.toml");
    let mut m = Machine::new(load_game(&cfg, &cfg.game).expect("ROM ddragon"));
    let mut audio: Vec<f32> = Vec::new();
    let mut total = std::time::Duration::ZERO;
    for _ in 0..FRAMES {
        let t = Instant::now();
        m.run_frame();
        total += t.elapsed();
        m.take_audio(&mut audio);
    }
    let ms = total.as_secs_f64() * 1000.0 / f64::from(FRAMES);
    let sat = audio.iter().filter(|s| s.abs() >= 0.999).count();
    let ratio = sat as f64 / audio.len() as f64;
    println!("{FRAMES} trames : {ms:.3} ms par trame (cible < {CIBLE_MS} ms)");
    println!(
        "{} échantillons, {sat} saturés ({:.4} %)",
        audio.len(),
        ratio * 100.0
    );
    let wav = wav_bytes(&audio, AUDIO_HZ.round() as u32);
    std::fs::write(saves.join("audio.wav"), wav).unwrap();
    assert!(
        ratio < 0.01,
        "trop d'échantillons saturés : {:.2} %",
        ratio * 100.0
    );
    assert!(audio.iter().any(|&s| s != 0.0), "audio muet");
    if ms >= CIBLE_MS {
        println!("ATTENTION : au-dessus de la cible de {CIBLE_MS} ms");
    }
}
