//! DONNÉES transcrites de MAME (m6801.cpp : cycles_63701 et hd63701_insn). Ne pas modifier.
// license:BSD-3-Clause
// copyright-holders:Aaron Giles

/// Cycles E par code opération (4 pour les codes non définis).
pub const CYCLES: [u8; 256] = [
     4,  1,  4,  4,  1,  1,  1,  1,  1,  1,  1,  1,  1,  1,  1,  1, // 00
     1,  1,  4,  4,  4,  4,  1,  1,  2,  2,  4,  1,  4,  4,  4,  4, // 10
     3,  3,  3,  3,  3,  3,  3,  3,  3,  3,  3,  3,  3,  3,  3,  3, // 20
     1,  1,  3,  3,  1,  1,  4,  4,  4,  5,  1, 10,  5,  7,  9, 12, // 30
     1,  4,  4,  1,  1,  4,  1,  1,  1,  1,  1,  4,  1,  1,  4,  1, // 40
     1,  4,  4,  1,  1,  4,  1,  1,  1,  1,  1,  4,  1,  1,  4,  1, // 50
     6,  7,  7,  6,  6,  7,  6,  6,  6,  6,  6,  5,  6,  4,  3,  5, // 60
     6,  6,  6,  6,  6,  6,  6,  6,  6,  6,  6,  4,  6,  4,  3,  5, // 70
     2,  2,  2,  3,  2,  2,  2,  4,  2,  2,  2,  2,  3,  5,  3,  4, // 80
     3,  3,  3,  4,  3,  3,  3,  3,  3,  3,  3,  3,  4,  5,  4,  4, // 90
     4,  4,  4,  5,  4,  4,  4,  4,  4,  4,  4,  4,  5,  5,  5,  5, // A0
     4,  4,  4,  5,  4,  4,  4,  4,  4,  4,  4,  4,  5,  6,  5,  5, // B0
     2,  2,  2,  3,  2,  2,  2,  4,  2,  2,  2,  2,  3,  4,  3,  4, // C0
     3,  3,  3,  4,  3,  3,  3,  3,  3,  3,  3,  3,  4,  4,  4,  4, // D0
     4,  4,  4,  5,  4,  4,  4,  4,  4,  4,  4,  4,  5,  5,  5,  5, // E0
     4,  4,  4,  5,  4,  4,  4,  4,  4,  4,  4,  4,  5,  5,  5,  5, // F0
];

/// Nom MAME de chaque opération ("trap" = code non défini). Sert au décodage et aux tests.
pub const NAMES: [&str; 256] = [
    "trap", "nop", "trap", "trap", "lsrd", "asld", "tap", "tpa", // 00
    "inx", "dex", "clv", "sev", "clc", "sec", "cli", "sei", // 08
    "sba", "cba", "undoc1", "undoc2", "trap", "trap", "tab", "tba", // 10
    "xgdx", "daa", "slp", "aba", "trap", "trap", "trap", "trap", // 18
    "bra", "brn", "bhi", "bls", "bcc", "bcs", "bne", "beq", // 20
    "bvc", "bvs", "bpl", "bmi", "bge", "blt", "bgt", "ble", // 28
    "tsx", "ins", "pula", "pulb", "des", "txs", "psha", "pshb", // 30
    "pulx", "rts", "abx", "rti", "pshx", "mul", "wai", "swi", // 38
    "nega", "trap", "trap", "coma", "lsra", "trap", "rora", "asra", // 40
    "asla", "rola", "deca", "trap", "inca", "tsta", "trap", "clra", // 48
    "negb", "trap", "trap", "comb", "lsrb", "trap", "rorb", "asrb", // 50
    "aslb", "rolb", "decb", "trap", "incb", "tstb", "trap", "clrb", // 58
    "neg_ix", "aim_ix", "oim_ix", "com_ix", "lsr_ix", "eim_ix", "ror_ix", "asr_ix", // 60
    "asl_ix", "rol_ix", "dec_ix", "tim_ix", "inc_ix", "tst_ix", "jmp_ix", "clr_ix", // 68
    "neg_ex", "aim_di", "oim_di", "com_ex", "lsr_ex", "eim_di", "ror_ex", "asr_ex", // 70
    "asl_ex", "rol_ex", "dec_ex", "tim_di", "inc_ex", "tst_ex", "jmp_ex", "clr_ex", // 78
    "suba_im", "cmpa_im", "sbca_im", "subd_im", "anda_im", "bita_im", "lda_im", "trap", // 80
    "eora_im", "adca_im", "ora_im", "adda_im", "cpx_im", "bsr", "lds_im", "trap", // 88
    "suba_di", "cmpa_di", "sbca_di", "subd_di", "anda_di", "bita_di", "lda_di", "sta_di", // 90
    "eora_di", "adca_di", "ora_di", "adda_di", "cpx_di", "jsr_di", "lds_di", "sts_di", // 98
    "suba_ix", "cmpa_ix", "sbca_ix", "subd_ix", "anda_ix", "bita_ix", "lda_ix", "sta_ix", // A0
    "eora_ix", "adca_ix", "ora_ix", "adda_ix", "cpx_ix", "jsr_ix", "lds_ix", "sts_ix", // A8
    "suba_ex", "cmpa_ex", "sbca_ex", "subd_ex", "anda_ex", "bita_ex", "lda_ex", "sta_ex", // B0
    "eora_ex", "adca_ex", "ora_ex", "adda_ex", "cpx_ex", "jsr_ex", "lds_ex", "sts_ex", // B8
    "subb_im", "cmpb_im", "sbcb_im", "addd_im", "andb_im", "bitb_im", "ldb_im", "trap", // C0
    "eorb_im", "adcb_im", "orb_im", "addb_im", "ldd_im", "trap", "ldx_im", "trap", // C8
    "subb_di", "cmpb_di", "sbcb_di", "addd_di", "andb_di", "bitb_di", "ldb_di", "stb_di", // D0
    "eorb_di", "adcb_di", "orb_di", "addb_di", "ldd_di", "std_di", "ldx_di", "stx_di", // D8
    "subb_ix", "cmpb_ix", "sbcb_ix", "addd_ix", "andb_ix", "bitb_ix", "ldb_ix", "stb_ix", // E0
    "eorb_ix", "adcb_ix", "orb_ix", "addb_ix", "ldd_ix", "std_ix", "ldx_ix", "stx_ix", // E8
    "subb_ex", "cmpb_ex", "sbcb_ex", "addd_ex", "andb_ex", "bitb_ex", "ldb_ex", "stb_ex", // F0
    "eorb_ex", "adcb_ex", "orb_ex", "addb_ex", "ldd_ex", "std_ex", "ldx_ex", "stx_ex", // F8
];

/// Nombre de codes définis.
pub const DEFINED: usize = 232;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defined_count() {
        assert_eq!(NAMES.iter().filter(|&&n| n != "trap").count(), DEFINED);
    }
}
