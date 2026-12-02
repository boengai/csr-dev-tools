//! What `main`'s `UnitPxToRem.tsx` draws that a form decides.

use dioxus::core::{AttributeValue, Mutation};

use super::*;

/// The attributes a render of the Tool for a form sets, as the element's own
/// text nodes and (element, name, value) triples.
struct Page {
    texts: Vec<String>,
    set: Vec<(usize, &'static str, String)>,
}

fn app(form: Form) -> Element {
    rsx! {
        Screen {
            form,
            on_px: move |_| {},
            on_rem: move |_| {},
            on_base: move |_| {},
        }
    }
}

fn render(form: Form) -> Page {
    let edits = VirtualDom::new_with_props(app, form).rebuild_to_vec().edits;
    let mut page = Page {
        texts: Vec::new(),
        set: Vec::new(),
    };
    for edit in edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => page.texts.push(value),
            Mutation::SetAttribute {
                id,
                name,
                value: AttributeValue::Text(text),
                ..
            } => page.set.push((id.0, name, text)),
            _ => {}
        }
    }
    page
}

impl Page {
    fn has_text(&self, text: &str) -> bool {
        self.texts.contains(&text.to_owned())
    }

    /// What the page sets `name` to, sorted: a render sets attributes from the
    /// bottom of the tree up, so their order says nothing of where they sit.
    fn texts_of(&self, name: &str) -> Vec<&str> {
        let mut values = Vec::new();
        for (_, attribute, value) in &self.set {
            if *attribute == name {
                values.push(value.as_str());
            }
        }
        values.sort_unstable();
        values
    }

    /// What `name` is set to on the element `element`.
    fn attribute(&self, element: usize, name: &str) -> Option<&str> {
        let (_, _, value) = self
            .set
            .iter()
            .find(|(id, attribute, _)| *id == element && *attribute == name)?;
        Some(value)
    }

    /// What the box called `name` shows: its `value`.
    fn box_shown(&self, name: &str) -> Option<&str> {
        let (element, _, _) = self
            .set
            .iter()
            .find(|(_, attribute, value)| *attribute == "name" && value == name)?;
        self.attribute(*element, "value")
    }
}

fn converted(px: &str) -> Form {
    let mut form = Form::default();
    let job = form.type_px(px.to_owned()).unwrap();
    form.solved(&job);
    form
}

#[test]
fn the_empty_page_shows_two_empty_boxes_and_the_base() {
    let page = render(Form::default());
    assert_eq!(page.box_shown("px"), Some(""));
    assert_eq!(page.box_shown("rem"), Some(""));
    assert_eq!(page.box_shown("base"), Some("16"));
    assert_eq!(page.texts_of("placeholder"), ["1", "16", "16"]);
    for label in ["PX", "REM", "Base (px)"] {
        assert!(page.has_text(label), "{label}");
    }
}

#[test]
fn a_converted_form_shows_its_boxes() {
    let page = render(converted("24"));
    assert_eq!(page.box_shown("px"), Some("24"));
    assert_eq!(page.box_shown("rem"), Some("1.5"));
    assert_eq!(page.box_shown("base"), Some("16"));
}

#[test]
fn each_length_has_a_copy_button_named_by_it() {
    let labels = render(converted("24")).texts_of("aria-label").join("|");
    assert!(labels.contains("Copy PX to clipboard"));
    assert!(labels.contains("Copy REM to clipboard"));
    assert!(!labels.contains("Copy Base"));
}

#[test]
fn the_base_is_named_under_the_boxes() {
    let page = render(Form::default());
    assert!(page.has_text("Calculation based on a root font-size of 16 pixel."));
    let mut form = Form::default();
    form.type_base("8".to_owned());
    assert!(render(form).has_text("Calculation based on a root font-size of 8 pixel."));
}

#[test]
fn a_base_that_is_not_above_zero_is_not_named() {
    for base in ["0", "-4", "", "abc"] {
        let mut form = Form::default();
        form.type_base(base.to_owned());
        let page = render(form);
        assert!(
            !page
                .texts
                .iter()
                .any(|text| text.starts_with("Calculation")),
            "{base:?}"
        );
        assert_eq!(page.box_shown("base"), Some(base), "{base:?}");
    }
}

#[test]
fn a_failed_solve_shows_its_message_beside_the_boxes_as_typed() {
    let mut form = Form::default();
    let job = form.type_px("abc".to_owned()).unwrap();
    form.solved(&job);
    let page = render(form);
    assert!(page.has_text("Enter a valid PX value (e.g., 16)"));
    assert_eq!(page.box_shown("px"), Some("abc"));
    assert_eq!(page.box_shown("rem"), Some(""));
}

#[test]
fn no_error_shows_no_message() {
    let page = render(converted("24"));
    assert!(!page.has_text("Enter a valid PX value (e.g., 16)"));
    assert!(!page.has_text("Base font size must be a positive number (e.g., 16)"));
}
