//! Pressing the button the shell draws, through the shell: the click reaches
//! the Tool's source, and its text is the source the rows are computed from.

use std::any::Any;
use std::cell::Cell;
use std::sync::PoisonError;

use dioxus::core::{Event, Mutation};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    HasMouseData, HtmlEventConverter, InteractionElementOffset, InteractionLocation, Modifiers,
    ModifiersInteraction, MouseData, PlatformEventData, PointerInteraction, set_event_converter,
};

use super::*;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::EVENT_CONVERTER;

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
        TransformerShell { tool, source: text_source as Source, storage: None }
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
    let _sending = EVENT_CONVERTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter));
    let mut texts = Vec::new();
    for id in listeners {
        let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
        dom.runtime()
            .handle_event("click", Event::new(data, true), id);
        texts.extend(settle(&mut dom).into_iter().filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => Some(value),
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
