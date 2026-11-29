//! HTML minifying.

/// The tags whose whitespace is kept.
const KEPT_TAGS: [&str; 4] = ["pre", "script", "style", "code"];

fn placeholder(index: usize) -> String {
    format!("\0PRESERVE_{index}\0")
}

/// Moves the next `tag` block of `html` into `blocks`, leaving a placeholder.
/// `false` means there is none to move.
fn keep_next_block(html: &mut String, tag: &str, blocks: &mut Vec<String>) -> bool {
    let lower = html.to_lowercase();
    let close_tag = format!("</{tag}>");
    let Some(open) = lower.find(&format!("<{tag}")) else {
        return false;
    };
    let Some(mut close) = lower.find(&close_tag) else {
        return false;
    };
    // The first closing tag counts, even one that ends right where the opening
    // one starts. One that ends earlier cannot close it, so look from there.
    if close + close_tag.len() < open {
        let Some(at) = lower.get(open..).and_then(|from| from.find(&close_tag)) else {
            return false;
        };
        close = open + at;
    }
    let end = close + close_tag.len();
    // These offsets are the lowercased copy's. After a character whose
    // lowercase has another length, they can miss `html`'s tags or fall inside
    // one of its characters.
    if !html.get(open..).is_some_and(|from| from.contains('>')) {
        return false;
    }
    let (Some(before), Some(block), Some(after)) =
        (html.get(..open), html.get(open..end), html.get(end..))
    else {
        return false;
    };
    let replaced = format!("{before}{}{after}", placeholder(blocks.len()));
    blocks.push(block.to_string());
    *html = replaced;
    true
}

/// Moves every `tag` block of `html` into `blocks`. When shifted offsets keep
/// finding the same tags and never take them out, it moves none. Each real
/// block holds its closing tag, and at most one empty block comes before it, so
/// there are fewer turns than `limit`, the input's length.
fn keep_blocks(html: &mut String, tag: &str, blocks: &mut Vec<String>, limit: usize) {
    let (untouched, kept) = (html.clone(), blocks.len());
    let ended = (0..limit).any(|_| !keep_next_block(html, tag, blocks));
    if !ended {
        *html = untouched;
        blocks.truncate(kept);
    }
}

fn remove_comments(mut html: String) -> String {
    while let Some((before, comment)) = html
        .find("<!--")
        .and_then(|start| html.split_at_checked(start))
        && let Some((_, after)) = comment.split_once("-->")
    {
        html = format!("{before}{after}");
    }
    html
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let mut html = input.to_string();
    let mut blocks = Vec::new();
    for tag in KEPT_TAGS {
        keep_blocks(&mut html, tag, &mut blocks, input.len());
    }

    let words = remove_comments(html);
    let collapsed = words.split_whitespace().collect::<Vec<_>>().join(" ");
    // Every run of whitespace is one space by now.
    let joined = collapsed.replace("> <", "><");

    // Oldest first, so a block that a later one swallowed stays a placeholder.
    blocks
        .iter()
        .enumerate()
        .fold(joined, |html, (index, block)| {
            html.replace(&placeholder(index), block)
        })
}
