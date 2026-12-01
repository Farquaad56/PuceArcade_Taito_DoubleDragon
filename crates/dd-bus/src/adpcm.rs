//! Lecteur ADPCM (commandes et événement VCK). spec: docs/spec/03-audio.md §Commandes ADPCM, §Événement VCK

use crate::hw::SoundHw;

/// Commande ADPCM écrite à 3800 + offset (offset = 0..7).
pub fn adpcm_command(snd: &mut SoundHw, offset: u8, data: u8) {
    let chip = (offset & 1) as usize;
    match offset >> 1 {
        0 => {
            snd.adpcm[chip].idle = false;
            snd.msm[chip].reset = false;
        }
        1 => {
            snd.adpcm[chip].end = ((data as u32) & 0x7F) << 9;
        }
        2 => {
            snd.adpcm[chip].pos = ((data as u32) & 0x7F) << 9;
        }
        3 => {
            snd.adpcm[chip].idle = true;
            snd.msm[chip].reset = true;
        }
        _ => {}
    }
}

/// Événement VCK pour les deux puces (0 puis 1).
pub fn adpcm_vck(snd: &mut SoundHw, rom: [&[u8]; 2]) {
    for chip in [0usize, 1] {
        let ch = &mut snd.adpcm[chip];
        if ch.pos >= ch.end || ch.pos >= rom[chip].len() as u32 {
            ch.idle = true;
            snd.msm[chip].reset = true;
        } else if let Some(b) = ch.data {
            snd.msm[chip].data = b & 0x0F;
            ch.data = None;
        } else {
            let b = rom[chip][ch.pos as usize];
            ch.pos += 1;
            ch.data = Some(b);
            snd.msm[chip].data = b >> 4;
        }
        snd.msm[chip].clock();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_set_end() {
        let mut snd = SoundHw::new();
        adpcm_command(&mut snd, 2, 0x01);
        assert_eq!(snd.adpcm[0].end, 0x200);
    }

    #[test]
    fn command_set_pos() {
        let mut snd = SoundHw::new();
        adpcm_command(&mut snd, 4, 0x00);
        assert_eq!(snd.adpcm[0].pos, 0);
    }

    #[test]
    fn command_start_playback() {
        let mut snd = SoundHw::new();
        snd.adpcm[0].idle = true;
        snd.msm[0].reset = true;
        adpcm_command(&mut snd, 0, 0);
        assert!(!snd.adpcm[0].idle);
        assert!(!snd.msm[0].reset);
    }

    #[test]
    fn command_stop_playback() {
        let mut snd = SoundHw::new();
        adpcm_command(&mut snd, 6, 0);
        assert!(snd.adpcm[0].idle);
        assert!(snd.msm[0].reset);
    }

    #[test]
    fn command_chip_select() {
        let mut snd = SoundHw::new();
        adpcm_command(&mut snd, 3, 0x01);
        assert_eq!(snd.adpcm[1].end, 0x200);
        assert_eq!(snd.adpcm[0].end, 0);
    }

    #[test]
    fn vck_first_byte() {
        let mut snd = SoundHw::new();
        snd.adpcm[0].end = 0x200;
        snd.adpcm[0].idle = false;
        let rom: [&[u8]; 2] = [vec![0x7F, 0x00].leak(), vec![].leak()];
        adpcm_vck(&mut snd, rom);
        assert_eq!(snd.adpcm[0].data, Some(0x7F));
        assert_eq!(snd.msm[0].data, 7);
        assert_eq!(snd.msm[0].signal, 30);
    }

    #[test]
    fn vck_second_nibble() {
        let mut snd = SoundHw::new();
        snd.adpcm[0].end = 0x200;
        snd.adpcm[0].idle = false;
        snd.adpcm[0].pos = 1;
        snd.adpcm[0].data = Some(0x7F);
        let rom: [&[u8]; 2] = [vec![0x7F, 0x00].leak(), vec![].leak()];
        adpcm_vck(&mut snd, rom);
        assert_eq!(snd.adpcm[0].data, None);
        assert_eq!(snd.msm[0].data, 0x0F);
        assert_eq!(snd.adpcm[0].pos, 1);
    }

    #[test]
    fn vck_next_byte() {
        let mut snd = SoundHw::new();
        snd.adpcm[0].end = 0x200;
        snd.adpcm[0].idle = false;
        snd.adpcm[0].pos = 1;
        snd.adpcm[0].data = None;
        let rom: [&[u8]; 2] = [vec![0x7F, 0x3C].leak(), vec![].leak()];
        adpcm_vck(&mut snd, rom);
        assert_eq!(snd.adpcm[0].pos, 2);
        assert_eq!(snd.adpcm[0].data, Some(0x3C));
    }

    #[test]
    fn vck_end_reached() {
        let mut snd = SoundHw::new();
        snd.adpcm[0].end = 1;
        snd.adpcm[0].pos = 1;
        snd.msm[0].signal = 100;
        let rom: [&[u8]; 2] = [vec![0x7F].leak(), vec![].leak()];
        adpcm_vck(&mut snd, rom);
        assert!(snd.adpcm[0].idle);
        assert!(snd.msm[0].reset);
        assert_eq!(snd.msm[0].signal, 0);
    }

    #[test]
    fn vck_rom_end() {
        let mut snd = SoundHw::new();
        snd.adpcm[0].end = 100;
        snd.adpcm[0].pos = 2;
        let rom: [&[u8]; 2] = [vec![0x7F, 0x3C].leak(), vec![].leak()];
        adpcm_vck(&mut snd, rom);
        assert!(snd.adpcm[0].idle);
    }
}
