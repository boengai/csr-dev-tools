//! What the open dialog holds, and how a run changes it: `main`'s
//! `useToolFields` pipeline, apart from its timer and the drawing.

use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

use logic_regex::{Match, Segment};

use crate::run::{self, Engine, Reading};

/// How long the visitor must pause before the pattern runs, `main`'s
/// `debounceMs`.
pub(crate) const PAUSE: Duration = Duration::from_millis(300);
/// The match cards drawn at first, and by each press of "Show more": thousands
/// at once stall the page. `main`'s `MATCH_PAGE_SIZE`.
pub(crate) const PAGE_SIZE: usize = 200;

/// A flag the Tool has a toggle for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flag {
    Global,
    IgnoreCase,
    Multiline,
}

impl Flag {
    /// In the order of the toggles, and of the flags a run is given.
    pub(crate) const ALL: [Self; 3] = [Self::Global, Self::IgnoreCase, Self::Multiline];

    pub(crate) fn letter(self) -> &'static str {
        match self {
            Self::Global => "g",
            Self::IgnoreCase => "i",
            Self::Multiline => "m",
        }
    }
}

/// Which flags are on. `g` alone is, at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Flags([bool; 3]);

impl Default for Flags {
    fn default() -> Self {
        Self([true, false, false])
    }
}

impl Flags {
    pub(crate) fn has(self, flag: Flag) -> bool {
        let [global, ignore_case, multiline] = self.0;
        match flag {
            Flag::Global => global,
            Flag::IgnoreCase => ignore_case,
            Flag::Multiline => multiline,
        }
    }

    fn toggle(&mut self, flag: Flag) {
        let [global, ignore_case, multiline] = &mut self.0;
        let on = match flag {
            Flag::Global => global,
            Flag::IgnoreCase => ignore_case,
            Flag::Multiline => multiline,
        };
        *on = !*on;
    }

    /// The flags as `RegExp` takes them.
    pub(crate) fn text(self) -> String {
        let on = Flag::ALL.into_iter().filter(|flag| self.has(*flag));
        on.map(Flag::letter).collect()
    }
}

/// What the visitor changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    Pattern(String),
    Text(String),
    Flag(Flag),
}

/// What a run found, ready to draw.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) capped: bool,
    pub(crate) copy: String,
    pub(crate) matches: Vec<Match>,
    pub(crate) segments: Vec<Segment>,
}

/// The fields, and what the last run left.
#[derive(Debug)]
pub(crate) struct Session {
    pub(crate) pattern: String,
    pub(crate) flags: Flags,
    pub(crate) text: String,
    /// The last run's matches, which stay up while the next one is on its way.
    pub(crate) found: Option<Rc<Found>>,
    /// Why there are none. It stays up too, until a run succeeds.
    pub(crate) error: Option<String>,
    pub(crate) pending: bool,
    /// How many match cards are drawn.
    pub(crate) limit: usize,
    /// Counts the edits, so that a run for an earlier one is dropped.
    latest: u64,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            flags: Flags::default(),
            text: String::new(),
            found: None,
            error: None,
            pending: false,
            limit: PAGE_SIZE,
            latest: 0,
        }
    }
}

impl Session {
    /// Takes an edit in. Gives the ticket of the run to start after a pause,
    /// or `None` with nothing to run: an empty pattern or text clears at once.
    /// Only the empty string is empty: a pattern of one space runs, and so does
    /// a text of spaces or line breaks (#885).
    fn edit(&mut self, edit: Edit) -> Option<u64> {
        match edit {
            Edit::Pattern(pattern) => self.pattern = pattern,
            Edit::Text(text) => self.text = text,
            Edit::Flag(flag) => self.flags.toggle(flag),
        }
        self.latest += 1;
        let blank = self.pattern.is_empty() || self.text.is_empty();
        if blank {
            self.found = None;
            self.error = None;
        }
        self.pending = !blank;
        self.pending.then_some(self.latest)
    }

    /// Whether the run `ticket` is still the one wanted.
    pub(crate) fn is_latest(&self, ticket: u64) -> bool {
        self.latest == ticket
    }

    /// Takes in what the run `ticket` came to.
    pub(crate) fn finish(&mut self, ticket: u64, reading: Option<Reading>) {
        if !self.is_latest(ticket) {
            return;
        }
        self.pending = false;
        match reading {
            None => {}
            Some(Ok(answer)) => {
                self.found = Some(Rc::new(Found {
                    capped: answer.capped,
                    copy: logic_regex::copy_text(&answer.matches),
                    segments: logic_regex::highlight(&self.text, &answer.matches),
                    matches: answer.matches,
                }));
                self.error = None;
                self.limit = PAGE_SIZE;
            }
            Some(Err(error)) => {
                self.found = None;
                self.error = Some(error);
            }
        }
    }

    pub(crate) fn show_more(&mut self) {
        self.limit += PAGE_SIZE;
    }
}

/// The visitor made an edit. A run in flight is stopped now, as `main`'s
/// signal aborts it, and not when the next one starts.
pub(crate) fn edited(session: &mut Session, engine: &impl Engine, edit: Edit) -> Option<u64> {
    run::supersede(engine);
    session.edit(edit)
}

/// The pause after the edit `ticket` is over: sends the run, and gives what
/// will come of it. `None` if another edit has been made since.
pub(crate) fn start<E: Engine>(
    session: &Session,
    engine: &E,
    ticket: u64,
) -> Option<impl Future<Output = Option<Reading>> + use<E>> {
    if !session.is_latest(ticket) {
        return None;
    }
    run::supersede(engine);
    let flags = session.flags.text();
    let request = logic_regex::request(&session.pattern, &flags, &session.text);
    let reply = engine.call(request);
    Some(async move { run::reading(reply.await) })
}
