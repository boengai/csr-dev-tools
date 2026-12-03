//! A small HTML tokenizer: where tags, attributes and comments start and end.

/// HTML whitespace (the chars that separate a tag name from its attributes).
pub(super) fn is_html_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

/// The value of an attribute, as char indices into the scanned text.
pub(super) struct AttrValue {
    /// First char of the value (after the opening quote, if any).
    pub(super) start: usize,
    /// One past the last char of the value (the closing quote, if any, is at `end`).
    pub(super) end: usize,
    pub(super) quote: Option<char>,
}

/// One attribute of a tag: `start..name_end` is the name, `end` is one past
/// the whole attribute (name, `=`, spacing and value). A quoted value that
/// never closes runs to the end of the text, and so does its tag: the tag is
/// not closed, and its attributes are not used.
pub(super) struct Attr {
    pub(super) start: usize,
    pub(super) name_end: usize,
    pub(super) end: usize,
    pub(super) value: Option<AttrValue>,
}

/// The first index at or after `from` whose char fails `keep`, or the end of
/// `chars`. A scan that ends at its first miss, so it cannot spin.
pub(super) fn skip_while(chars: &[char], from: usize, keep: impl Fn(char) -> bool) -> usize {
    chars.get(from..).map_or(from, |tail| {
        from + tail.iter().take_while(|&&c| keep(c)).count()
    })
}

/// Scan the body of a start or end tag, from `i` (just after the tag name) to
/// the `>` that closes it. Returns the attributes, the index one past the `>`
/// (or `chars.len()` if the tag never closes) and whether it closed.
///
/// This follows the HTML tokenizer's attribute states, which is what the
/// browser that later parses our output does, so the two never disagree about
/// where a tag ends: a quote only opens a value right after `=`, a quoted
/// value runs to its matching quote (a `>` inside it does not end the tag),
/// and the first char of a name is always part of the name (so `=` can be
/// one). Every turn consumes at least one char, so there are no more turns
/// than chars and the scan is linear.
pub(super) fn scan_tag(chars: &[char], mut i: usize) -> (Vec<Attr>, usize, bool) {
    let len = chars.len();
    let mut attrs = Vec::new();
    for _ in 0..len {
        i = skip_while(chars, i, |c| is_html_space(c) || c == '/');
        let Some(&first) = chars.get(i) else {
            break;
        };
        if first == '>' {
            return (attrs, i + 1, true);
        }

        let start = i;
        // The first char is part of the name even if it is `=`.
        let name_end = skip_while(chars, i + 1, |c| {
            !is_html_space(c) && !matches!(c, '/' | '=' | '>')
        });

        // Optional `= value`, with whitespace allowed around the `=`.
        let k = skip_while(chars, name_end, is_html_space);
        let mut end = name_end;
        let mut value = None;
        if chars.get(k) == Some(&'=') {
            let k = skip_while(chars, k + 1, is_html_space);
            if let Some(&quote @ ('"' | '\'')) = chars.get(k) {
                let vstart = k + 1;
                let vend = skip_while(chars, vstart, |c| c != quote);
                end = (vend + 1).min(len);
                value = Some(AttrValue {
                    start: vstart,
                    end: vend,
                    quote: Some(quote),
                });
            } else {
                let vend = skip_while(chars, k, |c| !is_html_space(c) && c != '>');
                end = vend;
                value = Some(AttrValue {
                    start: k,
                    end: vend,
                    quote: None,
                });
            }
        }
        attrs.push(Attr {
            start,
            name_end,
            end,
            value,
        });
        i = end;
    }
    (attrs, len, false)
}

/// Index one past the `>` that closes the tag whose name ends at `i`.
pub(super) fn tag_end(chars: &[char], i: usize) -> usize {
    scan_tag(chars, i).1
}

/// Elements whose content is text with character references decoded
/// (RCDATA). Their content is escaped, not removed: writing `<` as `&lt;`
/// shows the same text there. The raw-text elements (style, xmp, noembed,
/// noframes, noscript, plaintext) do not decode references, so they are
/// stripped with their content instead (see [`sanitize_pass`]).
pub(super) const TEXT_ELEMENTS: [&str; 2] = ["textarea", "title"];

/// Does `chars[at..]` start with `pattern` (lower-case ASCII), ignoring ASCII case?
pub(super) fn starts_with_ci(chars: &[char], at: usize, pattern: &str) -> bool {
    pattern.chars().enumerate().all(|(offset, expected)| {
        chars
            .get(at + offset)
            .is_some_and(|c| c.to_ascii_lowercase() == expected)
    })
}

/// One past the end of the comment that starts with `<!--` at `i`, or `None`
/// if it never closes. Per the HTML tokenizer a comment ends at `-->` or
/// `--!>`, and `<!-->` / `<!--->` are complete comments.
pub(super) fn comment_end(chars: &[char], i: usize) -> Option<usize> {
    let start = i + 4;
    if chars.get(start) == Some(&'>') {
        return Some(start + 1);
    }
    if chars.get(start..start + 2) == Some(&['-', '>'][..]) {
        return Some(start + 2);
    }
    chars
        .get(start..)?
        .windows(3)
        .enumerate()
        .find_map(|(offset, window)| {
            let at = start + offset;
            match window {
                ['-', '-', '>'] => Some(at + 3),
                ['-', '-', '!'] if chars.get(at + 3) == Some(&'>') => Some(at + 4),
                _ => None,
            }
        })
}

