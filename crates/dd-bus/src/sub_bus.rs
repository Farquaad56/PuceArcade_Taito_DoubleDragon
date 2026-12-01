//! Bus du MCU sprites (HD63701Y0). spec: docs/spec/02-sub-mcu.md.
//! RAM partagée com_ram en 0x8000-0x81FF, port 6 pour NMI et IRQ principal.

use crate::hw::Hw;
use dd_hd6301::McuBus;

pub struct SubBus<'a> {
    pub hw: &'a mut Hw,
}

impl<'a> McuBus for SubBus<'a> {
    fn ext_read(&mut self, addr: u16) -> u8 {
        if (0x8000..=0x81FF).contains(&addr) {
            let offset = (addr - 0x8000) as usize;
            return self.hw.com_ram[offset];
        }
        0x00
    }

    fn ext_write(&mut self, addr: u16, data: u8) {
        if (0x8000..=0x81FF).contains(&addr) {
            let offset = (addr - 0x8000) as usize;
            self.hw.com_ram[offset] = data;
        }
    }

    fn port6_out(&mut self, pins: u8) {
        // Effacer sub_nmi si bit 0 à 0
        if (pins & 0x01) == 0 {
            self.hw.sub_nmi = false;
        }
        // Front montant sur bit 1 -> IRQ principal
        let old_bit1 = (self.hw.sub_port6 & 0x02) != 0;
        let new_bit1 = (pins & 0x02) != 0;
        if !old_bit1 && new_bit1 {
            self.hw.main_irq = true;
        }
        self.hw.sub_port6 = pins;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_common::Dips;

    fn make_hw() -> Hw {
        Hw::new(Dips::default())
    }

    #[test]
    fn ext_write_com_ram_bounds() {
        let mut hw = make_hw();
        let mut bus = SubBus { hw: &mut hw };

        // Écriture dans la plage valide
        bus.ext_write(0x8000, 7);
        assert_eq!(bus.hw.com_ram[0], 7);

        bus.ext_write(0x81FF, 42);
        assert_eq!(bus.hw.com_ram[511], 42);

        // Hors plage : ignorée, lecture retourne 0
        bus.ext_write(0x8200, 99);
        assert_eq!(bus.ext_read(0x8200), 0);
    }

    #[test]
    fn sub_nmi_cleared_by_port6() {
        let mut hw = make_hw();
        // Poser sub_nmi avant de créer le bus
        hw.sub_nmi = true;
        let mut bus = SubBus { hw: &mut hw };

        // port6_out(0x01) : bit 0 à 1, ne l'efface pas
        bus.port6_out(0x01);
        assert!(bus.hw.sub_nmi);

        // port6_out(0x00) : bit 0 à 0, l'efface
        bus.port6_out(0x00);
        assert!(!bus.hw.sub_nmi);
    }

    #[test]
    fn main_irq_on_port6_edge() {
        let mut hw = make_hw();
        let mut bus = SubBus { hw: &mut hw };

        // sub_port6 initial à 0 : front montant sur bit 1 déclenche IRQ
        bus.port6_out(0x03);
        assert!(bus.hw.main_irq);

        // Remettre main_irq à false, pas de nouveau front -> pas d'IRQ
        bus.hw.main_irq = false;
        bus.port6_out(0x03);
        assert!(!bus.hw.main_irq);

        // Front descendant puis montant : IRQ
        bus.port6_out(0x01);
        bus.port6_out(0x03);
        assert!(bus.hw.main_irq);
    }
}
