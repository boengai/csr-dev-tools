//! The XML a browser must be able to read before it shows an SVG: a document
//! that is well formed, with one root element, and nothing is made of it but the
//! root's attributes. A reader this small judges the markup's shape (tags that
//! open and close, quoted attributes, references, prefixes in scope, characters
//! XML allows) and not its schema, and it never builds the tree or recurses: a
//! document may nest as deep as a browser reads, and no deeper.

mod chars;

use self::chars::{blank, declarations, is_char, name_end, numeric, qualified};

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";

/// How many elements may be open at once: a browser's limit.
const MAX_DEPTH: usize = 5000;

/// The root element of a well-formed document in the SVG namespace.
pub(crate) struct Root<'a> {
    pub(crate) attributes: Vec<(&'a str, &'a str)>,
}

/// The root of `text` if it is a well-formed XML document whose root is `svg`.
pub(crate) fn parse(text: &str) -> Option<Root<'_>> {
    if !text.chars().all(is_char) {
        return None;
    }
    let mut parser = Parser {
        text,
        at: 0,
        entities: Vec::new(),
        scopes: Vec::new(),
        open: Vec::new(),
        root: None,
    };
    parser.document()?;
    parser.root
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    /// The entities a document type declares.
    entities: Vec<&'a str>,
    /// The namespaces each open element declares: a prefix, `""` for none, and its URI.
    scopes: Vec<Vec<(&'a str, &'a str)>>,
    /// The names of the open elements.
    open: Vec<&'a str>,
    root: Option<Root<'a>>,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn eat(&mut self, literal: &str) -> bool {
        let found = self.rest().starts_with(literal);
        if found {
            self.at += literal.len();
        }
        found
    }

    /// Blanks, as XML has them: whether there were any.
    fn blanks(&mut self) -> bool {
        let rest = self.rest();
        let trimmed = rest.trim_start_matches([' ', '\t', '\r', '\n']);
        self.at += rest.len() - trimmed.len();
        trimmed.len() != rest.len()
    }

    /// What comes before `end`, which is passed over.
    fn until(&mut self, end: &str) -> Option<&'a str> {
        let (before, _) = self.rest().split_once(end)?;
        self.at += before.len() + end.len();
        Some(before)
    }

    fn name(&mut self) -> Option<&'a str> {
        let rest = self.rest();
        let name = rest.get(..name_end(rest)?)?;
        self.at += name.len();
        Some(name)
    }

    /// The document: an XML declaration only at the very start, then the prolog,
    /// one element and what follows it (comments, instructions, blanks).
    fn document(&mut self) -> Option<()> {
        if self.rest().starts_with("<?xml") && self.rest().get(5..6).is_some_and(blank) {
            self.until("?>")?;
        }
        self.misc(true)?;
        self.element()?;
        self.misc(false)?;
        self.rest().is_empty().then_some(())
    }

    /// Blanks, comments, instructions and, once, a document type.
    fn misc(&mut self, mut doctype: bool) -> Option<()> {
        for _ in 0..=self.text.len() {
            self.blanks();
            if self.eat("<!--") {
                self.comment()?;
            } else if self.eat("<?") {
                self.instruction()?;
            } else if doctype && self.eat("<!DOCTYPE") {
                doctype = false;
                self.doctype()?;
            } else {
                return Some(());
            }
        }
        None
    }

    /// A comment's text may not hold `--`.
    fn comment(&mut self) -> Option<()> {
        self.until("--")?;
        self.eat(">").then_some(())
    }

    /// An instruction's target may not be `xml`, which is the declaration's.
    fn instruction(&mut self) -> Option<()> {
        if self.name()?.eq_ignore_ascii_case("xml") {
            return None;
        }
        if !self.eat("?>") {
            self.blanks().then_some(())?;
            self.until("?>")?;
        }
        Some(())
    }

    /// A document type, to its `>` outside any quote or internal subset, and the
    /// entities its subset declares.
    fn doctype(&mut self) -> Option<()> {
        let (mut quote, mut subset) = (None, false);
        let text = self.rest();
        for (at, byte) in text.bytes().enumerate() {
            match (quote, byte) {
                (Some(open), _) if open == byte => quote = None,
                (None, b'"' | b'\'') => quote = Some(byte),
                (None, b'[') => subset = true,
                (None, b']') => subset = false,
                (None, b'>') if !subset => {
                    let declared = text.get(..at)?;
                    for (found, _) in declared.match_indices("<!ENTITY") {
                        let after = declared.get(found + 8..).unwrap_or_default();
                        let name = after.trim_start_matches([' ', '\t', '\r', '\n']);
                        if let Some(end) = name_end(name) {
                            self.entities.extend(name.get(..end));
                        }
                    }
                    self.at += at + 1;
                    return Some(());
                }
                _ => {}
            }
        }
        None
    }

    /// A start tag, then everything up to the end tag of the element it opens,
    /// children included: the open elements are in a list, not in the stack.
    fn element(&mut self) -> Option<()> {
        // Each pass reads at least one byte, so no more than this many are made.
        for _ in 0..=self.text.len() {
            self.start_tag()?;
            if self.content()? {
                return Some(());
            }
        }
        None
    }

    /// The text and markup inside the open elements, up to the next start tag
    /// (`false`) or the end tag of the root (`true`).
    fn content(&mut self) -> Option<bool> {
        for _ in 0..=self.text.len() {
            if self.open.is_empty() {
                return Some(true);
            }
            let rest = self.rest();
            let text = rest.get(..rest.find('<')?)?;
            if text.contains("]]>") || !self.references_ok(text) {
                return None;
            }
            self.at += text.len();
            if self.eat("</") {
                (self.name()? == self.open.pop()?).then_some(())?;
                self.blanks();
                self.eat(">").then_some(())?;
                self.scopes.pop();
            } else if self.eat("<!--") {
                self.comment()?;
            } else if self.eat("<![CDATA[") {
                self.until("]]>")?;
            } else if self.eat("<?") {
                self.instruction()?;
            } else {
                return Some(false);
            }
        }
        None
    }

    /// A start tag: its name, and attributes that are quoted, free of `<`,
    /// not repeated and each in a namespace in scope. An element it does not end
    /// is left open.
    fn start_tag(&mut self) -> Option<()> {
        if self.open.len() >= MAX_DEPTH || !self.eat("<") {
            return None;
        }
        let name = self.name()?;
        let mut attributes: Vec<(&str, &str)> = Vec::new();
        let empty = loop {
            let separated = self.blanks();
            if self.eat("/>") {
                break true;
            }
            if self.eat(">") {
                break false;
            }
            separated.then_some(())?;
            let key = self.name()?;
            self.blanks();
            self.eat("=").then_some(())?;
            self.blanks();
            let quote = if self.eat("\"") {
                "\""
            } else {
                self.eat("'").then_some("'")?
            };
            let value = self.until(quote)?;
            let repeated = attributes.iter().any(|&(seen, _)| seen == key);
            if value.contains('<') || repeated || !self.references_ok(value) {
                return None;
            }
            attributes.push((key, value));
        };
        self.scopes.push(declarations(&attributes));
        let named = qualified(name) && attributes.iter().all(|&(key, _)| qualified(key));
        let in_scope = self.resolves(name)
            && attributes
                .iter()
                .all(|&(key, _)| self.resolves_attribute(key));
        (named && in_scope).then_some(())?;
        if self.root.is_none() {
            let namespace = self.namespace(name.split_once(':').map_or("", |(prefix, _)| prefix));
            let is_svg = namespace == Some(SVG_NAMESPACE) && name.rsplit(':').next() == Some("svg");
            is_svg.then_some(())?;
            self.root = Some(Root { attributes });
        }
        if empty {
            self.scopes.pop();
        } else {
            self.open.push(name);
        }
        Some(())
    }

    /// Every `&` starts a reference that is one of the five, a character that XML
    /// allows or an entity the document type declared.
    fn references_ok(&self, text: &str) -> bool {
        text.split('&').skip(1).all(|after| {
            let Some((reference, _)) = after.split_once(';') else {
                return false;
            };
            if let Some(digits) = reference.strip_prefix("#x") {
                numeric(digits, 16)
            } else if let Some(digits) = reference.strip_prefix('#') {
                numeric(digits, 10)
            } else {
                matches!(reference, "lt" | "gt" | "amp" | "apos" | "quot")
                    || self.entities.contains(&reference)
            }
        })
    }

    /// The URI a prefix stands for here, `""` being the default namespace.
    fn namespace(&self, prefix: &str) -> Option<&'a str> {
        if prefix == "xml" {
            return Some(XML_NAMESPACE);
        }
        self.scopes
            .iter()
            .rev()
            .flat_map(|scope| scope.iter().rev())
            .find(|&&(declared, _)| declared == prefix)
            .map(|&(_, uri)| uri)
    }

    fn resolves(&self, name: &str) -> bool {
        name.split_once(':')
            .is_none_or(|(prefix, _)| self.namespace(prefix).is_some())
    }

    /// An attribute's prefix is declared, or is `xmlns`, which declares.
    fn resolves_attribute(&self, key: &str) -> bool {
        key.starts_with("xmlns:") || self.resolves(key)
    }
}
