use orko_macros::tool;

struct Greeter;

impl Greeter {
    #[tool]
    fn greet(&self) -> &'static str {
        "hello"
    }
}

fn main() {}
