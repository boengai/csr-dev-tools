//! Clicks for the test DOM. dioxus-html turns each event's platform data into
//! its typed data through a converter the renderer installs; on the host there
//! is none, so this installs one that knows clicks only.

use std::any::Any;
use std::rc::Rc;

use dioxus::core::{ElementId, Event, VirtualDom};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::point_interaction::{
    InteractionElementOffset, InteractionLocation, ModifiersInteraction, PointerInteraction,
};
use dioxus::html::*;

use super::Dom;

/// Clicks `node`, as the browser's interpreter hands a click to the
/// `VirtualDom`. The caller renders after it.
pub(crate) fn click(vdom: &VirtualDom, dom: &Dom, node: usize) {
    set_event_converter(Box::new(OnlyClicks));
    let id = dom.id(node).expect("the clicked node has an ElementId");
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
    vdom.runtime()
        .handle_event("click", Event::new(data, true), ElementId(id));
}

/// A click at the origin, with no button or modifier held.
struct Click;

impl InteractionLocation for Click {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::zero()
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::zero()
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::zero()
    }
}

impl InteractionElementOffset for Click {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::zero()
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

struct OnlyClicks;

/// Every event but a click is one the test DOM never sends.
macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("the test DOM sends clicks only")
            }
        )*
    };
}

impl HtmlEventConverter for OnlyClicks {
    fn convert_mouse_data(&self, _: &PlatformEventData) -> MouseData {
        MouseData::new(Click)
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
