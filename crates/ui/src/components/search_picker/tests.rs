use super::*;
use crate::test_support::{attributes, text};

fn item(id: &str, tokens: &[&str]) -> PickerItem {
    PickerItem {
        id: id.to_owned(),
        name: id.to_owned(),
        detail: String::new(),
        marked: false,
        tokens: tokens.iter().map(|&token| token.to_owned()).collect(),
    }
}

/// Every word of the query is part of a token.
fn has_every_word(query: &str, tokens: &[String]) -> bool {
    query
        .split_whitespace()
        .all(|word| tokens.iter().any(|token| token.contains(word)))
}

fn ids(count: usize) -> Vec<String> {
    (0..count).map(|at| format!("id-{at}")).collect()
}

#[test]
fn a_query_shows_the_items_it_finds_and_a_blank_one_shows_them_all() {
    let items = [
        item("a", &["tokyo"]),
        item("b", &["new", "york"]),
        item("c", &["york"]),
    ];
    assert_eq!(visible(&items, "york", Matches(has_every_word)), [1, 2]);
    assert_eq!(visible(&items, "new york", Matches(has_every_word)), [1]);
    assert_eq!(visible(&items, "", Matches(has_every_word)), [0, 1, 2]);
    assert_eq!(
        visible(&items, "zzz", Matches(has_every_word)),
        Vec::<usize>::new()
    );
}

#[test]
fn no_more_than_fifty_items_show() {
    let items: Vec<PickerItem> = (0..80).map(|at| item(&at.to_string(), &["x"])).collect();
    let shown = visible(&items, "", Matches(has_every_word));
    assert_eq!(shown.len(), 50);
    assert_eq!((shown[0], shown[49]), (0, 49));
}

/// Down from nothing is the first row; the ends hold; up from the first row
/// stays on it; up from nothing stays on nothing; an empty list has none.
#[test]
fn the_arrows_move_the_highlight_and_stop_at_the_ends() {
    assert_eq!(step(None, true, 3), Some(0));
    assert_eq!(step(Some(0), true, 3), Some(1));
    assert_eq!(step(Some(2), true, 3), Some(2));
    assert_eq!(step(Some(2), false, 3), Some(1));
    assert_eq!(step(Some(0), false, 3), Some(0));
    assert_eq!(step(None, false, 3), None);
    assert_eq!(step(None, true, 0), None);
    assert_eq!(step(Some(0), true, 0), None);
}

#[test]
fn an_open_list_answers_the_arrows_enter_and_escape() {
    let ids = ids(3);
    assert_eq!(
        on_key(&Key::ArrowDown, true, None, &ids),
        Keyed::Move(Some(0))
    );
    assert_eq!(
        on_key(&Key::ArrowUp, true, Some(2), &ids),
        Keyed::Move(Some(1))
    );
    assert_eq!(
        on_key(&Key::Enter, true, Some(1), &ids),
        Keyed::Pick("id-1".to_owned())
    );
    assert_eq!(on_key(&Key::Escape, true, Some(1), &ids), Keyed::Close);
}

#[test]
fn enter_with_nothing_highlighted_picks_nothing() {
    assert_eq!(on_key(&Key::Enter, true, None, &ids(3)), Keyed::Nothing);
    assert_eq!(on_key(&Key::Enter, true, Some(5), &ids(3)), Keyed::Nothing);
}

#[test]
fn a_closed_list_answers_no_key() {
    for key in [Key::ArrowDown, Key::ArrowUp, Key::Enter, Key::Escape] {
        assert_eq!(on_key(&key, false, Some(0), &ids(3)), Keyed::Nothing);
    }
}

#[test]
fn other_keys_are_left_to_the_field() {
    assert_eq!(on_key(&Key::Tab, true, Some(0), &ids(3)), Keyed::Nothing);
    assert_eq!(
        on_key(&Key::Character("a".to_owned()), true, Some(0), &ids(3)),
        Keyed::Nothing
    );
}

#[test]
fn two_sets_are_the_same_only_when_they_are_one_allocation() {
    let first = PickerItems::new(vec![item("a", &[])]);
    assert!(first == first.clone());
    assert!(first != PickerItems::new(vec![item("a", &[])]));
}

/// The field says it is a combobox with a closed list, named as it is told.
#[test]
fn the_field_is_a_closed_combobox() {
    fn app() -> Element {
        rsx! {
            SearchPicker {
                aria_label: "Search timezones to add",
                name: "timezone-search",
                placeholder: "Search to add timezone...",
                empty: "No timezones found",
                items: PickerItems::new(vec![item("a", &["a"])]),
                matches: Matches(has_every_word),
                on_select: move |_| {},
            }
        }
    }
    let attributes = attributes(app);
    assert_eq!(attributes["aria-expanded"], text("false"));
    assert_eq!(attributes["aria-label"], text("Search timezones to add"));
    assert_eq!(attributes["name"], text("timezone-search"));
}
