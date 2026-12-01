//! Bus principal (CPU m6809). spec: docs/spec/01-memory-map-main.md

use crate::hw::Hw;
use crate::main_io::{ack, read_port, write_bankswitch, write_scroll_lo};
use dd_m6809::Bus;

pub struct MainBus<'a> {
    pub hw: &'a mut Hw,
    rom: &'a [u8],
}

impl<'a> MainBus<'a> {
    pub fn new(hw: &'a mut Hw, rom: &'a [u8]) -> Self {
        Self { hw, rom }
    }
}

impl Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.hw.ram[addr as usize],
            0x1000..=0x11FF => self.hw.palette[(addr - 0x1000) as usize],
            0x1200..=0x13FF => self.hw.palette_ext[(addr - 0x1200) as usize],
            0x1400..=0x17FF => 0x00, // unmapped
            0x1800..=0x1FFF => self.hw.fg_ram[(addr - 0x1800) as usize],
            0x2000..=0x27FF => {
                if !self.hw.sub_suspended() {
                    0xFF
                } else {
                    self.hw.com_ram[(addr & 0x1FF) as usize]
                }
            }
            0x2800..=0x2FFF => self.hw.sprite_ram[(addr - 0x2800) as usize],
            0x3000..=0x37FF => self.hw.bg_ram[(addr - 0x3000) as usize],
            0x3800..=0x3804 => read_port(addr, self.hw),
            0x3805..=0x3807 => 0x00, // unmapped
            0x380B..=0x380F => ack(addr, 0xFF, self.hw),
            0x4000..=0x7FFF => {
                let offset = (self.hw.rom_bank as usize) * 0x4000 + ((addr - 0x4000) as usize);
                self.rom[0x10000 + offset]
            }
            0x8000..=0xFFFF => self.rom[addr as usize],
            _ => 0x00, // unmapped / I/O not yet implemented
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr {
            0x0000..=0x0FFF => self.hw.ram[addr as usize] = data,
            0x1000..=0x11FF => self.hw.palette[(addr - 0x1000) as usize] = data,
            0x1200..=0x13FF => self.hw.palette_ext[(addr - 0x1200) as usize] = data,
            0x1400..=0x17FF => {} // unmapped
            0x1800..=0x1FFF => self.hw.fg_ram[(addr - 0x1800) as usize] = data,
            0x2000..=0x27FF => {
                if !self.hw.sub_suspended() {
                    // write ignored when MCU is running
                } else {
                    self.hw.com_ram[(addr & 0x1FF) as usize] = data;
                }
            }
            0x2800..=0x2FFF => self.hw.sprite_ram[(addr - 0x2800) as usize] = data,
            0x3000..=0x37FF => self.hw.bg_ram[(addr - 0x3000) as usize] = data,
            0x3808 => write_bankswitch(data, self.hw),
            0x3809 | 0x380A => write_scroll_lo(addr, data, self.hw),
            0x380B..=0x380F => {
                ack(addr, data, self.hw);
            }
            _ => {} // unmapped / I/O not yet implemented / ROM writes ignored
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_common::Dips;

    fn make_rom() -> Vec<u8> {
        let mut rom = vec![0u8; 0x30000];
        for (i, byte) in rom.iter_mut().enumerate() {
            *byte = (i >> 12) as u8;
        }
        rom
    }

    #[test]
    fn test_rom_fixed_region() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // 0x8000 -> rom[0x8000] = (0x8000 >> 12) = 0x08
        assert_eq!(bus.read(0x8000), 0x08);
        // 0xFFFF -> rom[0xFFFF] = (0xFFFF >> 12) = 0x0F
        assert_eq!(bus.read(0xFFFF), 0x0F);
    }

    #[test]
    fn test_rom_banked_region() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // bank 0: 0x4000 -> rom[0x10000 + 0] = (0x10000 >> 12) = 0x10
        bus.hw.rom_bank = 0;
        assert_eq!(bus.read(0x4000), 0x10);

        // bank 1: 0x4000 -> rom[0x10000 + 0x4000] = (0x14000 >> 12) = 0x14
        bus.hw.rom_bank = 1;
        assert_eq!(bus.read(0x4000), 0x14);

        // bank 7: 0x4000 -> rom[0x10000 + 0x28000] = (0x38000 >> 12) = 0x2C
        bus.hw.rom_bank = 7;
        assert_eq!(bus.read(0x4000), 0x2C);
    }

    #[test]
    fn test_ram_write_read() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // write at low boundary
        bus.write(0x0000, 0xAA);
        assert_eq!(bus.read(0x0000), 0xAA);

        // write at high boundary
        bus.write(0x0FFF, 0xBB);
        assert_eq!(bus.read(0x0FFF), 0xBB);
    }

    #[test]
    fn test_palette_write_read() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // low boundary
        bus.write(0x1000, 0xCC);
        assert_eq!(bus.read(0x1000), 0xCC);

        // high boundary
        bus.write(0x11FF, 0xDD);
        assert_eq!(bus.read(0x11FF), 0xDD);
    }

    #[test]
    fn test_palette_ext_write_read() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // low boundary
        bus.write(0x1200, 0xEE);
        assert_eq!(bus.read(0x1200), 0xEE);

        // high boundary
        bus.write(0x13FF, 0xFF);
        assert_eq!(bus.read(0x13FF), 0xFF);
    }

    #[test]
    fn test_fg_ram_write_read() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // low boundary
        bus.write(0x1800, 0x11);
        assert_eq!(bus.read(0x1800), 0x11);

        // high boundary
        bus.write(0x1FFF, 0x22);
        assert_eq!(bus.read(0x1FFF), 0x22);
    }

    #[test]
    fn test_sprite_ram_write_read() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // low boundary
        bus.write(0x2800, 0x33);
        assert_eq!(bus.read(0x2800), 0x33);

        // high boundary
        bus.write(0x2FFF, 0x44);
        assert_eq!(bus.read(0x2FFF), 0x44);
    }

    #[test]
    fn test_bg_ram_write_read() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // low boundary
        bus.write(0x3000, 0x55);
        assert_eq!(bus.read(0x3000), 0x55);

        // high boundary
        bus.write(0x37FF, 0x66);
        assert_eq!(bus.read(0x37FF), 0x66);
    }

    #[test]
    fn test_unmapped_read_returns_zero() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        assert_eq!(bus.read(0x1400), 0x00);
    }

    #[test]
    fn test_rom_write_ignored() {
        let rom = make_rom();
        let mut hw = Hw::new(Dips::default());
        let mut bus = MainBus::new(&mut hw, &rom);

        // write to ROM region should not change read value
        bus.write(0x8000, 0xFF);
        assert_eq!(bus.read(0x8000), 0x08);
    }
}
