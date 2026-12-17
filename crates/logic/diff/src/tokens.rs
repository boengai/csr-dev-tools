//! What a diff compares: lines or words.

/// Split text into lines, keeping '\n' attached to each line.
/// If text doesn't end with '\n', the last segment has no trailing newline.
pub(crate) fn split_lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// How many lines [`split_lines`] would give, counted without taking them: the
/// size of the text is checked before anything is allocated for it.
pub(crate) fn count_lines(text: &str) -> usize {
    let newlines = text.bytes().filter(|&byte| byte == b'\n').count();
    newlines + usize::from(!text.is_empty() && !text.ends_with('\n'))
}

/// Split text into word-level tokens. Whitespace and non-whitespace runs
/// are kept as separate tokens so the original text can be reconstructed.
pub(crate) fn split_words(text: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut rest = text;
    let mut start = 0;
    let mut in_whitespace = text.starts_with(char::is_whitespace);

    for (i, c) in text.char_indices() {
        if c.is_whitespace() != in_whitespace {
            let (token, tail) = rest.split_at(i - start);
            tokens.push(token);
            rest = tail;
            start = i;
            in_whitespace = !in_whitespace;
        }
    }
    if !rest.is_empty() {
        tokens.push(rest);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_keep_their_newline() {
        assert_eq!(split_lines("hello\nworld\n"), ["hello\n", "world\n"]);
        assert_eq!(split_lines("hello\n"), ["hello\n"]);
        assert_eq!(split_lines("\n\na\r\n"), ["\n", "\n", "a\r\n"]);
    }

    #[test]
    fn the_last_line_may_have_none() {
        assert_eq!(split_lines("hello\nworld"), ["hello\n", "world"]);
    }

    #[test]
    fn lines_are_counted_as_they_are_split() {
        for text in [
            "",
            "a",
            "\n",
            "a\n",
            "a\nb",
            "a\nb\n",
            "\n\n",
            "a\n\nb",
            "a\r\nb\r\n",
            "é\n🌍",
        ] {
            assert_eq!(count_lines(text), split_lines(text).len(), "{text:?}");
        }
    }

    #[test]
    fn empty_text_has_no_lines_and_no_words() {
        assert_eq!(split_lines(""), Vec::<&str>::new());
        assert_eq!(split_words(""), Vec::<&str>::new());
    }

    #[test]
    fn words_and_the_whitespace_between_them() {
        assert_eq!(split_words("hello world"), ["hello", " ", "world"]);
        assert_eq!(split_words("hello  world"), ["hello", "  ", "world"]);
        assert_eq!(split_words(" a\t\n b "), [" ", "a", "\t\n ", "b", " "]);
        assert_eq!(split_words("   "), ["   "]);
        assert_eq!(split_words("é\u{3000}🌍x"), ["é", "\u{3000}", "🌍x"]);
    }
}
