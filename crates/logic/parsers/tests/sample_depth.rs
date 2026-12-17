//! A sample follows a chain of messages (each with a field of the next) no
//! deeper than the parsers' 128 levels, so the recursion ends well before the
//! 1 MiB stack of a wasm module does. Past `main`'s #625, `main` still runs out
//! of stack at about 3,000 levels.

use logic_parsers::{generate_sample_json_from_schema, parse_protobuf_schema};
use serde_json::Value;

/// `n` messages that each have a field of the next, and a last one with a number.
fn chain(n: usize) -> String {
    let messages = (0..n)
        .map(|i| format!("message M{i} {{ M{} a = 1; }}\n", i + 1))
        .collect::<Vec<String>>()
        .concat();
    format!("{messages}message M{n} {{ int32 x = 1; }}")
}

/// The sample of `M0` of `source`, on a thread with a wasm module's stack.
fn sample_of_m0(source: String) -> Result<String, String> {
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(move || {
            let parsed = parse_protobuf_schema(&source)?;
            let parsed: Value = serde_json::from_str(&parsed).map_err(|e| e.to_string())?;
            generate_sample_json_from_schema(&parsed["schema"].to_string(), "M0")
        })
        .unwrap_or_else(|error| unreachable!("{error}"))
        .join()
        .unwrap_or_else(|_| unreachable!("the thread panicked"))
}

#[test]
fn a_chain_of_128_levels_has_a_sample() {
    let sample = sample_of_m0(chain(128)).unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(sample.matches("\"a\"").count(), 128);
    assert!(sample.contains("\"x\": 0"));
}

#[test]
fn a_chain_of_129_levels_is_an_error() {
    assert_eq!(
        sample_of_m0(chain(129)),
        Err("Nesting is too deep (more than 128 levels)".to_string())
    );
}

#[test]
fn a_chain_far_past_the_limit_is_an_error_not_a_stack_overflow() {
    assert_eq!(
        sample_of_m0(chain(10_000)),
        Err("Nesting is too deep (more than 128 levels)".to_string())
    );
}
