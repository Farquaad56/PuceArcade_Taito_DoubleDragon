//! Mémoire interne, registres et port 6 du HD63701Y0.
//! spec: docs/spec/11-hd63701.md §Mémoire interne + §Registres émulés

use crate::bus::{Bus, McuBus};
use crate::regs::Core;
use crate::timer::Timer;
use serde::{Deserialize, Serialize};

/// Mémoire et registres internes du microcontrôleur.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Internal {
    /// RAM interne de 256 octets (adresses 0x0040-0x013F).
    pub ram: Vec<u8>,
    /// Registres internes (adresses 0x0000-0x0027), 40 octets.
    pub regs: Vec<u8>,
    /// Direction du port 6 (registre 0x16) : 1 = sortie, 0 = entrée.
    pub ddr6: u8,
    /// Données du port 6 (registre 0x17).
    pub p6_data: u8,
    /// Bits posés au premier accès à chaque registre inconnu (bit n = registre n).
    pub unknown_regs: u64,
    /// Timer 1.
    pub timer: Timer,
}

impl Internal {
    pub fn new() -> Self {
        Self {
            ram: vec![0; 256],
            regs: vec![0; 0x28],
            ddr6: 0,
            p6_data: 0,
            unknown_regs: 0,
            timer: Timer::new(),
        }
    }

    /// Calcule les broches du port 6 : (donnée & DDR) | !DDR.
    fn port6_pins(&self) -> u8 {
        (self.p6_data & self.ddr6) | (!self.ddr6)
    }
}

impl Default for Internal {
    fn default() -> Self {
        Self::new()
    }
}

/// Microcontrôleur HD63701Y0 complet : cœur CPU + mémoire interne + ROM + bus externe.
pub struct Mcu<B: McuBus> {
    pub core: Core,
    internal: Internal,
    rom: Vec<u8>,
    pub ext: B,
}

impl<B: McuBus> Mcu<B> {
    /// Crée un microcontrôleur avec la ROM donnée et le bus externe fourni.
    pub fn new(rom: &[u8], ext: B) -> Self {
        let core = Core::new();
        let internal = Internal::new();
        Self {
            core,
            internal,
            rom: rom.to_vec(),
            ext,
        }
    }

    /// Réinitialise le microcontrôleur (charge le vecteur de reset).
    pub fn reset(&mut self) {
        let mut view = View {
            io: &mut self.internal,
            rom: &self.rom,
            ext: &mut self.ext,
        };
        crate::exec::reset(&mut self.core, &mut view);
    }

    /// Exécute une instruction et retourne le nombre de cycles.
    pub fn step(&mut self) -> u32 {
        let mut view = View {
            io: &mut self.internal,
            rom: &self.rom,
            ext: &mut self.ext,
        };
        let cycles = crate::exec::step(&mut self.core, &mut view);
        // Avancer le timer de 1 par cycle E (après chaque step).
        self.internal.timer.advance(cycles);
        cycles
    }

    /// Accès direct à la RAM interne (pour les tests).
    pub fn ram(&self) -> &[u8] {
        &self.internal.ram
    }

    /// Accès direct aux registres internes (pour les tests).
    pub fn regs(&self) -> &[u8] {
        &self.internal.regs
    }

    /// Bits des registres inconnus accédés.
    pub fn unknown_regs(&self) -> u64 {
        self.internal.unknown_regs
    }
}

/// Vue privée du bus pour le cœur d'exécution, route les adresses selon la spec.
struct View<'a, B: McuBus> {
    io: &'a mut Internal,
    rom: &'a [u8],
    ext: &'a mut B,
}

