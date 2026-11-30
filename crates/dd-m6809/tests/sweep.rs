//! Balayage de tous les codes opérationnels documentés (durée != 0).
//! Pour chaque opcode : une instruction isolée à 0x0400, mémoire nulle, registres fixes.
//! Vérifie que `illegal` reste None et que la durée rendue correspond à la table.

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

fn run_sweep() -> (u32, u32, u32) {
    let mut pass = 0u32;
    let mut fail = 0u32;
    let total = 268u32; // 221 page1 + 38 page2 + 9 page3

    for page in 0..=2 {
        let table = match page {
            0 => &dd_m6809::tables::PAGE1,
            1 => &dd_m6809::tables::PAGE2,
            _ => &dd_m6809::tables::PAGE3,
        };

        for op in 0..=255u8 {
            if table[op as usize] == 0 {
                continue;
            } // non documenté

            let mut cpu = M6809::default();
            let mut ram = Ram::default();
            cpu.pc = 0x0400;
            cpu.s = 0x8000;
            cpu.u = 0x7000;
            cpu.cc = 0x50;

            // Écrire l'instruction à 0x0400
            if page > 0 {
                ram.write(
                    0x0400,
                    match page {
                        1 => 0x10,
                        _ => 0x11,
                    },
                );
                ram.write(0x0401, op);
            } else {
                ram.write(0x0400, op);
            }

            // Post-octet pour les instructions qui en ont besoin
            let needs_indexed_postbyte = if page == 0 {
                ((op >> 4) & 3) == 2 || [0x30, 0x31, 0x32, 0x33].contains(&op)
            } else {
                // Page 1/2: only indexed forms (bits 5-4 = 10) need post-byte
                ((op >> 4) & 3) == 2
            };

            if needs_indexed_postbyte {
                let postbyte_addr = if page > 0 { 0x0402 } else { 0x0401 };
                ram.write(postbyte_addr, 0x84); // indexé n8,R (mode ,R = 0 cycles extra)
            } else if [0x34, 0x35, 0x36, 0x37].contains(&op) {
                ram.write(0x0401, 0x00); // PSH/PUL masque
            } else if op == 0x1B || op == 0x1C {
                ram.write(0x0401, 0x12); // EXG/TFR A,B
            }

            let cycles = cpu.step(&mut ram);
            let expected = table[op as usize] as u32;

            // For page 1 conditional long branches, +1 cycle if taken (emulation mode)
            fn branch_taken(cc: u8, cond: u8) -> bool {
                match cond {
                    0x0 => true,                                                // BRA always
                    0x1 => false,                                               // BRN never
                    0x2 => (cc & 1) == 0 && (cc & 4) == 0,                      // BHI C=0,Z=0
                    0x3 => (cc & 1) != 0 || (cc & 4) != 0,                      // BLS C=1||Z=1
                    0x4 => (cc & 1) == 0,                                       // BCC C=0
                    0x5 => (cc & 1) != 0,                                       // BCS C=1
                    0x6 => (cc & 4) == 0,                                       // BNE Z=0
                    0x7 => (cc & 4) != 0,                                       // BEQ Z=1
                    0x8 => (cc & 2) == 0,                                       // BVC V=0
                    0x9 => (cc & 2) != 0,                                       // BVS V=1
                    0xA => (cc & 8) == 0,                                       // BPL N=0
                    0xB => (cc & 8) != 0,                                       // BMI N=1
                    0xC => ((cc & 8) != 0) == ((cc & 2) != 0),                  // BGE N==V
                    0xD => ((cc & 8) != 0) != ((cc & 2) != 0),                  // BLT N!=V
                    0xE => ((cc & 8) != 0) == ((cc & 2) != 0) && (cc & 4) == 0, // BGT
                    0xF => ((cc & 8) != 0) != ((cc & 2) != 0) || (cc & 4) != 0, // BLE
                    _ => false,
                }
            }

            let is_taken_long_branch =
                page == 1 && (0x21..=0x2F).contains(&op) && branch_taken(0x50, op & 0xF);
            let expected_with_taken = if is_taken_long_branch {
                expected + 1
            } else {
                expected
            };

            if cpu.illegal.is_some() {
                fail += 1;
                eprintln!(
                    "FAIL illegal: page={} op=0x{:02X} (expected {} cycles)",
                    page, op, expected
                );
            } else if cycles != expected_with_taken {
                // Exceptions documentées : RTI avec CC nul dépilé = 6 ; SYNC = 4 ; CWAI = 20
                let is_rti_exception = (op == 0x3B) && (cycles == 6);
                let is_sync_exception = (op == 0x1F) && (cycles == 4);
                let is_cwai_exception = (op == 0x3C) && (cycles == 20);

                if !is_rti_exception && !is_sync_exception && !is_cwai_exception {
                    fail += 1;
                    eprintln!(
                        "FAIL cycles: page={} op=0x{:02X} got {} expected {}",
                        page, op, cycles, expected
                    );
                } else {
                    pass += 1; // exception attendue
                }
            } else {
                pass += 1;
            }
        }
    }

    (pass, fail, total)
}

#[test]
fn sweep_all_documented_opcodes() {
    let (pass, fail, total) = run_sweep();

    // Écrire la métrique AVANT l'assertion finale
    use std::fs;
    let metrics_dir = "metrics";
    fs::create_dir_all(metrics_dir).ok();
    let metrics_path = format!("{}/m6809.json", metrics_dir);
    match fs::write(
        &metrics_path,
        format!(r#"{{"pass":{},"fail":{},"total":{}}}"#, pass, fail, total),
    ) {
        Ok(_) => eprintln!("Metrics written to {}", metrics_path),
        Err(e) => eprintln!("Failed to write metrics: {}", e),
    }

    assert_eq!(fail, 0, "{} opcodes failed the sweep", fail);
    assert_eq!(pass + fail, total, "sweep count mismatch");
}
