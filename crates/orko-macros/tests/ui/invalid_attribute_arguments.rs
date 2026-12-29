use orko_macros::tool;

#[tool(description = "hello")]
fn unknown_argument() -> &'static str {
    "hello"
}

#[tool(desc = 42)]
fn non_string_description() -> &'static str {
    "hello"
}

fn main() {}
