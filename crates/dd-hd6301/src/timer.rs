//! Timer 1 du HD63701Y0 : compteur, comparaison OCR, interruptions.
//! spec: docs/spec/11-hd63701.md §Timer 1

use serde::{Deserialize, Serialize};

/// Bits de TCSR (Timer Control and Status Register).
pub const ICF: u8 = 0x80; // Input Capture Flag
pub const OCF: u8 = 0x40; // Output Compare Flag
pub const TOF: u8 = 0x20; // Timer Overflow Flag
pub const EICI: u8 = 0x10; // Enable Interrupt on Input Capture
pub const EOCI: u8 = 0x08; // Enable Interrupt on Output Compare
pub const ETOI: u8 = 0x04; // Enable Interrupt on Timer Overflow
pub const IEDG: u8 = 0x02; // Input Edge Select
pub const OLVL: u8 = 0x01; // Output Level

/// Vecteurs d'interruption timer.
pub const IRQ_OCI: u16 = 0xFFF4; // Output Compare Interrupt
pub const IRQ_TOI: u16 = 0xFFF2; // Timer Overflow Interrupt

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timer {
    /// Compteur 16 bits.
    counter: u16,
    /// Registre de comparaison (Output Compare Register).
    ocr: u16,
    /// Registre de contrôle et statut du timer.
    tcsr: u8,
    /// Drapeau : TCSR a été lu depuis le dernier OCF.
    ocf_read: bool,
    /// Drapeau : TCSR a été lu depuis le dernier TOF.
    tof_read: bool,
    /// Octet mémorisé lors de l'écriture du compteur (haute partie).
    latch09: u8,
}

impl Timer {
    pub fn new() -> Self {
        Self {
            counter: 0,
            ocr: 0xFFFF,
            tcsr: 0,
            ocf_read: false,
            tof_read: false,
            latch09: 0,
        }
    }

    /// Avance le compteur de `cycles` cycles E.
    pub fn advance(&mut self, cycles: u32) {
        let old_counter = self.counter;
        // Calculer la nouvelle valeur du compteur (avec wrap-around).
        let new_counter = ((old_counter as u32) + cycles) & 0xFFFF;

        // Détection de TOF : passage par 0xFFFF -> 0x0000.
        if (old_counter as u32) + cycles >= 0x10000 {
            self.tcsr |= TOF;
            self.tof_read = false;
        }

        // Détection d'OCF : le compteur a atteint ou franchi OCR.
        // Une fois par tour, même si la valeur est franchie en un seul pas.
        if (old_counter as u32) <= (self.ocr as u32) && new_counter >= self.ocr.into() {
            self.tcsr |= OCF;
            self.ocf_read = false;
        }

        self.counter = new_counter as u16;
    }

    /// Lit un registre du timer.
    pub fn read(&mut self, reg: u8) -> u8 {
        match reg {
            0x08 => {
                // Lecture de TCSR : mémorise que les flags ont été lus.
                if (self.tcsr & OCF) != 0 {
                    self.ocf_read = true;
                }
                if (self.tcsr & TOF) != 0 {
                    self.tof_read = true;
                }
                self.tcsr
            }
            0x09 => {
                // Lecture de CH : efface TOF si il avait été lu.
                if self.tof_read && (self.tcsr & TOF) != 0 {
                    self.tcsr &= !TOF;
                }
                (self.counter >> 8) as u8
            }
            0x0A => {
                // Lecture de CL.
                self.counter as u8
            }
            0x0B => {
                // Lecture de OCRH.
                (self.ocr >> 8) as u8
            }
            0x0C => {
                // Lecture de OCRL.
                self.ocr as u8
            }
            _ => 0xFF,
        }
    }

    /// Écrit un registre du timer.
    pub fn write(&mut self, reg: u8, data: u8) {
        match reg {
            0x08 => {
                // Écriture de TCSR : seuls les bits 0-4 sont modifiables.
                let mask = EICI | EOCI | ETOI | IEDG | OLVL;
                self.tcsr = (self.tcsr & !mask) | (data & mask);
            }
            0x09 => {
                // Écriture de CH : mémorise l'octet, initialise le compteur.
                self.latch09 = data;
                self.counter = 0xFFF8;
            }
            0x0A => {
                // Écriture de CL : complète la valeur du compteur.
                self.counter = ((self.latch09 as u16) << 8) | (data as u16);
            }
            0x0B => {
                // Écriture de OCRH : efface OCF si il avait été lu.
                if self.ocf_read && (self.tcsr & OCF) != 0 {
                    self.tcsr &= !OCF;
                }
                let high = data as u16;
                let low = self.ocr & 0xFF;
                self.ocr = (high << 8) | low;
            }
            0x0C => {
                // Écriture de OCRL : efface OCF si il avait été lu.
                if self.ocf_read && (self.tcsr & OCF) != 0 {
                    self.tcsr &= !OCF;
                }
                let high = self.ocr & 0xFF00;
                let low = data as u16;
                self.ocr = high | low;
            }
            _ => {}
        }
    }

