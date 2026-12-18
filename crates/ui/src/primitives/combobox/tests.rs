mod insets;
mod page;
mod search;

use dioxus::prelude::*;

use self::page::Page;

const FIRST: &str = "command-palette-option-base64";
const SECOND: &str = "command-palette-option-grid";
const LAST: &str = "command-palette-option-uuid";

#[test]
fn it_opens_as_a_named_dialog_with_a_combobox_over_every_item_the_first_highlighted() {
    let page = Page::open();

    let field = page.field();
    assert_eq!(page.attribute(field, "aria-expanded"), Some("true"));
    assert_eq!(page.attribute(field, "aria-activedescendant"), Some(FIRST));
    let dialog = page.with("aria-labelledby");
    assert_eq!(
        page.attribute(dialog, "aria-labelledby"),
        Some("command-palette-title")
    );
    assert_eq!(
        page.attribute(dialog, "aria-describedby"),
        Some("command-palette-description")
    );
    assert_eq!(page.selected(), [FIRST]);
    assert_eq!(
        page.attribute(page.option(LAST), "aria-selected"),
        Some("false")
    );
}

#[test]
fn the_arrows_move_the_highlight_round_both_ends_and_never_the_caret() {
    let mut page = Page::open();

    assert!(page.press(Key::ArrowDown), "the key is the palette's");
    assert_eq!(page.highlighted(), Some(SECOND));
    assert!(page.press(Key::ArrowUp));
    assert!(page.press(Key::ArrowUp));
    assert_eq!(page.highlighted(), Some(LAST));
    assert_eq!(page.selected(), [LAST]);
    page.press(Key::ArrowDown);
    assert_eq!(page.highlighted(), Some(FIRST));
}

#[test]
fn home_end_escape_tab_and_letters_are_left_to_the_browser() {
    let mut page = Page::open();
    page.press(Key::ArrowDown);

    for key in [
        Key::Home,
        Key::End,
        Key::Escape,
        Key::Tab,
        Key::Character("a".to_owned()),
    ] {
        assert!(!page.press(key.clone()), "{key} is not prevented");
        assert_eq!(page.highlighted(), Some(SECOND), "{key} moves nothing");
    }
    assert_eq!(page.log(), Vec::<String>::new());
}

#[test]
fn each_edit_of_the_search_highlights_the_first_item_it_finds() {
    let mut page = Page::open();
    page.press(Key::ArrowUp);

    page.type_in(" GEN ");
    assert_eq!(page.highlighted(), Some(SECOND));
    assert_eq!(page.selected(), [SECOND]);
    page.press(Key::ArrowDown);
    page.type_in("gene");
    assert_eq!(page.highlighted(), Some(SECOND));
}

#[test]
fn a_search_that_finds_nothing_says_so_and_takes_no_pick() {
    let mut page = Page::open();

    page.type_in("zzz");
    let field = page.field();
    assert_eq!(page.attribute(field, "aria-expanded"), Some("false"));
    assert_eq!(page.highlighted(), None);
    assert!(page.drew("No tools found"));
    for key in [Key::ArrowDown, Key::ArrowUp, Key::Enter] {
        assert!(page.press(key), "the key is still the palette's");
    }
    assert_eq!(page.log(), Vec::<String>::new());
}

#[test]
fn enter_asks_to_close_and_then_hands_over_the_highlighted_item() {
    let mut page = Page::open();
    page.press(Key::ArrowDown);

    assert!(page.press(Key::Enter));
    assert_eq!(page.log(), ["asked to close", "picked grid"]);
}

#[test]
fn a_key_that_arrives_before_the_next_draw_acts_on_what_was_just_typed() {
    let mut page = Page::open();

    page.type_and_press("uuid", Key::Enter);
    assert_eq!(page.log(), ["asked to close", "picked uuid"]);
}

#[test]
fn a_key_that_arrives_before_the_next_draw_acts_on_where_the_arrow_went() {
    let mut page = Page::open();

    page.press_both(Key::ArrowDown, Key::Enter);
    assert_eq!(page.log(), ["asked to close", "picked grid"]);
}

#[test]
fn an_enter_that_repeats_picks_nothing() {
    let mut page = Page::open();

    assert!(page.repeat(Key::Enter), "it is held, not left to the field");
    assert_eq!(page.log(), Vec::<String>::new());
    page.repeat(Key::ArrowDown);
    assert_eq!(page.highlighted(), Some(SECOND), "a held arrow still moves");
}

#[test]
fn the_pointer_highlights_the_row_it_enters_and_a_click_picks_it() {
    let mut page = Page::open();

    page.hover(LAST);
    assert_eq!(page.highlighted(), Some(LAST));
    page.press(Key::ArrowUp);
    assert_eq!(page.highlighted(), Some(SECOND));
    page.click(LAST);
    assert_eq!(page.log(), ["asked to close", "picked uuid"]);
}

#[test]
fn a_palette_on_its_way_out_takes_no_pick() {
    let mut page = Page::open();

    page.set_open(false);
    page.press(Key::Enter);
    page.click(SECOND);
    assert_eq!(page.log(), Vec::<String>::new());
}

#[test]
fn a_pick_and_another_before_the_next_draw_tell_one_pick() {
    let mut page = Page::open();

    page.press_and_click(Key::Enter, LAST);
    assert_eq!(page.log(), ["asked to close", "picked base64"]);
}

#[test]
fn a_highlight_whose_item_is_taken_away_goes_to_the_last_one_left() {
    let mut page = Page::open();
    page.press(Key::ArrowUp);

    page.take_away(1);
    assert_eq!(page.highlighted(), Some(SECOND));
    assert_eq!(
        page.attribute(page.option(SECOND), "aria-selected"),
        Some("true")
    );
    page.press(Key::Enter);
    assert_eq!(page.log(), ["asked to close", "picked grid"]);
}

#[test]
fn each_opening_starts_with_an_empty_search_and_the_first_item() {
    let mut page = Page::open();
    page.type_in("gen");
    page.press(Key::ArrowDown);

    page.set_open(false);
    page.exit_ends();
    page.set_open(true);

    assert_eq!(page.attribute(page.field(), "value"), Some(""));
    assert_eq!(page.highlighted(), Some(FIRST));
}
