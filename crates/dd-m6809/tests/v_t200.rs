mod common;

#[test]
fn vectors() {
    common::run_opcodes(&[
        "0012", "0086", "0096", "00b6", "00c6", "00d6", "00f6", "0097", "00b7", "00d7", "00f7",
    ]);
}
