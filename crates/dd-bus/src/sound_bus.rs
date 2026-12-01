//! Bus du CPU son (MC6809). spec: docs/spec/03-audio.md.
//! RAM 0x0000-0x0FFF, latch 0x1000, état ADPCM 0x1800, YM2151 0x2800-0x2801,
//! commandes ADPCM 0x3800-0x3807, ROM son 0x8000-0xFFFF.

use crate::adpcm::adpcm_command;
use crate::hw::{Hw, SoundHw};
use dd_m6809::Bus;

pub struct SoundBus<'a> {
    pub hw: &'a mut Hw,
    pub snd: &'a mut SoundHw,
    rom: &'a [u8],
}

impl<'a> SoundBus<'a> {
    pub fn new(hw: &'a mut Hw, snd: &'a mut SoundHw, rom: &'a [u8]) -> Self {
        Self { hw, snd, rom }
    }
}

impl Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.snd.ram[addr as usize],
            0x1000 => {
                let val = self.hw.sound_latch;
                self.hw.sound_pending = false;
                val
            }
            0x1800 => {
                let mut status: u8 = 0x03; // both idle by default
                if !self.snd.adpcm[0].idle {
                    status &= !0x01;
                }
                if !self.snd.adpcm[1].idle {
                    status &= !0x02;
                }
                status
            }
            0x2800 | 0x2801 => self.snd.ym.read((addr & 1) as u8),
            0x8000..=0xFFFF => self.rom[addr as usize],
            _ => 0x00, // unmapped
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr {
            0x0000..=0x0FFF => self.snd.ram[addr as usize] = data,
            0x1000 | 0x1800 => {} // ignored
            0x2800 | 0x2801 => {
                self.snd.ym.write((addr & 1) as u8, data);
            }
            0x3800..=0x3807 => {
                adpcm_command(self.snd, (addr - 0x3800) as u8, data);
            }
            _ => {} // unmapped / ROM writes ignored
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_common::Dips;

    fn make_hw() -> Hw {
        Hw::new(Dips::default())
    }

    fn make_rom() -> Vec<u8> {
        let mut rom = vec![0u8; 0x10000];
        for (i, byte) in rom.iter_mut().enumerate() {
            *byte = (i >> 12) as u8;
        }
        rom
    }

    #[test]
    fn test_ram_write_read() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        // write at low boundary
        bus.write(0x0000, 0xAA);
        assert_eq!(bus.read(0x0000), 0xAA);

        // write at high boundary
        bus.write(0x0FFF, 0xBB);
        assert_eq!(bus.read(0x0FFF), 0xBB);
    }

    #[test]
    fn test_rom_read() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        // 0x8000 -> rom[0x8000] = (0x8000 >> 12) = 0x08
        assert_eq!(bus.read(0x8000), 0x08);
    }

    #[test]
    fn test_sound_latch_read_clears_pending() {
        let mut hw = make_hw();
        hw.sound_latch = 0x33;
        hw.sound_pending = true;
        let mut snd = SoundHw::new();
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        assert_eq!(bus.read(0x1000), 0x33);
        assert!(!bus.hw.sound_pending);
    }

    #[test]
    fn test_adpcm_status_both_idle() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        // both channels idle by default
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        assert_eq!(bus.read(0x1800), 0x03);
    }

    #[test]
    fn test_adpcm_status_channel_not_idle() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        snd.adpcm[0].idle = false; // channel 0 not idle
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        assert_eq!(bus.read(0x1800), 0x02);
    }

    #[test]
    fn test_adpcm_command_set_pos() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        // command 2 (offset 4) sets pos: write(0x3804, 0x01) -> pos = 0x01 << 9 = 0x200
        bus.write(0x3804, 0x01);
        assert_eq!(bus.snd.adpcm[0].pos, 0x200);
    }

    #[test]
    fn test_ym_write_read() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        // write to YM register 0 (address 0x2800)
        bus.write(0x2800, 0x14);
        // read back YM status (register 1 at address 0x2801) - should be 0 at reset
        assert_eq!(bus.read(0x2801), 0);
    }

    #[test]
    fn test_unmapped_read_returns_zero() {
        let mut hw = make_hw();
        let mut snd = SoundHw::new();
        let rom = make_rom();
        let mut bus = SoundBus::new(&mut hw, &mut snd, &rom);

        assert_eq!(bus.read(0x4000), 0);
    }
}
