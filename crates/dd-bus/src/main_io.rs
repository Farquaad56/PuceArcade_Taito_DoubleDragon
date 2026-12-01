//! E/S du bus principal : entrées, DIP, bankswitch, défilement, acquittements.
//! spec: docs/spec/01-memory-map-main.md (3800-380F), docs/spec/06-inputs-dips.md

use crate::hw::Hw;

/// Lecture d'un port d'entrée ou DIP.
pub fn read_port(addr: u16, hw: &mut Hw) -> u8 {
    match addr {
        0x3800 => hw.inputs.p1,
        0x3801 => hw.inputs.p2,
        0x3802 => {
            // EXTRA : bits 0-2 = inputs.extra & 0x07, bit 3 = vblank (actif HAUT),
            // bit 4 = bus sub libre (0 si MCU suspendu, 1 sinon)
            let extra_bits = hw.inputs.extra & 0x07;
            let vblank_bit = if hw.vblank { 0x08 } else { 0 };
            let sub_free_bit = if hw.sub_suspended() { 0 } else { 0x10 };
            extra_bits | vblank_bit | sub_free_bit
        }
        0x3803 => hw.dips.dsw0,
        0x3804 => hw.dips.dsw1,
        _ => unreachable!("read_port called with non-I/O address"),
    }
}

/// Écriture bankswitch (0x3808).
pub fn write_bankswitch(data: u8, hw: &mut Hw) {
    hw.scroll_x_hi = data & 0x01;
    hw.scroll_y_hi = (data >> 1) & 0x01;
    // flip_screen actif à 0
    hw.flip_screen = (data & 0x04) == 0;
    // sub_reset : 0 = MCU maintenu en reset
    hw.sub_reset = (data & 0x08) == 0;
    // sub_halt : 1 = MCU halté
    hw.sub_halt = (data & 0x10) != 0;
    // rom_bank bits 5-7
    hw.rom_bank = (data >> 5) & 0x07;
}

/// Écriture scroll bas (0x3809, 0x380A).
pub fn write_scroll_lo(addr: u16, data: u8, hw: &mut Hw) {
    match addr {
        0x3809 => hw.scroll_x_lo = data,
        0x380A => hw.scroll_y_lo = data,
        _ => unreachable!("write_scroll_lo called with wrong address"),
    }
}

/// Acquittement (lecture ou écriture de 0x380B-0x380F).
/// Applique l'effet et rend 0xFF.
pub fn ack(addr: u16, data: u8, hw: &mut Hw) -> u8 {
    match addr {
        0x380B => hw.main_nmi = false,
        0x380C => hw.main_firq = false,
        0x380D => hw.main_irq = false,
        0x380E => {
            hw.sound_latch = data;
            hw.sound_pending = true;
        }
        0x380F => hw.sub_nmi = true,
        _ => unreachable!("ack called with wrong address"),
    }
    0xFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use dd_common::Dips;

    fn make_hw() -> Hw {
        Hw::new(Dips::default())
    }

    #[test]
    fn test_input_ports_at_rest() {
        let mut hw = make_hw();
        // P1/P2 at rest: all buttons up (active low) = 0xFF
        assert_eq!(read_port(0x3800, &mut hw), 0xFF);
        assert_eq!(read_port(0x3801, &mut hw), 0xFF);
    }

    #[test]
    fn test_extra_at_rest() {
        let mut hw = make_hw();
        // At rest: MCU active (not suspended), no vblank
        // extra_bits=0x07, vblank_bit=0, sub_free_bit=0x10 -> 0x17
        assert_eq!(read_port(0x3802, &mut hw), 0x17);
    }

    #[test]
    fn test_extra_sub_reset_vblank() {
        let mut hw = make_hw();
        // sub_reset=true -> sub_suspended=true -> sub_free_bit=0
        // vblank=true -> vblank_bit=0x08
        hw.sub_reset = true;
        hw.vblank = true;
        assert_eq!(read_port(0x3802, &mut hw), 0x0F);
    }

    #[test]
    fn test_dip_switches() {
        let mut hw = make_hw();
        // Default DIPs are 0xFF
        assert_eq!(read_port(0x3803, &mut hw), 0xFF);
        assert_eq!(read_port(0x3804, &mut hw), 0xFF);

        // Set custom DIP values
        hw.dips.dsw0 = 0xAA;
        hw.dips.dsw1 = 0x55;
        assert_eq!(read_port(0x3803, &mut hw), 0xAA);
        assert_eq!(read_port(0x3804, &mut hw), 0x55);
    }

    #[test]
    fn test_bankswitch_write() {
        let mut hw = make_hw();
        // write(3808, 0xE9): scroll_x_hi=1, scroll_y_hi=0, flip=true (bit2=0),
        // sub_reset=false (bit3=1), sub_halt=false (bit4=0), rom_bank=7 (bits5-7=111)
        write_bankswitch(0xE9, &mut hw);
        assert_eq!(hw.scroll_x_hi, 1);
        assert_eq!(hw.scroll_y_hi, 0);
        assert!(hw.flip_screen);
        assert!(!hw.sub_reset);
        assert!(!hw.sub_halt);
        assert_eq!(hw.rom_bank, 7);
    }

    #[test]
    fn test_bankswitch_write2() {
        let mut hw = make_hw();
        // write(3808, 0x16): scroll_x_hi=0, scroll_y_hi=1, flip=false (bit2=1),
        // sub_reset=true (bit3=0), sub_halt=true (bit4=1), rom_bank=0
        write_bankswitch(0x16, &mut hw);
        assert_eq!(hw.scroll_x_hi, 0);
        assert_eq!(hw.scroll_y_hi, 1);
        assert!(!hw.flip_screen);
        assert!(hw.sub_reset);
        assert!(hw.sub_halt);
        assert_eq!(hw.rom_bank, 0);
    }

    #[test]
    fn test_scroll_lo_write() {
        let mut hw = make_hw();
        write_scroll_lo(0x3809, 0xAB, &mut hw);
        assert_eq!(hw.scroll_x_lo, 0xAB);
        write_scroll_lo(0x380A, 0xCD, &mut hw);
        assert_eq!(hw.scroll_y_lo, 0xCD);
    }

    #[test]
    fn test_ack_clears_nmi() {
        let mut hw = make_hw();
        hw.main_nmi = true;
        let result = ack(0x380B, 0xFF, &mut hw);
        assert_eq!(result, 0xFF);
        assert!(!hw.main_nmi);
    }

    #[test]
    fn test_ack_clears_firq() {
        let mut hw = make_hw();
        hw.main_firq = true;
        ack(0x380C, 0xFF, &mut hw);
        assert!(!hw.main_firq);
    }

    #[test]
    fn test_ack_clears_irq() {
        let mut hw = make_hw();
        hw.main_irq = true;
        let result = ack(0x380D, 0xFF, &mut hw);
        assert_eq!(result, 0xFF);
        assert!(!hw.main_irq);
    }

    #[test]
    fn test_ack_sound_latch() {
        let mut hw = make_hw();
        let result = ack(0x380E, 0x42, &mut hw);
        assert_eq!(result, 0xFF);
        assert_eq!(hw.sound_latch, 0x42);
        assert!(hw.sound_pending);
    }

    #[test]
    fn test_ack_sub_nmi() {
        let mut hw = make_hw();
        ack(0x380F, 0xFF, &mut hw);
        assert!(hw.sub_nmi);
    }
}
