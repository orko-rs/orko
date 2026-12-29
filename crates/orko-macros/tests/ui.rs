#[test]
fn tool_error_messages() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
