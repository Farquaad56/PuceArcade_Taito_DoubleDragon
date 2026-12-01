//! T303 : branchements, pile, interruptions, WAI, SLP, TRAP (valeurs de la carte).

use dd_hd6301::{Bus, Core};

struct Ram {
    mem: Vec<u8>,
    internal: Option<u16>,
}

impl Bus for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.mem[usize::from(addr)]
    }
    fn write(&mut self, addr: u16, data: u8) {
        self.mem[usize::from(addr)] = data;
    }
    fn internal_irq(&mut self) -> Option<u16> {
        self.internal
    }
}

/// CPU en 0xC000, S = 0x013F ; vecteurs distincts.
fn setup(code: &[u8]) -> (Core, Ram) {
    let mut ram = Ram {
        mem: vec![0; 0x1_0000],
        internal: None,
    };
    ram.mem[0xC000..0xC000 + code.len()].copy_from_slice(code);
    for (vec, hi) in [
        (0xFFEE, 0xE0),
        (0xFFF4, 0xE1),
        (0xFFF8, 0xE2),
        (0xFFFC, 0xE3),
    ] {
        ram.mem[vec] = hi;
    }
    let mut c = Core::new();
    c.pc = 0xC000;
    c.s = 0x013F;
    c.cc = 0xC0;
    (c, ram)
}

const I: u8 = 0x10;

#[test]
fn conditions_de_branchement() {
    for flags in 0u8..16 {
        let (n, z, v, carry) = (
            flags & 8 != 0,
            flags & 4 != 0,
            flags & 2 != 0,
            flags & 1 != 0,
        );
        let expected = [
            true,
            false,
            !(carry || z),
            carry || z,
            !carry,
            carry,
            !z,
            z,
            !v,
            v,
            !n,
            n,
            n == v,
            n != v,
            !z && n == v,
            z || n != v,
        ];
        for (low, taken) in expected.iter().enumerate() {
            let (mut c, mut ram) = setup(&[0x20 + low as u8, 0x10]);
            c.cc = 0xC0 | flags;
            assert_eq!(c.step(&mut ram), 3);
            let pc = if *taken { 0xC012 } else { 0xC002 };
            assert_eq!(c.pc, pc, "opcode 2{low:x} NZVC={flags:04b}");
        }
    }
}

#[test]
fn boucle_sur_elle_meme() {
    let (mut c, mut ram) = setup(&[0x20, 0xFE]);
    assert_eq!(c.step(&mut ram), 3);
    assert_eq!(c.pc, 0xC000);
}

#[test]
fn jsr_et_rts() {
    let (mut c, mut ram) = setup(&[0xBD, 0xD0, 0x00]);
    ram.mem[0xD000] = 0x39;
    assert_eq!(c.step(&mut ram), 6);
    assert_eq!((c.pc, c.s), (0xD000, 0x013D));
    assert_eq!(ram.mem[0x013E..=0x013F], [0xC0, 0x03]);
    assert_eq!(c.step(&mut ram), 5);
    assert_eq!((c.pc, c.s), (0xC003, 0x013F));
}

#[test]
fn tsx_et_mul() {
    let (mut c, mut ram) = setup(&[0x30, 0x3D]);
    c.s = 0x0100;
    c.step(&mut ram);
    assert_eq!(c.x, 0x0101);
    (c.a, c.b) = (0x0C, 0x64);
    assert_eq!(c.step(&mut ram), 7);
    assert_eq!(c.d(), 0x04B0);
    assert_eq!(c.cc & 1, 1);
}

#[test]
fn nmi_masque_ignore_et_front_unique() {
    let (mut c, mut ram) = setup(&[0x01, 0x01]);
    (c.a, c.b, c.x, c.cc) = (0xAA, 0xBB, 0x1234, 0xC0 | I);
    c.set_nmi(true);
    assert_eq!(c.step(&mut ram), 12);
    assert_eq!((c.pc, c.s), (0xE300, 0x0138));
    assert_ne!(c.cc & I, 0);
    // adresses croissantes : CC B A XH XL PCH PCL
    assert_eq!(
        ram.mem[0x0139..=0x013F],
        [0xD0, 0xBB, 0xAA, 0x12, 0x34, 0xC0, 0x00]
    );
    ram.mem[0xE300] = 0x01;
    c.set_nmi(true);
    assert_eq!(c.step(&mut ram), 1);
    assert_eq!(c.pc, 0xE301);
}

