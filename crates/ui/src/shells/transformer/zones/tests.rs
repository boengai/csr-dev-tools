//! What the zones row holds and draws.

use std::cell::Cell;

use super::super::choice::tests::{drawn, of};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::favorites::toggled;
use super::row::items;
use super::*;
use crate::test_support::click::{click, click_listeners, with_clicks};

fn zone(id: &str, city: &str) -> Zone {
    Zone {
        id: id.to_owned(),
        city: city.to_owned(),
        detail: "— X, GMT".to_owned(),
        summary: format!("{city} (X)"),
        tokens: vec![city.to_lowercase()],
    }
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|&id| id.to_owned()).collect()
}

const ZONES: Zones = Zones {
    source_label: "Source timezone",
    source_placeholder: "Search timezones...",
    targets_label: "Target timezones",
    add_label: "+ Add Timezone",
    add_name: "Add target timezone",
    add_search_label: "Search timezones to add",
    add_search_placeholder: "Search to add timezone...",
    empty: "No timezones found",
    result_label: "Converted times",
    now_label: "Now",
    now: |zone| Some(format!("now in {zone}")),
    favorites: StorageKey::TEXT_SORT_DEDUPE,
    list: || vec![zone("UTC", "UTC"), zone("Asia/Tokyo", "Tokyo")],
    matches: Matches(|_, _| true),
    initial: || ("UTC".to_owned(), vec!["Asia/Tokyo".to_owned()]),
    city_of: |id| id.to_uppercase(),
};

#[test]
fn the_tool_opens_on_the_zones_it_names() {
    let row = ZonesRow { zones: ZONES };
    assert_eq!(row.initial(), "UTC\u{1f}Asia/Tokyo");
    assert_eq!(row.label("anything"), "Converted times");
}

#[test]
fn what_is_chosen_comes_apart_as_it_went_together() {
    let chosen = Chosen::encode("Asia/Bangkok", &ids(&["UTC", "Europe/London"]));
    let chosen = Chosen::of(&chosen);
    assert_eq!(chosen.source(), "Asia/Bangkok");
    assert_eq!(
        chosen.targets().collect::<Vec<_>>(),
        ["UTC", "Europe/London"]
    );
}

#[test]
fn a_row_with_no_targets_has_none_and_keeps_its_source() {
    let chosen = Chosen::encode("UTC", &[]);
    let chosen = Chosen::of(&chosen);
    assert_eq!(chosen.source(), "UTC");
    assert_eq!(chosen.targets().count(), 0);
    assert_eq!(Chosen::of("UTC").targets().count(), 0);
}

#[test]
fn a_star_is_added_last_and_removed_where_it_is() {
    let starred = ids(&["UTC", "Asia/Tokyo"]);
    assert_eq!(
        toggled(&starred, "Europe/London"),
        ids(&["UTC", "Asia/Tokyo", "Europe/London"])
    );
    assert_eq!(toggled(&starred, "UTC"), ids(&["Asia/Tokyo"]));
    assert_eq!(toggled(&[], "UTC"), ids(&["UTC"]));
}

/// The starred zones come first, in the order of the list, marked; the rest
/// follow in the order of the list.
#[test]
fn the_starred_zones_head_the_list() {
    let list = [zone("A/a", "a"), zone("B/b", "b"), zone("C/c", "c")];
    let shown = items(&list, &ids(&["C/c", "A/a"]));
    let shown = shown.picker_items();
    let order: Vec<(&str, bool)> = shown
        .iter()
        .map(|item| (item.id.as_str(), item.marked))
        .collect();
    assert_eq!(order, [("A/a", true), ("C/c", true), ("B/b", false)]);
}

/// What drawing the row for a Tool that chose `chosen` sets.
fn row_edits(chosen: &'static str) -> super::super::choice::tests::Drawn {
    drawn(
        VirtualDom::new_with_props(
            |chosen: &'static str| {
                let transform =
                    use_transform(Compute::ChosenFields(|_, _| Ok(Vec::new())), chosen, None);
                ZonesRow { zones: ZONES }.draw(transform)
            },
            chosen,
        )
        .rebuild_to_vec()
        .edits,
    )
}

