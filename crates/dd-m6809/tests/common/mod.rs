//! Comparaison avec les vecteurs tirés du coeur 6809 de MAME : registres, octets écrits, durée. GELÉ.
//! Format : tests-data/m6809/README.md. Les lectures du bus ne sont pas comparées.
#![allow(dead_code)]

use std::collections::BTreeSet;

use dd_m6809::{Bus, M6809};

struct Ram {
    mem: Vec<u8>,
    written: BTreeSet<u16>,
}

impl Bus for Ram {
    fn read(&mut self, a: u16) -> u8 {
        self.mem[usize::from(a)]
    }
    fn write(&mut self, a: u16, v: u8) {
        self.written.insert(a);
        self.mem[usize::from(a)] = v;
    }
}

fn hex(s: &str) -> u16 {
    u16::from_str_radix(s, 16).expect("hexadécimal")
}

fn cpu_from(regs: &str) -> M6809 {
    let v: Vec<u16> = regs.split_whitespace().map(hex).collect();
    let mut c = M6809::new();
    (c.a, c.b, c.dp, c.cc) = (v[0] as u8, v[1] as u8, v[2] as u8, v[3] as u8);
    (c.x, c.y, c.u, c.s, c.pc) = (v[4], v[5], v[6], v[7], v[8]);
    c
}

fn regs_of(c: &M6809) -> String {
    format!(
        "{:02x} {:02x} {:02x} {:02x} {:04x} {:04x} {:04x} {:04x} {:04x}",
        c.a, c.b, c.dp, c.cc, c.x, c.y, c.u, c.s, c.pc
    )
}

fn check_case(line: &str) -> Result<(), String> {
    let f: Vec<&str> = line.split('|').collect();
    let mut c = cpu_from(f[1]);
    let mut ram = Ram {
        mem: vec![0; 0x1_0000],
        written: BTreeSet::new(),
    };
    for p in f[2].split_whitespace() {
        let (a, v) = p.split_once(':').expect("adresse:valeur");
        ram.mem[usize::from(hex(a))] = hex(v) as u8;
    }
    let want_cycles: u32 = f[5].trim().parse().expect("durée");
    let cycles = c.step(&mut ram);
    let report = |what: &str, want: String, got: String| {
        Err(format!(
            "{what}\n  code {} registres de départ {}\n  mémoire {}\n  attendu {want}\n  obtenu  {got}",
            f[0], f[1], f[2]
        ))
    };
    if let Some(i) = c.illegal {
        return report("code signalé illégal", "None".into(), format!("{i:?}"));
    }
    if regs_of(&c) != f[3] {
        return report("registres", f[3].into(), regs_of(&c));
    }
    let got: Vec<String> = ram
        .written
        .iter()
        .map(|a| format!("{a:04x}:{:02x}", ram.mem[usize::from(*a)]))
        .collect();
    let want: Vec<&str> = f[4].split_whitespace().collect();
    if got != want {
        return report("octets écrits", want.join(" "), got.join(" "));
    }
    if cycles != want_cycles {
        return report("durée", want_cycles.to_string(), cycles.to_string());
    }
    Ok(())
}

/// Vérifie les 25 cas de chacun des codes donnés.
pub fn run_opcodes(ops: &[&str]) {
    let path = format!(
        "{}/../../tests-data/m6809/instr.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path} : {e}"));
    let (mut total, mut failed, mut first) = (0, 0, None);
    for line in text.lines().filter(|l| ops.contains(&&l[..4])) {
        total += 1;
        if let Err(e) = check_case(line) {
            failed += 1;
            first.get_or_insert(e);
        }
    }
    assert_eq!(total, 25 * ops.len(), "codes absents des vecteurs");
    assert!(
        failed == 0,
        "{failed}/{total} cas faux. Premier :\n{}",
        first.unwrap_or_default()
    );
}
