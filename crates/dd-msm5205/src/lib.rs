//! OKI MSM5205 (ADPCM 4 bits). spec: docs/spec/03-audio.md §MSM5205
//! Types GELÉS ; les méthodes sont à écrire (carte T401).
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Msm5205 {
    /// Quartet en attente (4 bits).
    pub data: u8,
    /// Broche RESET.
    pub reset: bool,
    /// Signal 12 bits signé, -2048..=2047.
    pub signal: i16,
    /// Index de pas, 0..=48.
    pub step: u8,
}
