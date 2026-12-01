//! Tests unitaires pour les instructions inhérentes HD63701.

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
fn xgdx() {
    // XGDX: échange D et X, pas de drapeaux
    let mut cpu = make_cpu(0x12, 0x34, 0x56, 0xABCD);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x18; // XGDX
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.d(), 0xABCD);
    assert_eq!(cpu.x, 0x1234);
    assert_eq!(cpu.cc, 0x56); // inchangé
}

#[test]
fn inx_z_flag() {
    // INX de 0xFFFF : x=0, Z=1, autres drapeaux inchangés (N et V préservés)
    let mut cpu = make_cpu(0, 0, 0x08, 0xFFFF); // N=1 au départ
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x08; // INX
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.x, 0);
    assert_ne!(cpu.cc & 0x04, 0); // Z=1
    assert_ne!(cpu.cc & 0x08, 0); // N preserved (INX only affects Z)
}

#[test]
fn asld_flags() {
    // ASLD 0x8000 : d=0, C=1, Z=1, V=1
    let mut cpu = make_cpu(0x80, 0x00, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x05; // ASLD
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.d(), 0);
    // C=1 (0x01), Z=1 (0x04), V=1 (0x02) -> 0x07
    assert_eq!(cpu.cc & 0x0F, 0x07);
}

#[test]
fn lsrd_flags() {
    // LSRD 0x0001 : d=0, C=1, Z=1, V=1
    let mut cpu = make_cpu(0x00, 0x01, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x04; // LSRD
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.d(), 0);
    // C=1 (0x01), Z=1 (0x04), V=1 (0x02) -> 0x07
    assert_eq!(cpu.cc & 0x0F, 0x07);
}

#[test]
fn tap_tpa() {
    // TAP: A -> CC (Transfer Accumulator to Processor status)
    let mut cpu = make_cpu(0xAB, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x06; // TAP
    ram.mem[0x101] = 0x07; // TPA (CC -> A)
    ram.mem[0x102] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.cc, 0xAB); // CC now has A's value

    // TPA: CC -> A (Transfer Processor status to Accumulator)
    let mut cpu2 = make_cpu(0, 0, 0xCD, 0);
    let mut ram2 = Ram::default();
    ram2.mem[0x100] = 0x07; // TPA
    ram2.mem[0x101] = 0x01;
    cpu2.step(&mut ram2);
    assert_eq!(cpu2.a, 0xCD); // A now has CC's value
}

#[test]
fn tab_tba() {
    // TAB: B = A avec drapeaux N Z
    let mut cpu = make_cpu(0x80, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x16; // TAB
    ram.mem[0x101] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.b, 0x80);
    assert_ne!(cpu.cc & 0x08, 0); // N=1

    // TBA: A = B avec drapeaux N Z
    let mut cpu2 = make_cpu(0, 0x40, 0, 0);
    let mut ram2 = Ram::default();
    ram2.mem[0x100] = 0x17; // TBA
    ram2.mem[0x101] = 0x01;
    cpu2.step(&mut ram2);
    assert_eq!(cpu2.a, 0x40);
}

#[test]
fn clv_sev_clc_sec() {
    // CLV: clear V
    let mut cpu = make_cpu(0, 0, 0x02, 0); // V=1
    let mut ram = Ram::default();
    ram.mem[0x100] = 0x0A; // CLV
    ram.mem[0x101] = 0x0B; // SEV
    ram.mem[0x102] = 0x0C; // CLC
    ram.mem[0x103] = 0x0D; // SEC
    ram.mem[0x104] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(cpu.cc & 0x02, 0); // V cleared
    cpu.step(&mut ram);
    assert_ne!(cpu.cc & 0x02, 0); // V set
    cpu.step(&mut ram);
    assert_eq!(cpu.cc & 0x01, 0); // C cleared
    cpu.step(&mut ram);
    assert_ne!(cpu.cc & 0x01, 0); // C set
}
