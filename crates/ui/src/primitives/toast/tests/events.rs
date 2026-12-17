//! Pointer events, sent to the listeners of a rendered `VirtualDom`.
//! dioxus-html turns each event's platform data into its typed data through a
//! converter the renderer installs; on the host there is none, so this installs
//! one that knows the pointer events and nothing else.

use std::any::Any;
use std::rc::Rc;
use std::sync::PoisonError;

use dioxus::core::{ElementId, Event, Mutation};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    HasPointerData, HtmlEventConverter, InteractionElementOffset, InteractionLocation, Modifiers,
    ModifiersInteraction, PlatformEventData, PointerData, PointerInteraction, set_event_converter,
};

use crate::test_support::EVENT_CONVERTER;

/// What a pointer event says: a mouse at the origin, holding nothing, unless
/// a test says otherwise.
#[derive(Clone, Copy)]
pub(super) struct Sent {
    pub(super) at: (f64, f64),
    pub(super) touch: bool,
    /// The button that went down or up, if any.
    pub(super) button: Option<MouseButton>,
    /// Whether the pointer's main button, or a contact, is down.
    pub(super) held: bool,
    pub(super) pointer: i32,
    pub(super) primary: bool,
}

impl Default for Sent {
    fn default() -> Self {
        Self {
            at: (0.0, 0.0),
            touch: false,
            button: None,
            held: false,
            pointer: 1,
            primary: true,
        }
    }
}

struct Mouse(Sent);

impl InteractionLocation for Mouse {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::new(self.0.at.0, self.0.at.1)
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::default()
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::default()
    }
}

impl InteractionElementOffset for Mouse {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::default()
    }
}

impl ModifiersInteraction for Mouse {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for Mouse {
    fn trigger_button(&self) -> Option<MouseButton> {
        self.0.button
    }
    fn held_buttons(&self) -> MouseButtonSet {
        if self.0.held {
            MouseButtonSet::only(MouseButton::Primary)
        } else {
            MouseButtonSet::empty()
        }
    }
}

impl HasPointerData for Mouse {
    fn pointer_id(&self) -> i32 {
        self.0.pointer
    }
    fn width(&self) -> f64 {
        1.0
    }
    fn height(&self) -> f64 {
        1.0
    }
    fn pressure(&self) -> f32 {
        0.0
    }
    fn tangential_pressure(&self) -> f32 {
        0.0
    }
    fn tilt_x(&self) -> i32 {
        0
    }
    fn tilt_y(&self) -> i32 {
        0
    }
    fn twist(&self) -> i32 {
        0
    }
    fn pointer_type(&self) -> String {
        if self.0.touch { "touch" } else { "mouse" }.to_owned()
    }
    fn is_primary(&self) -> bool {
        self.0.primary
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Converter(Sent);

/// Every event but the pointer's is one these tests never send.
macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("these tests send pointer events only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_pointer_data(&self, _: &PlatformEventData) -> PointerData {
        PointerData::new(Mouse(self.0))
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
        convert_mouse_data -> dioxus::html::MouseData,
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

/// The element that listens for `name` in `edits`, if one is set there.
pub(super) fn listener(edits: &[Mutation], name: &str) -> Option<ElementId> {
    edits.iter().find_map(|edit| match edit {
        Mutation::NewEventListener { name: heard, id } if *heard == name => Some(*id),
        _ => None,
    })
}

/// Sends the pointer event `name` to `id`, with the pointer converter
/// installed and held, so no other test's converter is in its place.
pub(super) fn send(dom: &dioxus::prelude::VirtualDom, name: &str, id: ElementId) {
    send_with(dom, name, id, Sent::default());
}

/// [`send`], with the pointer saying what `sent` does.
pub(super) fn send_with(dom: &dioxus::prelude::VirtualDom, name: &str, id: ElementId, sent: Sent) {
    let _sending = EVENT_CONVERTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter(sent)));
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
    dom.runtime().handle_event(name, Event::new(data, true), id);
}