impl<B: McuBus> Bus for View<'_, B> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            // Registres internes (0x0000-0x0027)
            0x0000..=0x0027 => {
                let reg = addr as usize;
                if reg == 0x16 {
                    // DDR6 : lecture retourne 0xFF (write-only)
                    return 0xFF;
                }
                if reg == 0x17 {
                    // P6 : lecture = donnée | !DDR (entrées à 1)
                    let ddr = self.io.ddr6;
                    return (self.io.p6_data & ddr) | (!ddr);
                }
                // Timer registers: TCSR(08), FRC(09/0A), OCR(0B/0C)
                if (0x08..=0x0C).contains(&reg) {
                    return self.io.timer.read(reg as u8);
                }
                // Autres registres : mémoire simple, noter l'accès inconnu
                if reg < 64 {
                    self.io.unknown_regs |= 1 << reg;
                }
                self.io.regs[reg]
            }
            // Externe (0x0028-0x003F)
            0x0028..=0x003F => self.ext.ext_read(addr),
            // RAM interne (0x0040-0x013F)
            0x0040..=0x013F => {
                let offset = (addr - 0x0040) as usize;
                self.io.ram[offset]
            }
            // Externe (0x0140-0xBFFF)
            0x0140..=0xBFFF => self.ext.ext_read(addr),
            // ROM interne (0xC000-0xFFFF)
            0xC000..=0xFFFF => {
                let offset = (addr - 0xC000) as usize;
                if offset < self.rom.len() {
                    self.rom[offset]
                } else {
                    0xFF
                }
            }
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr {
            // Registres internes (0x0000-0x0027)
            0x0000..=0x0027 => {
                let reg = addr as usize;
                if reg == 0x16 {
                    // DDR6 : si la valeur CHANGE, appeler port6_out
                    if self.io.ddr6 != data {
                        self.io.ddr6 = data;
                        self.ext.port6_out(self.io.port6_pins());
                    }
                    return;
                }
                if reg == 0x17 {
                    // P6 : mémoriser puis appeler port6_out à chaque écriture
                    self.io.p6_data = data;
                    self.ext.port6_out(self.io.port6_pins());
                    return;
                }
                // Timer registers: TCSR(08), FRC(09/0A), OCR(0B/0C)
                if (0x08..=0x0C).contains(&reg) {
                    self.io.timer.write(reg as u8, data);
                    return;
                }
                // Autres registres : mémoire simple, noter l'accès inconnu
                if reg < 64 {
                    self.io.unknown_regs |= 1 << reg;
                }
                self.io.regs[reg] = data;
            }
            // Externe (0x0028-0x003F)
            0x0028..=0x003F => self.ext.ext_write(addr, data),
            // RAM interne (0x0040-0x013F)
            0x0040..=0x013F => {
                let offset = (addr - 0x0040) as usize;
                self.io.ram[offset] = data;
            }
            // Externe (0x0140-0xBFFF)
            0x0140..=0xBFFF => self.ext.ext_write(addr, data),
            // ROM interne (0xC000-0xFFFF) : écriture ignorée
            0xC000..=0xFFFF => {}
        }
    }

    fn internal_irq(&mut self) -> Option<u16> {
        self.io.timer.irq()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bus externe de test qui enregistre les appels.
    struct TestBus {
        pub reads: Vec<u16>,
        pub writes: Vec<(u16, u8)>,
        pub port6_calls: Vec<u8>,
        pub read_value: u8,
    }

    impl TestBus {
        fn new() -> Self {
            Self {
                reads: vec![],
                writes: vec![],
                port6_calls: vec![],
                read_value: 0xAA,
            }
        }
    }

    impl McuBus for TestBus {
        fn ext_read(&mut self, addr: u16) -> u8 {
            self.reads.push(addr);
            self.read_value
        }

        fn ext_write(&mut self, addr: u16, data: u8) {
            self.writes.push((addr, data));
        }

        fn port6_out(&mut self, pins: u8) {
            self.port6_calls.push(pins);
        }
    }

    #[test]
    fn test_reset_vector() {
        // ROM de 16 Ko avec vecteur FFFE = C0 00 → PC doit être 0xC000 après reset
        let mut rom = vec![0xFF; 16 * 1024];
        rom[0x3FFE] = 0xC0; // high byte of vector at FFFE
        rom[0x3FFF] = 0x00; // low byte

        let ext = TestBus::new();
        let mut mcu = Mcu::new(&rom, ext);
        mcu.reset();
        assert_eq!(mcu.core.pc, 0xC000);
    }

    #[test]
    fn test_internal_ram() {
        let rom = vec![0xFF; 16 * 1024];
        let ext = TestBus::new();
        let mut mcu = Mcu::new(&rom, ext);

        // Write to internal RAM at 0x0040
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x0040, 0x5A);
        }

        // Read it back
        let val;
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            val = view.read(0x0040);
        }
        assert_eq!(val, 0x5A);

        // Write to ROM area should be ignored
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0xC000, 0x12);
        }
        let rom_val;
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            rom_val = view.read(0xC000);
        }
        assert_eq!(rom_val, 0xFF); // unchanged
    }

    #[test]
    fn test_external_access() {
        let rom = vec![0xFF; 16 * 1024];
        let ext = TestBus::new();
        let mut mcu = Mcu::new(&rom, ext);

        // Write to external area 0x8005
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x8005, 0x42);
        }
        assert_eq!(mcu.ext.writes.len(), 1);
        assert_eq!(mcu.ext.writes[0], (0x8005, 0x42));

        // Read from external area 0x0140
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.read(0x0140);
        }
        assert_eq!(mcu.ext.reads.len(), 1);
        assert_eq!(mcu.ext.reads[0], 0x0140);

        // Read from register area that maps to external (0x0030)
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.read(0x0030);
        }
        assert_eq!(mcu.ext.reads.len(), 2);
        assert_eq!(mcu.ext.reads[1], 0x0030);
    }

    #[test]
    fn test_port6_ddr_change() {
        let rom = vec![0xFF; 16 * 1024];
        let ext = TestBus::new();
        let mut mcu = Mcu::new(&rom, ext);

        // DDR6 := 0xFF → port6_out(0x00) because p6_data is 0 and ddr was 0
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x16, 0xFF);
        }
        assert_eq!(mcu.ext.port6_calls.len(), 1);
        assert_eq!(mcu.ext.port6_calls[0], 0x00);

        // P6 := 0x02 → port6_out(0x02) because ddr is now 0xFF
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x17, 0x02);
        }
        assert_eq!(mcu.ext.port6_calls.len(), 2);
        assert_eq!(mcu.ext.port6_calls[1], 0x02);

        // DDR6 := 0xFF again → no call (value didn't change)
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x16, 0xFF);
        }
        assert_eq!(mcu.ext.port6_calls.len(), 2);
    }

    #[test]
    fn test_port6_ddr_mask() {
        let rom = vec![0xFF; 16 * 1024];
        let ext = TestBus::new();
        let mut mcu = Mcu::new(&rom, ext);

        // DDR6 = 0x03 (bits 0-1 are outputs)
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x16, 0x03);
        }
        assert_eq!(mcu.ext.port6_calls.len(), 1);
        assert_eq!(mcu.ext.port6_calls[0], 0xFC); // !ddr = 0xFC

        // P6 := 0x01 → port6_out(0xFD) because (0x01 & 0x03) | 0xFC = 0x01 | 0xFC = 0xFD
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x17, 0x01);
        }
        assert_eq!(mcu.ext.port6_calls.len(), 2);
        assert_eq!(mcu.ext.port6_calls[1], 0xFD);

        // Read P6 with DDR6=0 → should return 0xFF (all inputs high)
        let p6_val;
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.write(0x16, 0x00);
            p6_val = view.read(0x17);
        }
        assert_eq!(p6_val, 0xFF);
    }

    #[test]
    fn test_unknown_regs() {
        let rom = vec![0xFF; 16 * 1024];
        let ext = TestBus::new();
        let mut mcu = Mcu::new(&rom, ext);

        // Read register 0x14 (bit 20 in unknown_regs)
        {
            let mut view = View {
                io: &mut mcu.internal,
                rom: &mcu.rom,
                ext: &mut mcu.ext,
            };
            view.read(0x14);
        }

        assert!(mcu.unknown_regs() & (1 << 20) != 0);
    }
}
