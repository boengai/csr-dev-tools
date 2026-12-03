//! HTML minifying.

use crate::scan::run_len;

/// The tags whose whitespace is kept.
const KEPT_TAGS: [&str; 5] = ["pre", "script", "style", "code", "textarea"];

/// What follows `prefix` (ASCII) at the start of `hay`, in any ASCII case.
fn after_prefix<'a>(hay: &'a [u8], prefix: &str) -> Option<&'a [u8]> {
    let (head, tail) = hay.split_at_checked(prefix.len())?;
    head.eq_ignore_ascii_case(prefix.as_bytes()).then_some(tail)
}

/// What follows the first `needle` (ASCII) in `hay`, in any ASCII case. Only
/// ASCII is folded, so a place in the result is a place in the original text:
/// no copy that has other lengths is ever searched.
fn after_first<'a>(hay: &'a [u8], needle: &str) -> Option<&'a [u8]> {
    (0..hay.len()).find_map(|at| after_prefix(&hay[at..], needle))
}

/// Whether `byte` can follow a tag's name.
fn ends_name(byte: Option<&u8>) -> bool {
    matches!(
        byte,
        Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
    )
}

/// What follows the first end tag `</name`, spaces and `>` in `hay`, whatever
/// the case of the name.
fn after_end_tag<'a>(hay: &'a [u8], name: &str) -> Option<&'a [u8]> {
    let needle = format!("</{name}");
    (0..hay.len()).find_map(|at| {
        let after_name = after_prefix(&hay[at..], &needle)?;
        let blanks = run_len(after_name, |byte| byte.is_ascii_whitespace());
        after_name[blanks..].strip_prefix(b">")
    })
}

/// A character that is not in `input`, so that no text in it can be taken for a
/// placeholder.
fn pick_sentinel(input: &str) -> Option<char> {
    ('\u{0}'..='\u{8}')
        .chain('\u{E000}'..='\u{F8FF}')
        .find(|c| !input.contains(*c))
}

/// Where a scan of a start tag stands in its attributes.
#[derive(Clone, Copy)]
enum Attribute {
    /// Between attributes, or in a name.
    Name,
    /// After an `=`: the value follows, after any whitespace.
    Equals,
    /// In an unquoted value. A quote there is a character, and whitespace
    /// ends it.
    Unquoted,
    /// In a quoted value, which its quote ends: it can hold `>` or `<!--`.
    Quoted(u8),
}

impl Attribute {
    /// Where the scan stands after `byte`.
    fn after(self, byte: u8) -> Self {
        match (self, byte) {
            (Self::Quoted(open), _) if byte == open => Self::Name,
            (Self::Unquoted, _) if byte.is_ascii_whitespace() => Self::Name,
            (Self::Equals, b'"' | b'\'') => Self::Quoted(byte),
            (Self::Equals, _) if !byte.is_ascii_whitespace() => Self::Unquoted,
            (Self::Name, b'=') => Self::Equals,
            _ => self,
        }
    }
}

/// What follows the start tag whose name begins `rest`: the text after its
/// `>`, or nothing. A quoted attribute value (a quote right after `=`) can hold
/// `>` or `<!--`.
fn after_start_tag(mut rest: &[u8]) -> &[u8] {
    let mut attribute = Attribute::Name;
    while let [byte, tail @ ..] = rest {
        if *byte == b'>' && !matches!(attribute, Attribute::Quoted(_)) {
            return tail;
        }
        attribute = attribute.after(*byte);
        rest = tail;
    }
    rest
}

fn slice(text: &str, from: usize, to: usize) -> &str {
    text.get(from..to).unwrap_or_default()
}

/// What a search is known not to find, so that it is not run again for every
/// later start: where one fails, it fails for all that follow.
#[derive(Default)]
struct Missing {
    comment_close: bool,
    title_close: bool,
    /// For each kept tag: no end tag follows. With no `>` at all after a tag
    /// name, none of them has one.
    close: [bool; KEPT_TAGS.len()],
}

/// One pass from left to right: drops comments, and swaps each whitespace
/// sensitive block (`pre`, `script`, `style`, `code`, `textarea`, whole tag
/// names in any ASCII case) for a placeholder. The outermost block wins, so a
/// block inside another stays in it, and nothing has to be put back in a
/// particular order. It looks at each `<` once, at most as many turns as there
/// are `<`.
fn extract_blocks(input: &str, sentinel: char) -> (String, Vec<&str>) {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut blocks: Vec<&str> = Vec::new();
    let mut missing = Missing::default();
    // The text before `copied` is in `out`, or was taken out of it. The `<` before
    // `read_to` are in what has been read: a comment, a block, a title or a tag.
    let mut copied = 0;
    let mut read_to = 0;
    // Where what follows `after` starts.
    let end_of = |after: &[u8]| bytes.len() - after.len();

    for (at, _) in bytes.iter().enumerate().filter(|&(_, &byte)| byte == b'<') {
        if at < read_to {
            continue;
        }
        let rest = &bytes[at..];

        if after_prefix(rest, "<!--").is_some() {
            if !missing.comment_close {
                match after_first(rest, "-->") {
                    Some(after) => {
                        out.push_str(slice(input, copied, at));
                        copied = end_of(after);
                        read_to = copied;
                    }
                    None => missing.comment_close = true,
                }
            }
            continue;
        }

        if let Some(len) = block_len(rest, &mut missing) {
            let end = at + len;
            out.push_str(slice(input, copied, at));
            out.push(sentinel);
            out.push_str(&blocks.len().to_string());
            out.push(sentinel);
            blocks.push(slice(input, at, end));
            copied = end;
            read_to = end;
            continue;
        }

        let after_lt = &rest[1..];
        // `<title>` holds text only: tags and comment openers in it are characters.
        let title = after_prefix(after_lt, "title").filter(|name| ends_name(name.first()));
        if let Some(name) = title.filter(|_| !missing.title_close) {
            match after_end_tag(after_start_tag(name), "title") {
                Some(after) => {
                    read_to = end_of(after);
                    continue;
                }
                None => missing.title_close = true,
            }
        }
        // Any other start tag: its attribute values are text, not markup.
        if after_lt.first().is_some_and(u8::is_ascii_alphabetic) {
            read_to = end_of(after_start_tag(after_lt));
        }
    }

    out.push_str(slice(input, copied, input.len()));
    (out, blocks)
}

/// How many of `rest`, which starts with a `<`, are the kept block that opens
/// there, if one does.
fn block_len(rest: &[u8], missing: &mut Missing) -> Option<usize> {
    for (k, tag) in KEPT_TAGS.iter().enumerate() {
        let Some(name) = after_prefix(&rest[1..], tag) else {
            continue;
        };
        if !ends_name(name.first()) || missing.close[k] {
            continue;
        }
        let mut inside = name.iter();
        if !inside.any(|&byte| byte == b'>') {
            missing.close = [true; KEPT_TAGS.len()];
            continue;
        }
        match after_end_tag(inside.as_slice(), tag) {
            Some(after) => return Some(rest.len() - after.len()),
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
