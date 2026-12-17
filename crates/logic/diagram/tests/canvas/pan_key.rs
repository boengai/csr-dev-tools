use logic_diagram::canvas::{PanKey, PressedIn};

fn space(key: &mut PanKey, modified: bool, pressed_in: PressedIn) -> bool {
    key.down("Space", " ", modified, pressed_in)
}

#[test]
fn space_pans_and_does_not_scroll_the_page() {
    let mut key = PanKey::default();
    assert!(!key.held());
    assert!(space(&mut key, false, PressedIn::Elsewhere));
    assert!(key.held());
    // The key repeats while it is held.
    assert!(space(&mut key, false, PressedIn::Elsewhere));
    key.up("Space", " ");
    assert!(!key.held());
}

#[test]
fn a_field_keeps_a_bare_space() {
    let mut key = PanKey::default();
    assert!(!space(&mut key, false, PressedIn::Typing));
    assert!(!key.held());
    assert!(space(&mut key, true, PressedIn::Typing));
    assert!(key.held());
}

#[test]
fn space_on_a_button_pans_and_still_presses_it() {
    let mut key = PanKey::default();
    assert!(!space(&mut key, false, PressedIn::Control));
    assert!(key.held());
    key.reset();
    assert!(space(&mut key, true, PressedIn::Control));
}

#[test]
fn space_is_not_it_while_another_key_is_down() {
    let mut key = PanKey::default();
    assert!(!key.down("KeyA", "a", false, PressedIn::Elsewhere));
    key.down("KeyB", "b", false, PressedIn::Elsewhere);
    key.up("KeyQ", "a");
    assert!(!space(&mut key, false, PressedIn::Elsewhere));
    assert!(!key.held());
}

#[test]
fn letting_go_of_the_other_key_frees_space() {
    let mut key = PanKey::default();
    key.down("KeyA", "a", false, PressedIn::Elsewhere);
    key.up("KeyA", "a");
    assert!(space(&mut key, false, PressedIn::Elsewhere));
}

#[test]
fn any_release_lets_a_held_space_go() {
    let mut key = PanKey::default();
    space(&mut key, false, PressedIn::Elsewhere);
    assert!(!key.down("KeyA", "a", false, PressedIn::Elsewhere));
    assert!(key.held());
    key.up("KeyA", "a");
    assert!(!key.held());
    assert!(space(&mut key, false, PressedIn::Elsewhere));
}

#[test]
fn letting_go_of_meta_forgets_the_keys_a_mac_never_released() {
    let mut key = PanKey::default();
    key.down("MetaLeft", "Meta", true, PressedIn::Elsewhere);
    key.down("KeyC", "c", true, PressedIn::Elsewhere);
    key.up("MetaLeft", "Meta");
    assert!(space(&mut key, false, PressedIn::Elsewhere));
}

#[test]
fn a_page_that_lost_the_keyboard_holds_nothing() {
    let mut key = PanKey::default();
    space(&mut key, false, PressedIn::Elsewhere);
    key.reset();
    assert!(!key.held());
    assert!(space(&mut key, false, PressedIn::Elsewhere));
}
