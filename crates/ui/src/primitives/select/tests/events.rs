//! The wheel in the open list, sent to a rendered tree that has the select's
//! layer inside an ancestor that listens for it.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::PoisonError;

use dioxus::core::{ElementId, Event, Mutation, NoOpMutations};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint, WheelDelta};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::*;
use dioxus::prelude::*;

use super::super::list::Layer;
use super::super::state::use_state;
use super::options;
use crate::test_support::EVENT_CONVERTER;

/// A wheel turned one pixel at the origin, with nothing held.
struct Wheel;

impl InteractionLocation for Wheel {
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

impl InteractionElementOffset for Wheel {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::default()
    }
}

impl ModifiersInteraction for Wheel {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for Wheel {
    fn trigger_button(&self) -> Option<MouseButton> {
        None
    }
    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::empty()
    }
}

impl HasMouseData for Wheel {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl HasWheelData for Wheel {
    fn delta(&self) -> WheelDelta {
        WheelDelta::pixels(0.0, 1.0, 0.0)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Converter;

macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("this test sends the wheel only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_wheel_data(&self, _: &PlatformEventData) -> WheelData {
        WheelData::new(Wheel)
    }

    not_sent! {
        convert_animation_data -> AnimationData,
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
        convert_focus_data -> FocusData,
        convert_form_data -> FormData,
        convert_image_data -> ImageData,
        convert_keyboard_data -> KeyboardData,
        convert_media_data -> MediaData,
        convert_mounted_data -> MountedData,
        convert_mouse_data -> MouseData,
        convert_pointer_data -> PointerData,
        convert_resize_data -> ResizeData,
        convert_scroll_data -> ScrollData,
        convert_selection_data -> SelectionData,
        convert_toggle_data -> ToggleData,
        convert_touch_data -> TouchData,
        convert_transition_data -> TransitionData,
        convert_visible_data -> VisibleData,
    }
}

thread_local! {
    /// How many wheels the ancestor has seen.
    static HEARD: Cell<u32> = const { Cell::new(0) };
}

/// The open list's layer inside an ancestor that counts the wheels it sees.
fn app() -> Element {
    let value = use_signal(|| None::<String>);
    let options = use_signal(options);
    let state = use_state(options.into(), value.into(), EventHandler::new(|_| {}));
    use_context_provider(|| state);
    rsx! {
        div { onwheel: move |_| HEARD.set(HEARD.get() + 1),
            Layer { list_id: "list" }
        }
    }
}

#[test]
fn a_wheel_in_the_open_list_does_not_reach_the_selects_ancestors() {
    let mut dom = VirtualDom::new(app);
    let listeners: Vec<ElementId> = dom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "wheel" => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(listeners.len(), 2, "the ancestor's and the layer's");

    let sending = EVENT_CONVERTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter));
    for id in listeners {
        let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
        dom.runtime()
            .handle_event("wheel", Event::new(data, true), id);
    }
    drop(sending);
    dom.render_immediate(&mut NoOpMutations);

    // The ancestor's own only: the one sent on the layer stopped there.
    assert_eq!(HEARD.get(), 1);
}
