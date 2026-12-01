//! The edges of each test the parser makes: which name is found first, which
//! characters are digits, and where a line ends.

use super::*;

#[test]
fn browsers_are_found_in_main_order() {
    let name = |ua: &str| parse_user_agent(ua).browser.name;
    // Edge and Opera come before Chrome, which they also say.
    assert_eq!(name("Chrome/1 Edg/2 OPR/3"), "Edge");
    assert_eq!(name("Chrome/1 OPR/3"), "Opera");
    assert_eq!(name("Chrome/1"), "Chrome");
    // Chromium is not Chrome, and Safari does not take a Chrome either.
    assert_eq!(name("Chromium/1 Chrome/1"), "Unknown");
    assert_eq!(name("Safari/1 Version/2"), "Safari");
    assert_eq!(name("Safari/1 Version/2 CriOS/3"), "Unknown");
    assert_eq!(name("Safari/1 Version/2 Chrome"), "Unknown");
    assert_eq!(name("Safari/1"), "Unknown");
    assert_eq!(name("Version/2"), "Unknown");
    assert_eq!(name("Firefox/1"), "Firefox");
    assert_eq!(name("Safari/1 Version/2 Firefox/3"), "Safari");
    assert_eq!(name("Trident/7.0; rv:11.0"), "Internet Explorer");
    assert_eq!(name("MSIE 9.0"), "Internet Explorer");
    assert_eq!(name("Chromium/1 Firefox/3"), "Firefox");
}

#[test]
fn a_name_matches_in_any_ascii_case_and_a_version_only_as_written() {
    let result = parse_user_agent("edg/12.5 CHROME/3");
    assert_eq!(result.browser.name, "Edge");
    assert_eq!(result.browser.version, "");
    assert_eq!(parse_user_agent("EDG/9").browser.version, "");
    assert_eq!(parse_user_agent("Edg/9").browser.version, "9");
}

#[test]
fn a_letter_outside_ascii_is_not_an_ascii_letter() {
    // U+017F (long s) and U+212A (Kelvin) fold to `s` and `k` in Unicode, not
    // in JavaScript's `i` without `u`.
    assert_eq!(
        parse_user_agent("\u{17f}afari/1 Version/2").browser.name,
        "Unknown"
    );
    assert_eq!(parse_user_agent("Linu\u{212a}").os.name, "Unknown");
    assert_eq!(parse_user_agent("Linux").os.name, "Linux");
}

#[test]
fn a_version_is_the_run_of_digits_and_dots_after_the_first_name_that_has_one() {
    let version = |ua: &str| parse_user_agent(ua).browser.version;
    assert_eq!(version("Chrome/12.3.4abc"), "12.3.4");
    // The first `Chrome/` has no digit, so the second one is read.
    assert_eq!(version("Chrome/ Chrome/7"), "7");
    assert_eq!(version("Chrome/"), "");
    assert_eq!(version("Chrome/.."), "..");
    // Only ASCII digits are `\d`.
    assert_eq!(version("Chrome/\u{663}5"), "");
}

#[test]
fn an_internet_explorer_version_follows_msie_or_rv() {
    let version = |ua: &str| parse_user_agent(ua).browser.version;
    assert_eq!(version("MSIE 9.0; Trident/5.0"), "9.0");
    assert_eq!(version("Trident/7.0; rv:11.0"), "11.0");
    // The leftmost of the two wins, not the first named.
    assert_eq!(version("rv:11.0 MSIE 9.0 Trident/5.0"), "11.0");
    assert_eq!(version("MSIE 9.0 rv:11.0 Trident/5.0"), "9.0");
    assert_eq!(version("MSIE x rv:11.0 Trident/5.0"), "11.0");
    assert_eq!(version("MSIE"), "");
}

#[test]
fn operating_systems_are_found_in_main_order() {
    let name = |ua: &str| parse_user_agent(ua).os.name;
    assert_eq!(name("iPhone Android"), "iOS");
    assert_eq!(name("iPad"), "iOS");
    assert_eq!(name("iPod"), "iOS");
    assert_eq!(name("Android Mac OS X"), "Android");
    assert_eq!(name("Mac OS X Windows NT"), "macOS");
    assert_eq!(name("Windows NT CrOS"), "Windows");
    assert_eq!(name("CrOS Linux"), "Chrome OS");
    assert_eq!(name("Linux"), "Linux");
    assert_eq!(name("BeOS"), "Unknown");
}

#[test]
fn operating_system_versions() {
    let os = |ua: &str| parse_user_agent(ua).os.version;
    assert_eq!(os("iPhone OS 17_2_1 like Mac OS X"), "17.2.1");
    assert_eq!(os("iPhone OS x iPad OS 9_1"), "9.1");
    assert_eq!(os("iPhone iOS 17"), "17");
    assert_eq!(os("iPhone os 17"), "");
    assert_eq!(os("Android 4.4.2"), "4.4.2");
    assert_eq!(os("Android"), "");
    assert_eq!(os("Mac OS X 10_15_7"), "10.15.7");
    assert_eq!(os("Mac OS X 10.15"), "10.15");
    assert_eq!(os("Mac OS X"), "");
    assert_eq!(os("Windows NT 5.1"), "5.1");
    assert_eq!(os("Windows NT"), "");
    assert_eq!(os("CrOS x86_64 14541.0.0"), "");
    assert_eq!(os("Linux x86_64"), "");
}

