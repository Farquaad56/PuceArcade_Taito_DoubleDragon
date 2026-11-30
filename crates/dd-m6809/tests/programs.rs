//! Programmes de contrôle : boucle de somme 1..10 dans A (55).
//! Programme à 0x0400, s=0x8000 ; exécuter jusqu'à pc=0x040A (au plus 200 steps).

use dd_m6809::{Bus, M6809};

struct Ram(Vec<u8>);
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

#[test]
fn sum_loop_program() {
    let mut cpu = M6809::default();
    let mut ram = Ram::default();

    // Programme : somme 1..10 dans A (résultat attendu : 55)
    // CLRA, LDB #10, boucle ADDA ,S+ / DECB / BNE -7, BRA *
    let program: [u8; 12] = [
        0x4F, // CLRA
        0xC6, 0x0A, // LDB #10
        0x34, 0x04, // PSHS B
        0xAB, 0xE0, // ADDA ,S+
        0x5A, // DECB
        0x26, 0xF9, // BNE -7 (back to ADDA)
        0x20, 0xFE, // BRA * (infinite loop at end)
    ];

    cpu.pc = 0x0400;
    cpu.s = 0x8000;
    cpu.u = 0x7000;
    cpu.cc = 0x50;

    // Charger le programme à 0x0400
    for (i, &byte) in program.iter().enumerate() {
        ram.write(0x0400 + i as u16, byte);
    }

    // Exécuter jusqu'à pc=0x040A (au plus 200 steps)
    let mut steps = 0;
    while cpu.pc != 0x040A && steps < 200 {
        cpu.step(&mut ram);
        steps += 1;
    }

    assert_eq!(cpu.a, 0x37, "Expected A=55 (sum of 1..10), got {}", cpu.a);
    assert_eq!(cpu.b, 0, "Expected B=0 after loop, got {}", cpu.b);
    assert_eq!(
        cpu.s, 0x8000,
        "Expected S restored to 0x8000, got {:#06X}",
        cpu.s
    );
}
