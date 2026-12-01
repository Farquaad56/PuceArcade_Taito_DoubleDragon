//! T306 — Timer 1 : compteur, comparaison, interruptions.
//! spec: docs/spec/11-hd63701.md §Timer 1

use dd_hd6301::bus::McuBus;
use dd_hd6301::internal::Mcu;

/// Bus externe de test qui enregistre les appels.
struct TestBus {
    pub reads: Vec<u16>,
    pub writes: Vec<(u16, u8)>,
    pub port6_calls: Vec<u8>,
}

impl TestBus {
    fn new() -> Self {
        Self {
            reads: vec![],
            writes: vec![],
            port6_calls: vec![],
        }
    }
}

impl McuBus for TestBus {
    fn ext_read(&mut self, addr: u16) -> u8 {
        self.reads.push(addr);
        0xFF
    }

    fn ext_write(&mut self, addr: u16, data: u8) {
        self.writes.push((addr, data));
    }

    fn port6_out(&mut self, pins: u8) {
        self.port6_calls.push(pins);
    }
}

/// Programme qui configure le timer (OCR=30, EOCI) puis boucle.
/// Le vecteur OCI doit être pris quand OCF se déclenche.
#[test]
fn test_mcu_timer_irq() {
    // ROM avec programme de configuration + boucle infinie à 0xC000.
    let mut rom = vec![0xFF; 16 * 1024];

    // Vecteur reset -> 0xC000
    rom[0x3FFE] = 0xC0;
    rom[0x3FFF] = 0x00;

    // Vecteur OCI (0xFFF4/0xFFF5) -> 0xC100 (ISR)
    let oci_offset = 0xFFF4 - 0xC000;
    rom[oci_offset] = 0xC1;
    rom[oci_offset + 1] = 0x00;

    // ISR à 0xC100 : RTI (retour)
    let isr_offset = 0x100;
    rom[isr_offset] = 0x3B; // RTI

    // Programme à 0xC000 :
    // LDA #0x00     (86 00) - charger OCRH
    // STA $0B       (97 0B) - écrire OCRH
    // LDA #30       (86 1E) - charger OCRL
    // STA $0C       (97 0C) - écrire OCRL
    // LDA #0x08     (86 08) - charger EOCI
    // STA $08       (97 08) - écrire TCSR
    // CLI           (0E)    - activer les interruptions
    // BRA -2        (20 FE) - boucle infinie

    let prog = [
        0x86, 0x00, // LDA #0x00
        0x97, 0x0B, // STA $0B (OCRH)
        0x86, 0x1E, // LDA #30
        0x97, 0x0C, // STA $0C (OCRL)
        0x86, 0x08, // LDA #0x08 (EOCI)
        0x97, 0x08, // STA $08 (TCSR)
        0x0E, // CLI
        0x20, 0xFE, // BRA -2 (boucle infinie)
    ];

    for (i, &byte) in prog.iter().enumerate() {
        rom[i] = byte;
    }

    let ext = TestBus::new();
    let mut mcu = Mcu::new(&rom, ext);
    mcu.reset();

    // Exécuter jusqu'à ce que l'interruption soit prise ou timeout.
    let mut steps = 0;
    loop {
        mcu.step();
        steps += 1;
        if steps > 200 {
            panic!("Timer IRQ not taken within 200 steps");
        }
        // Vérifier si le CPU a sauté à l'ISR (PC = 0xC100).
        if mcu.core.pc == 0xC100 {
            break;
        }
    }

    // Le vecteur OCI doit avoir été pris (PC = adresse de l'ISR).
    assert_eq!(mcu.core.pc, 0xC100);
}
