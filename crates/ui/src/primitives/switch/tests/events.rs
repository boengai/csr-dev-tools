//! The two events the switch listens for. dioxus-html turns each event's
//! platform data into its typed data through a converter the renderer
//! installs; on the host there is none, so this installs one.

use std::any::Any;
use std::rc::Rc;
use std::sync::PoisonError;

use dioxus::core::{Event, Mutation, VirtualDom};
use dioxus::html::*;

use crate::test_support::EVENT_CONVERTER;

pub(super) enum Sent {
    /// A change, and the state the input then has.
    Checked(bool),
    Key(Key),
}

/// Renders `dom` and sends `sent` to the element that listens for `name`.
pub(super) fn send(dom: &mut VirtualDom, name: &'static str, sent: Sent) {
    let id = dom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name: heard, id } if heard == name => Some(id),
            _ => None,
        })
        .expect("the input listens for it");
    let _sending = EVENT_CONVERTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter(sent)));
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
    dom.runtime().handle_event(name, Event::new(data, true), id);
}

struct Input(bool);

impl HasFileData for Input {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}

impl HasFormData for Input {
    fn value(&self) -> String {
        self.0.to_string()
    }
    fn valid(&self) -> bool {
        true
    }
    fn values(&self) -> Vec<(String, FormValue)> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Keyboard(Key);

impl ModifiersInteraction for Keyboard {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl HasKeyboardData for Keyboard {
    fn key(&self) -> Key {
        self.0.clone()
    }
    fn code(&self) -> Code {
        Code::Unidentified
    }
    fn location(&self) -> Location {
        Location::Standard
    }
    fn is_auto_repeating(&self) -> bool {
        false
    }
    fn is_composing(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Converter(Sent);

/// Every other event is one these tests never send.
macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("these tests send a change and a key only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_form_data(&self, _: &PlatformEventData) -> FormData {
        match self.0 {
            Sent::Checked(on) => FormData::new(Input(on)),
            Sent::Key(_) => unreachable!("a change listener was sent a key"),
        }
    }

    fn convert_keyboard_data(&self, _: &PlatformEventData) -> KeyboardData {
        match &self.0 {
            Sent::Key(key) => KeyboardData::new(Keyboard(key.clone())),
            Sent::Checked(_) => unreachable!("a key listener was sent a change"),
        }
    }

    not_sent! {
        convert_animation_data -> AnimationData,
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
        convert_focus_data -> FocusData,
        convert_image_data -> ImageData,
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
        convert_wheel_data -> WheelData,
    }
}
