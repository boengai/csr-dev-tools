//! What the shell draws for each source kind.

use std::rc::Rc;

use dioxus::core::{ElementId, Template, TemplateNode, WriteMutations};

use super::*;
use crate::components::code_field::tests::settle;
use crate::components::field_list::Field;
use crate::frame::presentation::ToolPresentation;

/// The element tags `app` renders, as its template holds them. The edits
/// alone name no tag: an element is cloned out of its template.
#[derive(Default)]
struct Tags(Vec<&'static str>);

impl WriteMutations for Tags {
    fn load_template(&mut self, template: Template, _: usize, _: ElementId) {
        fn walk(node: &TemplateNode, tags: &mut Vec<&'static str>) {
            if let TemplateNode::Element { tag, children, .. } = node {
                tags.push(tag);
                for child in *children {
                    walk(child, tags);
                }
            }
        }
        for root in template.roots {
            walk(root, &mut self.0);
        }
    }

    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
    fn create_text_node(&mut self, _: &str, _: ElementId) {}
    fn replace_node_with(&mut self, _: ElementId, _: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _: &'static [u8], _: usize) {}
    fn insert_nodes_after(&mut self, _: ElementId, _: usize) {}
    fn insert_nodes_before(&mut self, _: ElementId, _: usize) {}
    fn set_attribute(
        &mut self,
        _: &'static str,
        _: Option<&'static str>,
        _: &dioxus::core::AttributeValue,
        _: ElementId,
    ) {
    }
    fn set_node_text(&mut self, _: &str, _: ElementId) {}
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

fn tags(app: fn() -> Element) -> Vec<&'static str> {
    let mut mutations = Tags::default();
    VirtualDom::new(app).rebuild(&mut mutations);
    mutations.0
}

/// Drawn inside a component, as the shell draws it: it holds a `Transform`.
fn draw(source: Source) -> Element {
    let transform = use_transform(Compute::Fields(|_| Ok(Vec::new())), "", None);
    source(
        "Source".to_owned(),
        "Type here...".to_owned(),
        String::new(),
        EventHandler::new(|_| {}),
        &transform,
    )
}

#[test]
fn the_text_source_is_a_one_line_input() {
    assert_eq!(
        tags(|| draw(text_source)),
        ["fieldset", "label", "div", "input"]
    );
}

#[test]
fn the_textarea_source_is_a_textarea() {
    assert_eq!(
        tags(|| draw(textarea_source)),
        ["fieldset", "label", "div", "textarea"]
    );
}

/// A label finds its field by id: two kinds in one page must not share one.
#[test]
fn a_text_and_a_textarea_source_have_their_own_ids() {
    let ids: Vec<String> = VirtualDom::new(|| {
        rsx! {
            {draw(text_source)}
            {draw(textarea_source)}
        }
    })
    .rebuild_to_vec()
    .edits
    .into_iter()
    .filter_map(|edit| match edit {
        dioxus::core::Mutation::SetAttribute {
            name: "id",
            value: dioxus::core::AttributeValue::Text(id),
            ..
        } => Some(id),
        _ => None,
    })
    .collect();
    assert_eq!(ids.len(), 4, "a field and its label, twice: {ids:?}");
    let mut distinct = ids.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct, {
        let mut sorted = ids;
        sorted.sort();
        sorted
    });
}

/// What drawing the `text` output of `text` writes: the attributes it sets,
/// and the text nodes it creates.
struct Drawn {
    attributes: Vec<(&'static str, String)>,
    texts: Vec<String>,
}

impl Drawn {
    fn text_output(text: &'static str) -> Self {
        Self::rows(Rc::from([Field::new("", text)]))
    }

    /// What the shell draws for `rows`: none of them, for a blank source or
    /// an error.
    fn rows(rows: Rc<[Field]>) -> Self {
        use dioxus::core::{AttributeValue, Mutation};
        let edits = VirtualDom::new_with_props(
            |rows: Rc<[Field]>| (Text::DRAW)("Result", "Paste to begin", &rows),
            rows,
        )
        .rebuild_to_vec()
        .edits;
        let mut drawn = Self {
            attributes: vec![],
            texts: vec![],
        };
        for edit in edits {
            match edit {
                Mutation::SetAttribute { name, value, .. } => drawn.attributes.push((
                    name,
                    match value {
                        AttributeValue::Text(text) => text,
                        AttributeValue::Bool(on) => on.to_string(),
                        _ => "none".to_owned(),
                    },
                )),
                Mutation::CreateTextNode { value, .. } => drawn.texts.push(value),
                _ => {}
            }
        }
        drawn
    }

    /// How many elements set `name` to `value`.
    fn count(&self, name: &str, value: &str) -> usize {
        self.attributes
            .iter()
            .filter(|(set, to)| *set == name && to == value)
            .count()
    }
}

#[test]
fn the_text_output_is_a_block_under_a_label_with_a_copy() {
    let tags = tags(|| (Text::DRAW)("Result", "", &Rc::from([Field::new("", "x")])));
    // The Copy is a component, so its tags come after the output's own.
    assert_eq!(tags[..5], ["section", "fieldset", "div", "span", "pre"]);
    assert!(tags.contains(&"button"), "{tags:?}");
}

/// The shell hands the output no rows for a blank source and for an error, so
/// neither can leave the last text on the page or leave Copy enabled.
#[test]
fn no_rows_draw_the_empty_text_output() {
    let drawn = Drawn::rows(Rc::from([]));
    assert_eq!(drawn.texts, ["Paste to begin", "Result"]);
    assert_eq!(drawn.count("disabled", "true"), 1);
    assert_eq!(drawn.count("data-has-value", ""), 0);
}

#[test]
fn an_empty_text_output_shows_its_placeholder_and_cannot_copy() {
    let drawn = Drawn::text_output("");
    assert_eq!(drawn.texts, ["Paste to begin", "Result"]);
    assert_eq!(drawn.count("disabled", "true"), 1);
    // `data-has-value` is there only with a value.
    assert_eq!(drawn.count("data-has-value", ""), 0);
}

/// What Copy takes is `text_of`'s value, which the page shows too. The host
/// has no clipboard, so the write itself is `CopyButton`'s and the browser's.
#[test]
fn the_text_is_the_one_rows_value_as_it_is() {
    let text_of = super::output::text_of;
    assert_eq!(text_of(&[Field::new("", "  a\nb\n")]), "  a\nb\n");
    assert_eq!(text_of(&[]), "");
}

#[test]
fn a_text_output_shows_its_text_as_it_is_and_copies() {
    let drawn = Drawn::text_output("  a\nb\n");
    assert!(drawn.texts.contains(&"  a\nb\n".to_owned()));
    assert!(!drawn.texts.contains(&"Paste to begin".to_owned()));
    assert_eq!(drawn.count("disabled", "false"), 1);
    // The region and its block both say they hold a value.
    assert_eq!(drawn.count("data-has-value", ""), 2);
    assert_eq!(drawn.count("aria-label", "Copy Result to clipboard"), 1);
    assert_eq!(drawn.count("aria-label", "Result"), 1);
}

#[test]
fn the_code_source_is_a_field_with_an_editor_to_draw_in() {
    assert_eq!(
        tags(|| draw(code_source)),
        ["fieldset", "label", "div", "div"]
    );
}

fn code_tool() -> TransformerShellProps {
    TransformerShellProps {
        title: "JSON Formatter".to_owned(),
        description: None,
        trigger_label: "Format",
        source_label: "JSON".to_owned(),
        source_placeholder: "{}".to_owned(),
        result_label: "Formatted".to_owned(),
        result_placeholder: "Paste JSON to format it".to_owned(),
        compute: |source| Ok(vec![Field::new("Source", source)]),
    }
}

/// A bridge that did not load is no input error, but it is why the Tool has
/// no source to type in, so the status slot says so, and no toast does.
#[test]
fn a_code_source_whose_bridge_does_not_load_says_so_in_the_status_slot() {
    let mut vdom = VirtualDom::new(|| {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        ToolView::transformer_code(code_tool()).into_element()
    });
    let mut edits = vdom.rebuild_to_vec().edits;
    edits.extend(settle(&mut vdom));
    assert!(
        edits.iter().any(|edit| matches!(
            edit,
            dioxus::core::Mutation::CreateTextNode { value, .. }
                | dioxus::core::Mutation::SetText { value, .. }
                if value == "no browser to load a bridge in"
        )),
        "{edits:?}"
    );
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn some_ua() -> Option<String> {
    Some("agent".to_owned())
}

const USE_MINE: SourceButton = SourceButton {
    label: "Use my UA",
    source: some_ua,
};

#[test]
fn the_source_button_is_one_button_in_a_row() {
    let tags = tags(|| {
        let on_press = use_callback(|()| {});
        super::source_button::source_button_control(&USE_MINE, on_press)
    });
    // The button is a component, so its own tags come after the row's.
    assert_eq!(tags[..2], ["div", "button"]);
    assert_eq!(tags.iter().filter(|tag| **tag == "button").count(), 1);
}

#[test]
fn the_source_button_says_its_label() {
    let edits = VirtualDom::new(|| {
        let on_press = use_callback(|()| {});
        super::source_button::source_button_control(&USE_MINE, on_press)
    })
    .rebuild_to_vec()
    .edits;
    let texts: Vec<String> = edits
        .into_iter()
        .filter_map(|edit| match edit {
            dioxus::core::Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Use my UA"]);
}

/// A Tool with a button is not a Tool without one, so the shell redraws.
#[test]
fn a_tool_with_a_source_button_differs_from_one_without() {
    let props = || TransformerProps::<Text> {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        compute: |source| Ok(source.to_owned()),
    };
    let plain = Tool::from(props());
    assert!(plain.source_button.is_none());
    let with = Tool::from(props()).with_source_button(USE_MINE);
    assert!(with.source_button.is_some());
    assert!(plain != with);
    assert!(with == Tool::from(props()).with_source_button(USE_MINE));
    assert!(
        with != Tool::from(props()).with_source_button(SourceButton {
            label: "Other",
            ..USE_MINE
        })
    );
}

/// Pressing the button the shell draws, through the shell: the click reaches
/// the Tool's source, and its text is the source the rows are computed from.
mod pressing {
    use std::any::Any;
    use std::cell::Cell;
    use std::sync::{Mutex, PoisonError};

    use dioxus::core::{Event, Mutation};
    use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
    use dioxus::html::input_data::{MouseButton, MouseButtonSet};
    use dioxus::html::{
        HasMouseData, HtmlEventConverter, InteractionElementOffset, InteractionLocation, Modifiers,
        ModifiersInteraction, MouseData, PlatformEventData, PointerInteraction,
        set_event_converter,
    };

    use super::*;
    use crate::frame::presentation::ToolPresentation;

    thread_local! {
        static GIVEN: Cell<u32> = const { Cell::new(0) };
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "a SourceButton's source is a function of this type"
    )]
    fn given() -> Option<String> {
        GIVEN.with(|given| given.set(given.get() + 1));
        Some("from the button".to_owned())
    }

    /// A click at the origin, with nothing held.
    struct Click;

    impl InteractionLocation for Click {
        fn client_coordinates(&self) -> ClientPoint {
            ClientPoint::default()
        }
        fn screen_coordinates(&self) -> ScreenPoint {
            ScreenPoint::default()
        }
        fn page_coordinates(&self) -> PagePoint {
            PagePoint::default()
        }
    }

    impl InteractionElementOffset for Click {
        fn element_coordinates(&self) -> ElementPoint {
            ElementPoint::default()
        }
    }

    impl ModifiersInteraction for Click {
        fn modifiers(&self) -> Modifiers {
            Modifiers::empty()
        }
    }

    impl PointerInteraction for Click {
        fn trigger_button(&self) -> Option<MouseButton> {
            Some(MouseButton::Primary)
        }
        fn held_buttons(&self) -> MouseButtonSet {
            MouseButtonSet::empty()
        }
    }

    impl HasMouseData for Click {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    /// Only a click is sent, and a click is a mouse event.
    struct Converter;

    macro_rules! not_sent {
        ($($converter:ident -> $data:ty,)*) => {
            $(
                fn $converter(&self, _: &PlatformEventData) -> $data {
                    unreachable!("these tests send a click only")
                }
            )*
        };
    }

    impl HtmlEventConverter for Converter {
        fn convert_mouse_data(&self, _: &PlatformEventData) -> MouseData {
            MouseData::new(Click)
        }

        not_sent! {
            convert_animation_data -> dioxus::html::AnimationData,
            convert_cancel_data -> dioxus::html::CancelData,
            convert_clipboard_data -> dioxus::html::ClipboardData,
            convert_composition_data -> dioxus::html::CompositionData,
            convert_drag_data -> dioxus::html::DragData,
            convert_focus_data -> dioxus::html::FocusData,
            convert_form_data -> dioxus::html::FormData,
            convert_image_data -> dioxus::html::ImageData,
            convert_keyboard_data -> dioxus::html::KeyboardData,
            convert_media_data -> dioxus::html::MediaData,
            convert_mounted_data -> dioxus::html::MountedData,
            convert_pointer_data -> dioxus::html::PointerData,
            convert_resize_data -> dioxus::html::ResizeData,
            convert_scroll_data -> dioxus::html::ScrollData,
            convert_selection_data -> dioxus::html::SelectionData,
            convert_toggle_data -> dioxus::html::ToggleData,
            convert_touch_data -> dioxus::html::TouchData,
            convert_transition_data -> dioxus::html::TransitionData,
            convert_visible_data -> dioxus::html::VisibleData,
            convert_wheel_data -> dioxus::html::WheelData,
        }
    }

    /// The converter is the process's, and tests run on several threads.
    static SENDING: Mutex<()> = Mutex::new(());

    fn app() -> Element {
        let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
        use_context_provider(|| ToolPresentation::Page { register_reset });
        let tool = Tool::from(TransformerShellProps {
            title: "T".to_owned(),
            description: None,
            trigger_label: "Go",
            source_label: "S".to_owned(),
            source_placeholder: String::new(),
            result_label: "R".to_owned(),
            result_placeholder: String::new(),
            compute: |source| Ok(vec![Field::new("Source", source)]),
        })
        .with_source_button(SourceButton {
            label: "Give",
            source: given,
        });
        rsx! {
            TransformerShell {
                tool,
                source: text_source as Source,
                storage: None,
            }
        }
    }

    #[test]
    fn a_press_gives_the_source_and_shows_its_rows() {
        let mut dom = VirtualDom::new(app);
        let listeners: Vec<_> = dom
            .rebuild_to_vec()
            .edits
            .into_iter()
            .filter_map(|edit| match edit {
                Mutation::NewEventListener { name, id } if name == "click" => Some(id),
                _ => None,
            })
            .collect();
        assert!(!listeners.is_empty(), "the shell draws no button");
        // The shell's buttons are the Tool's own, the trigger's and the
        // frame's. The one the Tool gave is the one that calls `given`; the
        // others only clear or run what is there.
        let _sending = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
        set_event_converter(Box::new(Converter));
        let mut texts = Vec::new();
        for id in listeners {
            let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
            dom.runtime()
                .handle_event("click", Event::new(data, true), id);
            texts.extend(settle(&mut dom).into_iter().filter_map(|edit| match edit {
                Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                    Some(value)
                }
                _ => None,
            }));
            if GIVEN.with(Cell::get) > 0 {
                break;
            }
        }
        assert_eq!(
            GIVEN.with(Cell::get),
            1,
            "no button asked the Tool for a source"
        );
        assert!(
            texts.iter().any(|text| text == "from the button"),
            "the rows were not computed from the given source: {texts:?}"
        );
    }
}
