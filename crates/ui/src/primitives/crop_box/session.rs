//! What a crop box remembers while a person drags, and what each event does to
//! it. The component only wires events to these.

use std::rc::Rc;

use dioxus::html::MountedData;
use dioxus::html::input_data::MouseButton;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::pointer;

use super::geometry::{Arrow, Crop, Drag, Grab, Handle, Limits, Size, nudged, resized_by_key};
use super::gesture::{Active, Begin, Gesture, Release};

/// What the owner passed that an event needs.
#[derive(Clone, Copy)]
pub(super) struct Config {
    pub(super) aspect: Option<f64>,
    pub(super) min_width: f64,
    pub(super) min_height: f64,
    pub(super) on_change: EventHandler<Crop>,
    pub(super) on_complete: EventHandler<Crop>,
}

#[derive(Clone, Copy)]
pub(super) struct Session {
    pub(super) mounted: Signal<Option<Rc<MountedData>>>,
    pub(super) frame: Signal<Option<ElementRef>>,
    pub(super) size: Signal<Size>,
    /// The crop as last told to the owner or handed in by it.
    pub(super) latest: Signal<Option<Crop>>,
    gesture: Signal<Gesture>,
}

pub(super) fn use_session() -> Session {
    Session {
        mounted: use_signal(|| None),
        frame: use_signal(|| None),
        size: use_signal(Size::default),
        latest: use_signal(|| None),
        gesture: use_signal(Gesture::default),
    }
}

/// The step an arrow key moves by: 1, 10 with Shift, 100 with Ctrl or Meta.
fn step(event: &KeyboardEvent) -> f64 {
    let modifiers = event.modifiers();
    if modifiers.ctrl() || modifiers.meta() {
        100.0
    } else if modifiers.shift() {
        10.0
    } else {
        1.0
    }
}

fn arrow(event: &KeyboardEvent) -> Option<Arrow> {
    match event.key() {
        Key::ArrowLeft => Some(Arrow::Left),
        Key::ArrowRight => Some(Arrow::Right),
        Key::ArrowUp => Some(Arrow::Up),
        Key::ArrowDown => Some(Arrow::Down),
        _ => None,
    }
}

impl Session {
    /// A new crop is being drawn: none of the handles are drawn meanwhile.
    pub(super) fn drawing(&self) -> bool {
        self.gesture.read().drawing()
    }

    fn limits(&self, config: &Config) -> Limits {
        Limits {
            image: *self.size.peek(),
            aspect: config.aspect,
            min_width: config.min_width,
            min_height: config.min_height,
        }
    }

    fn told(mut self, config: &Config, crop: Crop) {
        self.latest.set(Some(crop));
        config.on_change.call(crop);
    }

    /// The pointer went down to `grab`. The box takes the pointer, and the drag
    /// begins once the image's place is known.
    pub(super) fn press(self, event: &PointerEvent, config: Config, grab: Grab) {
        // Only the main button, a finger or a pen tip grabs: a right click opens
        // the browser's menu, and does not clear the crop. Only a primary
        // pointer: a second finger does not take a drag from the first.
        if event.trigger_button() != Some(MouseButton::Primary) || !event.is_primary() {
            return;
        }
        event.prevent_default();
        let pointer_id = event.pointer_id();
        let mut this = self;
        let press = this.gesture.write().press(pointer_id);
        if let Some(frame) = self.frame.peek().as_ref() {
            // A pointer that is already up cannot be captured: the drag still works
            // while the pointer stays over the image.
            if let Err(error) = pointer::set_pointer_capture(frame, pointer_id) {
                warn!("the crop box could not capture the pointer: {error}");
            }
        }
        let Some(mounted) = self.mounted.peek().clone() else {
            return;
        };
        let point = event.client_coordinates();
        let (px, py) = (point.x, point.y);
        spawn(async move {
            let Ok(rect) = mounted.get_client_rect().await else {
                return;
            };
            let origin = (rect.origin.x, rect.origin.y);
            let pointer = (px - origin.0, py - origin.1);
            let crop = this.latest.peek().unwrap_or_default();
            let drag = Drag::begin(pointer, crop, grab);
            let active = Active {
                pointer: pointer_id,
                drag,
                origin,
            };
            let begun = this.gesture.write().begin(press, active);
            // A newer press has the crop now: this one is stale and changes nothing.
            if begun == Begin::Replaced {
                return;
            }
            if grab == Grab::Draw {
                let started = Crop {
                    x: pointer.0,
                    y: pointer.1,
                    width: 0.0,
                    height: 0.0,
                };
                this.told(&config, started);
            }
            // Released before the image's place was known: the press and the
            // release are the whole gesture, a click.
            if begun == Begin::Released
                && let Some(crop) = *this.latest.peek()
            {
                config.on_complete.call(crop);
            }
        });
    }

    pub(super) fn moved(self, event: &PointerEvent, config: Config) {
        let Some(active) = self.gesture.peek().of(event.pointer_id()) else {
            return;
        };
        event.prevent_default();
        let point = event.client_coordinates();
        let pointer = (point.x - active.origin.0, point.y - active.origin.1);
        let current = self.latest.peek().unwrap_or_default();
        let next = active.drag.crop_at(pointer, current, &self.limits(&config));
        if next != current {
            self.told(&config, next);
        }
    }

    /// The pointer was released or cancelled: the crop is final.
    pub(super) fn release(mut self, event: &PointerEvent, config: Config) {
        let released = self.gesture.write().release(event.pointer_id());
        if released == Release::Ended
            && let Some(crop) = *self.latest.peek()
        {
            config.on_complete.call(crop);
        }
    }

    /// An arrow key on the crop (`ord` is `None`) or on a handle.
    pub(super) fn key(self, event: &KeyboardEvent, config: Config, ord: Option<Handle>) {
        let (Some(key), Some(crop)) = (arrow(event), *self.latest.peek()) else {
            return;
        };
        event.stop_propagation();
        event.prevent_default();
        let step = step(event);
        let next = match ord {
            None => nudged(crop, key, step, *self.size.peek()),
            Some(ord) => resized_by_key(crop, ord, key, step, &self.limits(&config)),
        };
        if next != crop {
            self.told(&config, next);
            config.on_complete.call(next);
        }
    }
}
