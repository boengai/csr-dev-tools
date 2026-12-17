//! Where a `/` starts a regular expression and where it divides. The minifier
//! tells this the way a JavaScript engine's tokenizer does: from the last
//! significant token, kept as the source is read (never from the text written
//! so far), with a stack of the open parentheses and braces.
//!
//! The choices where the token alone cannot say are made here, each the
//! commoner reading:
//!
//! - `)` closes an `if`, `while`, `for` or `with` head: a regex may follow (the
//!   statement's body). Any other `)` ends an expression: a `/` divides.
//! - `}` closes a block (a statement body, a function or class declaration): a
//!   regex may follow. It closes an object literal, or a function or class
//!   expression: a `/` divides. A `{` is a block after `)`, `=>`, `;`, `else`,
//!   `do`, `try`, `catch`, `finally`, a block's `{` or `}`, at the start, and
//!   after a colon in a block (a label, a `case`); an object literal elsewhere,
//!   after `return` and `yield` too, even across a line break. The colon of a
//!   conditional (a `?` counted in each bracket) is an operator.
//!   The `;` of a `for (` head separates expressions: what follows is an operand's
//!   place, not a statement's.
//! - A `function` or `class` is an expression after an operator, `=>`, or the
//!   colon of an object, and a declaration anywhere else; an `async` before it
//!   is read as a name, and what stood before the `async` judges. One that is a
//!   property name or a field ends at the next `:`, `;`, `=` or `}`.
//! - `++` and `--` after an operand are postfix, which stays an operand;
//!   otherwise prefix. The longest token wins: `i+++ /a/` is `i`, `++`, `+`, a regex.
//! - `of` is a keyword between a name (or a group) and an expression in a `for (`
//!   head; `var`, `let` and `const` are followed by a binding, so `for (const of of`
//!   reads. `await` and `yield` are always keywords (as in an async function,
//!   a generator and a module); as names in a script, a `/` after one is read
//!   as a regex start.
//! - A word after `.` or `?.` is a member name, whatever separates them.
//! - A number takes its `.` (`1.`, `1..toString`); an exponent's sign is an operator.
//! - A name is ASCII letters and digits, `_`, `$`, `#`, `\` and any non-ASCII
//!   character that is not whitespace to `char::is_whitespace` or JavaScript
//!   (U+FEFF): the Unicode tables of `char::is_alphanumeric` stay out of the wasm.
//! - A string and a template are one operand each. A template is copied as
//!   written, `${ ... }` holes included, so a regex in a hole is not read.

use crate::regex;

mod bracket;
mod word;

/// The last token read, as far as the next `/`, `{` and `function` care.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prev {
    /// A name, number, string, template or regex, a `]`, a postfix operator, the
    /// `}` of an expression: a `/` divides.
    Operand,
    /// A `)` that ends an expression: a `/` divides, a `{` opens a body.
    Group,
    /// An operator, an opening bracket, a comma, a keyword that takes an
    /// operand: a `/` starts a regex.
    Operator,
    /// The start, a `;`, a `{` or `}` of a block, a statement's head: a `/` starts
    /// a regex, a `{` is a block.
    Statement,
    /// `=>`: a regex may follow; a `{` is a block, a `function` an expression.
    Arrow,
    /// `:`: a regex may follow.
    Colon,
}

/// The word before an open `(`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Head {
    No,
    /// `if`, `while`, `with`: a `/` after the `)` starts a regex.
    Control,
    /// `for`: the same, and `of` is a keyword inside.
    For,
}

/// What an open `{` is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Brace {
    Block,
    /// An object literal, or the body of a function or class expression.
    Object,
}

/// What a `/` is, and so what the minifier does with it.
pub(crate) enum Slash {
    /// A division, or a `/` that opens no literal the minifier can read.
    Plain,
    /// A regex that holds a tab: this many characters, the closing `/` included,
    /// are copied as written.
    Tabbed(usize),
    /// A regex with no tab: what it holds is read as text, as it always was, up to
    /// its closing `/`, where this many characters are left.
    Text(usize),
}

