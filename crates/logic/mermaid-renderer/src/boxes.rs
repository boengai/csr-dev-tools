//! `box … end` blocks that hold more than participants. A `box` only groups
//! participants, so a message, a note, a `create` or a block inside one is an
//! error to Mermaid, and the block was meant as a `rect`.

use crate::colors::split;
use crate::sequence::{Kind, scan};

/// `code` with each closed `box` that holds more than participants written as a
/// `rect`: the colour it started with, or a grey where it had none, and the
/// rest of its header, the title, in a `%%` comment above, so that no text is
/// lost. Everything else stays byte for byte, a box that holds only
/// participants and a box that is never closed included.
pub(crate) fn to_rects(code: &str) -> String {
    rewritten(code).unwrap_or_else(|| code.to_owned())
}

fn rewritten(code: &str) -> Option<String> {
    let statements = scan(code)?;
    // The blocks still open, and which blocks hold more than participants and
    // which were closed.
    let mut open: Vec<usize> = Vec::new();
    let mut holds = vec![false; statements.len()];
    let mut closed = vec![false; statements.len()];
    for (index, statement) in statements.iter().enumerate() {
        match statement.kind {
            Kind::End => {
                if let Some(block) = open.pop() {
                    closed[block] = true;
                }
            }
            Kind::Declare => {}
            Kind::Box(_) | Kind::Open | Kind::Other => {
                // A block in a block is a statement of the one around it, so
                // marking the innermost marks them all.
                if let Some(block) = open.last() {
                    holds[*block] = true;
                }
                if !matches!(statement.kind, Kind::Other) {
                    open.push(index);
                }
            }
        }
    }
    let mut fixed = String::with_capacity(code.len());
    let mut done = 0;
    let mut indent = Indent::default();
    for (index, statement) in statements.iter().enumerate() {
        let Kind::Box(text) = &statement.kind else {
            continue;
        };
        if holds[index] && closed[index] {
            fixed.push_str(code.get(done..statement.start)?);
            let indent = indent.of_line_at(code, statement.start)?;
            fixed.push_str(&rect(indent, code.get(text.clone())?));
            done = text.end;
        }
    }
    fixed.push_str(code.get(done..)?);
    Some(fixed)
}

/// The space a line starts with, found for each box of a line from the one
/// before it, so that a line of many boxes is read once.
#[derive(Default)]
struct Indent {
    /// Where the text read so far ends, and the indent of the line it ends in.
    read: usize,
    indent: String,
}

impl Indent {
    fn of_line_at(&mut self, code: &str, at: usize) -> Option<&str> {
        let new_lines = code.get(self.read..at)?;
        let from = match new_lines.rfind('\n') {
            Some(line) => Some(self.read + line + 1),
            None if self.read == 0 => Some(0),
            None => None,
        };
        if let Some(from) = from {
            let line = code.get(from..)?;
            let space = line.len() - line.trim_start_matches([' ', '\t']).len();
            line.get(..space)?.clone_into(&mut self.indent);
        }
        self.read = at;
        Some(&self.indent)
    }
}

/// The `rect` for a `box` with the header `text`, behind a comment that holds
/// its title, if it has one, on a line that starts with `indent`.
fn rect(indent: &str, text: &str) -> String {
    let (colour, title) = split(text);
    if title.is_empty() {
        format!("rect {colour}")
    } else {
        format!("%% box: {title}\n{indent}rect {colour}")
    }
}
