//! User Agent Parser's parts, `main`'s `src/utils/user-agent.ts`. It reads a
//! user agent string with the same tests `main` makes with its regular
//! expressions: names are matched without regard to ASCII case, `\d` is an
//! ASCII digit, and `.` stops at a line terminator.

/// A name and the version found after it, `""` when there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub name: &'static str,
    pub version: String,
}

/// What [`parse_user_agent`] finds in a user agent string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserAgent {
    pub browser: Named,
    pub device: &'static str,
    pub engine: Named,
    pub os: Named,
}

const UNKNOWN: &str = "Unknown";

fn named(name: &'static str, version: impl Into<String>) -> Named {
    Named {
        name,
        version: version.into(),
    }
}

/// JavaScript's `\s` as `String.prototype.trim` takes it: Unicode's
/// `White_Space` without U+0085, which `char::is_whitespace` has, and with
/// U+FEFF, which it lacks.
fn is_js_whitespace(ch: char) -> bool {
    (ch.is_whitespace() && ch != '\u{85}') || ch == '\u{feff}'
}

/// A line terminator, which `.` does not match.
fn is_line_terminator(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `/needle/i` for an ASCII `needle`. A letter outside ASCII never matches an
/// ASCII one, as `i` without `u` has it.
fn has(ua: &str, needle: &str) -> bool {
    positions(ua, needle).next().is_some()
}

/// Where `/needle/gi` matches, as the text that follows each match. `needle`
/// is ASCII, so each match ends on a character boundary.
fn positions<'a>(ua: &'a str, needle: &'a str) -> impl Iterator<Item = &'a str> {
    let length = needle.len();
    ua.char_indices().filter_map(move |(start, _)| {
        let end = start.checked_add(length)?;
        let window = ua.get(start..end)?;
        window
            .eq_ignore_ascii_case(needle)
            .then(|| ua.get(end..))
            .flatten()
    })
}

/// Whether any of `needles` is in `ua`, as `/a|b|c/i`.
fn has_any(ua: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| has(ua, needle))
}

/// The first digits of `/prefix([class]+)/` in `ua`: the text of the leftmost
/// `prefix` (any of `prefixes`) that is followed by at least one character of
/// `class`, and all the characters of `class` after it. `""` when there is
/// none, as `match` in `user-agent.ts` gives.
fn capture<'a>(ua: &'a str, prefixes: &[&str], class: fn(char) -> bool) -> &'a str {
    for (start, _) in ua.char_indices() {
        for prefix in prefixes {
            let Some(rest) = ua.get(start..).and_then(|tail| tail.strip_prefix(prefix)) else {
                continue;
            };
            let run = rest.find(|ch| !class(ch)).unwrap_or(rest.len());
            if run > 0 {
                return rest.get(..run).unwrap_or_default();
            }
        }
    }
    ""
}

/// `[\d.]`.
fn digit_or_dot(ch: char) -> bool {
    ch.is_ascii_digit() || ch == '.'
}

/// `[\d_]`.
fn digit_or_underscore(ch: char) -> bool {
    ch.is_ascii_digit() || ch == '_'
}

/// `[\d_.]`.
fn digit_underscore_or_dot(ch: char) -> bool {
    ch.is_ascii_digit() || matches!(ch, '_' | '.')
}

/// The version after `prefix`, digits and dots.
fn dotted(ua: &str, prefix: &str) -> String {
    capture(ua, &[prefix], digit_or_dot).to_owned()
}

fn detect_browser(ua: &str) -> Named {
    if has(ua, "Edg/") {
        named("Edge", dotted(ua, "Edg/"))
    } else if has(ua, "OPR/") {
        named("Opera", dotted(ua, "OPR/"))
    } else if has(ua, "Chrome/") && !has(ua, "Chromium") {
        named("Chrome", dotted(ua, "Chrome/"))
    } else if has(ua, "Safari/") && has(ua, "Version/") && !has(ua, "Chrome") && !has(ua, "CriOS") {
        named("Safari", dotted(ua, "Version/"))
    } else if has(ua, "Firefox/") {
        named("Firefox", dotted(ua, "Firefox/"))
    } else if has(ua, "Trident/") || has(ua, "MSIE") {
        named(
            "Internet Explorer",
            capture(ua, &["MSIE ", "rv:"], digit_or_dot),
        )
    } else {
        named(UNKNOWN, "")
    }
}

fn detect_os(ua: &str) -> Named {
    if has_any(ua, &["iPhone", "iPad", "iPod"]) {
        named(
            "iOS",
            capture(ua, &["OS "], digit_or_underscore).replace('_', "."),
        )
    } else if has(ua, "Android") {
        named("Android", capture(ua, &["Android "], digit_or_dot))
    } else if has(ua, "Mac OS X") {
        named(
            "macOS",
            capture(ua, &["Mac OS X "], digit_underscore_or_dot).replace('_', "."),
        )
    } else if has(ua, "Windows NT") {
        let version = capture(ua, &["Windows NT "], digit_or_dot);
        let release = match version {
            "10.0" => "10/11",
            "6.3" => "8.1",
            "6.2" => "8",
            "6.1" => "7",
            other => other,
        };
        named("Windows", release)
    } else if has(ua, "CrOS") {
        named("Chrome OS", "")
    } else if has(ua, "Linux") {
        named("Linux", "")
    } else {
        named(UNKNOWN, "")
    }
}

/// Whether `Android` is followed, on its line, by `Mobile`: `Android.*Mobile`.
/// Every `Android` in the text counts, as the pattern tries each in turn. A
/// later `Android` on a line has less after it than an earlier one, so only
/// the first of a line can find a `Mobile` the others cannot, and only the
/// last can lack one the others have: each line is scanned once.
fn android_with(ua: &str, mobile: bool) -> bool {
    ua.split(is_line_terminator).any(|line| {
        let mut tails = positions(line, "Android");
        let tail = if mobile { tails.next() } else { tails.last() };
        tail.is_some_and(|after| has(after, "Mobile") == mobile)
    })
}

fn detect_device(ua: &str) -> &'static str {
    if has_any(ua, &["iPhone", "iPod"]) || android_with(ua, true) {
        "Mobile"
    } else if has(ua, "iPad") || android_with(ua, false) {
        "Tablet"
    } else {
        "Desktop"
    }
}

fn detect_engine(ua: &str) -> Named {
    if has(ua, "Trident") {
        named("Trident", dotted(ua, "Trident/"))
    } else if has(ua, "Gecko/") && has(ua, "Firefox") {
        named("Gecko", dotted(ua, "rv:"))
    } else if has(ua, "AppleWebKit") {
        let version = dotted(ua, "AppleWebKit/");
        if has(ua, "Chrome") {
            named("Blink", version)
        } else {
            named("WebKit", version)
        }
    } else {
        named(UNKNOWN, "")
    }
}

/// The browser, OS, device and engine of `ua`. A text of only whitespace is
/// `Unknown` in every part.
pub fn parse_user_agent(ua: &str) -> UserAgent {
    if ua.trim_matches(is_js_whitespace).is_empty() {
        return UserAgent {
            browser: named(UNKNOWN, ""),
            device: UNKNOWN,
            engine: named(UNKNOWN, ""),
            os: named(UNKNOWN, ""),
        };
    }
    UserAgent {
        browser: detect_browser(ua),
        device: detect_device(ua),
        engine: detect_engine(ua),
        os: detect_os(ua),
    }
}

#[cfg(test)]
mod tests;
