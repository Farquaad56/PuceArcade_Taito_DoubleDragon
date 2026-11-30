//! Base de temps entière : 1 tick = 1 période du quartz principal (12 MHz).
//! spec: docs/spec/00-clock-timing.md

/// Instant ou durée en ticks à 12 MHz.
pub type Tick = u64;

pub const TICK_HZ: u64 = 12_000_000;
/// Un cycle E du HD6309E principal (3 MHz).
pub const MAIN_CYCLE: Tick = 4;
/// Un cycle E du HD63701Y0 (1,5 MHz).
pub const SUB_CYCLE: Tick = 8;
/// Un cycle E du MC6809 son (1,5 MHz).
pub const SOUND_CYCLE: Tick = 8;
/// Une période VCK des MSM5205 : 375 kHz / 48 = 7812,5 Hz.
pub const MSM_VCK: Tick = 32 * 48;
/// Quartz du YM2151 (non multiple de TICK_HZ : voir `ym_clocks_at`).
pub const YM_HZ: u64 = 3_579_545;
/// Un échantillon YM2151 toutes les 64 horloges ; c'est aussi la fréquence de sortie audio.
pub const YM_CLOCKS_PER_SAMPLE: u64 = 64;
pub const AUDIO_HZ: f64 = YM_HZ as f64 / YM_CLOCKS_PER_SAMPLE as f64;

/// Pixel 6 MHz, 384 pixels par ligne.
pub const LINE: Tick = 768;
pub const LINES_PER_FRAME: u64 = 272;
/// Lignes 0..240 visibles ; VBLANK de la ligne 240 à la ligne 271.
pub const VISIBLE_LINES: u64 = 240;
pub const FRAME: Tick = LINE * LINES_PER_FRAME;
pub const REFRESH_HZ: f64 = TICK_HZ as f64 / FRAME as f64;

/// Nombre d'horloges YM2151 écoulées à l'instant `t` (arrondi inférieur, sans dérive).
pub fn ym_clocks_at(t: Tick) -> u64 {
    (u128::from(t) * u128::from(YM_HZ) / u128::from(TICK_HZ)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dividers() {
        assert_eq!(MAIN_CYCLE * 3_000_000, TICK_HZ);
        assert_eq!(SUB_CYCLE * 1_500_000, TICK_HZ);
        assert_eq!(SOUND_CYCLE * 1_500_000, TICK_HZ);
        assert_eq!(MSM_VCK, 1536);
        assert_eq!(FRAME, 208_896);
        assert!((REFRESH_HZ - 57.4449).abs() < 0.0001);
        assert_eq!(ym_clocks_at(TICK_HZ), YM_HZ);
        assert_eq!(ym_clocks_at(TICK_HZ * 3600), YM_HZ * 3600);
    }
}
