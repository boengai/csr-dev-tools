//! The Typst worker's answer, read from its bytes (`worker-typst`'s
//! `request.rs`): the number of pages, each page's length and SVG, then the PDF.
//! Every length is a little-endian `u32`.

/// The pages' SVGs, in order, and the PDF.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Reply<'a> {
    pub(super) pages: Vec<&'a str>,
    pub(super) pdf: &'a [u8],
}

/// `None` for bytes that are not such an answer.
pub(super) fn read(bytes: &[u8]) -> Option<Reply<'_>> {
    let (count, mut rest) = length(bytes)?;
    // Not reserved for `count`, which the bytes may not bear out.
    let mut pages = Vec::new();
    for _ in 0..count {
        let (size, after) = length(rest)?;
        let (svg, after) = after.split_at_checked(size)?;
        pages.push(std::str::from_utf8(svg).ok()?);
        rest = after;
    }
    Some(Reply { pages, pdf: rest })
}

fn length(bytes: &[u8]) -> Option<(usize, &[u8])> {
    let (head, rest) = bytes.split_first_chunk::<4>()?;
    Some((usize::try_from(u32::from_le_bytes(*head)).ok()?, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_is_its_pages_in_order_and_the_rest_is_the_pdf() {
        let bytes = [
            &[2, 0, 0, 0][..],
            &[4, 0, 0, 0],
            b"<a/>",
            &[2, 0, 0, 0],
            "é".as_bytes(),
            b"%PDF",
        ]
        .concat();
        assert_eq!(
            read(&bytes),
            Some(Reply {
                pages: vec!["<a/>", "é"],
                pdf: b"%PDF",
            })
        );
        // The worker's answer to blank Markdown.
        assert_eq!(
            read(&[0; 4]),
            Some(Reply {
                pages: vec![],
                pdf: b"",
            })
        );
    }

    #[test]
    fn bytes_that_stop_short_or_hold_no_text_are_no_reply() {
        let cases: [&[u8]; 6] = [
            &[],
            &[1, 0, 0],
            &[1, 0, 0, 0],
            &[1, 0, 0, 0, 5, 0, 0, 0, b'<'],
            &[255, 255, 255, 255, 0, 0, 0, 0],
            &[1, 0, 0, 0, 1, 0, 0, 0, 0xff],
        ];
        for bytes in cases {
            assert_eq!(read(bytes), None, "{bytes:?}");
        }
    }
}
