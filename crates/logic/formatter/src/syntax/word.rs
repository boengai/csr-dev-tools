//! What a word does to the tokens: a keyword that takes an operand, one that
//! takes a statement, a head, a member name, and the body a `function` or
//! `class` opens.

use super::{Brace, Head, Prev, Syntax};

impl Syntax {
    /// A word or a number, just read.
    pub(crate) fn word(&mut self, word: &str) {
        let (member, head, prev) = (self.member, self.head, self.prev);
        // `of` is the keyword of the head itself, not of a body inside it.
        let in_for = self.for_heads.last() == Some(&self.depth());
        let next = if member || word.starts_with(|c: char| c.is_ascii_digit()) {
            Prev::Operand
        } else {
            match word {
                "return" | "typeof" | "instanceof" | "in" | "new" | "delete" | "void" | "throw"
                | "case" | "yield" | "await" | "extends" | "function" | "class" | "if"
                | "while" | "for" | "with" | "var" | "const" => Prev::Operator,
                // In `for (x of`, after a name or a group (`(x)`): not `for (of of`
                // or `for (let of of`, where the first is the binding.
                "of" if in_for
                    && !self.after_let
                    && matches!(prev, Prev::Operand | Prev::Group) =>
                {
                    Prev::Operator
                }
                "else" | "do" | "try" | "catch" | "finally" => Prev::Statement,
                _ => Prev::Operand,
            }
        };
        if !member && matches!(word, "function" | "class") {
            let brace = self.expression_body();
            self.bodies.push((self.depth(), brace));
        }
        let before_async = self.async_prev.unwrap_or(prev);
        self.set(next);
        // An `async` is read as a name, and a `function` after it is judged by
        // what stood before it.
        if !member && word == "async" {
            self.async_prev = Some(before_async);
        }
        // `let` is a keyword before a binding and a name before a `/`.
        self.after_let = !member && word == "let";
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
        match self.async_prev.unwrap_or(self.prev) {
            Prev::Operator | Prev::Arrow => Brace::Object,
            Prev::Colon if self.braces.last() == Some(&Brace::Object) => Brace::Object,
            _ => Brace::Block,
        }
    }
}