#[test]
fn irq1_masquee_et_irq_interne() {
    let (mut c, mut ram) = setup(&[0x01]);
    c.cc = 0xC0 | I;
    c.set_irq(true);
    assert_eq!(c.step(&mut ram), 1);
    assert_eq!(c.pc, 0xC001);

    let (mut c, mut ram) = setup(&[0x01]);
    ram.internal = Some(0xFFF4);
    assert_eq!(c.step(&mut ram), 12);
    assert_eq!(c.pc, 0xE100);
}

#[test]
fn cli_retarde_l_interruption_d_une_instruction() {
    let (mut c, mut ram) = setup(&[0x0E, 0x01, 0x01]);
    c.cc = 0xC0 | I;
    c.set_irq(true);
    c.step(&mut ram); // CLI
    assert_eq!(c.step(&mut ram), 1); // NOP exécuté
    assert_eq!(c.pc, 0xC002);
    assert_eq!(c.step(&mut ram), 12);
    assert_eq!(c.pc, 0xE200);
}

#[test]
fn cli_deja_autorise_ne_retarde_pas() {
    let (mut c, mut ram) = setup(&[0x0E, 0x01]);
    c.step(&mut ram);
    c.set_irq(true);
    assert_eq!(c.step(&mut ram), 12);
}

#[test]
fn wai_puis_nmi_sans_second_empilement() {
    let (mut c, mut ram) = setup(&[0x3E]);
    assert_eq!(c.step(&mut ram), 9);
    assert_eq!(c.s, 0x0138);
    assert_eq!(c.step(&mut ram), 1);
    c.set_nmi(true);
    assert_eq!(c.step(&mut ram), 4);
    assert_eq!((c.pc, c.s), (0xE300, 0x0138));
    ram.mem[0xE300] = 0x01;
    assert_eq!(c.step(&mut ram), 1);
}

#[test]
fn slp_masque_reprend_apres_slp() {
    let (mut c, mut ram) = setup(&[0x1A, 0x08]);
    c.cc = 0xC0 | I;
    c.step(&mut ram);
    assert_eq!(c.step(&mut ram), 1);
    assert_eq!(c.pc, 0xC001);
    c.set_irq(true);
    c.step(&mut ram); // INX après SLP
    assert_eq!((c.pc, c.x, c.s), (0xC002, 1, 0x013F));
}

#[test]
fn trap_sur_code_non_defini() {
    let (mut c, mut ram) = setup(&[0x00]);
    // 4 cycles (table) + 12 d'entrée, comme MAME
    assert_eq!(c.step(&mut ram), 16);
    assert_eq!(c.trapped, Some(0xC000));
    assert_eq!(c.pc, 0xE000);
    // l'adresse empilée est celle du code fautif
    assert_eq!(ram.mem[0x013E..=0x013F], [0xC0, 0x00]);
}

/// Z porte sur l'octet résultat, même quand une retenue sort (ROLA, ROLB, ROL mémoire, DAA).
#[test]
fn resultat_nul_avec_retenue() {
    for code in [&[0x49][..], &[0x59], &[0x79, 0x20, 0x00]] {
        let (mut c, mut ram) = setup(code);
        (c.a, c.b) = (0x80, 0x80);
        ram.mem[0x2000] = 0x80;
        c.step(&mut ram);
        assert_eq!(c.cc & 0x05, 0x05, "code {:02x} : Z et C", code[0]);
    }
    let (mut c, mut ram) = setup(&[0x19]);
    c.a = 0x9A;
    c.step(&mut ram);
    assert_eq!((c.a, c.cc & 0x05), (0x00, 0x05));
}