/// Elements whose content a browser reads as raw text up to the matching
/// close tag (no markup, no references). `plaintext` has no close tag.
pub(super) const RAW_TEXT_ELEMENTS: [&str; 8] = [
    "script",
    "iframe",
    "style",
    "xmp",
    "noembed",
    "noframes",
    "noscript",
    "plaintext",
];

/// Index of the `</name` that ends the text-element content starting at
/// `from` (a close tag needs a space, `/` or `>` after the name), or `chars.len()`.
pub(super) fn find_closer(chars: &[char], from: usize, name: &str) -> usize {
    let closer = format!("</{name}");
    (from..chars.len())
        .find(|&j| {
            chars[j] == '<'
                && starts_with_ci(chars, j, &closer)
                && chars
                    .get(j + closer.len())
                    .is_some_and(|&c| is_html_space(c) || matches!(c, '/' | '>'))
        })
        .unwrap_or(chars.len())
}

/// Where tags start in a text, in two strengths (see [`real_tag_starts`]).
pub(super) struct TagStarts {
    /// `<` that the strippers must see: real tag starts, plus a `<` inside a
    /// tag name or among attribute names or unquoted values, which is not
    /// markup to a browser but may join into a tag once its surroundings go.
    pub(super) visible: Vec<bool>,
    /// Only the `<` a browser reads as the start of a tag. A `</name` here is
    /// a real end tag, so it can close a stripped element.
    pub(super) genuine: Vec<bool>,
}

/// One past the first `>` after the two chars that open a bogus construct
/// (`<!`, `<?`, `</ `) at `at`, or the end of the text.
pub(super) fn bogus_end(chars: &[char], at: usize) -> usize {
    chars
        .get(at + 2..)
        .and_then(|tail| tail.iter().position(|&c| c == '>'))
        .map_or(chars.len(), |found| at + 2 + found + 1)
}

/// Which `<` in `chars` start a real tag, as a browser tokenizes the text?
///
/// The strippers look for `<script`, `<base` and the like by substring, but
/// that text is only markup where a browser would read markup: not inside a
/// quoted attribute value (`<p title="<base href='">`), a comment, or the
/// content of a raw-text or text element. Matching it there changes (or, with
/// an unmatched quote, truncates) markup that was safe. This walk follows the
/// same rules as [`rewrite_attributes`] (tags through [`scan_tag`], comments,
/// bogus `<!`/`<?`/`</ ` constructs up to their first `>`) and, like a
/// browser, treats the content of raw-text and text elements as text up to
/// the close tag (when there is none, the strippers drop only the open tag and
/// the content becomes markup, so it is walked as markup). The walk stops at a tag that never closes (the rest is
/// inside it, and a browser drops it). Linear: every step moves forward.
pub(super) fn real_tag_starts(chars: &[char]) -> TagStarts {
    let len = chars.len();
    let mut starts = vec![false; len];
    let mut genuine = vec![false; len];
    let mut no_closer: Vec<String> = Vec::new();
    let mut i = 0;
    // Every turn moves forward, so there are no more turns than chars.
    for _ in 0..len {
        let Some(&here) = chars.get(i) else {
            break;
        };
        let ('<', Some(&next)) = (here, chars.get(i + 1)) else {
            i += 1;
            continue;
        };
        let is_end_tag = next == '/' && chars.get(i + 2).is_some_and(char::is_ascii_alphabetic);
        if !(next.is_ascii_alphabetic() || is_end_tag) {
            if next == '!' && chars.get(i + 2..i + 4) == Some(&['-', '-'][..]) {
                i = comment_end(chars, i).unwrap_or(len);
            } else if matches!(next, '!' | '?' | '/') {
                i = bogus_end(chars, i);
            } else {
                i += 1;
            }
            continue;
        }
        starts[i] = true;
        genuine[i] = true;
        let name_start = i + if is_end_tag { 2 } else { 1 };
        let name_end = skip_while(chars, name_start, |c| {
            !is_html_space(c) && !matches!(c, '/' | '>')
        });
        let name: String = chars[name_start..name_end]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();
        let (attrs, end, closed) = scan_tag(chars, name_end);
        if !closed {
            break;
        }
        // A `<` in the tag name or among the attribute names is not markup to
        // a browser either, but stripping it removes text that would join into
        // a tag once its surroundings go (`<scr<script>q</script>ipt ...>`),
        // so those stay visible to the strippers. Only quoted values are
        // hidden: text there stays text, whatever is removed around it.
        for (k, c) in chars.iter().enumerate().take(end).skip(name_start) {
            if *c == '<' {
                starts[k] = true;
            }
        }
        for attr in &attrs {
            if let Some(v) = &attr.value
                && v.quote.is_some()
            {
                starts[v.start..v.end].fill(false);
            }
        }
        i = end;
        if !is_end_tag
            && (RAW_TEXT_ELEMENTS.contains(&name.as_str())
                || TEXT_ELEMENTS.contains(&name.as_str()))
            && !no_closer.contains(&name)
        {
            let stop = find_closer(chars, i, &name);
            if stop == len {
                // No close tag: the strippers drop just this open tag, and
                // what follows becomes markup, so keep walking it as markup
                // (over-marking only strips more). Later ones have no closer
                // either; do not search to the end again for each.
                no_closer.push(name);
            } else {
                i = stop;
            }
        }
    }
    TagStarts {
        visible: starts,
        genuine,
    }
}
