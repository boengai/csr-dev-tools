//! HTML minifying.

/// The tags whose whitespace is kept.
const KEPT_TAGS: [&str; 5] = ["pre", "script", "style", "code", "textarea"];

/// Whether `needle` (ASCII, lowercase) sits at `at` in `hay`, in any ASCII case.
fn matches_at(hay: &[u8], at: usize, needle: &str) -> bool {
    hay.get(at..at + needle.len())
        .is_some_and(|found| found.eq_ignore_ascii_case(needle.as_bytes()))
}

/// The first place at or after `from` where `needle` matches, in any ASCII
/// case. Only ASCII is folded, so a byte offset in the result is an offset into
/// the original text: no copy that has other lengths is ever searched.
fn find_ignore_ascii_case(hay: &[u8], from: usize, needle: &str) -> Option<usize> {
    let last = hay.len().checked_sub(needle.len())?;
    (from..=last).find(|&at| matches_at(hay, at, needle))
}

/// Whether `byte` can follow a tag's name.
fn ends_name(byte: Option<&u8>) -> bool {
    matches!(
        byte,
        Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
    )
}

/// The end, just past the `>`, of the first end tag `</name`, spaces and `>` at
/// or after `from`, whatever the case of the name.
fn find_end_tag(hay: &[u8], from: usize, name: &str) -> Option<usize> {
    let mut at = from;
    loop {
        let open = find_ignore_ascii_case(hay, at, &format!("</{name}"))?;
        let mut end = open + 2 + name.len();
        while hay.get(end).is_some_and(u8::is_ascii_whitespace) {
            end += 1;
        }
        if hay.get(end) == Some(&b'>') {
            return Some(end + 1);
        }
        at = open + 1;
    }
}

/// A character that is not in `input`, so that no text in it can be taken for a
/// placeholder.
fn pick_sentinel(input: &str) -> Option<char> {
    ('\u{0}'..='\u{8}')
        .chain('\u{E000}'..='\u{F8FF}')
        .find(|c| !input.contains(*c))
}

/// The end, just past the `>`, of the start tag whose name begins at `from`, or
/// the end of the text. A quoted attribute value (a quote right after `=`) can
/// hold `>` or `<!--`.
fn start_tag_end(bytes: &[u8], from: usize) -> usize {
    let mut quote: Option<u8> = None;
    let mut after_eq = false;
    // In an unquoted value a quote is a character, and whitespace or `>` ends it.
    let mut unquoted = false;
    for (at, &byte) in bytes.iter().enumerate().skip(from) {
        match quote {
            Some(open) if byte == open => quote = None,
            Some(_) => {}
            None if byte == b'>' => return at + 1,
            None if unquoted => unquoted = !byte.is_ascii_whitespace(),
            None if after_eq && matches!(byte, b'"' | b'\'') => {
                quote = Some(byte);
                after_eq = false;
            }
            None if after_eq && !byte.is_ascii_whitespace() => {
                after_eq = false;
                unquoted = true;
            }
            None => {
                if !byte.is_ascii_whitespace() {
                    after_eq = byte == b'=';
                }
            }
        }
    }
    bytes.len()
}

fn slice(text: &str, from: usize, to: usize) -> &str {
    text.get(from..to).unwrap_or_default()
}

/// What a search is known not to find, so that it is not run again for every
/// later start: where one fails, it fails for all that follow.
#[derive(Default)]
struct Missing {
    gt: bool,
    comment_close: bool,
    title_close: bool,
    close: [bool; KEPT_TAGS.len()],
}

/// One pass from left to right: drops comments, and swaps each whitespace
/// sensitive block (`pre`, `script`, `style`, `code`, `textarea`, whole tag
/// names in any ASCII case) for a placeholder. The outermost block wins, so a
/// block inside another stays in it, and nothing has to be put back in a
/// particular order.
fn extract_blocks(input: &str, sentinel: char) -> (String, Vec<&str>) {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut blocks: Vec<&str> = Vec::new();
    let mut missing = Missing::default();
    let mut copied = 0;
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }

        if matches_at(bytes, i, "<!--") {
            if !missing.comment_close {
                if let Some(end) = find_ignore_ascii_case(bytes, i + 2, "-->") {
                    out.push_str(slice(input, copied, i));
                    copied = end + 3;
                    i = copied;
                    continue;
                }
                missing.comment_close = true;
            }
            i += 1;
            continue;
        }

        if let Some(end) = take_block(input, i, &mut missing) {
            out.push_str(slice(input, copied, i));
            out.push(sentinel);
            out.push_str(&blocks.len().to_string());
            out.push(sentinel);
            blocks.push(slice(input, i, end));
            copied = end;
            i = end;
            continue;
        }

        // `<title>` holds text only: tags and comment openers in it are characters.
        if matches_at(bytes, i + 1, "title") && ends_name(bytes.get(i + 6)) && !missing.title_close
        {
            let content = start_tag_end(bytes, i + 6);
            match find_end_tag(bytes, content, "title") {
                Some(end) => {
                    i = end;
                    continue;
                }
                None => missing.title_close = true,
            }
        }
        // Any other start tag: its attribute values are text, not markup.
        i = if bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
            start_tag_end(bytes, i + 1)
        } else {
            i + 1
        };
    }

    out.push_str(slice(input, copied, input.len()));
    (out, blocks)
}

/// Where the kept block that opens at `at` ends, if one does.
fn take_block(input: &str, at: usize, missing: &mut Missing) -> Option<usize> {
    let bytes = input.as_bytes();
    for (k, tag) in KEPT_TAGS.iter().enumerate() {
        let name_end = at + 1 + tag.len();
        if !matches_at(bytes, at + 1, tag)
            || !ends_name(bytes.get(name_end))
            || missing.gt
            || missing.close[k]
        {
            continue;
        }
        let Some(gt) = bytes.get(name_end..)?.iter().position(|&b| b == b'>') else {
            missing.gt = true;
            continue;
        };
        match find_end_tag(bytes, name_end + gt + 1, tag) {
            Some(end) => return Some(end),
            None => missing.close[k] = true,
        }
    }
    None
}

/// Puts the blocks back where their placeholders are.
fn restore_blocks(text: &str, sentinel: char, blocks: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(sentinel) {
        out.push_str(before);
        let block = after
            .split_once(sentinel)
            .and_then(|(index, tail)| Some((blocks.get(index.parse::<usize>().ok()?)?, tail)));
        if let Some((block, tail)) = block {
            out.push_str(block);
            rest = tail;
        } else {
            out.push(sentinel);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    // With no free character for a placeholder (each is in the input), the
    // input is left as it is.
    let Some(sentinel) = pick_sentinel(input) else {
        return input.to_string();
    };
    let (html, blocks) = extract_blocks(input, sentinel);

    let collapsed = html.split_whitespace().collect::<Vec<_>>().join(" ");
    // Every run of whitespace is one space by now.
    let joined = collapsed.replace("> <", "><");

    restore_blocks(&joined, sentinel, &blocks)
}
