//! Word Counter's counts, `main`'s `src/utils/word-counter.ts`. Lengths are
//! UTF-16 code units, as JavaScript's `String.length` counts them, and
//! whitespace is JavaScript's `\s`.

/// What [`count_text_stats`] counts in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextStats {
    pub characters: usize,
    pub characters_no_spaces: usize,
    pub words: usize,
    pub sentences: usize,
    pub paragraphs: usize,
    pub lines: usize,
    pub reading_time: String,
    pub speaking_time: String,
}

/// Words read per minute, silently and aloud.
const READING_WORDS_PER_MINUTE: usize = 200;
const SPEAKING_WORDS_PER_MINUTE: usize = 130;

/// `\s` in JavaScript: Unicode's `White_Space` without U+0085, which
/// `char::is_whitespace` has, and with U+FEFF, which it lacks.
fn is_js_whitespace(ch: char) -> bool {
    (ch.is_whitespace() && ch != '\u{85}') || ch == '\u{feff}'
}

/// The time `words` take at `per_minute`: `0 min`, `< 1 min`, or the minutes
/// rounded up.
fn format_time(words: usize, per_minute: usize) -> String {
    if words == 0 {
        "0 min".to_owned()
    } else if words < per_minute {
        "< 1 min".to_owned()
    } else {
        format!("{} min", words.div_ceil(per_minute))
    }
}

/// The sentences of `text`: its pieces between runs of `.`, `!` and `?`, those
/// with something other than whitespace.
fn sentences(text: &str) -> usize {
    let mut count = 0;
    let mut has_content = false;
    for ch in text.chars() {
        if matches!(ch, '.' | '!' | '?') {
            count += usize::from(has_content);
            has_content = false;
        } else if !is_js_whitespace(ch) {
            has_content = true;
        }
    }
    count + usize::from(has_content)
}

/// The paragraphs of `text`: its pieces between `/\n\s*\n/`, those with
/// something other than whitespace. That split cuts exactly where a run of
/// whitespace holds two line feeds, so a paragraph starts at each character
/// that is not whitespace and follows such a run, or starts the text.
fn paragraphs(text: &str) -> usize {
    let mut count = 0;
    // Whether a piece with content is open, and the line feeds since it.
    let mut open = false;
    let mut line_feeds = 0;
    for ch in text.chars() {
        if is_js_whitespace(ch) {
            line_feeds += usize::from(ch == '\n');
        } else {
            if !open || line_feeds >= 2 {
                count += 1;
            }
            open = true;
            line_feeds = 0;
        }
    }
    count
}

/// The words, sentences, paragraphs and lines of `text`, and how long it
/// takes to read and to say.
pub fn count_text_stats(text: &str) -> TextStats {
    if text.is_empty() {
        return TextStats {
            characters: 0,
            characters_no_spaces: 0,
            words: 0,
            sentences: 0,
            paragraphs: 0,
            lines: 0,
            reading_time: "0 min".to_owned(),
            speaking_time: "0 min".to_owned(),
        };
    }
    let words = text
        .split(is_js_whitespace)
        .filter(|word| !word.is_empty())
        .count();
    TextStats {
        characters: text.encode_utf16().count(),
        characters_no_spaces: text
            .chars()
            .filter(|&ch| !is_js_whitespace(ch))
            .map(char::len_utf16)
            .sum(),
        words,
        sentences: sentences(text),
        paragraphs: paragraphs(text),
        lines: text.split('\n').count(),
        reading_time: format_time(words, READING_WORDS_PER_MINUTE),
        speaking_time: format_time(words, SPEAKING_WORDS_PER_MINUTE),
    }
}

#[cfg(test)]
mod tests;
