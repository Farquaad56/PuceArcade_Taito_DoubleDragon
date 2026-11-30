//! Utilitaires de test : RAM plate 64 Ko pour les bancs CPU.

use crate::Bus;

pub struct Ram(pub Vec<u8>);

impl Default for Ram {
    fn default() -> Self {
        Self(vec![0; 0x1_0000])
    }
}

impl Bus for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.0[usize::from(addr)]
    }
    fn write(&mut self, addr: u16, data: u8) {
        self.0[usize::from(addr)] = data;
    }
}

impl Ram {
    pub fn load(&mut self, org: u16, bytes: &[u8]) {
        for (i, &b) in bytes.iter().enumerate() {
            let addr = org + i as u16;
            self.0[usize::from(addr)] = b;
        }
    }
}
