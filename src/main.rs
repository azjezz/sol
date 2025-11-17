use bumpalo::Bump;
use sol_source::Source;
use sol_syntax::parser::parse_source;
use std::borrow::Cow;

fn main() {
    let tests = [
        (
            "01-hello-fib.sol",
            include_str!("../examples/01-hello-fib.sol"),
        ),
        (
            "02-channels-and-spawn.sol",
            include_str!("../examples/02-channels-and-spawn.sol"),
        ),
        (
            "03-concurrently-and-defer.sol",
            include_str!("../examples/03-concurrently-and-defer.sol"),
        ),
    ];

    for (filename, code) in &tests {
        println!("Parsing {}...", filename);
        let arena = Bump::new();
        let source = Source::new(Cow::Borrowed(filename), None, Cow::Borrowed(*code));

        let (_program, error) = parse_source(&arena, &source);

        if let Some(err) = error {
            println!("  ❌ FAILED: {:?}", err);
        } else {
            println!("  ✅ SUCCESS");
        }
    }
}