/// A target is named for its city, and a zone the list lacks for what the
/// Tool makes of its id.
#[test]
fn each_target_has_a_star_and_a_cross_named_for_its_city() {
    let (attributes, texts) = row_edits("UTC\u{1f}Asia/Tokyo\u{1f}Zone/Unknown");
    assert_eq!(
        of(&attributes, "aria-label"),
        [
            "Add target timezone",
            "Add Tokyo to favorites",
            "Remove Tokyo",
            "Add ZONE/UNKNOWN to favorites",
            "Remove ZONE/UNKNOWN",
        ]
    );
    assert!(texts.contains(&"Target timezones".to_owned()));
}

#[test]
fn the_source_zone_is_named_beside_its_label() {
    let (_, texts) = row_edits("Asia/Tokyo\u{1f}UTC");
    assert!(texts.contains(&"Source timezone".to_owned()));
    assert!(texts.contains(&"Tokyo (X)".to_owned()));
}

#[test]
fn the_add_picker_is_closed_until_the_button_is_pressed() {
    let (attributes, _) = row_edits("UTC\u{1f}");
    assert!(!of(&attributes, "aria-label").contains(&"Search timezones to add"));
}

/// A `fields` output that follows a choice is handed the source and what is
/// chosen, and a blank source is the empty state.
#[test]
fn a_fields_compute_with_a_choice_is_run_on_the_source_and_the_choice() {
    use crate::components::field_list::Field;
    let compute = Compute::ChosenFields(|source, chosen| Ok(vec![Field::new(chosen, source)]));
    let rows = compute.run("12:00", "UTC", "").unwrap();
    assert_eq!(&*rows, [Field::new("UTC", "12:00")]);
    assert!(compute.run("  ", "UTC", "").unwrap().is_empty());
}

// Now is the time as the source zone reads it, which is the zone the source is
// read in, so a press names the zone that is chosen when it is made.
#[test]
fn now_is_asked_for_the_source_zone_that_is_chosen() {
    assert_eq!(
        ZONES.now_for("Asia/Tokyo\u{1f}UTC"),
        Some("now in Asia/Tokyo".to_owned())
    );
    assert_eq!(ZONES.now_for("UTC"), Some("now in UTC".to_owned()));
}

// A label is part of what the row is: a Tool whose only difference is one is not
// the same row, so the row is drawn again for it.
#[test]
fn zones_that_differ_in_a_label_are_not_the_same() {
    assert!(ZONES == ZONES);
    assert!(
        ZONES
            != Zones {
                now_label: "Present",
                ..ZONES
            }
    );
    assert!(
        ZONES
            != Zones {
                source_label: "From",
                ..ZONES
            }
    );
    assert!(
        ZONES
            != Zones {
                empty: "None",
                ..ZONES
            }
    );
}

thread_local! {
    static KEPT: Cell<Option<Transform>> = const { Cell::new(None) };
}

// The press asks for the zone that is chosen when it is made, not the one the
// row was drawn with: a Tool opened on UTC, then given Tokyo, is asked for Tokyo.
#[test]
fn pressing_now_uses_the_zone_chosen_after_the_row_was_drawn() {
    let mut dom = VirtualDom::new(|| {
        let transform = use_transform(
            Compute::ChosenFields(|_, _| Ok(Vec::new())),
            "UTC\u{1f}",
            None,
        );
        KEPT.with(|kept| kept.set(Some(transform)));
        ZonesRow { zones: ZONES }.draw(transform)
    });
    let listeners = click_listeners(&mut dom);
    let Some(mut transform) = KEPT.with(Cell::get) else {
        panic!("the row was not drawn");
    };
    dom.in_scope(ScopeId::ROOT, || {
        transform.choose(Chosen::encode("Asia/Tokyo", &[]));
    });
    with_clicks(|| {
        for id in listeners {
            click(&mut dom, id);
        }
    });
    dom.in_scope(ScopeId::ROOT, || {
        assert_eq!(transform.source(), "now in Asia/Tokyo");
    });
}
