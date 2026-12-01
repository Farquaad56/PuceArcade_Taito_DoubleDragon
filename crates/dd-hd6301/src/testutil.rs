//! Bus de test : 64 Ko de RAM plate, pour les tests unitaires CPU.

use crate::bus::Bus;

#[allow(dead_code)]
pub struct Ram(pub Vec<u8>);

impl Default for Ram {
    fn default() -> Self {
        Self(vec![0u8; 65536])
    }
}

impl Bus for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.0[addr as usize]
    }

    fn write(&mut self, addr: u16, data: u8) {
        self.0[addr as usize] = data;
    }
}
