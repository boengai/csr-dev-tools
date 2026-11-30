//! The Typst source being written, and the lists open at its end.

pub(super) enum ListKind {
    Bullet,
    Ordered,
}

struct List {
    kind: ListKind,
    /// Markdown made this list loose, which pulldown-cmark shows by wrapping
    /// the inline content of every item in a paragraph. An item with no
    /// inline content (only a code block, say) shows nothing, so a list whose
    /// items are all like that stays tight.
    loose: bool,
    /// Where each item closed so far ended, while the list still looked
    /// tight, so a blank line can be put there once a later item shows it is
    /// loose.
    item_ends: Vec<usize>,
}

/// Typst nests a list by indenting its markers and ends a list item at the
/// first line that is not indented past its marker. So every line of an
/// item's content, whatever block or inline starts it, is indented to the
/// item's depth; [`Out::put`] does that lazily, when something is written at
/// the start of a line. Typst also makes a list wide when a blank line
/// separates two of its items and tight otherwise, so the blank lines between
/// items follow the Markdown list's looseness, not whatever blank line the
/// last block of an item left behind.
#[derive(Default)]
pub(super) struct Out {
    buf: String,
    lists: Vec<List>,
    /// Where the newest item's marker ends: a block that starts right there
    /// shares the marker's line.
    marker_end: Option<usize>,
}

impl Out {
    pub(super) fn into_source(self) -> String {
        self.buf
    }

    /// Write content, indenting it to the open item first if it starts a
    /// line.
    pub(super) fn put(&mut self, s: &str) {
        if !self.lists.is_empty() && self.buf.ends_with('\n') {
            self.buf.push_str(&"  ".repeat(self.lists.len()));
        }
        self.buf.push_str(s);
    }

    /// End the current line (`"\n"`) or paragraph (`"\n\n"`).
    pub(super) fn end_line(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    /// Start a block on a line of its own, or on the marker's line when it is
    /// the first thing in an item. Outside a list, `blank_before` keeps the
    /// empty line some blocks have always started with.
    pub(super) fn open_block(&mut self, blank_before: bool) {
        if self.lists.is_empty() {
            if blank_before {
                self.buf.push('\n');
            }
        } else if self.marker_end != Some(self.buf.len()) && !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
    }

    pub(super) fn open_list(&mut self, kind: ListKind) {
        // A nested list in a tight item follows the item text with no
        // paragraph end; it must start on a line of its own.
        if !self.lists.is_empty() && !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
        self.lists.push(List {
            kind,
            loose: false,
            item_ends: Vec::new(),
        });
    }

    pub(super) fn close_list(&mut self) {
        self.lists.pop();
        // The enclosing item ends the line itself.
        if self.lists.is_empty() {
            self.buf.push('\n');
        }
    }

    pub(super) fn open_item(&mut self) {
        let marker = match self.lists.last().map(|list| &list.kind) {
            Some(ListKind::Ordered) => "+ ",
            Some(ListKind::Bullet) | None => "- ",
        };
        self.buf
            .push_str(&"  ".repeat(self.lists.len().saturating_sub(1)));
        self.buf.push_str(marker);
        self.marker_end = Some(self.buf.len());
    }

    pub(super) fn close_item(&mut self) {
        // The item's last block, or a nested item that closed just before,
        // may already have ended the line or left a blank one.
        while self.buf.ends_with("\n\n") {
            self.buf.pop();
        }
        if !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
        let end = self.buf.len();
        match self.lists.last_mut() {
            Some(list) if list.loose => self.buf.push('\n'),
            Some(list) => list.item_ends.push(end),
            None => {}
        }
    }

    /// The innermost list is loose: put a blank line after every item of it
    /// closed so far, and after the ones still to close.
    pub(super) fn mark_loose(&mut self) {
        let Some(list) = self.lists.last_mut() else {
            return;
        };
        if list.loose {
            return;
        }
        list.loose = true;
        let ends = std::mem::take(&mut list.item_ends);
        let Some(&first) = ends.first() else {
            return;
        };
        // Each end is where a line starts, so rebuild everything after the
        // first one line by line, in one pass, rather than insert at each end
        // and shift the rest of the output every time.
        let tail = self.buf.split_off(first);
        let mut ends = ends.iter().copied().peekable();
        let mut at = first;
        for line in tail.split_inclusive('\n') {
            if ends.next_if_eq(&at).is_some() {
                self.buf.push('\n');
            }
            self.buf.push_str(line);
            at += line.len();
        }
        // `marker_end` now lies behind by the blank lines put in, but it is
        // not read again before the next marker: this runs as a paragraph
        // starts, and the paragraph writes its text at once.
    }
}
