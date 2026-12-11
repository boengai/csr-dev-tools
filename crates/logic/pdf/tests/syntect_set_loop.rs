//! syntect's regression tests for upstream trishume/syntect#706, run
//! against the vendored copy in `wasm/vendor/syntect` (#350).
//!
//! The `[patch.crates-io]` in the root `Cargo.toml` makes the `syntect`
//! dev-dependency that copy, so `cargo test -p logic-pdf` runs these.
//! The tests themselves cannot run in place: syntect's `#[cfg(test)]` module
//! needs its `testdata/` and default syntax dumps, which are not vendored.
//!
//! The first four tests and their syntaxes are copied unchanged from
//! `wasm/vendor/syntect/src/parsing/parser.rs`: the two that #706 added, and
//! the two older ones that check a `set` after consumed input is still taken.
//! The last is ours, for the captures in the guard's key (see PATCHED.md).
//! `expect_scope_stacks` is rebuilt on syntect's public API, and each parse
//! runs against a deadline so a loop fails the test instead of hanging CI.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use syntect::parsing::{
    ParseState, ScopeStack, ScopeStackOp, SyntaxDefinition, SyntaxSet, SyntaxSetBuilder,
};

const DEADLINE: Duration = Duration::from_secs(30);

/// Check that each expected scope stack appears at least once while parsing
/// `line`, with and without newlines, as syntect's own helper does.
fn expect_scope_stacks(
    line_without_newline: &str,
    expect: &[&str],
    syntax: &str,
) -> Result<(), String> {
    let line_with_newline = format!("{line_without_newline}\n");
    for (line, newlines) in [
        (line_with_newline.as_str(), true),
        (line_without_newline, false),
    ] {
        let syntax =
            SyntaxDefinition::load_from_str(syntax, newlines, None).map_err(|e| e.to_string())?;
        let stacks = stack_states(&parse_in_time(line, syntax)?)?;
        for expectation in expect {
            if !stacks.iter().any(|s| s.contains(expectation)) {
                return Err(format!(
                    "expected scope stack '{expectation}' missing (newlines: {newlines}); got {stacks:#?}"
                ));
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::disallowed_methods,
    reason = "a host test: the parse runs on its own thread, against a deadline"
)]
fn parse_in_time(
    line: &str,
    syntax: SyntaxDefinition,
) -> Result<Vec<(usize, ScopeStackOp)>, String> {
    let line = line.to_string();
    let (tx, rx) = mpsc::channel();
    // A parse stuck in a loop is left running; the test process exits when
    // the harness finishes.
    thread::spawn(move || {
        let syntax_set = link(syntax);
        let mut state = ParseState::new(&syntax_set.syntaxes()[0]);
        tx.send(
            state
                .parse_line(&line, &syntax_set)
                .map_err(|e| e.to_string()),
        )
        .ok()
    });
    rx.recv_timeout(DEADLINE)
        .map_err(|_| format!("still parsing after {DEADLINE:?}"))?
}

fn link(syntax: SyntaxDefinition) -> SyntaxSet {
    let mut builder = SyntaxSetBuilder::new();
    builder.add(syntax);
    builder.build()
}

fn stack_states(ops: &[(usize, ScopeStackOp)]) -> Result<Vec<String>, String> {
    let mut states = Vec::new();
    let mut stack = ScopeStack::new();
    for (_, op) in ops {
        stack.apply(op).map_err(|e| format!("{e:?}"))?;
        let scopes: Vec<String> = stack.as_slice().iter().map(|s| format!("{s:?}")).collect();
        states.push(scopes.join(", "));
    }
    Ok(states)
}

#[test]
fn can_parse_non_consuming_sets_that_would_loop() {
    let syntax = r#"
name: test
scope: source.test
contexts:
  main:
    # This makes us go into "a" without consuming any characters
    - match: (?=test)
      set: a
  a:
    # And this one into "b", still without consuming anything
    - match: (?=t)
      set: b
    - match: \w+
      scope: test.matched
  b:
    # Which sends us straight back to "a". Neither of the two is a push or a
    # pop, so the stack depth never moves and the push/pop loop check above
    # never sees a thing. ST stops taking a "set" that already fired at this
    # position and advances instead.
    - match: (?=t)
      set: a
    - match: \w+
      scope: test.matched
"#;

    let line = "test";
    let expect = ["<source.test>, <test.matched>"];
    expect_scope_stacks(line, &expect, syntax).unwrap();
}

#[test]
fn can_parse_non_consuming_sets_that_would_loop_with_prototype() {
    let syntax = r#"
name: test
scope: source.test
contexts:
  main:
    - match: (?=x)
      set: a
  a:
    # Sets "b" without consuming anything. A "set" keeps the prototypes of
    # the context it replaces and adds its own, so every lap through here
    # adds another copy of this prototype.
    - match: (?=x)
      set: b
      with_prototype:
        - match: z
          scope: test.prototype
    - match: y
      scope: test.a
  b:
    # And straight back to "a", which now has the prototype. That is not the
    # state the first "set" was taken from, so it is taken again. The loop is
    # caught one lap later, on "b" with the prototype twice, which matches
    # exactly like "b" with it once.
    - match: (?=x)
      set: a
    - match: y
      scope: test.b
"#;

    let line = "xyz";
    let expect = ["<source.test>, <test.b>", "<source.test>, <test.prototype>"];
    expect_scope_stacks(line, &expect, syntax).unwrap();
}

#[test]
fn can_parse_non_consuming_set_after_consuming_push_that_does_not_loop() {
    let syntax = r#"
name: test
scope: source.test
contexts:
  main:
    # This makes us go into "a", but we consumed a character
    - match: t
      push: a
    - match: \w+
      scope: test.matched
  a:
    # This makes us go into "b" without consuming
    - match: (?=e)
      set: b
  b:
    # This match does not result in an infinite loop because we already consumed
    # a character to get into "a", so it's ok to pop back into "main".
    - match: (?=e)
      pop: true
"#;

    let line = "test";
    let expect = ["<source.test>, <test.matched>"];
    expect_scope_stacks(line, &expect, syntax).unwrap();
}

#[test]
fn can_parse_non_consuming_set_after_consuming_set_that_does_not_loop() {
    let syntax = r#"
name: test
scope: source.test
contexts:
  main:
    - match: (?=hello)
      push: a
    - match: \w+
      scope: test.matched
  a:
    - match: h
      set: b
  b:
    - match: (?=e)
      set: c
  c:
    # This is not an infinite loop because "a" consumed a character, so we can
    # actually pop back into main and then match the rest of the input.
    - match: (?=e)
      pop: true
"#;

    let line = "hello";
    let expect = ["<source.test>, <test.matched>"];
    expect_scope_stacks(line, &expect, syntax).unwrap();
}

#[test]
fn a_set_taken_again_with_other_captures_is_not_a_loop() {
    // Not one of the upstream tests: it covers the key `set_state_hash`
    // uses, which the vendored copy extends (see PATCHED.md).
    //
    // `x` and `y` take each other's `set` at one byte, which is a loop only
    // if everything they carry is the same on the second lap. `y` carries what
    // `main` captured, and its pop pattern `(?=\1a)` reads it, so a lap that
    // arrives with other captures is not a repeat. On "baa" the guard used to
    // read it as one, skipped the `a` at byte 1, and left it unscoped.
    let syntax = r#"
name: test
scope: source.test
contexts:
  main:
    - match: (?=(b))
      set: y
    - match: (?=(a))
      set: y
  x:
    - match: (?=\1a)
      pop: true
    - match: \1
      scope: test.hit
      pop: true
  y:
    - match: (?=\1a)
      pop: true
    - match: (?=(a))
      set: x
"#;

    let syntax = SyntaxDefinition::load_from_str(syntax, true, None).unwrap();
    let ops = parse_in_time("baa\n", syntax).unwrap();
    let hit = syntect::parsing::Scope::new("test.hit").unwrap();
    let starts: Vec<usize> = ops
        .iter()
        .filter(|(_, op)| matches!(op, ScopeStackOp::Push(scope) if *scope == hit))
        .map(|(at, _)| *at)
        .collect();
    assert_eq!(starts, [1, 2], "both a's are scoped; got {ops:?}");
}
