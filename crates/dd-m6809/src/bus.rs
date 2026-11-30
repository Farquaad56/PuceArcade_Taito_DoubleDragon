//! Interface entre le CPU et la carte.

/// Espace d'adressage 64 Ko vu par le CPU.
pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, data: u8);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Nmi,
    Firq,
    Irq,
}
