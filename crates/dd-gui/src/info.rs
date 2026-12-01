//! Description de la carte pour le frontal (`BoardInfo`). spec: tasks/T800.md

use dd_cart::dips::{BANK_NAMES, DIP_SWITCHES};
use dd_cart::romset::RomSet;
use dd_common::clock::{AUDIO_HZ, REFRESH_HZ};
use dd_common::video::{HEIGHT, WIDTH};
use dd_common::Dips;
use puce_jamma::audio::AudioInfo;
use puce_jamma::board::BoardInfo;
use puce_jamma::dips::{DipBank, DipSetting, DipSwitch};
use puce_jamma::video::{Rotation, VideoInfo};

/// Description du jeu pour le frontal : 2 joueurs, 3 boutons, 256x240, mono.
pub fn board_info(set: &RomSet, dips: Dips) -> BoardInfo {
    let values = [dips.dsw0, dips.dsw1];
    BoardInfo {
        system: "Technos / Taito Double Dragon".into(),
        name: set.name.into(),
        title: set.title.into(),
        players: 2,
        buttons: 3,
        video: VideoInfo {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            refresh_hz: REFRESH_HZ,
            aspect: (4, 3),
            rotation: Rotation::Rot0,
        },
        audio: AudioInfo {
            sample_rate: AUDIO_HZ,
            channels: 1,
        },
        dip_banks: BANK_NAMES
            .iter()
            .zip(values)
            .map(|(name, default)| DipBank {
                name: (*name).into(),
                default,
            })
            .collect(),
        dips: DIP_SWITCHES
            .iter()
            .map(|sw| DipSwitch {
                bank: sw.bank,
                mask: sw.mask,
                label: sw.name.into(),
                default: values[sw.bank] & sw.mask,
                settings: sw
                    .options
                    .iter()
                    .map(|&(value, label)| DipSetting {
                        label: label.into(),
                        value,
                    })
                    .collect(),
            })
            .collect(),
        has_analog: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_cart::romset::find_set;

    #[test]
    fn info_ddragon() {
        let set = find_set("ddragon").unwrap();
        let i = board_info(set, Dips::default());
        assert_eq!(i.name, "ddragon");
        assert_eq!((i.players, i.buttons, i.has_analog), (2, 3, false));
        assert_eq!(i.dip_banks.len(), 2);
        assert!(i.dip_banks.iter().all(|b| b.default == 0xFF));
        assert_eq!(i.dips.len(), DIP_SWITCHES.len());
        assert_eq!((i.video.width, i.video.height), (256, 240));
        assert_eq!(i.video.aspect, (4, 3));
        assert_eq!(i.audio.channels, 1);
        assert!(i.dips.iter().all(|d| d.default & !d.mask == 0));
    }
}
