//! A position in a `str`, for the XML parser and the YAML flow parser.

pub(crate) struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self { rest: input }
    }

    /// Everything not read yet.
    pub(crate) fn rest(&self) -> &'a str {
        self.rest
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    pub(crate) fn starts_with(&self, prefix: &str) -> bool {
        self.rest.starts_with(prefix)
    }

    /// Moves past `prefix`, if the rest starts with it.
    pub(crate) fn eat(&mut self, prefix: &str) -> bool {
        let after = self.rest.strip_prefix(prefix);
        self.rest = after.unwrap_or(self.rest);
        after.is_some()
    }

    pub(crate) fn skip_whitespace(&mut self) {
        self.rest = self
            .rest
            .trim_start_matches(|c: char| c.is_ascii_whitespace());
    }

    /// Takes everything before the first character that `stops` accepts.
    pub(crate) fn take_until(&mut self, stops: impl Fn(char) -> bool) -> &'a str {
        let end = self.rest.find(stops).unwrap_or(self.rest.len());
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        taken
    }

    /// Takes everything before `delimiter` and moves past it. The position
    /// does not move if the delimiter is not there.
    pub(crate) fn take_through(&mut self, delimiter: &str) -> Option<&'a str> {
        let (taken, rest) = self.rest.split_once(delimiter)?;
        self.rest = rest;
        Some(taken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eat_moves_only_past_a_matching_prefix() {
        let mut cursor = Cursor::new("</a>");
        assert!(!cursor.eat("<?"));
        assert!(cursor.eat("</"));
        assert_eq!(cursor.peek(), Some('a'));
        assert!(cursor.starts_with("a>"));
        assert!(!cursor.starts_with(">"));
    }

    #[test]
    fn skips_ascii_whitespace_only() {
        let mut cursor = Cursor::new(" \t\r\n\u{c}\u{a0}x");
        cursor.skip_whitespace();
        assert_eq!(cursor.peek(), Some('\u{a0}'));
    }

    #[test]
    fn takes_up_to_a_stop_or_to_the_end() {
        let mut cursor = Cursor::new("é中<x");
        assert_eq!(cursor.take_until(|c| c == '<'), "é中");
        assert_eq!(cursor.take_until(|c| c == '?'), "<x");
        assert_eq!(cursor.peek(), None);
    }

    #[test]
    fn takes_through_a_delimiter_or_stays() {
        let mut cursor = Cursor::new("a]]>b");
        assert_eq!(cursor.take_through("-->"), None);
        assert_eq!(cursor.take_through("]]>"), Some("a"));
        assert_eq!(cursor.peek(), Some('b'));
    }
}
