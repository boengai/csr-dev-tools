//! The brackets: what is open, and the bodies of the `function`s and `class`es
//! that wait for their `{`.

use super::{Brace, Head, Prev, Syntax};

impl Syntax {
    /// How many brackets of any kind are open.
    pub(super) fn depth(&self) -> usize {
        self.outer_ternary.len()
    }

    /// Whether the innermost `{` is the one that was open at the nearest `for (`,
    /// which is still open: a word or a `;` here is the head's own, not a body's.
    pub(super) fn in_for_head(&self) -> bool {
        self.parens.last() == Some(&Head::For) && self.for_heads.last() == Some(&self.braces.len())
    }

    /// Forgets the bodies of the `function`s and `class`es that a `:`, `;`, `=` or `}`
    /// at their depth shows to be a property name (`{class: 1}`, a field) or a
    /// statement's end.
    pub(super) fn end_body(&mut self) {
        let depth = self.depth();
        while self.bodies.last().is_some_and(|&(at, _)| at >= depth) {
            self.bodies.pop();
        }
    }

    pub(super) fn open_brace(&mut self) -> Brace {
        let depth = self.depth();
        if let Some(&(_, brace)) = self.bodies.last().filter(|&&(at, _)| at == depth) {
            self.bodies.pop();
            return brace;
        }
        match self.prev {
            Prev::Statement | Prev::Group | Prev::Arrow => Brace::Block,
            Prev::Colon if self.braces.last() != Some(&Brace::Object) => Brace::Block,
            _ => Brace::Object,
        }
    }

    /// An opening bracket: what is open inside it starts with no `?` open.
    pub(super) fn open(&mut self) {
        self.outer_ternary.push(std::mem::take(&mut self.ternary));
    }

    /// A closing bracket: back to the `?` that were open outside it.
    pub(super) fn close(&mut self) {
        self.ternary = self.outer_ternary.pop().unwrap_or(0);
    }

    /// A bracket, which the stacks of what is open follow.
    pub(super) fn bracket(&mut self, bracket: char) -> Prev {
        match bracket {
            '(' => {
                self.parens.push(self.head);
                self.open();
                if self.head == Head::For {
                    self.for_heads.push(self.braces.len());
                }
                Prev::Operator
            }
            ')' => {
                if self.parens.last() == Some(&Head::For) {
                    self.for_heads.pop();
                }
                self.close();
                match self.parens.pop() {
                    Some(Head::Control | Head::For) => Prev::Statement,
                    _ => Prev::Group,
                }
            }
            '[' => {
                self.open();
                Prev::Operator
            }
            ']' => {
                self.close();
                Prev::Operand
            }
            '{' => {
                let brace = self.open_brace();
                self.open();
                self.braces.push(brace);
                if brace == Brace::Block {
                    Prev::Statement
                } else {
                    Prev::Operator
                }
            }
            _ => {
                self.end_body();
                self.close();
                match self.braces.pop() {
                    Some(Brace::Object) => Prev::Operand,
                    _ => Prev::Statement,
                }
            }
        }
    }
}
