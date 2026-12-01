mod common;

use dd_hd6301::{Bus, Core};

#[test]
fn vectors() {
    common::run_opcodes(&[
        "86", "8e", "96", "97", "9e", "9f", "a6", "a7", "ae", "af", "b6", "b7", "be", "bf", "c6",
        "cc", "ce", "d6", "d7", "dc", "dd", "de", "df", "e6", "e7", "ec", "ed", "ee", "ef", "f6",
        "f7", "fc", "fd", "fe", "ff",
    ]);
}

struct Ram(Vec<u8>);

impl Bus for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.0[addr as usize]
    }
    fn write(&mut self, addr: u16, data: u8) {
        self.0[addr as usize] = data;
    }
}

#[test]
fn reset_loads_pc_from_vector() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    // Vecteur FFFE = C0 00 -> pc 0xC000
    ram.0[0xFFFE] = 0xC0;
    ram.0[0xFFFF] = 0x00;
    dd_hd6301::reset(&mut c, &mut ram);
    assert_eq!(c.pc, 0xC000);
    // cc = 0xC0 | I (I=0 au reset) -> 0xD0 selon la spec
    assert_eq!(c.cc, 0xD0);
}

#[test]
fn lda_immediate_sets_flags() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    // 86 80 : LDA #0x80 -> a=0x80, N=1, 2 cycles
    ram.0[0] = 0x86;
    ram.0[1] = 0x80;
    let cycles = c.step(&mut ram);
    assert_eq!(c.a, 0x80);
    assert_ne!(c.cc & 0x08, 0); // N=1
    assert_eq!(cycles, 2);
}

#[test]
fn ldd_immediate_sets_z() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    // CC 00 00 : LDD #0 -> Z=1, 3 cycles
    ram.0[0] = 0xCC;
    ram.0[1] = 0x00;
    ram.0[2] = 0x00;
    let cycles = c.step(&mut ram);
    assert_eq!(c.d(), 0);
    assert_ne!(c.cc & 0x04, 0); // Z=1
    assert_eq!(cycles, 3);
}

#[test]
fn std_extended_writes_memory() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    c.set_d(0x1234);
    // FD 20 00 : STD $2000 -> mem[0x2000]=0x12, mem[0x2001]=0x34, 5 cycles
    ram.0[0] = 0xFD;
    ram.0[1] = 0x20;
    ram.0[2] = 0x00;
    let cycles = c.step(&mut ram);
    assert_eq!(ram.0[0x2000], 0x12);
    assert_eq!(ram.0[0x2001], 0x34);
    assert_eq!(cycles, 5);
}

#[test]
fn lda_indexed_reads_at_x_plus_offset() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    c.x = 0x2000;
    // A6 FF : LDA $FF,X -> lit 0x20FF, 4 cycles
    ram.0[0] = 0xA6;
    ram.0[1] = 0xFF;
    let cycles = c.step(&mut ram);
    assert_eq!(cycles, 4);
}

#[test]
fn sta_direct_writes_to_page_zero() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    c.a = 0x42;
    // 97 40 : STA $40 -> mem[0x40]=0x42, 3 cycles
    ram.0[0] = 0x97;
    ram.0[1] = 0x40;
    let cycles = c.step(&mut ram);
    assert_eq!(ram.0[0x40], 0x42);
    assert_eq!(cycles, 3);
}

#[test]
fn push_pull_16bit() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    c.s = 0x00FF;
    // push16(0x1234) : mem[0xFF]=0x34, mem[0xFE]=0x12, s=0xFD
    dd_hd6301::push16(&mut c, &mut ram, 0x1234);
    assert_eq!(ram.0[0x00FF], 0x34);
    assert_eq!(ram.0[0x00FE], 0x12);
    assert_eq!(c.s, 0x00FD);
    // pull16 rend 0x1234
    let val = dd_hd6301::pull16(&mut c, &mut ram);
    assert_eq!(val, 0x1234);
}

#[test]
fn lds_immediate_sets_stack() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    // 8E 01 3F : LDS #0x013F -> s=0x013F
    ram.0[0] = 0x8E;
    ram.0[1] = 0x01;
    ram.0[2] = 0x3F;
    c.step(&mut ram);
    assert_eq!(c.s, 0x013F);
}

#[test]
fn unknown_opcode_traps() {
    let mut c = Core::new();
    let mut ram = Ram(vec![0u8; 65536]);
    // 02 : code non défini -> trapped Some(pc)
    ram.0[0] = 0x02;
    c.step(&mut ram);
    assert!(c.trapped.is_some());
}