#[test]
fn windows_releases_are_named() {
    let os = |ua: &str| parse_user_agent(ua).os.version;
    assert_eq!(os("Windows NT 10.0"), "10/11");
    assert_eq!(os("Windows NT 6.3"), "8.1");
    assert_eq!(os("Windows NT 6.2"), "8");
    assert_eq!(os("Windows NT 6.1"), "7");
    assert_eq!(os("Windows NT 6.0"), "6.0");
    assert_eq!(os("Windows NT 10"), "10");
}

#[test]
fn devices() {
    let device = |ua: &str| parse_user_agent(ua).device;
    assert_eq!(device("iPhone"), "Mobile");
    assert_eq!(device("iPod"), "Mobile");
    assert_eq!(device("IPHONE"), "Mobile");
    assert_eq!(device("iPad"), "Tablet");
    assert_eq!(device("Android Mobile"), "Mobile");
    assert_eq!(device("Android 14; Mobile"), "Mobile");
    assert_eq!(device("Android"), "Tablet");
    assert_eq!(device("Mobile Android"), "Tablet");
    assert_eq!(device("Windows NT"), "Desktop");
    // An iPhone is mobile even when it also says iPad or Android.
    assert_eq!(device("iPad iPhone"), "Mobile");
    assert_eq!(device("iPad Android Mobile"), "Mobile");
}

#[test]
fn android_and_mobile_must_share_a_line() {
    let device = |ua: &str| parse_user_agent(ua).device;
    for terminator in ["\n", "\r", "\u{2028}", "\u{2029}"] {
        assert_eq!(
            device(&format!("Android{terminator}Mobile")),
            "Tablet",
            "{terminator:?}"
        );
    }
    // Other whitespace does not end the line.
    for space in ["\t", "\u{b}", "\u{c}", "\u{85}", "\u{a0}"] {
        assert_eq!(
            device(&format!("Android{space}Mobile")),
            "Mobile",
            "{space:?}"
        );
    }
}

#[test]
fn every_android_is_tried() {
    let device = |ua: &str| parse_user_agent(ua).device;
    // The second Android has a Mobile after it on its line.
    assert_eq!(device("Android\nAndroid Mobile"), "Mobile");
    // The first Android has one, so it is mobile.
    assert_eq!(device("Android Mobile\nAndroid"), "Mobile");
    // Neither has one on its line: the Mobile before them does not count.
    assert_eq!(device("Mobile Android\nAndroid"), "Tablet");
    // The second has no Mobile after it, though the first has: still mobile.
    assert_eq!(device("Android Mobile Android"), "Mobile");
}

#[test]
fn engines_are_found_in_main_order() {
    let engine = |ua: &str| parse_user_agent(ua).engine;
    assert_eq!(
        engine("Trident/7.0 Gecko/1 Firefox"),
        named("Trident", "7.0")
    );
    assert_eq!(engine("Trident"), named("Trident", ""));
    assert_eq!(engine("Gecko/2010 Firefox rv:3.5"), named("Gecko", "3.5"));
    assert_eq!(engine("Gecko/2010 Firefox"), named("Gecko", ""));
    assert_eq!(engine("Gecko/2010"), named("Unknown", ""));
    assert_eq!(engine("Firefox rv:3.5"), named("Unknown", ""));
    assert_eq!(engine("AppleWebKit/1.2 Chrome"), named("Blink", "1.2"));
    assert_eq!(engine("AppleWebKit/1.2"), named("WebKit", "1.2"));
    assert_eq!(engine("AppleWebKit"), named("WebKit", ""));
    assert_eq!(
        engine("Gecko/1 Firefox AppleWebKit/1.2"),
        named("Gecko", "")
    );
}

#[test]
fn each_part_is_found_on_its_own() {
    let result = parse_user_agent("Firefox/3 Windows NT 6.1");
    assert_eq!(result.browser, named("Firefox", "3"));
    assert_eq!(result.os, named("Windows", "7"));
    assert_eq!(result.device, "Desktop");
    assert_eq!(result.engine, named("Unknown", ""));
}

/// Each line is scanned once, not once per `Android` on it: a long line of
/// them, with no `Mobile`, is still read at once.
#[test]
fn a_long_line_of_androids_is_read_in_one_pass() {
    let line = "Android ".repeat(50_000);
    assert_eq!(parse_user_agent(&line).device, "Tablet");
    assert_eq!(parse_user_agent(&format!("{line}Mobile")).device, "Mobile");
}
