//! Nothing starts over: input that fails a scan again and again is read once,
//! so each of these ends at once. A scan that read it again from each start
//! would not end in the life of the test.
//!
//! It is a test file of its own so that cargo-mutants, which stops at the first
//! test binary that fails, reaches it only for a mutant the unit tests and the
//! differential test did not catch: a mutant that makes a scan quadratic would
//! otherwise be a timeout of this test and not a failure of the ones that
//! pin its output.

use logic_svg::optimize;

#[test]
fn hostile_input_is_read_in_linear_time() {
    let many = |unit: &str| unit.repeat(200_000);
    for unit in [
        "<?xml ",
        "<!--",
        "<metadata",
        "<title",
        "<desc",
        " a=\"\" ",
        "> ",
        "  ",
    ] {
        let result = optimize(&many(unit));
        assert!(result.original_size > 0);
    }
}
