//! What `main`'s `PasswordGenerator.tsx` and its journeys do with the options.

use dioxus::core::{AttributeValue, Mutation};

use super::options::{TOGGLES, flip, number};
use super::*;

/// A source of numbers that varies, as the browser's do.
fn varying() -> impl FnMut() -> Result<u32, platform::Error> {
    let mut state = 0x2545_F491_u32;
    move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        Ok(state)
    }
}

/// The default options with only the sets named by their buttons turned on.
fn only(labels: &[&str]) -> Password {
    Password {
        digits: labels.contains(&"123"),
        lowercase: labels.contains(&"abc"),
        symbols: labels.contains(&"!@#"),
        uppercase: labels.contains(&"ABC"),
        ..Password::default()
    }
}

/// `DEFAULT_PASSWORD_OPTIONS` with `count: 1`, saved in the order `main`
/// saves them.
#[test]
fn it_starts_on_16_characters_one_password_and_every_set() {
    let start = Password::default();
    assert_eq!((start.length, start.count), (16.0, 1.0));
    assert!(start.digits && start.lowercase && start.symbols && start.uppercase);
    assert_eq!(
        serde_json::to_string(&start).unwrap(),
        r#"{"digits":true,"length":16.0,"lowercase":true,"symbols":true,"uppercase":true,"count":1.0}"#
    );
}

/// The journey: a password on load.
#[test]
fn it_generates_a_password_for_the_count() {
    let one = generate_from(&Password::default(), varying()).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].len(), 16);
    let several = Password {
        count: 5.0,
        length: 24.0,
        ..Password::default()
    };
    let several = generate_from(&several, varying()).unwrap();
    assert_eq!(several.len(), 5);
    assert!(several.iter().all(|password| password.len() == 24));
}

/// The journey: Generate rerolls the password.
#[test]
fn another_press_gives_another_password() {
    let mut next = varying();
    let first = generate_from(&Password::default(), &mut next).unwrap();
    let second = generate_from(&Password::default(), &mut next).unwrap();
    assert_ne!(first, second);
}

/// A number out of range is clamped, not an error: a cleared number box is 0.
#[test]
fn a_length_and_a_count_out_of_range_are_held_to_it() {
    let cleared = Password {
        length: 0.0,
        count: 0.0,
        ..Password::default()
    };
    let made = generate_from(&cleared, varying()).unwrap();
    assert_eq!((made.len(), made[0].len()), (1, 8));
    let past = Password {
        length: 999.0,
        count: 999.0,
        ..Password::default()
    };
    let made = generate_from(&past, varying()).unwrap();
    assert_eq!((made.len(), made[0].len()), (20, 128));
}

/// The layout fixture: saved options with every set off.
#[test]
fn no_character_set_is_an_error_for_the_status_slot() {
    let none = only(&[]);
    assert_eq!(
        generate_from(&none, varying()),
        Err("Pick at least one character set".to_owned())
    );
}

#[test]
fn a_source_that_fails_is_the_generic_error() {
    let refused = || Err(platform::Error::Unsupported);
    assert_eq!(
        generate_from(&Password::default(), refused),
        Err("Unable to generate with these options".to_owned())
    );
}

/// The browser's random source is not there on the host.
#[test]
fn the_browsers_random_numbers_are_not_on_the_host() {
    assert_eq!(random_number(), Err(platform::Error::Unsupported));
    assert!(generate(&Password::default()).is_err());
}

/// `parseNumber`: `Number(text)`, and NaN changes nothing.
#[test]
fn the_number_box_text_is_a_number_or_changes_nothing() {
    assert_eq!(number("12"), Some(12.0));
    assert_eq!(number(" 5 "), Some(5.0));
    assert_eq!(number("-3"), Some(-3.0));
    assert_eq!(number("2.5"), Some(2.5));
    assert_eq!(number(""), Some(0.0), "a cleared box is 0");
    assert_eq!(number("-"), None);
    assert_eq!(number("abc"), None);
    assert_eq!(number("inf"), None);
    assert_eq!(number("NaN"), None);
}

fn toggle(label: &str) -> &'static options::Toggle {
    TOGGLES.iter().find(|toggle| toggle.label == label).unwrap()
}

/// The last character set on cannot be turned off.
#[test]
fn the_last_set_on_stays_on() {
    let mut only_digits = only(&["123"]);
    flip(&mut only_digits, toggle("123"));
    assert_eq!(only_digits, only(&["123"]));
    flip(&mut only_digits, toggle("abc"));
    assert_eq!(only_digits, only(&["123", "abc"]));
    flip(&mut only_digits, toggle("123"));
    assert_eq!(only_digits, only(&["abc"]));
    let mut all = Password::default();
    flip(&mut all, toggle("ABC"));
    assert!(!all.uppercase && all.digits && all.lowercase && all.symbols);
    flip(&mut all, toggle("!@#"));
    assert!(!all.uppercase && !all.symbols && all.digits && all.lowercase);
}

fn drawn(options: Password) -> Vec<Mutation> {
    VirtualDom::new_with_props(
        |options: Password| {
            let set = use_callback(|_: ui::shells::generator::Edit<Password>| {});
            options::draw(&options, set)
        },
        options,
    )
    .rebuild_to_vec()
    .edits
}

fn attribute(edits: &[Mutation], name: &str) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: set,
                value: AttributeValue::Text(text),
                ..
            } if *set == name => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The slider journey: "Length" runs 8 to 128 from 16, "Count" 1 to 20 from 1.
#[test]
fn the_sliders_have_the_ranges_and_values_the_slider_journey_reads() {
    let edits = drawn(Password::default());
    assert_eq!(attribute(&edits, "min"), ["8", "8", "1", "1"]);
    assert_eq!(attribute(&edits, "max"), ["128", "128", "20", "20"]);
    assert_eq!(attribute(&edits, "value"), ["16", "16", "1", "1"]);
}

/// The persistence journey names the buttons "Toggle ABC" and reads
/// `aria-pressed`.
#[test]
fn each_set_has_a_pressed_button_named_for_it() {
    let edits = drawn(only(&["ABC", "abc", "!@#"]));
    assert_eq!(
        attribute(&edits, "aria-label"),
        ["Toggle ABC", "Toggle abc", "Toggle 123", "Toggle !@#"]
    );
    assert_eq!(
        attribute(&edits, "aria-pressed"),
        ["true", "true", "false", "true"]
    );
}

/// The sets are drawn in the order `main` lists them, whatever was turned on
/// first.
#[test]
fn the_sets_on_are_listed_in_main_s_order() {
    use logic_password::Set;
    assert_eq!(
        Password::default().sets(),
        [Set::Uppercase, Set::Lowercase, Set::Digits, Set::Symbols]
    );
    assert_eq!(only(&["123", "!@#"]).sets(), [Set::Digits, Set::Symbols]);
}
