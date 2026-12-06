//! Every code block from the "does not return" and "compiles" tables of #350,
//! compiled end to end through `compile_markdown`. Each case runs on its own
//! thread against one shared deadline, so a regression of the syntect `set`
//! loop (see `wasm/vendor/syntect/PATCHED.md`) fails the test instead of
//! hanging the suite.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use logic_pdf::compile_markdown;

const DEADLINE: Duration = Duration::from_secs(60);

/// (language, code block body) for every row of the issue's two tables.
const CASES: &[(&str, &str)] = &[
    // Did not return.
    ("js", "x = 1 /* c */"),
    ("js", "x /* c */"),
    ("js", "a /* b */"),
    ("js", "1 /* c */"),
    ("js", "return x /* c */"),
    ("js", "  value /* c */"),
    ("js", "I /*"),
    ("javascript", "x = 1 /*"),
    ("js", "a /*\n*/"),
    // Compiled already; the guard must not break them.
    ("js", "const n = 42 /* answer */"),
    ("js", "let total = price /* per unit */;"),
    ("js", "total /* sum */ += 1"),
    ("js", "foo() /* c */"),
    ("js", "a/* c */"),
    ("js", "a /*c*/;"),
    ("js", "/* header */"),
    ("js", "x // y"),
    ("js", "x / y"),
    ("ts", "I /*"),
    ("jsx", "I /*"),
    ("java", "I /*"),
    ("c", "I /*"),
    ("rust", "I /*"),
    ("", "I /*"),
    ("typescript", "a /* b */"),
];

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "a host test: each case runs on its own thread, against one shared deadline"
)]
fn every_row_of_the_issue_tables_compiles_in_time() {
    let (tx, rx) = mpsc::channel();
    for (i, (lang, body)) in CASES.iter().enumerate() {
        let md = format!("```{lang}\n{body}\n```");
        let tx = tx.clone();
        // A thread stuck in a loop is left running; the test process exits
        // when the harness finishes.
        thread::spawn(move || {
            tx.send((
                i,
                compile_markdown(&md).map(|r| r.svgs.len()).map_err(|_| ()),
            ))
            .ok()
        });
    }
    drop(tx);

    let deadline = Instant::now() + DEADLINE;
    let mut done = vec![false; CASES.len()];
    while done.iter().any(|d| !d) {
        let Ok((i, result)) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        else {
            break;
        };
        done[i] = true;
        let pages = result.unwrap_or_else(|()| panic!("{:?} failed to compile", CASES[i]));
        assert!(pages >= 1, "{:?} produced no page", CASES[i]);
    }
    let hung: Vec<_> = CASES
        .iter()
        .zip(&done)
        .filter(|(_, d)| !**d)
        .map(|(c, _)| c)
        .collect();
    assert!(
        hung.is_empty(),
        "still compiling after {DEADLINE:?}: {hung:?}"
    );
}
