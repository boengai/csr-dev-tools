//! A source time zone, a Now button and a list of target time zones, `main`'s
//! `renderControls` for Timezone Converter. The source zone and the targets
//! are searched in a [`SearchPicker`](crate::components::search_picker), the
//! targets can be starred and removed, and the starred ones come first in
//! every list and are saved apart from the Tool's fields, under a key of their
//! own. A pick, a star or a press runs the Tool at once.
//!
//! What the row chooses is one `String`, the source zone and then each target
//! ([`Chosen`]), so no new `Signal` or `Callback` type reaches a Tool's module
//! (the options row is held the same way).

mod favorites;
mod props;
mod row;

use std::rc::Rc;

use dioxus::prelude::*;
use registry::StorageKey;

pub use self::props::TransformerZonesShellProps;
use self::row::ZonesRowView;
use super::controls::Controls;
use super::keyed::JOIN;
use super::run::Transform;
use crate::components::search_picker::Matches;

/// A time zone as the row draws it, in the order the list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    /// What `compute` is handed and what is saved: `Asia/Tokyo`.
    pub id: String,
    /// What the zone is called in a chip and in the list: `Tokyo`.
    pub city: String,
    /// What follows the city in the list: `— JST, GMT+09:00`.
    pub detail: String,
    /// What names the source zone beside its label: `Tokyo (JST)`.
    pub summary: String,
    /// What a search looks at ([`Matches`]).
    pub tokens: Vec<String>,
}

/// What a Tool's zones row holds.
#[derive(Clone, Copy)]
pub struct Zones {
    /// Names the source zone's field ("Source timezone").
    pub source_label: &'static str,
    pub source_placeholder: &'static str,
    /// Names the chips ("Target timezones").
    pub targets_label: &'static str,
    /// The button that opens the picker for a target ("+ Add Timezone"), and
    /// its name.
    pub add_label: &'static str,
    pub add_name: &'static str,
    /// The target picker's name and placeholder.
    pub add_search_label: &'static str,
    pub add_search_placeholder: &'static str,
    /// What a list says when nothing matches.
    pub empty: &'static str,
    /// Names the output, and its Copy.
    pub result_label: &'static str,
    /// The Now button's label. It sets the source, in the same row.
    pub now_label: &'static str,
    /// What Now sets the source to, from the source zone chosen: the current
    /// time as that zone reads it, since that is the zone the source is read
    /// in. `None` where there is no clock, and the source stays as it is.
    pub now: fn(&str) -> Option<String>,
    /// Where the starred zones are saved, as a list of ids.
    pub favorites: StorageKey,
    /// Every zone, in the order the list shows them. Asked once, when the Tool
    /// opens.
    pub list: fn() -> Vec<Zone>,
    pub matches: Matches,
    /// The source zone and the targets a Tool opens on.
    pub initial: fn() -> (String, Vec<String>),
    /// What a chip says for a zone the list does not hold.
    pub city_of: fn(&str) -> String,
}

impl PartialEq for Zones {
    fn eq(&self, other: &Self) -> bool {
        let words = |zones: &Self| {
            [
                zones.source_label,
                zones.source_placeholder,
                zones.targets_label,
                zones.add_label,
                zones.add_name,
                zones.add_search_label,
                zones.add_search_placeholder,
                zones.empty,
                zones.result_label,
                zones.now_label,
            ]
        };
        words(self) == words(other)
            && std::ptr::fn_addr_eq(self.now, other.now)
            && self.matches == other.matches
            && self.favorites == other.favorites
            && std::ptr::fn_addr_eq(self.list, other.list)
            && std::ptr::fn_addr_eq(self.initial, other.initial)
            && std::ptr::fn_addr_eq(self.city_of, other.city_of)
    }
}

/// What the row has chosen, as a Tool's `compute` is handed it: the source
/// zone and the targets.
#[derive(Clone, Copy)]
pub struct Chosen<'a> {
    source: &'a str,
    targets: &'a str,
}

impl<'a> Chosen<'a> {
    /// What the string a `compute` is handed holds.
    pub fn of(chosen: &'a str) -> Self {
        let (source, targets) = chosen.split_once(JOIN).unwrap_or((chosen, ""));
        Self { source, targets }
    }

    /// The source zone.
    pub fn source(self) -> &'a str {
        self.source
    }

    /// The targets, in order.
    pub fn targets(self) -> impl Iterator<Item = &'a str> {
        self.targets.split(JOIN).filter(|target| !target.is_empty())
    }

    /// The source zone and the targets as one string: what a Tool that saves
    /// its controls turns its fields into.
    pub fn encode(source: &str, targets: &[String]) -> String {
        let mut chosen = source.to_owned();
        chosen.push(JOIN);
        chosen.push_str(&targets.join(&JOIN.to_string()));
        chosen
    }
}

impl Zones {
    /// What Now sets the source to when `chosen` is what the row has chosen.
    fn now_for(&self, chosen: &str) -> Option<String> {
        (self.now)(Chosen::of(chosen).source())
    }
}

/// The row, with the zones it draws.
pub(super) struct ZonesRow {
    pub(super) zones: Zones,
}

impl Controls for ZonesRow {
    fn initial(&self) -> String {
        let (source, targets) = (self.zones.initial)();
        Chosen::encode(&source, &targets)
    }

    fn label(&self, _: &str) -> String {
        self.zones.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        rsx! {
            ZonesRowView { transform, zones: self.zones }
        }
    }
}

/// Every zone, shared by the row's pickers.
type List = Rc<[Zone]>;

#[cfg(test)]
mod tests;
