use dd_hd6301::bus::McuBus;
use dd_hd6301::internal::Mcu;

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

fn main() {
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

    // Programme à 0xC000 : configure timer, boucle
    let prog = [
        0xA9, 0x00, // LDA #0x00
        0x87, 0x0B, // STA $0B (OCRH)
        0xA9, 0x1E, // LDA #30
        0x87, 0x0C, // STA $0C (OCRL)
        0xA9, 0x08, // LDA #0x08 (EOCI)
        0x87, 0x08, // STA $08 (TCSR)
        0x0E, // CLI
        0x20, 0xFE, // BRA -2 (boucle infinie)
    ];

    for (i, &byte) in prog.iter().enumerate() {
        rom[i] = byte;
    }

    let ext = TestBus::new();
    let mut mcu = Mcu::new(&rom, ext);
    mcu.reset();

    println!(
        "After reset: PC={:#06x}, CC_I={}",
        mcu.core.pc,
        (mcu.core.cc >> 4) & 1
    );

    for step in 1..=50 {
        let cycles = mcu.step();

        // Check timer state via internal access
        let tcsr = mcu.regs()[8];
        let counter_high = mcu.regs()[9];
        let counter_low = mcu.regs()[10];
        let ocr_high = mcu.regs()[11];
        let ocr_low = mcu.regs()[12];

        println!(
            "Step {:3}: PC={:#06x} cycles={} TCSR={:#04x} counter={:#06x} OCR={:#06x}",
            step,
            mcu.core.pc,
            cycles,
            tcsr,
            ((counter_high as u16) << 8) | (counter_low as u16),
            ((ocr_high as u16) << 8) | (ocr_low as u16)
        );

        if mcu.core.pc == 0xC100 {
            println!("Interrupt taken at step {}", step);
            break;
        }
    }
}
