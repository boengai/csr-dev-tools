//! HTML minifying.

/// The tags whose whitespace is kept.
const KEPT_TAGS: [&str; 4] = ["pre", "script", "style", "code"];

fn placeholder(index: usize) -> String {
    format!("\0PRESERVE_{index}\0")
}

/// Moves every `tag` block of `html` into `blocks`, leaving a placeholder for
/// each. A block runs from an opening tag to the first closing tag after it.
fn keep_blocks(html: &str, tag: &str, blocks: &mut Vec<String>) -> String {
    // Only ASCII letters change case, so every offset in `lower` is the same
    // one in `html`. No other character's lowercase can spell one of these tags.
    let lower = html.to_ascii_lowercase();
    let close_tag = format!("</{tag}>");
    let mut out = String::new();
    // How much of `html` is in `out` or `blocks`.
    let mut done = 0;

    for (open, _) in lower.match_indices(&format!("<{tag}")) {
        // An opening tag inside the last block is part of it.
        if open < done {
            continue;
        }
        let Some(at) = lower.get(open..).and_then(|from| from.find(&close_tag)) else {
            break;
        };
        let end = open + at + close_tag.len();
        if let (Some(before), Some(block)) = (html.get(done..open), html.get(open..end)) {
            out.push_str(before);
            out.push_str(&placeholder(blocks.len()));
            blocks.push(block.to_string());
            done = end;
        }
    }

    out.push_str(html.get(done..).unwrap_or_default());
    out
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
        html = keep_blocks(&html, tag, &mut blocks);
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
