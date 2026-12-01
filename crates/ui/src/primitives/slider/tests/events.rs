//! Events for the slider's tests. dioxus-html turns each event's platform
//! data into its typed data through a converter the renderer installs; on the
//! host there is none, so this installs one that knows the two events the
//! slider listens to: an input, which carries its text, and a blur.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use dioxus::core::{ElementId, Event, Mutation, VirtualDom};
use dioxus::html::*;

/// What the owner was called with, in order.
pub(super) type Log = Rc<RefCell<Vec<String>>>;

/// The elements of the slider `dom` first renders that listen for `name`, in
/// document order: the range's input, then the number box's. Rendering it
/// twice would hand out new ids, so a test calls this once per `VirtualDom`.
pub(super) struct Listeners(Vec<(String, ElementId)>);

impl Listeners {
    pub(super) fn of(dom: &mut VirtualDom) -> Self {
        Self(
            dom.rebuild_to_vec()
                .edits
                .into_iter()
                .filter_map(|edit| match edit {
                    Mutation::NewEventListener { name, id } => Some((name.clone(), id)),
                    _ => None,
                })
                .collect(),
        )
    }

    pub(super) fn named(&self, name: &str) -> Vec<ElementId> {
        self.0
            .iter()
            .filter(|(heard, _)| heard == name)
            .map(|(_, id)| *id)
            .collect()
    }
}

/// The converter is the process's, and tests run on several threads: one that
/// installs its text must send before another installs its own.
static SENDING: Mutex<()> = Mutex::new(());

/// Sends `name` to `id`: an input with `text`, or a blur with none. The text
/// is held by the converter, since `PlatformEventData::downcast` is not for
/// `ui` (ADR-0035).
pub(super) fn send(dom: &VirtualDom, name: &str, id: ElementId, text: Option<&str>) {
    let _sending = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
    set_event_converter(Box::new(Converter(text.unwrap_or_default().to_owned())));
    let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(())));
    dom.runtime().handle_event(name, Event::new(data, true), id);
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

struct Blur;

impl HasFocusData for Blur {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct Converter(String);

/// Every event but the two is one these tests never send.
macro_rules! not_sent {
    ($($converter:ident -> $data:ty,)*) => {
        $(
            fn $converter(&self, _: &PlatformEventData) -> $data {
                unreachable!("these tests send an input and a blur only")
            }
        )*
    };
}

impl HtmlEventConverter for Converter {
    fn convert_form_data(&self, _: &PlatformEventData) -> FormData {
        FormData::new(Input(self.0.clone()))
    }

    fn convert_focus_data(&self, _: &PlatformEventData) -> FocusData {
        FocusData::new(Blur)
    }

    not_sent! {
        convert_animation_data -> AnimationData,
        convert_cancel_data -> CancelData,
        convert_clipboard_data -> ClipboardData,
        convert_composition_data -> CompositionData,
        convert_drag_data -> DragData,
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
