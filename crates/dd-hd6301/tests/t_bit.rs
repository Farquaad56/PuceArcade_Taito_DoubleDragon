//! Tests unitaires pour les opérations de bits mémoire HD63701.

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
fn oim_indexed() {
    // OIM indexé: x=0x0040, mem[0x0045]=0xF0, opcode 62 0F 05 -> mem=0xFF, N=1
    let mut cpu = make_cpu(0, 0, 0, 0x0040);
    let mut ram = Ram::default();
    ram.mem[0x0045] = 0xF0;
    // Program: OIM #0x0F,X (62 0F 05), then NOP
    ram.mem[0x100] = 0x62;
    ram.mem[0x101] = 0x0F;
    ram.mem[0x102] = 0x05;
    ram.mem[0x103] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(ram.mem[0x0045], 0xFF); // 0xF0 | 0x0F = 0xFF
    assert_ne!(cpu.cc & 0x08, 0); // N=1 (result is 0xFF)
}

#[test]
fn aim_direct() {
    // AIM direct: mem[0x45]=0xF0, opcode 71 0F 45 -> mem=0x00, Z=1
    let mut cpu = make_cpu(0, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x45] = 0xF0;
    // Program: AIM #0x0F,$45 (71 0F 45), then NOP
    ram.mem[0x100] = 0x71;
    ram.mem[0x101] = 0x0F;
    ram.mem[0x102] = 0x45;
    ram.mem[0x103] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(ram.mem[0x45], 0x00); // 0xF0 & 0x0F = 0x00
    assert_ne!(cpu.cc & 0x04, 0); // Z=1 (result is 0)
}

#[test]
fn tim_indexed() {
    // TIM indexé: x=0x0040, mem[0x0045]=0x80, opcode 6B 80 05 -> N=1, mémoire inchangée
    let mut cpu = make_cpu(0, 0, 0, 0x0040);
    let mut ram = Ram::default();
    ram.mem[0x0045] = 0x80;
    // Program: TIM #0x80,X (6B 80 05), then NOP
    ram.mem[0x100] = 0x6B;
    ram.mem[0x101] = 0x80;
    ram.mem[0x102] = 0x05;
    ram.mem[0x103] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(ram.mem[0x0045], 0x80); // mémoire inchangée
    assert_ne!(cpu.cc & 0x08, 0); // N=1 (result of AND is 0x80)
}

#[test]
fn eim_direct() {
    // EIM direct: mem[0x45]=0xF0, opcode 75 FF 45 -> mem=0x0F (inverse)
    let mut cpu = make_cpu(0, 0, 0, 0);
    let mut ram = Ram::default();
    ram.mem[0x45] = 0xF0;
    // Program: EIM #0xFF,$45 (75 FF 45), then NOP
    ram.mem[0x100] = 0x75;
    ram.mem[0x101] = 0xFF;
    ram.mem[0x102] = 0x45;
    ram.mem[0x103] = 0x01;
    cpu.step(&mut ram);
    assert_eq!(ram.mem[0x45], 0x0F); // 0xF0 ^ 0xFF = 0x0F
}
