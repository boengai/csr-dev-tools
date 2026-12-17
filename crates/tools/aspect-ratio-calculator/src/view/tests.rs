//! What `main`'s `AspectRatioCalculator.tsx` draws that a form decides.

use dioxus::core::{AttributeValue, ElementId, Mutation};

use super::*;

/// A render of the Tool for a form: the text nodes it creates, and the text
/// attributes it sets, each with the element it sets it on.
struct Page {
    texts: Vec<String>,
    set: Vec<(ElementId, &'static str, String)>,
}

fn app(form: Form) -> Element {
    rsx! {
        Screen {
            form,
            on_width: move |_| {},
            on_height: move |_| {},
            on_ratio: move |_| {},
            on_preset: move |_| {},
            on_lock: move |_| {},
        }
    }
}

fn render(form: Form) -> Page {
    let edits = VirtualDom::new_with_props(app, form).rebuild_to_vec().edits;
    let texts = edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect();
    let set = edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                id,
                name,
                value: AttributeValue::Text(text),
                ..
            } => Some((id, name, text)),
            _ => None,
        })
        .collect();
    Page { texts, set }
}

impl Page {
    fn has_text(&self, text: &str) -> bool {
        self.texts.iter().any(|shown| shown == text)
    }

    /// What the page sets `name` to, sorted: a render sets attributes from the
    /// bottom of the tree up, so their order says nothing of where they sit.
    fn texts_of(&self, name: &str) -> Vec<&str> {
        let mut values: Vec<&str> = self
            .set
            .iter()
            .filter(|(_, attribute, _)| *attribute == name)
            .map(|(_, _, value)| value.as_str())
            .collect();
        values.sort_unstable();
        values
    }

    /// What the box called `name` shows: its `value`, set on the element whose
    /// `name` it is.
    fn box_shown(&self, name: &str) -> Option<&str> {
        let (element, _, _) = self
            .set
            .iter()
            .find(|(_, attribute, value)| *attribute == "name" && value == name)?;
        self.set
            .iter()
            .find(|(id, attribute, _)| id == element && *attribute == "value")
            .map(|(_, _, value)| value.as_str())
    }

    /// The preset buttons the page shows as the ratio's, by their text: the
    /// ones whose class is the blue one.
    fn marked_presets(&self) -> usize {
        self.texts_of("class")
            .into_iter()
            .filter(|class| class.contains("bg-blue-500/20"))
            .count()
    }
}

fn solved(width: &str, ratio: &str) -> Form {
    let mut form = Form::default();
    let job = form.type_width(width.to_owned()).unwrap();
    form.solved(&job);
    form.preset(ratio);
    form
}

#[test]
fn the_empty_page_shows_three_empty_boxes_with_their_placeholders() {
    let page = render(Form::default());
    for (name, placeholder) in [("width", "1920"), ("height", "1080"), ("ratio", "16:9")] {
        assert_eq!(page.box_shown(name), Some(""), "{name}");
        assert!(
            page.texts_of("placeholder").contains(&placeholder),
            "{name}"
        );
    }
    assert_eq!(page.texts_of("placeholder"), ["1080", "16:9", "1920"]);
    for label in ["Width", "Height", "Ratio"] {
        assert!(page.has_text(label), "{label}");
    }
}

#[test]
fn a_solved_form_shows_its_boxes() {
    let page = render(solved("1920", "16:9"));
    assert_eq!(page.box_shown("width"), Some("1920"));
    assert_eq!(page.box_shown("height"), Some("1080"));
    assert_eq!(page.box_shown("ratio"), Some("16:9"));
}

#[test]
fn each_box_has_a_copy_button_named_by_it() {
    let page = render(solved("1920", "16:9"));
    let labels = page.texts_of("aria-label");
    for name in [
        "Copy Width to clipboard",
        "Copy Height to clipboard",
        "Copy Ratio to clipboard",
    ] {
        assert!(labels.contains(&name), "{name}");
    }
}

#[test]
fn the_five_presets_are_listed_in_mains_order() {
    let page = render(Form::default());
    let shown: Vec<&str> = page
        .texts
        .iter()
        .map(String::as_str)
        .filter(|text| PRESETS.iter().any(|(label, _, _)| label == text))
        .collect();
    let mut shown_sorted = shown.clone();
    shown_sorted.sort_unstable();
    let mut listed: Vec<&str> = PRESETS.iter().map(|(label, _, _)| *label).collect();
    listed.sort_unstable();
    assert_eq!(shown_sorted, listed);
}

#[test]
fn the_preset_the_ratio_box_holds_is_marked_and_the_others_are_not() {
    for (label, _, _) in PRESETS {
        assert_eq!(
            preset_class("16:9", label).contains("bg-blue-500/20"),
            label == "16:9",
            "{label}"
        );
    }
    assert_eq!(render(solved("1920", "16:9")).marked_presets(), 1);
    assert_eq!(render(solved("1920", "21:9")).marked_presets(), 1);
    assert_eq!(render(Form::default()).marked_presets(), 0);
}

/// `main` compares the box as typed, so a ratio that is no preset's label
/// marks none, however alike.
#[test]
fn a_ratio_that_is_no_preset_marks_none() {
    for ratio in ["", "16:9 ", " 16:9", "16:09", "1.778", "32:18", "16 : 9"] {
        for (label, _, _) in PRESETS {
            assert!(
                !preset_class(ratio, label).contains("bg-blue-500/20"),
                "{ratio:?} {label}"
            );
        }
    }
}

#[test]
fn a_lock_is_titled_for_what_pressing_it_does() {
    assert_eq!(lock_title(Dimension::Width, false), "Lock width");
    assert_eq!(lock_title(Dimension::Width, true), "Unlock width");
    assert_eq!(lock_title(Dimension::Height, false), "Lock height");
    assert_eq!(lock_title(Dimension::Height, true), "Unlock height");
    let page = render(Form::default());
    assert_eq!(page.texts_of("title"), ["Lock height", "Lock width"]);
    assert!(page.has_text("🔓"));
    assert!(!page.has_text("🔒"));
}

#[test]
fn a_locked_side_shows_its_lock_closed_and_titled_to_unlock() {
    for (side, titles) in [
        (Dimension::Width, ["Lock height", "Unlock width"]),
        (Dimension::Height, ["Lock width", "Unlock height"]),
    ] {
        let mut form = Form::default();
        form.toggle_lock(side);
        let page = render(form);
        assert_eq!(page.texts_of("title"), titles);
        assert!(page.has_text("🔒"));
        assert!(page.has_text("🔓"));
    }
}

#[test]
fn a_lock_is_blue_when_locked_and_grey_when_not() {
    let mut form = Form::default();
    form.toggle_lock(Dimension::Width);
    let classes = render(form).texts_of("class").join(" ");
    assert!(classes.contains("text-blue-400"));
    assert!(classes.contains("text-gray-500"));
    let classes = render(Form::default()).texts_of("class").join(" ");
    assert!(!classes.contains("text-blue-400"));
}

#[test]
fn an_invalid_width_shows_its_message_in_the_status_slot_beside_the_boxes_as_typed() {
    let mut form = Form::default();
    let job = form.type_width("abc".to_owned()).unwrap();
    form.solved(&job);
    let page = render(form);
    assert!(page.has_text("Enter a valid width (e.g., 1920)"));
    assert_eq!(page.box_shown("width"), Some("abc"));
}

#[test]
fn no_error_shows_no_message() {
    let page = render(solved("1920", "16:9"));
    assert!(!page.has_text("Enter a valid width (e.g., 1920)"));
    assert!(!page.has_text("Maximum call stack size exceeded"));
}
