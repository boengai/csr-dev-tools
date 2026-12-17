//! Every case in `main`'s `src/utils/user-agent.spec.ts`, with its input and
//! its answer, and the edges of each test the parser makes.

use super::*;

const CHROME_WINDOWS: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

#[test]
fn chrome_on_windows_10() {
    let result = parse_user_agent(CHROME_WINDOWS);
    assert_eq!(result.browser.name, "Chrome");
    assert_eq!(result.browser.version, "120.0.0.0");
    assert_eq!(result.os.name, "Windows");
    assert_eq!(result.os.version, "10/11");
    assert_eq!(result.device, "Desktop");
    assert_eq!(result.engine.name, "Blink");
    assert_eq!(result.engine.version, "537.36");
}

#[test]
fn firefox_on_macos() {
    let result = parse_user_agent(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:121.0) Gecko/20100101 Firefox/121.0",
    );
    assert_eq!(result.browser.name, "Firefox");
    assert_eq!(result.browser.version, "121.0");
    assert_eq!(result.os.name, "macOS");
    assert_eq!(result.os.version, "10.15");
    assert_eq!(result.engine.name, "Gecko");
    assert_eq!(result.engine.version, "121.0");
}

#[test]
fn safari_on_ios_iphone_is_mobile() {
    let result = parse_user_agent(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1",
    );
    assert_eq!(result.browser.name, "Safari");
    assert_eq!(result.browser.version, "17.2");
    assert_eq!(result.os.name, "iOS");
    assert_eq!(result.os.version, "17.2");
    assert_eq!(result.device, "Mobile");
    assert_eq!(result.engine.name, "WebKit");
    assert_eq!(result.engine.version, "605.1.15");
}

#[test]
fn edge_on_windows() {
    let result = parse_user_agent(&format!("{CHROME_WINDOWS} Edg/120.0.0.0"));
    assert_eq!(result.browser.name, "Edge");
    assert_eq!(result.browser.version, "120.0.0.0");
}

#[test]
fn chrome_on_android_is_mobile() {
    let result = parse_user_agent(
        "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36",
    );
    assert_eq!(result.browser.name, "Chrome");
    assert_eq!(result.os.name, "Android");
    assert_eq!(result.os.version, "14");
    assert_eq!(result.device, "Mobile");
}

#[test]
fn an_android_tablet_is_a_tablet() {
    let result = parse_user_agent(
        "Mozilla/5.0 (Linux; Android 13; SM-X800) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    );
    assert_eq!(result.device, "Tablet");
}

#[test]
fn googlebot_has_no_browser() {
    let result = parse_user_agent(
        "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
    );
    assert_eq!(result.browser.name, "Unknown");
}

#[test]
fn an_empty_string_is_unknown_in_every_part() {
    let result = parse_user_agent("");
    assert_eq!(result.browser, named("Unknown", ""));
    assert_eq!(result.os, named("Unknown", ""));
    assert_eq!(result.device, "Unknown");
    assert_eq!(result.engine, named("Unknown", ""));
}

#[test]
fn opera() {
    let result = parse_user_agent(&format!("{CHROME_WINDOWS} OPR/106.0.0.0"));
    assert_eq!(result.browser.name, "Opera");
    assert_eq!(result.browser.version, "106.0.0.0");
}

#[test]
fn a_garbage_string_has_no_browser() {
    let result = parse_user_agent("not a real user agent string at all");
    assert_eq!(result.browser.name, "Unknown");
    assert_eq!(result.os.name, "Unknown");
    assert_eq!(result.device, "Desktop");
    assert_eq!(result.engine.name, "Unknown");
}

#[test]
fn text_of_only_whitespace_is_unknown() {
    for blank in [" ", "\t\n", "\u{a0}\u{feff}\u{2028}"] {
        assert_eq!(parse_user_agent(blank).device, "Unknown", "{blank:?}");
    }
}

/// U+0085 is not whitespace to JavaScript, so a text of it is parsed.
#[test]
fn next_line_is_not_whitespace() {
    assert_eq!(parse_user_agent("\u{85}").device, "Desktop");
}

mod edges;
