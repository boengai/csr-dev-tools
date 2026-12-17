//! The events a palette listens for. dioxus-html turns each event's platform
//! data into its typed data through a converter the renderer installs; on the
//! host there is none, so this installs one that holds the one event to send.

use std::any::Any;

use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::*;

/// What the next event carries.
#[derive(Clone)]
pub(super) enum Sent {
    /// A key, and whether it repeats because it is held.
    Key(Key, bool),
    /// The field's value after an edit.
    Text(String),
    /// A mouse at the origin, holding nothing.
    Mouse,
}

pub(super) struct Converter(pub(super) Sent);

struct Keyboard(Key, bool);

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
        self.1
    }
    fn is_composing(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Input(String);

impl HasFileData for Input {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}

impl HasFormData for Input {
    fn value(&self) -> String {
        self.0.clone()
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

struct Mouse;

impl InteractionLocation for Mouse {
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
        Some(MouseButton::Primary)
    }
    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::empty()
    }
}

impl HasMouseData for Mouse {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Every other event is one these tests never send.
macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("these tests send keys, edits and a mouse only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_keyboard_data(&self, _: &PlatformEventData) -> KeyboardData {
        match &self.0 {
            Sent::Key(key, repeats) => KeyboardData::new(Keyboard(key.clone(), *repeats)),
            _ => unreachable!("a key listener was sent something else"),
        }
    }

    fn convert_form_data(&self, _: &PlatformEventData) -> FormData {
        match &self.0 {
            Sent::Text(text) => FormData::new(Input(text.clone())),
            _ => unreachable!("an input listener was sent something else"),
        }
    }

    fn convert_mouse_data(&self, _: &PlatformEventData) -> MouseData {
        MouseData::new(Mouse)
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
