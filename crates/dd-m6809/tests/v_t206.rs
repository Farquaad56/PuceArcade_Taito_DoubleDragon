mod common;

#[test]
fn vectors() {
    common::run_opcodes(&["0034", "0035", "0036", "0037", "001e", "001f"]);
}
