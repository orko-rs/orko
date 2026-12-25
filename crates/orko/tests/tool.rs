#![cfg(feature = "macros")]

// This package itself depends on orko-core. Hide that dependency to model a
// downstream crate that imports only the facade.
extern crate self as orko_core;

use orko::tool;

#[tool(desc = "Echo the given word.")]
fn echo(word: String) -> String {
    word
}

#[test]
fn call_a_tool_through_the_facade() {
    let tool = echo();
    assert_eq!(tool.description(), "Echo the given word.");
    assert_eq!(
        tool.call_blocking(serde_json::json!({"word": "hello"}))
            .unwrap(),
        "hello"
    );
}
