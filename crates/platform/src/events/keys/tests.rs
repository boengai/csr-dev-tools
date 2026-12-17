use super::*;

#[test]
fn key_listeners_are_unsupported_on_the_host() {
    assert!(on_document_key_down(|_| {}).is_err_and(|e| e == Error::Unsupported));
    assert!(on_document_key_up(|_| {}).is_err_and(|e| e == Error::Unsupported));
}

#[test]
fn a_key_down_gives_its_code() {
    assert_eq!(KeyDown::new("F8").code(), "F8");
}

#[test]
fn a_key_down_carries_its_key_and_the_modifiers_held() {
    let plain = KeyDown::new("Enter");
    assert_eq!(plain.key(), "Enter");
    assert!(!plain.ctrl() && !plain.meta() && !plain.modified());
    let ctrl = KeyDown::chord("Enter", true, false);
    assert!(ctrl.ctrl() && !ctrl.meta() && ctrl.modified());
    let meta = KeyDown::chord("Enter", false, true);
    assert!(!meta.ctrl() && meta.meta() && meta.modified());
    let shifted = KeyDown::new("Enter").with_shift_or_alt();
    assert!(!shifted.ctrl() && !shifted.meta() && shifted.modified());
}

#[test]
fn a_key_down_says_where_it_was_pressed() {
    assert_eq!(KeyDown::new("Space").target(), KeyTarget::Other);
    let typed = KeyDown::new("Space").pressed_in(KeyTarget::TextEntry);
    assert_eq!(typed.target(), KeyTarget::TextEntry);
}

#[test]
fn presses_are_equal_when_key_modifiers_and_place_are() {
    let press = KeyDown::new("F8");
    assert_eq!(press, KeyDown::new("F8"));
    assert_ne!(press, KeyDown::new("F7"));
    assert_ne!(press, KeyDown::chord("F8", true, false));
    assert_ne!(press, KeyDown::chord("F8", false, true));
    assert_ne!(press, KeyDown::new("F8").with_shift_or_alt());
    assert_ne!(press, KeyDown::new("F8").pressed_in(KeyTarget::Control));
}

#[test]
fn a_key_up_gives_its_code_and_key() {
    let release = KeyUp::new("Space");
    assert_eq!((release.code(), release.key()), ("Space", "Space"));
    assert_ne!(release, KeyUp::new("Enter"));
}

#[test]
fn preventing_a_press_built_for_a_test_does_nothing() {
    KeyDown::chord("Enter", true, false).prevent_default();
}
