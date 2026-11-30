//! Interfaces mémoire.

/// Espace 64 Ko vu par le cœur d'exécution (RAM et registres internes compris).
pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, data: u8);
    /// Vecteur de l'interruption interne demandée et autorisée par son périphérique
    /// (timer : OCI 0xFFF4, TOI 0xFFF2), hors masque I du CPU. None par défaut.
    fn internal_irq(&mut self) -> Option<u16> {
        None
    }
}

/// Ce que la carte fournit au microcontrôleur (hors mémoire interne).
pub trait McuBus {
    /// Accès hors registres, RAM et ROM internes (ici : la RAM partagée en 0x8000-0x81FF).
    fn ext_read(&mut self, addr: u16) -> u8;
    fn ext_write(&mut self, addr: u16, data: u8);
    /// Nouvelle valeur des broches du port 6 : (donnée & DDR) | !DDR.
    fn port6_out(&mut self, pins: u8);
}
