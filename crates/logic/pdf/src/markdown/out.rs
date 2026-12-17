//! The Typst source being written, and the lists open at its end.

/// Block quotes and lists, together, open at once past which the translator
/// stops nesting them: a deeper one adds no level, and its content stays in
/// the one around it.
///
/// Typst refuses a document nested too deep ("maximum show rule depth
/// exceeded"), and the wasm build overflows its stack well before 500 levels.
/// Measured on Typst 0.14.2, a plain document compiles up to 63 nested quotes
/// or 31 nested lists, and with both, up to 30 pairs of a quote and a list, or
/// 31 quotes with 31 lists inside. 16 levels of either kind, or of both
/// together, is about a quarter of the most that compiled, which leaves room
/// for what a level holds (marks, links, a table: see
/// `the_deepest_nesting_allowed_compiles_with_marked_up_content`). Real
/// documents stay under a handful.
pub(super) const MAX_NESTING: usize = 16;

pub(super) enum ListKind {
    Bullet,
    Ordered,
}

struct List {
    kind: ListKind,
    /// The number of the first item of an ordered list, until it is written.
    /// Only that item carries one: Typst counts on from it, and a number on
    /// every list's first item keeps two lists in a row (`1.` then `1)`),
    /// which Typst would otherwise join, apart.
    first_number: Option<u64>,
    /// The list is nested past [`MAX_NESTING`]: its items add no marker and
    /// no level, so their content stays in the item around it.
    flat: bool,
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
    /// Where the output ended when the last list closed. A list that opens
    /// at that same offset follows it directly.
    list_end: Option<usize>,
    /// Block quotes and lists open that added a level, which is what
    /// [`MAX_NESTING`] limits.
    depth: usize,
    /// How many of those are lists, which is how far an item's lines are
    /// indented.
    list_depth: usize,
}

impl Out {
    pub(super) fn into_source(self) -> String {
        self.buf
    }

    /// Write content, indenting it to the open item first if it starts a
    /// line.
    pub(super) fn put(&mut self, s: &str) {
        if !self.lists.is_empty() && self.buf.ends_with('\n') {
            self.buf.push_str(&"  ".repeat(self.list_depth));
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

    pub(super) fn open_list(&mut self, kind: ListKind, first_number: Option<u64>) {
        // A nested list in a tight item follows the item text with no
        // paragraph end; it must start on a line of its own.
        if !self.lists.is_empty() && !self.buf.ends_with('\n') {
            self.buf.push('\n');
        }
        let flat = self.depth >= MAX_NESTING;
        // Typst joins list items across blank lines into one list, and makes
        // all of it wide if any two items are apart. Two Markdown lists in a
        // row (`1.` then `1)`, `-` then `*`) would merge, so an element that
        // is not a list item goes between them. It takes no space.
        if !flat && self.list_end == Some(self.buf.len()) {
            self.put("#v(0pt)");
            self.end_line("\n\n");
        }
        if !flat {
            self.depth += 1;
            self.list_depth += 1;
        }
        self.lists.push(List {
            kind,
            first_number,
            flat,
            loose: false,
            item_ends: Vec::new(),
        });
    }

    /// A block quote opens. Returns whether it adds a level: past
    /// [`MAX_NESTING`] its content stays in the quote or list around it.
    pub(super) fn open_quote(&mut self) -> bool {
        let nested = self.depth < MAX_NESTING;
        if nested {
            self.depth += 1;
        }
        nested
    }

    pub(super) fn close_quote(&mut self) {
        self.depth -= 1;
    }

    pub(super) fn close_list(&mut self) {
        if self.lists.pop().is_some_and(|list| !list.flat) {
            self.depth -= 1;
            self.list_depth -= 1;
        }
        // The enclosing item ends the line itself.
        if self.lists.is_empty() {
            self.buf.push('\n');
        }
        self.list_end = Some(self.buf.len());
    }

    pub(super) fn open_item(&mut self) {
        // Past the cap Typst stops nesting, and an item adds only its
        // content, so output stays linear in the input: `- - - …` on one
        // line would otherwise write a marker per level.
        if self.lists.last().is_some_and(|list| list.flat) {
            return;
        }
        let marker = match self.lists.last_mut() {
            Some(List {
                kind: ListKind::Ordered,
                first_number,
                ..
            }) => match first_number.take() {
                Some(number) => format!("{number}. "),
                None => "+ ".to_string(),
            },
            _ => "- ".to_string(),
        };
        self.buf
            .push_str(&"  ".repeat(self.list_depth.saturating_sub(1)));
        self.buf.push_str(&marker);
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
        let old_len = self.buf.len();
        let tail = self.buf.split_off(first);
        let mut pending = ends.iter().copied().peekable();
        let mut at = first;
        for line in tail.split_inclusive('\n') {
            if pending.next_if_eq(&at).is_some() {
                self.buf.push('\n');
            }
            self.buf.push_str(line);
            at += line.len();
        }
        // The last item closed right here: nothing was written after it yet,
        // as when the next item's start is what shows the list is loose.
        if pending.next_if_eq(&at).is_some() {
            self.buf.push('\n');
        }
        // The blank lines put in moved what lies after them. The marker of an
        // item still open, which a block may share the line of, is one of
        // those: a block that starts a list or a quote is where this runs.
        let shift = ends.len();
        if let Some(marker_end) = self.marker_end.as_mut() {
            *marker_end += shift;
        }
        // A sublist that closed in the item still open ended where the output
        // did, and still does. One that closed earlier is left behind.
        if self.list_end == Some(old_len) {
            self.list_end = Some(self.buf.len());
        }
    }
}