pub(crate) struct Syntax {
    prev: Prev,
    /// The head word just read: the next `(` takes it.
    head: Head,
    /// The head of each `(` open.
    parens: Vec<Head>,
    /// How many `{` were open at each `for (` open: its own `;` and `of` are at that
    /// many.
    for_heads: Vec<usize>,
    braces: Vec<Brace>,
    /// What the `{` of each `function` or `class` read opens, and how many
    /// brackets were open there (its parameters and heritage are deeper).
    bodies: Vec<(usize, Brace)>,
    /// The last word was `let`, which a `for (let of of` binds.
    after_let: bool,
    /// What stood before the `async` just read, which a `function` after it is
    /// judged by.
    async_prev: Option<Prev>,
    /// The `?` not yet matched by a `:`, in the brackets that are open, and in
    /// each one outside them.
    ternary: usize,
    outer_ternary: Vec<usize>,
    /// A `.` was read last: the next word is a member name.
    member: bool,
    /// A scan for a regex found none on this line, so none is looked for until
    /// the next line: a scan from inside it would read on to the same end. That
    /// keeps the work linear, with no limit on how long a literal is.
    blocked: bool,
}

impl Syntax {
    pub(crate) const fn new() -> Self {
        Self {
            prev: Prev::Statement,
            head: Head::No,
            parens: Vec::new(),
            for_heads: Vec::new(),
            braces: Vec::new(),
            bodies: Vec::new(),
            async_prev: None,
            after_let: false,
            ternary: 0,
            outer_ternary: Vec::new(),
            member: false,
            blocked: false,
        }
    }

    fn set(&mut self, prev: Prev) {
        self.prev = prev;
        self.head = Head::No;
        self.member = false;
        self.async_prev = None;
        self.after_let = false;
    }

    /// A line break, which ends a regex that was looked for in vain.
    pub(crate) fn line_break(&mut self) {
        self.blocked = false;
    }

    /// A string, a template or any other operand.
    pub(crate) fn operand(&mut self) {
        self.set(Prev::Operand);
    }

    /// The `/` just read, which `tail` follows. Not a comment: the minifier sees
    /// those first.
    pub(crate) fn slash(&mut self, tail: &[char]) -> Slash {
        let divides = matches!(self.prev, Prev::Operand | Prev::Group);
        self.set(Prev::Operator);
        if divides || self.blocked {
            return Slash::Plain;
        }
        match regex::literal(tail) {
            Ok(literal) if literal.has_tab => {
                self.set(Prev::Operand);
                Slash::Tabbed(literal.len)
            }
            Ok(literal) if !literal.before_comment => {
                self.set(Prev::Operand);
                Slash::Text(tail.len() - literal.len)
            }
            // A regex with no tab that a comment touches stays as it always was.
            _ => {
                self.blocked = true;
                Slash::Plain
            }
        }
    }

    /// The punctuation that starts `chars`, which is not a word, a quote, a
    /// whitespace or a slash: how many characters it takes.
    pub(crate) fn punct(&mut self, chars: &[char]) -> usize {
        let (len, next) = match chars {
            ['.', '.', '.', ..] => (3, Prev::Operator),
            // `a.b` and `a?.b`: the word after is a member. (`a?.5:1` is a `?`.)
            ['?', '.', ..] if !matches!(chars.get(2), Some('0'..='9')) => {
                self.set(Prev::Operator);
                self.member = true;
                return 2;
            }
            ['.', ..] => {
                self.set(Prev::Operator);
                self.member = true;
                return 1;
            }
            ['+', '+', ..] | ['-', '-', ..] => (
                2,
                if matches!(self.prev, Prev::Operand | Prev::Group) {
                    Prev::Operand
                } else {
                    Prev::Operator
                },
            ),
            ['=', '>', ..] => (2, Prev::Arrow),
            ['=', ..] => {
                self.end_body();
                (1, Prev::Operator)
            }
            ['?', '?', ..] => (2, Prev::Operator),
            ['?', ..] => {
                self.ternary += 1;
                (1, Prev::Operator)
            }
            [c @ ('(' | ')' | '[' | ']' | '{' | '}'), ..] => (1, self.bracket(*c)),
            // The `;` of a `for` head separates expressions, not statements.
            [';', ..] => {
                self.end_body();
                let clause = self.in_for_head();
                (
                    1,
                    if clause {
                        Prev::Operator
                    } else {
                        Prev::Statement
                    },
                )
            }
            // The colon of a conditional is an operator; any other is a label's,
            // a `case`'s or a property's.
            [':', ..] if self.ternary > 0 => {
                self.ternary -= 1;
                (1, Prev::Operator)
            }
            // A colon after a `function` or `class` shows it a property's name.
            [':', ..] => {
                self.end_body();
                (1, Prev::Colon)
            }
            _ => (1, Prev::Operator),
        };
        self.set(next);
        len
    }
}
