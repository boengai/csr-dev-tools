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
    /// A quoted value that reached the end of the text without its closing quote.
    pub(super) closed: bool,
}

/// One attribute of a tag: `start..name_end` is the name, `end` is one past
/// the whole attribute (name, `=`, spacing and value).
pub(super) struct Attr {
    pub(super) start: usize,
    pub(super) name_end: usize,
    pub(super) end: usize,
    pub(super) value: Option<AttrValue>,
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
/// one). Every loop turn consumes at least one char, so the scan is linear.
pub(super) fn scan_tag(chars: &[char], mut i: usize) -> (Vec<Attr>, usize, bool) {
    let len = chars.len();
    let mut attrs = Vec::new();
    while i < len {
        if is_html_space(chars[i]) || chars[i] == '/' {
            i += 1;
            continue;
        }
        if chars[i] == '>' {
            return (attrs, i + 1, true);
        }

        let start = i;
        i += 1; // the first char is part of the name even if it is `=`
        while i < len && !is_html_space(chars[i]) && !matches!(chars[i], '/' | '=' | '>') {
            i += 1;
        }
        let name_end = i;

        // Optional `= value`, with whitespace allowed around the `=`.
        let mut k = i;
        while k < len && is_html_space(chars[k]) {
            k += 1;
        }
        let mut end = name_end;
        let mut value = None;
        if k < len && chars[k] == '=' {
            k += 1;
            while k < len && is_html_space(chars[k]) {
                k += 1;
            }
            if k < len && matches!(chars[k], '"' | '\'') {
                let quote = chars[k];
                let vstart = k + 1;
                let mut vend = vstart;
                while vend < len && chars[vend] != quote {
                    vend += 1;
                }
                let closed = vend < len;
                end = if closed { vend + 1 } else { vend };
                value = Some(AttrValue {
                    start: vstart,
                    end: vend,
                    quote: Some(quote),
                    closed,
                });
            } else {
                let mut vend = k;
                while vend < len && !is_html_space(chars[vend]) && chars[vend] != '>' {
                    vend += 1;
                }
                end = vend;
                value = Some(AttrValue {
                    start: k,
                    end: vend,
                    quote: None,
                    closed: true,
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
    if start < chars.len() && chars[start] == '>' {
        return Some(start + 1);
    }
    if start + 1 < chars.len() && chars[start] == '-' && chars[start + 1] == '>' {
        return Some(start + 2);
    }
    let mut j = start;
    while j + 2 < chars.len() {
        if chars[j] == '-' && chars[j + 1] == '-' {
            if chars[j + 2] == '>' {
                return Some(j + 3);
            }
            if chars[j + 2] == '!' && j + 3 < chars.len() && chars[j + 3] == '>' {
                return Some(j + 4);
            }
        }
        j += 1;
    }
    None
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
    let mut j = from;
    while j < chars.len() {
        if chars[j] == '<'
            && starts_with_ci(chars, j, &closer)
            && j + closer.len() < chars.len()
            && (is_html_space(chars[j + closer.len()])
                || matches!(chars[j + closer.len()], '/' | '>'))
        {
            return j;
        }
        j += 1;
    }
    chars.len()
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
    while i < len {
        if chars[i] != '<' || i + 1 >= len {
            i += 1;
            continue;
        }
        let next = chars[i + 1];
        let is_end_tag = next == '/' && i + 2 < len && chars[i + 2].is_ascii_alphabetic();
        if !(next.is_ascii_alphabetic() || is_end_tag) {
            if next == '!' && i + 3 < len && chars[i + 2] == '-' && chars[i + 3] == '-' {
                i = comment_end(chars, i).unwrap_or(len);
            } else if matches!(next, '!' | '?' | '/') {
                i += 2;
                while i < len && chars[i] != '>' {
                    i += 1;
                }
                i = (i + 1).min(len);
            } else {
                i += 1;
            }
            continue;
        }
        starts[i] = true;
        genuine[i] = true;
        let name_start = i + if is_end_tag { 2 } else { 1 };
        let mut name_end = name_start;
        while name_end < len
            && !is_html_space(chars[name_end])
            && !matches!(chars[name_end], '/' | '>')
        {
            name_end += 1;
        }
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
