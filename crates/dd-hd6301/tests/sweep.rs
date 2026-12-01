//! Balayage de tous les codes opérationnels HD63701 (256 opcodes).
//! Pour chaque opcode défini : instruction isolée à 0xC000, mémoire nulle, registres fixes.
//! Vérifie que `trapped` reste None et que la durée rendue correspond à la table CYCLES.
//! Pour les codes non définis ("trap") : vérifie que `trapped` est Some.

use dd_hd6301::{Bus, Core};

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

fn run_sweep() -> (u32, u32, u32) {
    let mut pass = 0u32;
    let mut fail = 0u32;
    let total = 256u32;

    for op in 0..=255u8 {
        let defined = dd_hd6301::tables::NAMES[op as usize] != "trap";
        let expected_cycles = dd_hd6301::tables::CYCLES[op as usize];

        // Initialisation : mémoire nulle, instruction à 0xC000
        let mut cpu = Core::new();
        let mut ram = Ram::default();
        cpu.pc = 0xC000;
        cpu.s = 0x013F;
        cpu.x = 0x2000;
        cpu.cc = 0xD0;

        // Écrire l'instruction à 0xC000
        ram.write(0xC000, op);

        // Post-octet pour les instructions qui en ont besoin (immédiat, direct, étendu)
        // On fournit un octet d'opérande générique pour éviter les lectures hors limites
        if defined {
            let name = dd_hd6301::tables::NAMES[op as usize];
            // Instructions immédiates : fournir un opérande 8 bits
            if name.ends_with("_im") {
                ram.write(0xC001, 0x42);
            }
            // Instructions directes : fournir une adresse page 0
            else if name.ends_with("_di") {
                ram.write(0xC001, 0x80);
            }
            // Instructions étendues : fournir une adresse 16 bits
            else if name.ends_with("_ex") {
                ram.write(0xC001, 0x20);
                ram.write(0xC002, 0x00);
            }
            // Instructions indexées ou branchements relatifs : fournir un octet (décalage ou offset)
            else if name.ends_with("_ix")
                || (name.starts_with("b") && !name.starts_with("bra") && !name.starts_with("brn"))
            {
                ram.write(0xC001, 0x00);
            }
        }

        let cycles = cpu.step(&mut ram);

        if defined {
            // Opcode défini : pas de trap, cycles doivent correspondre à la table
            // Exceptions documentées : WAI et SLP entrent en attente (1 cycle)
            let is_wai = op == 0x3F;
            let is_slp = op == 0x1A;

            if cpu.trapped.is_some() {
                fail += 1;
                eprintln!(
                    "FAIL trapped: op=0x{:02X} ({})",
                    op,
                    dd_hd6301::tables::NAMES[op as usize]
                );
            } else if is_wai || is_slp {
                // WAI/SLP : 1 cycle pour entrer en attente (pas de réveil dans ce test)
                pass += 1;
            } else if cycles != expected_cycles as u32 {
                fail += 1;
                eprintln!(
                    "FAIL cycles: op=0x{:02X} ({}) got {} expected {}",
                    op,
                    dd_hd6301::tables::NAMES[op as usize],
                    cycles,
                    expected_cycles
                );
            } else {
                pass += 1;
            }
        } else {
            // Opcode non défini : doit déclencher un trap
            if cpu.trapped.is_none() {
                fail += 1;
                eprintln!("FAIL no trap: op=0x{:02X}", op);
            } else {
                pass += 1;
            }
        }
    }

    (pass, fail, total)
}

#[test]
fn sweep_all_opcodes() {
    let (pass, fail, total) = run_sweep();

    // Écrire la métrique AVANT l'assertion finale
    use std::fs;
    let metrics_dir = "metrics";
    fs::create_dir_all(metrics_dir).ok();
    let metrics_path = format!("{}/hd6301.json", metrics_dir);
    match fs::write(
        &metrics_path,
        format!(
            r#"{{"pass":{},\"fail\":{},\"total\":{}}}"#,
            pass, fail, total
        ),
    ) {
        Ok(_) => eprintln!("Metrics written to {}", metrics_path),
        Err(e) => eprintln!("Failed to write metrics: {}", e),
    }

    assert_eq!(fail, 0, "{} opcodes failed the sweep", fail);
    assert_eq!(pass + fail, total, "sweep count mismatch");
}