    /// Vérifie si une interruption timer doit être déclenchée.
    pub fn irq(&self) -> Option<u16> {
        // Priorité : OCI avant TOI.
        if (self.tcsr & EOCI) != 0 && (self.tcsr & OCF) != 0 {
            return Some(IRQ_OCI);
        }
        if (self.tcsr & ETOI) != 0 && (self.tcsr & TOF) != 0 {
            return Some(IRQ_TOI);
        }
        None
    }

    /// Accès direct au compteur (pour les tests).
    pub fn counter(&self) -> u16 {
        self.counter
    }

    /// Accès direct à OCR (pour les tests).
    pub fn ocr(&self) -> u16 {
        self.ocr
    }

    /// Accès direct à TCSR (pour les tests).
    pub fn tcsr(&self) -> u8 {
        self.tcsr
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reset_state() {
        let t = Timer::new();
        assert_eq!(t.counter(), 0);
        assert_eq!(t.ocr(), 0xFFFF);
        assert_eq!(t.tcsr(), 0);
    }

    #[test]
    fn test_ocf_on_reach() {
        let mut t = Timer::new();
        // OCR = 16 (0x0010)
        t.write(0x0B, 0x00);
        t.write(0x0C, 0x10);

        // Avancer de 15 cycles : pas encore OCF.
        t.advance(15);
        assert_eq!(t.tcsr() & OCF, 0);

        // Un cycle de plus : OCF doit se déclencher.
        t.advance(1);
        assert_ne!(t.tcsr() & OCF, 0);
    }

    #[test]
    fn test_tof_on_overflow() {
        let mut t = Timer::new();
        // Avancer de 0x10000 cycles depuis 0 : TOF doit se déclencher.
        t.advance(0x10000);
        assert_ne!(t.tcsr() & TOF, 0);
    }

    #[test]
    fn test_ocf_on_skip() {
        let mut t = Timer::new();
        // OCR = 5
        t.write(0x0B, 0x00);
        t.write(0x0C, 0x05);

        // Avancer de 12 cycles d'un coup : OCF doit se déclencher.
        t.advance(12);
        assert_ne!(t.tcsr() & OCF, 0);
    }

    #[test]
    fn test_ocf_clear() {
        let mut t = Timer::new();
        // OCR = 5
        t.write(0x0B, 0x00);
        t.write(0x0C, 0x05);

        // Déclencher OCF.
        t.advance(10);
        assert_ne!(t.tcsr() & OCF, 0);

        // Lire TCSR (marque ocf_read).
        let _ = t.read(0x08);

        // Écrire OCR : OCF doit être effacé.
        t.write(0x0C, 0x10);
        assert_eq!(t.tcsr() & OCF, 0);
    }

    #[test]
    fn test_ocf_not_cleared_without_read() {
        let mut t = Timer::new();
        // OCR = 5
        t.write(0x0B, 0x00);
        t.write(0x0C, 0x05);

        // Déclencher OCF.
        t.advance(10);
        assert_ne!(t.tcsr() & OCF, 0);

        // Écrire OCR sans avoir lu TCSR : OCF reste.
        t.write(0x0C, 0x10);
        assert_ne!(t.tcsr() & OCF, 0);
    }

    #[test]
    fn test_tof_clear() {
        let mut t = Timer::new();
        // Déclencher TOF.
        t.advance(0x10000);
        assert_ne!(t.tcsr() & TOF, 0);

        // Lire TCSR (marque tof_read).
        let _ = t.read(0x08);

        // Lire CH : TOF doit être effacé.
        let _ = t.read(0x09);
        assert_eq!(t.tcsr() & TOF, 0);
    }

    #[test]
    fn test_irq_oci() {
        let mut t = Timer::new();
        // OCR = 5
        t.write(0x0B, 0x00);
        t.write(0x0C, 0x05);

        // Activer EOCI.
        t.write(0x08, EOCI);

        // Déclencher OCF.
        t.advance(10);

        // Vérifier l'interruption.
        assert_eq!(t.irq(), Some(IRQ_OCI));
    }

    #[test]
    fn test_irq_toi() {
        let mut t = Timer::new();
        // Activer ETOI.
        t.write(0x08, ETOI);

        // Déclencher TOF.
        t.advance(0x10000);

        // Vérifier l'interruption.
        assert_eq!(t.irq(), Some(IRQ_TOI));
    }

    #[test]
    fn test_irq_priority() {
        let mut t = Timer::new();
        // OCR = 5
        t.write(0x0B, 0x00);
        t.write(0x0C, 0x05);

        // Activer EOCI et ETOI.
        t.write(0x08, EOCI | ETOI);

        // Déclencher OCF et TOF (en avançant beaucoup).
        t.advance(0x10005);

        // OCI doit avoir priorité sur TOI.
        assert_eq!(t.irq(), Some(IRQ_OCI));
    }

    #[test]
    fn test_counter_write() {
        let mut t = Timer::new();
        // Écrire le compteur : 0x1234
        t.write(0x09, 0x12);
        assert_eq!(t.counter(), 0xFFF8); // Après écriture de CH seul.

        t.write(0x0A, 0x34);
        assert_eq!(t.counter(), 0x1234); // Après écriture de CL.
    }
}
