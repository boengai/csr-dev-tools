//! What a request and its answer hold.
//!
//! The request is the Markdown. The answer is bytes, every length a
//! little-endian `u32`:
//!
//! | bytes | what |
//! |---|---|
//! | 4 | the number of pages, `n` |
//! | `n` times: 4, then that many | one page's SVG, UTF-8, in page order |
//! | the rest | the PDF |
//!
//! Blank Markdown has no pages and no PDF: its answer is four zero bytes. The
//! SVGs are `typst_svg::svg`'s, which write no `style` and no script, so the
//! preview puts them in the page as they are (ADR-0034, the amendment of
//! 2026-11-29).
//!
//! A refusal is the size limit's text, which counts characters, or Typst's
//! messages after `Typst compile failed: `.

use logic_pdf::Compiled;

/// The most Markdown a compile takes, in characters (Unicode scalar values).
///
/// What Typst takes to lay a document out follows its characters, not the bytes
/// they are written in: three bytes of Japanese cost it about what three bytes of
/// English do for one character, so a limit in bytes refused a Japanese document
/// at a third of the length of an English one (#905). `tests/built_wasm_limit.rs`
/// compiles the longest document of each script this allows, in the wasm as it
/// ships, within a time and a memory bound.
const MAX_MARKDOWN_CHARS: usize = 256 * 1024;

/// Compiles `markdown` and lays out the answer. `started` is called once the
/// request is accepted, before Typst runs.
pub(crate) fn answer(markdown: &str, started: impl FnOnce()) -> Result<Vec<u8>, String> {
    // Blank first, as `main` does: blank input of any length is an empty answer.
    if markdown.trim().is_empty() {
        return encode(&Compiled::default());
    }
    // A character is at least a byte, so a text of that many bytes needs no count.
    if markdown.len() > MAX_MARKDOWN_CHARS {
        let characters = markdown.chars().count();
        if characters > MAX_MARKDOWN_CHARS {
            return Err(format!(
                "Input too large ({} characters). Maximum is {} characters.",
                grouped(characters),
                grouped(MAX_MARKDOWN_CHARS)
            ));
        }
    }
    started();
    let compiled = logic_pdf::compile_markdown(markdown).map_err(|error| error.to_string())?;
    encode(&compiled)
}

/// `number` with a comma between its thousands: `262,144`.
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn encode(compiled: &Compiled) -> Result<Vec<u8>, String> {
    let svg_bytes: usize = compiled.svgs.iter().map(|svg| 4 + svg.len()).sum();
    let mut out = Vec::with_capacity(4 + svg_bytes + compiled.pdf.len());
    out.extend(length(compiled.svgs.len())?);
    for svg in &compiled.svgs {
        out.extend(length(svg.len())?);
        out.extend_from_slice(svg.as_bytes());
    }
    out.extend_from_slice(&compiled.pdf);
    Ok(out)
}

fn length(of: usize) -> Result<[u8; 4], String> {
    // A wasm32 length always fits; this is the host's arm.
    u32::try_from(of)
        .map(u32::to_le_bytes)
        .map_err(|_| "The compiled document is too large".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_is_a_count_then_each_page_then_the_pdf() {
        let compiled = Compiled {
            svgs: vec!["<a/>".to_owned(), "é".to_owned()],
            pdf: b"%PDF".to_vec(),
        };
        assert_eq!(
            encode(&compiled).unwrap(),
            [
                &[2, 0, 0, 0][..],
                &[4, 0, 0, 0],
                b"<a/>",
                &[2, 0, 0, 0],
                "é".as_bytes(),
                b"%PDF",
            ]
            .concat()
        );
    }

    #[test]
    fn blank_markdown_is_four_zero_bytes_and_starts_nothing() {
        for blank in ["", " \n\t ", &" ".repeat(MAX_MARKDOWN_CHARS + 1)] {
            let mut started = false;
            assert_eq!(answer(blank, || started = true).unwrap(), [0; 4]);
            assert!(!started);
        }
    }

    #[test]
    fn a_document_answers_with_what_the_logic_crate_compiles() {
        // Long enough for a second page.
        let markdown = "A line of text.\n\n".repeat(60);
        let mut starts = 0;
        let answered = answer(&markdown, || starts += 1).unwrap();
        let compiled = logic_pdf::compile_markdown(&markdown).unwrap();

        assert_eq!(starts, 1);
        assert_eq!(compiled.svgs.len(), 2);
        assert_eq!(answered, encode(&compiled).unwrap());
    }

    #[test]
    fn the_limit_is_in_characters_and_one_over_is_refused() {
        // Of one, two, three and four bytes each: the limit is not a count of bytes.
        for character in ['x', 'é', '漢', '🎉'] {
            let over = character.to_string().repeat(MAX_MARKDOWN_CHARS + 1);
            let mut started = false;
            assert_eq!(
                answer(&over, || started = true).unwrap_err(),
                "Input too large (262,145 characters). Maximum is 262,144 characters."
            );
            assert!(!started);

            // At the limit it is accepted, though it is up to four times the bytes
            // that were once the limit. The spaces after a short document cost
            // Typst nothing.
            let at = character.to_string() + &" ".repeat(MAX_MARKDOWN_CHARS - 1);
            assert_eq!(at.chars().count(), MAX_MARKDOWN_CHARS);
            assert!(answer(&at, || {}).is_ok());
        }
    }

    #[test]
    fn a_number_is_grouped_by_thousands() {
        let groups: Vec<_> = [0, 7, 999, 1_000, 12_345, 262_144, 1_000_000]
            .map(grouped)
            .into();
        assert_eq!(
            groups,
            ["0", "7", "999", "1,000", "12,345", "262,144", "1,000,000"]
        );
    }

    #[test]
    fn a_document_typst_refuses_answers_with_its_message() {
        // Strong text nested past Typst's show-rule depth.
        let nested = "**a ".repeat(100) + &"a**".repeat(100);
        let mut started = false;
        let refusal = answer(&nested, || started = true).unwrap_err();
        assert!(started, "a refusal by Typst comes after the start");
        assert_eq!(
            refusal,
            "Typst compile failed: maximum show rule depth exceeded"
        );
    }
}
