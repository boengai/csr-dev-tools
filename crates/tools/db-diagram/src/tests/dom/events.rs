//! A click and a typed value, as the converter gives them to a handler.

use std::any::Any;
use std::cell::RefCell;

use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    FileData, FormData, FormValue, HasFileData, HasFormData, HasMouseData, HtmlEventConverter,
    InteractionElementOffset, InteractionLocation, Modifiers, ModifiersInteraction, MouseData,
    PlatformEventData, PointerInteraction, set_event_converter,
};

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

struct Typed(String);

impl HasFileData for Typed {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}

impl HasFormData for Typed {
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

thread_local! {
    /// What the next input event holds.
    static VALUE: RefCell<String> = const { RefCell::new(String::new()) };
}

pub(super) fn type_next(value: &str) {
    VALUE.set(value.to_owned());
}

struct Converter;

macro_rules! not_sent {
    ($($converter:ident -> $data:ident,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> dioxus::html::$data {
                unreachable!("these tests send a click or an input only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_mouse_data(&self, _: &PlatformEventData) -> MouseData {
        MouseData::new(Click)
    }

    fn convert_form_data(&self, _: &PlatformEventData) -> FormData {
        FormData::new(Typed(VALUE.take()))
    }

    not_sent! {
        convert_animation_data -> AnimationData,
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
        convert_focus_data -> FocusData,
        convert_image_data -> ImageData,
        convert_keyboard_data -> KeyboardData,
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

pub(super) fn install() {
    set_event_converter(Box::new(Converter));
}
