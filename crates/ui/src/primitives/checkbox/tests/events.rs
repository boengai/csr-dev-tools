//! Events for the checkbox's tests. dioxus-html turns each event's platform
//! data into its typed data through a converter the renderer installs; on the
//! host there is none, so this installs one that knows the one event the
//! checkbox listens to: a change, which carries the state the input now has.

use std::any::Any;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use dioxus::core::{ElementId, Event, Mutation, VirtualDom};
use dioxus::html::*;

/// The elements of the rendered tree that listen for `name`, in document order.
pub(super) fn listeners(dom: &mut VirtualDom, name: &str) -> Vec<ElementId> {
    dom.rebuild_to_vec()
        .edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name: heard, id } if heard == name => Some(id),
            _ => None,
        })
        .collect()
}

/// The converter is the process's, and tests run on several threads: one that
/// installs its state must send before another installs its own.
static SENDING: Mutex<()> = Mutex::new(());

/// Sends a change to `id`, as the browser does after a click or Space: its
/// form value is `"true"` or `"false"`, the state the input now has.
pub(super) fn send(dom: &VirtualDom, id: ElementId, state: &str) {
    let _sending = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter(state.to_owned())));
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
    dom.runtime()
        .handle_event("change", Event::new(data, true), id);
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

struct Converter(String);

/// Every event but the one is one these tests never send.
macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("these tests send a change only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_form_data(&self, _: &PlatformEventData) -> FormData {
        FormData::new(Input(self.0.clone()))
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
