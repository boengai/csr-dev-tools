//! Clicks, sent to a rendered `VirtualDom`'s listeners.
//!
//! Under `tests/`, which the copied-code gate leaves out, as `app`'s own copy
//! of the converter is.

use std::any::Any;
use std::rc::Rc;
use std::sync::PoisonError;

use dioxus::core::{ElementId, Event, Mutation};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    HasMouseData, HtmlEventConverter, InteractionElementOffset, InteractionLocation, Modifiers,
    ModifiersInteraction, MouseData, PlatformEventData, PointerInteraction, set_event_converter,
};
use dioxus::prelude::VirtualDom;

use crate::components::code_field::tests::settle;
use crate::test_support::EVENT_CONVERTER;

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

/// The ids of the click listeners the first render sets, in the order
/// the page draws them.
pub(crate) fn click_listeners(dom: &mut VirtualDom) -> Vec<ElementId> {
    dom.rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "click" => Some(id),
            _ => None,
        })
        .collect()
}

/// Runs `send`, which clicks, with the click converter installed and
/// held, so no other test's converter is in its place.
pub(crate) fn with_clicks<R>(send: impl FnOnce() -> R) -> R {
    let _sending = EVENT_CONVERTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter));
    send()
}

/// Clicks the listener `id` and returns what the page then changes. Call
/// it inside [`with_clicks`].
pub(crate) fn click(dom: &mut VirtualDom, id: ElementId) -> Vec<Mutation> {
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
    dom.runtime()
        .handle_event("click", Event::new(data, true), id);
    settle(dom)
}
