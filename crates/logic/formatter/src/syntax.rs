//! Where a `/` starts a regular expression and where it divides. The minifier
//! tells this the way a JavaScript engine's tokenizer does: from the last
//! significant token, kept as the source is read (never from the text written
//! so far), with a stack of the open parentheses and braces.
//!
//! The choices where the token alone cannot say are made here, and each is
//! the commoner reading:
//!
//! - `)` closes an `if`, `while`, `for` or `with` head: a regex may follow (the
//!   body of the statement). Any other `)` ends an expression: a `/` divides.
//! - `}` closes a block (a statement body, a function or class declaration):
//!   a regex may follow. It closes an object literal, a function or class
//!   expression: a `/` divides. A `{` opens a block after `)`, `=>`, `;`, `else`,
//!   `do`, `try`, `catch`, `finally`, a block's `{` or `}`, at the start and
//!   after the colon of a label or `case` (the colon of a block); an object
//!   literal after anything else, `return` and `yield` included, even across a
//!   line break. A `function` or `class` is an expression after an operator
//!   or `=>`, and a declaration anywhere else (`async function` too).
//! - `++` and `--` follow an operand: postfix, still an operand. Otherwise
//!   prefix, the same as any operator. The longest token wins: `i+++ /a/` is
//!   `i`, `++`, `+`, then a regex.
//! - `of` is a keyword only between a name and an expression in a `for (` head;
//!   `await` and `yield` always are one (as in an async function, a generator and
//!   a module): used as a name in a script, the `/` after one is read as the
//!   start of a regex.
//! - A word after `.` or `?.` is a member name, never a keyword, whatever
//!   separates them.
//! - A number takes its `.`, its exponent and its sign (`1e+3`, `1.5`, `1.`).
//! - A name is a run of ASCII letters and digits, `_`, `$`, `#`, `\` and any
//!   non-ASCII character that is not JavaScript whitespace (U+FEFF is one, and
//!   the rest of it is what `char::is_whitespace` knows). That keeps the Unicode
//!   tables of `char::is_alphanumeric` out of the wasm.
//! - A template literal and a string are one operand each. The minifier copies a
//!   template as written, `${ ... }` holes included, so a regex in a hole is not
//!   read here.

use crate::regex;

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
    braces: Vec<Brace>,
    /// What the `{` of the `function` or `class` read last opens, and how many
    /// `(` were open there (its parameters and heritage are deeper).
    body: Option<(usize, Brace)>,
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
            braces: Vec::new(),
            body: None,
            member: false,
            blocked: false,
        }
    }

    fn set(&mut self, prev: Prev) {
        self.prev = prev;
        self.head = Head::No;
        self.member = false;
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

    /// A word or a number, just read.
    pub(crate) fn word(&mut self, word: &str) {
        let (member, head, prev) = (self.member, self.head, self.prev);
        let in_for = self.parens.last() == Some(&Head::For);
        let next = if member || word.starts_with(|c: char| c.is_ascii_digit()) {
            Prev::Operand
        } else {
            match word {
                "return" | "typeof" | "instanceof" | "in" | "new" | "delete" | "void" | "throw"
                | "case" | "yield" | "await" | "extends" | "function" | "class" | "if"
                | "while" | "for" | "with" => Prev::Operator,
                "of" if in_for && prev == Prev::Operand => Prev::Operator,
                "else" | "do" | "try" | "catch" | "finally" => Prev::Statement,
                _ => Prev::Operand,
            }
        };
        let body = match word {
            "function" | "class" if !member => Some((self.parens.len(), self.expression_body())),
            _ => self.body,
        };
        self.set(next);
        self.body = body;
        self.head = match word {
            _ if member => Head::No,
            "if" | "while" | "with" => Head::Control,
            "for" => Head::For,
            "await" if head == Head::For => Head::For,
            _ => Head::No,
        };
    }

    /// Whether the `function` or `class` read now is an expression, or a declaration.
    fn expression_body(&self) -> Brace {
        match self.prev {
            Prev::Operator | Prev::Arrow => Brace::Object,
            Prev::Colon if self.braces.last() == Some(&Brace::Object) => Brace::Object,
            _ => Brace::Block,
        }
    }

    /// Forgets the body of a `function` or `class` that a `;` or `}` at its depth
    /// shows to be a property name (`{class: 1}`) or a statement's end.
    fn end_body(&mut self) {
        if self
            .body
            .is_some_and(|(depth, _)| depth == self.parens.len())
        {
            self.body = None;
        }
    }

    fn open_brace(&mut self) -> Brace {
        let depth = self.parens.len();
        if let Some((_, brace)) = self.body.filter(|&(at, _)| at == depth) {
            self.body = None;
            return brace;
        }
        match self.prev {
            Prev::Statement | Prev::Group | Prev::Arrow => Brace::Block,
            Prev::Colon if self.braces.last() != Some(&Brace::Object) => Brace::Block,
            _ => Brace::Object,
        }
    }

    /// The punctuation that starts `chars`, which is not a word, a quote, a
    /// whitespace or a slash: how many characters it takes.
    pub(crate) fn punct(&mut self, chars: &[char]) -> usize {
        let (len, next) = match chars {
            ['.', '.', '.', ..] => (3, Prev::Operator),
            // `a.b` and `a?.b`: the word after is a member.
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
            ['(', ..] => {
                self.parens.push(self.head);
                (1, Prev::Operator)
            }
            [')', ..] => match self.parens.pop() {
                Some(Head::Control | Head::For) => (1, Prev::Statement),
                _ => (1, Prev::Group),
            },
            [']', ..] => (1, Prev::Operand),
            ['{', ..] => {
                let brace = self.open_brace();
                self.braces.push(brace);
                (
                    1,
                    if brace == Brace::Block {
                        Prev::Statement
                    } else {
                        Prev::Operator
                    },
                )
            }
            ['}', ..] => {
                self.end_body();
                match self.braces.pop() {
                    Some(Brace::Object) => (1, Prev::Operand),
                    _ => (1, Prev::Statement),
                }
            }
            [';', ..] => {
                self.end_body();
                (1, Prev::Statement)
            }
            [':', ..] => (1, Prev::Colon),
            _ => (1, Prev::Operator),
        };
        self.set(next);
        len
    }
}
