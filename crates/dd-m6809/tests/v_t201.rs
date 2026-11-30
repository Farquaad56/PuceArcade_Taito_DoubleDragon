mod common;

#[test]
fn vectors() {
    common::run_opcodes(&[
        "00a6", "00e6", "00a7", "00e7", "0030", "0031", "0032", "0033",
    ]);
}
