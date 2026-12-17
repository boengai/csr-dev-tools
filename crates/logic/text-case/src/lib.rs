//! Text Case Converter's cases, `main`'s `src/utils/text-case.ts`. Every case
//! starts from the same split of the input into words: at a lower-to-upper
//! change (`helloWorld`), before the last capital of an acronym
//! (`HTMLParser`), at each letter-digit change (`v2release`), and on runs of
//! whitespace, `_`, `-`, `.` and `/`.

/// Splits `input` into words the way `main`'s `splitWords` does.
fn split_words(input: &str) -> Vec<String> {
    let chars: Vec<char> = input.chars().collect();
    let mut spaced = String::with_capacity(input.len());
    for (index, &ch) in chars.iter().enumerate() {
        if index > 0 {
            let previous = chars[index - 1];
            let next = chars.get(index + 1).copied();
            let boundary = (previous.is_ascii_lowercase() && ch.is_ascii_uppercase())
                || (previous.is_ascii_uppercase()
                    && ch.is_ascii_uppercase()
                    && next.is_some_and(|next| next.is_ascii_lowercase()))
                || (previous.is_ascii_alphabetic() && ch.is_ascii_digit())
                || (previous.is_ascii_digit() && ch.is_ascii_alphabetic());
            if boundary {
                spaced.push(' ');
            }
        }
        spaced.push(ch);
    }
    spaced
        .split(|ch: char| is_js_whitespace(ch) || matches!(ch, '_' | '-' | '.' | '/'))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `\s` in JavaScript: Unicode's `White_Space` without U+0085, which
/// `char::is_whitespace` has, and with U+FEFF, which it lacks.
fn is_js_whitespace(ch: char) -> bool {
    (ch.is_whitespace() && ch != '\u{85}') || ch == '\u{feff}'
}

/// `word` with its first character upper-cased and the rest lower-cased, as
/// `w.charAt(0).toUpperCase() + w.slice(1).toLowerCase()` does. `charAt(0)` is
/// one UTF-16 unit, half of a character outside the BMP, and half a character
/// has no case: such a first character stays as it is.
fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        let rest = chars.as_str().to_lowercase();
        if first.len_utf16() == 1 {
            first.to_uppercase().chain(rest.chars()).collect()
        } else {
            std::iter::once(first).chain(rest.chars()).collect()
        }
    })
}

fn joined(input: &str, separator: &str, map: fn(&str) -> String) -> String {
    split_words(input)
        .iter()
        .map(|word| map(word))
        .collect::<Vec<String>>()
        .join(separator)
}

/// `hello world test` → `helloWorldTest`
pub fn camel_case(input: &str) -> String {
    split_words(input)
        .iter()
        .enumerate()
        .map(|(index, word)| {
            if index == 0 {
                word.to_lowercase()
            } else {
                capitalized(word)
            }
        })
        .collect::<String>()
}

/// `hello world test` → `HelloWorldTest`
pub fn pascal_case(input: &str) -> String {
    joined(input, "", capitalized)
}

/// `hello world test` → `hello_world_test`
pub fn snake_case(input: &str) -> String {
    joined(input, "_", str::to_lowercase)
}

/// `hello world test` → `hello-world-test`
pub fn kebab_case(input: &str) -> String {
    joined(input, "-", str::to_lowercase)
}

/// `hello world test` → `HELLO_WORLD_TEST`
pub fn constant_case(input: &str) -> String {
    joined(input, "_", str::to_uppercase)
}

/// `hello world test` → `Hello World Test`
pub fn title_case(input: &str) -> String {
    joined(input, " ", capitalized)
}

/// `hello world test` → `HELLO WORLD TEST`, the input itself uppercased: no
/// split, as `main` uppercases the whole string.
pub fn upper_case(input: &str) -> String {
    input.to_uppercase()
}

/// `HELLO WORLD` → `hello world`, the input itself lowercased.
pub fn lower_case(input: &str) -> String {
    input.to_lowercase()
}

/// `hello world test` → `Hello world test`: the first word capitalized, the
/// rest lowercased.
pub fn sentence_case(input: &str) -> String {
    split_words(input)
        .iter()
        .enumerate()
        .map(|(index, word)| {
            if index == 0 {
                capitalized(word)
            } else {
                word.to_lowercase()
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// `hello world test` → `hello.world.test`
pub fn dot_case(input: &str) -> String {
    joined(input, ".", str::to_lowercase)
}

/// `hello world test` → `hello/world/test`
pub fn path_case(input: &str) -> String {
    joined(input, "/", str::to_lowercase)
}

#[cfg(test)]
mod tests;
