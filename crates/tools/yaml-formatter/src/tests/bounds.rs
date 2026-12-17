//! An untrusted source stays bounded: it is refused with a message, or written
//! out within the output limit, and never panics or takes a stack of its own to
//! hold. Each runs on a stack the size of WebAssembly's.

use super::*;
use std::fmt::Write;
use std::sync::mpsc;
use std::time::Duration;

/// Runs `body` on a 1 MiB stack, as the page runs it, and fails if it has not
/// finished in `seconds`: a source that makes the Tool hang is a failure here
/// and not a stuck run.
fn on_one_mebibyte(seconds: u64, body: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(move || {
            body();
            done.send(())
                .unwrap_or_else(|error| unreachable!("{error}"));
        })
        .unwrap_or_else(|error| unreachable!("{error}"));
    // A thread that panicked drops `done`, which reads as a disconnect.
    assert_eq!(
        finished.recv_timeout(Duration::from_secs(seconds)),
        Ok(()),
        "the thread panicked or took more than {seconds} s"
    );
}

/// `count` lines `pad(at)` then `tail`, each `at` spaces further in.
fn staircase(count: usize, tail: &str) -> String {
    (0..count).fold(String::new(), |mut text, at| {
        text.push_str(&" ".repeat(at));
        text.push_str(tail);
        text.push('\n');
        text
    })
}

/// A refusal reads as `main`'s `Invalid YAML: …`.
fn refused(source: &str) -> String {
    let error = written(source).unwrap_err();
    assert!(error.starts_with("Invalid YAML: "), "{error}");
    error
}

#[test]
fn deep_flow_collections_are_refused() {
    on_one_mebibyte(20, || {
        for depth in [200, 5_000, 100_000] {
            let sequences = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
            assert!(refused(&sequences).contains("too deep"));
            let maps = format!("a: {}1{}", "{b: ".repeat(depth), "}".repeat(depth));
            assert!(refused(&maps).contains("too deep"));
        }
    });
}

#[test]
fn deep_block_collections_are_refused() {
    on_one_mebibyte(20, || {
        let maps = staircase(1_000, "a:");
        assert!(refused(&format!("{maps}{}k: v", " ".repeat(1_000))).contains("too deep"));
        let items = staircase(1_000, "-");
        assert!(refused(&format!("{items}{}- 1", " ".repeat(1_000))).contains("too deep"));
    });
}

/// A pile of anchors and aliases that is a billion strings when expanded is
/// not expanded.
#[test]
fn a_pile_of_aliases_does_not_blow_up() {
    on_one_mebibyte(60, || {
        let mut lines = vec![
            r#"a0: &a0 ["lol", "lol", "lol", "lol", "lol", "lol", "lol", "lol", "lol"]"#.to_owned(),
        ];
        for at in 1..=40 {
            let previous = at - 1;
            let refs = vec![format!("*a{previous}"); 9].join(", ");
            lines.push(format!("a{at}: &a{at} [{refs}]"));
        }
        // Written once, as the text it is, or refused: either is small.
        let answer = written(&lines.join("\n")).unwrap_or_else(|error| error);
        assert!(answer.len() < 1_000_000, "{}", answer.len());
    });
}

#[test]
fn a_huge_scalar_and_a_huge_map_are_written_or_refused_in_bounds() {
    on_one_mebibyte(60, || {
        let scalar = format!("a: {}", "x".repeat(8 * 1024 * 1024));
        assert_eq!(written(&scalar).unwrap().len(), scalar.len() + 1);
        let map = (0..200_000).fold(String::new(), |mut text, at| {
            writeln!(text, "k{at}: {at}").unwrap_or_else(|error| unreachable!("{error}"));
            text
        });
        assert!(format(&map, &chosen("2", true)).unwrap().len() >= map.len());
        let items = "- a\n".repeat(500_000);
        assert_eq!(written(&items).unwrap().len(), items.len());
    });
}

/// A document that asks for more than the output limit is refused with the
/// writer's message, not written: 80 KB of source would be about 77 MB at the
/// widest indent, and `main` writes all of it.
#[test]
fn a_source_that_asks_for_too_much_output_is_refused() {
    on_one_mebibyte(60, || {
        let source = format!(
            "{}{}{}",
            "[".repeat(120),
            vec!["1"; 40_000].join(","),
            "]".repeat(120)
        );
        for sort in [false, true] {
            assert_eq!(
                format(&source, &chosen("16", sort)),
                Err("Output is too large (more than 64 MiB)".to_owned())
            );
        }
        // At two spaces the same source is written, 6 MB of it.
        assert!(format(&source, &chosen("2", false)).unwrap().len() > 5_000_000);
    });
}

/// Shapes that make a hand-written reader do quadratic work or recurse once per
/// character: each is a megabyte or more and has to finish in seconds, written
/// or refused.
#[test]
fn long_repetitive_shapes_finish_quickly() {
    on_one_mebibyte(60, || {
        let shapes = [
            "- ".repeat(500_000),
            "- - ".repeat(250_000),
            format!("[{}]", "1,".repeat(1_000_000)),
            format!("{{{}}}", "a: 1, ".repeat(300_000)),
            "\"".repeat(1_000_000),
            "'".repeat(1_000_000),
            "a: \"b".repeat(200_000),
            format!("a: {}", "&x ".repeat(300_000)),
            format!("a: {}", "!t ".repeat(300_000)),
            "? ".repeat(500_000),
            "a:\n  - b\n".repeat(100_000),
            format!("a: |\n{}", "  line\n".repeat(200_000)),
            "---\n".repeat(200_000),
            "#".repeat(2_000_000),
            "\n".repeat(2_000_000) + "a: 1",
            " ".repeat(2_000_000) + "a: 1",
            format!("{}a: 1", "\t".repeat(500_000)),
            format!("k: {}", "x".repeat(3_000_000)),
        ];
        for shape in shapes {
            for sort in [false, true] {
                let answer = format(&shape, &chosen("2", sort));
                drop(answer);
            }
        }
    });
}

#[test]
fn tags_directives_and_several_documents_are_written_or_refused_without_a_panic() {
    on_one_mebibyte(60, || {
        for source in [
            "!!python/object/apply:os.system [echo]",
            "a: !!binary aGVsbG8=",
            "%TAG ! tag:x,2000:\n---\na: !e!x 1",
            "---\na: 1\n---\nb: 2\n---\nc: 3",
            "a: 1\n...\n---\nb: 2\n...",
            "--- !!map\na: 1",
            "a: *undefined",
            "&a [*a]",
            "a: &a\n  b: *a",
            "\u{feff}a: 1",
            "a: \u{0}\u{1}\u{7f}",
        ] {
            drop(written(source));
        }
    });
}
