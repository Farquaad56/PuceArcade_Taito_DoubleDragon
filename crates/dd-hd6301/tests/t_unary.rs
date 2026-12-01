//! Tests unitaires pour les opérations unaires HD63701.

use dd_hd6301::{Bus, Core};

struct Ram {
    mem: Vec<u8>,
}

impl Default for Ram {
    fn default() -> Self {
        Self {
            mem: vec![0u8; 65536],
        }
    }
}

impl Bus for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.mem[addr as usize]
    }
    fn write(&mut self, addr: u16, data: u8) {
        self.mem[addr as usize] = data;
    }
}

fn make_cpu(a: u8, b: u8, cc: u8, x: u16) -> Core {
    let mut c = Core::new();
    c.a = a;
    c.b = b;
    c.cc = cc;
    c.x = x;
    c.pc = 0x100;
    c.s = 0xFFFE;
    c
}

#[test]
fn nega_flags() {
    // NEGA 0x80 -> 0x80, N=1 Z=0 V=1 C=1 (bits 0x0B)
    let mut cpu = make_cpu(0x80, 0, 0, 0);
    let mut ram = Ram::default();
    // Program: NEGA (0x40), then NOP (0x01) to stop
    ram.mem[0x100] = 0x40;
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x80);
    // N=1 (0x08), V=1 (0x02), C=1 (0x01) -> 0x0B
    assert_eq!(cpu.cc & 0x0F, 0x0B);
}

#[test]
fn coma_flags() {
    // COMA 0x00 -> 0xFF, N=1 Z=0 C=1 (bits 0x09)
    let mut cpu = make_cpu(0x00, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x43; // COMA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0xFF);
    // N=1 (0x08), C=1 (0x01) -> 0x09
    assert_eq!(cpu.cc & 0x0F, 0x09);
}

#[test]
fn lsra_flags() {
    // LSRA 0x01 -> 0x00, Z=1 V=1 C=1 (bits 0x07)
    let mut cpu = make_cpu(0x01, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x44; // LSRA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x00);
    // Z=1 (0x04), V=1 (0x02), C=1 (0x01) -> 0x07
    assert_eq!(cpu.cc & 0x0F, 0x07);

    // LSRA 0x80 -> 0x40, no flags set (bits 0x00)
    let mut cpu2 = make_cpu(0x80, 0, 0, 0);
    let mut ram2 = Ram::default();
    ram2.mem[0x100] = 0x44;
    ram2.mem[0x101] = 0x01;
    cpu2.step(&mut ram2);
    assert_eq!(cpu2.a, 0x40);
    assert_eq!(cpu2.cc & 0x0F, 0x00);
}

#[test]
fn asra_flags() {
    // ASRA 0x81 -> 0xC0, N=1 C=1 (bits 0x09), V = N xor C = 0
    let mut cpu = make_cpu(0x81, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x47; // ASRA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0xC0);
    // N=1 (0x08), C=1 (0x01) -> 0x09, V should be 0
    assert_eq!(cpu.cc & 0x0F, 0x09);

    // ASRA 0x80 -> 0xC0, N=1 Z=0 V=1 C=0 (bits 0x0A)
    let mut cpu2 = make_cpu(0x80, 0, 0, 0);
    let mut ram2 = Ram::default();
    ram2.mem[0x100] = 0x47;
    ram2.mem[0x101] = 0x01;
    cpu2.step(&mut ram2);
    assert_eq!(cpu2.a, 0xC0);
    // N=1 (0x08), V=1 (0x02) -> 0x0A
    assert_eq!(cpu2.cc & 0x0F, 0x0A);
}

#[test]
fn rora_flags() {
    // RORA 0x00 with C=1 -> 0x80, N=1 V=1 (bits 0x0A)
    let mut cpu = make_cpu(0x00, 0, 0x01, 0); // C=1
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x46; // RORA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x80);
    // N=1 (0x08), V=1 (0x02) -> 0x0A
    assert_eq!(cpu.cc & 0x0F, 0x0A);

    // RORA 0x01 -> 0x00, Z=1 V=1 C=1 (bits 0x07)
    let mut cpu2 = make_cpu(0x01, 0, 0, 0);
    let mut ram2 = Ram::default();
    ram2.mem[0x100] = 0x46;
    ram2.mem[0x101] = 0x01;
    cpu2.step(&mut ram2);
    assert_eq!(cpu2.a, 0x00);
    // Z=1 (0x04), V=1 (0x02), C=1 (0x01) -> 0x07
    assert_eq!(cpu2.cc & 0x0F, 0x07);
}

#[test]
fn asla_flags() {
    // ASLA 0x80 -> 0x00, Z=1 V=1 C=1 (bits 0x07)
    let mut cpu = make_cpu(0x80, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x48; // ASLA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x00);
    // Z=1 (0x04), V=1 (0x02), C=1 (0x01) -> 0x07
    assert_eq!(cpu.cc & 0x0F, 0x07);

    // ASLA 0x40 -> 0x80, N=1 V=1 (bits 0x0A)
    let mut cpu2 = make_cpu(0x40, 0, 0, 0);
    let mut ram2 = Ram::default();
    ram2.mem[0x100] = 0x48;
    ram2.mem[0x101] = 0x01;
    cpu2.step(&mut ram2);
    assert_eq!(cpu2.a, 0x80);
    // N=1 (0x08), V=1 (0x02) -> 0x0A
    assert_eq!(cpu2.cc & 0x0F, 0x0A);
}

#[test]
fn rola_flags() {
    // ROLA 0x80 with C=1 -> 0x01, V=1 C=1 (bits 0x03)
    let mut cpu = make_cpu(0x80, 0, 0x01, 0); // C=1
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x49; // ROLA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x01);
    // V=1 (0x02), C=1 (0x01) -> 0x03
    assert_eq!(cpu.cc & 0x0F, 0x03);
}

#[test]
fn inca_flags() {
    // INCA 0x7F -> 0x80, N=1 V=1 (bits 0x0A)
    let mut cpu = make_cpu(0x7F, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x4C; // INCA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x80);
    // N=1 (0x08), V=1 (0x02) -> 0x0A
    assert_eq!(cpu.cc & 0x0F, 0x0A);
}

#[test]
fn deca_flags() {
    // DECA 0x80 -> 0x7F, V=1 (bits 0x02)
    let mut cpu = make_cpu(0x80, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x4A; // DECA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x7F);
    // V=1 (0x02) only
    assert_eq!(cpu.cc & 0x0F, 0x02);
}

#[test]
fn tsta_flags() {
    // TSTA 0x80 with C=1, V=1 -> N=1, V=0, C=0 (bits 0x08)
    let mut cpu = make_cpu(0x80, 0, 0x03, 0); // C=1, V=1
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x4D; // TSTA
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.a, 0x80);
    // N=1 (0x08) only, V and C cleared
    assert_eq!(cpu.cc & 0x0F, 0x08);
}
