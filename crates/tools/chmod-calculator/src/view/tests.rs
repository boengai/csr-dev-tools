//! What `main`'s `ChmodCalculator.tsx` draws that a mode decides.

use dioxus::core::{AttributeValue, ElementId, Mutation};

use super::*;
use crate::form::{OCTAL_ERROR, SYMBOLIC_ERROR};

#[test]
fn the_preset_the_octal_box_shows_is_primary_and_the_others_are_not() {
    for shown in PRESETS {
        for preset in PRESETS {
            let expected = if shown == preset {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Default
            };
            assert_eq!(preset_variant(shown, preset), expected, "{shown} {preset}");
        }
    }
}

/// `main` compares the octal box as typed, so a box holding something that is
/// not a preset marks none of them.
#[test]
fn a_box_that_is_no_preset_marks_none() {
    for shown in ["", "75", "7555", "0755", "abc", " 755"] {
        for preset in PRESETS {
            assert_eq!(preset_variant(shown, preset), ButtonVariant::Default);
        }
    }
}

#[test]
fn the_grid_is_headed_read_write_execute() {
    assert_eq!(COLUMNS.map(|(bit, _)| bit), Bit::ALL);
    assert_eq!(
        COLUMNS.map(|(_, label)| label.to_lowercase()),
        Bit::ALL.map(|bit| bit.name().to_owned())
    );
}

/// What a render of the whole Tool for a form puts on the page: its text, and
/// the attributes it sets, in the order they are set.
struct Page {
    texts: Vec<String>,
    attributes: Vec<(ElementId, &'static str, AttributeValue)>,
}

fn app(form: Form) -> Element {
    rsx! {
        Screen {
            form,
            on_preset: move |_| {},
            on_octal: move |_| {},
            on_symbolic: move |_| {},
            on_toggle: move |_| {},
        }
    }
}

fn render(form: Form) -> Page {
    let mut page = Page {
        texts: Vec::new(),
        attributes: Vec::new(),
    };
    for edit in VirtualDom::new_with_props(app, form).rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => page.texts.push(value),
            Mutation::SetAttribute {
                id, name, value, ..
            } => page.attributes.push((id, name, value)),
            _ => {}
        }
    }
    page
}

impl Page {
    fn has_text(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown == text)
    }

    /// The text attributes called `name`, in the order they are set.
    fn texts_of(&self, name: &str) -> Vec<&str> {
        self.attributes
            .iter()
            .filter_map(|(_, attribute, value)| match value {
                AttributeValue::Text(text) if *attribute == name => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// What the box called `name` shows: its `value`, on the element whose
    /// `name` it is.
    fn box_shown(&self, name: &str) -> Option<&str> {
        let element = self.attributes.iter().find_map(|(id, attribute, value)| {
            (*attribute == "name" && matches!(value, AttributeValue::Text(text) if text == name))
                .then_some(*id)
        })?;
        self.attributes
            .iter()
            .find_map(|(id, attribute, value)| match value {
                AttributeValue::Text(text) if *id == element && *attribute == "value" => {
                    Some(text.as_str())
                }
                _ => None,
            })
    }

    /// The boxes the grid shows checked, in reading order.
    fn checked(&self) -> Vec<bool> {
        self.attributes
            .iter()
            .filter_map(|(_, name, value)| match value {
                AttributeValue::Bool(on) if *name == "checked" => Some(*on),
                _ => None,
            })
            .collect()
    }
}

fn typed_octal(octal: &str) -> Form {
    let mut form = Form::default();
    form.type_octal(octal.to_owned());
    form
}

#[test]
fn the_default_page_shows_755_in_both_boxes_the_grid_and_the_readouts() {
    let page = render(Form::default());
    assert_eq!(page.box_shown("octal-input"), Some("755"));
    assert_eq!(page.box_shown("symbolic-input"), Some("rwxr-xr-x"));
    assert_eq!(
        page.checked(),
        [true, true, true, true, false, true, true, false, true]
    );
    assert!(page.has_text("chmod 755 filename"));
    assert!(
        page.has_text("Owner: read, write, execute | Group: read, execute | Other: read, execute")
    );
    assert!(!page.has_text(OCTAL_ERROR) && !page.has_text(SYMBOLIC_ERROR));
}

#[test]
fn each_checkbox_is_named_by_its_group_and_permission_in_reading_order() {
    let names: Vec<String> = Group::ALL
        .into_iter()
        .flat_map(|group| Bit::ALL.into_iter().map(move |bit| (group, bit)))
        .map(|(group, bit)| format!("{} {} permission", group.name(), bit.name()))
        .collect();
    let page = render(Form::default());
    let labelled: Vec<&str> = page
        .texts_of("aria-label")
        .into_iter()
        .filter(|label| label.ends_with(" permission"))
        .collect();
    assert_eq!(
        labelled,
        names.iter().map(String::as_str).collect::<Vec<_>>()
    );
}

#[test]
fn a_mode_changes_the_grid_the_description_and_the_command_the_page_shows() {
    let page = render(typed_octal("600"));
    assert_eq!(page.box_shown("octal-input"), Some("600"));
    assert_eq!(page.box_shown("symbolic-input"), Some("rw-------"));
    assert_eq!(
        page.checked(),
        [true, true, false, false, false, false, false, false, false]
    );
    assert!(page.has_text("chmod 600 filename"));
    assert!(page.has_text("Owner: read, write | Group: none | Other: none"));
    assert!(!page.has_text("chmod 755 filename"));
}

#[test]
fn an_invalid_octal_shows_its_error_in_the_status_slot_beside_the_unchanged_mode() {
    let page = render(typed_octal("888"));
    assert!(page.has_text(OCTAL_ERROR));
    assert!(!page.has_text(SYMBOLIC_ERROR));
    assert_eq!(page.box_shown("octal-input"), Some("888"));
    assert_eq!(page.box_shown("symbolic-input"), Some("rwxr-xr-x"));
    assert!(page.has_text("chmod 755 filename"));
}

#[test]
fn an_invalid_symbolic_shows_its_error_and_a_valid_one_shows_none() {
    let mut form = Form::default();
    form.type_symbolic("abc".to_owned());
    let page = render(form.clone());
    assert!(page.has_text(SYMBOLIC_ERROR));
    assert_eq!(page.box_shown("octal-input"), Some("755"));
    assert_eq!(page.box_shown("symbolic-input"), Some("abc"));

    form.type_symbolic("rw-r--r--".to_owned());
    let page = render(form);
    assert!(!page.has_text(SYMBOLIC_ERROR) && !page.has_text(OCTAL_ERROR));
    assert_eq!(page.box_shown("octal-input"), Some("644"));
    assert_eq!(page.box_shown("symbolic-input"), Some("rw-r--r--"));
    assert!(page.has_text("chmod 644 filename"));
}
