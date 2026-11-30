mod common;

#[test]
fn vectors() {
    common::run_opcodes(&["003f", "103f", "113f", "003b"]);
}
