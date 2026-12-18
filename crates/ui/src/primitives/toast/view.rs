//! The list as it is drawn: the region, its toasts and the live nodes, in
//! whichever host has it, and in the page's [`Toaster`] the timers.

use std::rc::Rc;

use dioxus::events::MountedEvent;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::events::{KeyDown, Listener, on_document_key_down, on_window_blur, on_window_focus};
use platform::focus::focus;
use platform::popup::{self, Shown};
use platform::timers::Timeout;
use platform::{ElementRef, Error};

use super::board::{Host, Kind, Toast, Wait};
use super::swipe::Drag;
use super::{BOARD, now};

/// The toasts while no modal is open, and the timers of every toast, wherever
/// it is drawn. The app renders it once.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::toast::Toaster;
/// fn app() -> Element {
///     rsx! {
///         Toaster {}
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::toast::Toaster;
/// fn app() -> Element {
///     rsx! {
///         Toaster { class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Toaster() -> Element {
    rsx! {
        Timers {}
        WindowFocus {}
        ToastOutlet { host: Host::Page }
    }
}

#[component]
fn Timers() -> Element {
    let waits = BOARD.read().waits();
    rsx! {
        for wait in waits {
            Timer { key: "{wait.key()}", wait }
        }
    }
}

/// One wait's timer: it starts when the wait appears and is dropped, so
/// cancelled, when the wait is gone.
#[component]
fn Timer(wait: Wait) -> Element {
    let elapsed = use_callback(move |()| BOARD.write().elapsed(wait));
    use_hook(move || {
        Rc::new(
            Timeout::start(wait.delay, move || elapsed.call(()))
                .inspect_err(|error| warn!("a toast cannot be timed: {error}"))
                .ok(),
        )
    });
    rsx! {}
}

/// Window blur pauses every toast and window focus resumes it, as on `main`.
#[component]
fn WindowFocus() -> Element {
    let blurred = use_callback(move |()| BOARD.write().window_blurred(now()));
    let focused = use_callback(move |()| BOARD.write().window_focused(now()));
    use_hook(move || {
        Rc::new((
            listening(on_window_blur(move || blurred.call(()))),
            listening(on_window_focus(move || focused.call(()))),
        ))
    });
    rsx! {}
}

/// F8 moves focus to the list, wherever focus is, `<body>` included.
#[component]
fn ListKey(on_press: Callback<()>) -> Element {
    use_hook(move || {
        Rc::new(listening(on_document_key_down(move |key| {
            if moves_to_the_list(key) {
                on_press.call(());
            }
        })))
    });
    rsx! {}
}

/// As on `main`, only the key's code counts: Shift+F8 moves focus too.
pub(super) fn moves_to_the_list(key: &KeyDown) -> bool {
    key.code() == "F8"
}

fn listening(listener: Result<Listener, Error>) -> Option<Listener> {
    listener
        .inspect_err(|error| warn!("a toast cannot listen: {error}"))
        .ok()
}

/// Draws the list and the live nodes while `host` has them.
#[component]
pub(crate) fn ToastOutlet(host: Host) -> Element {
    if BOARD.read().host() != host {
        return rsx! {};
    }
    rsx! {
        Region { host }
        LiveNodes {}
    }
}

#[component]
fn Region(host: Host) -> Element {
    let mut list = use_signal(|| None::<ElementRef>);
    let focus_list = use_callback(move |()| {
        if let Some(list) = list.peek().as_ref()
            && let Err(error) = focus(list)
        {
            warn!("the toast list cannot be focused: {error}");
        }
    });
    let toasts: Vec<Toast> = BOARD.read().newest_first().cloned().collect();
    let in_modal = host != Host::Page;
    // In a modal the list goes to the top layer (#348), which is placed from
    // the viewport whatever the dialog around it does: its fade, scale and
    // shift do not reach the toasts. It is taken to be there until the browser
    // says it is not.
    let mut top_layer = use_signal(|| true);
    let place = match (in_modal, top_layer()) {
        (false, _) | (true, true) => "top-0 w-full",
        // A browser with no `popover` (ADR-0034 §7) leaves the list in the
        // dialog, whose transform is the containing block of this `fixed`
        // list: the viewport's top is half the height it leaves over, upwards.
        (true, false) => "top-[calc((100%-100dvh)/2)] w-dvw",
    };
    rsx! {
        // Not in a modal, as on `main`, whose focus trap takes focus straight
        // back.
        if host == Host::Page {
            ListKey { on_press: focus_list }
        }
        div {
            role: "region",
            "aria-label": "Notifications (F8)",
            tabindex: "-1",
            onfocusin: move |_| BOARD.write().focus_changed(true, now()),
            onfocusout: move |_| BOARD.write().focus_changed(false, now()),
            // As on `main`, where a pointer over the list holds every toast.
            // On the page the list takes no pointer, so only a toast in a modal
            // is ever under one.
            // A pointer moves many times a second: only the first, which pauses,
            // and a leave that resumes, change what is drawn.
            onpointermove: move |_| {
                if !BOARD.peek().is_paused() {
                    BOARD.write().pointer_moved(now());
                }
            },
            onpointerleave: move |_| {
                if BOARD.peek().is_paused() {
                    BOARD.write().pointer_left(now());
                }
            },
            ol {
                // The top layer, in a modal. The browser's own style for a popover (a
                // margin, a border, a background, `overflow: auto` and an inset of 0 on
                // every side) is put back to what the page's list has.
                popover: if in_modal { "manual" },
                class: "right-auto bottom-auto m-0 overflow-visible border-0 bg-transparent",
                class: "pointer-events-none fixed left-1/2 z-999 mt-(--header-height) flex -translate-x-1/2 flex-col items-center gap-2 p-2 outline-none",
                // Clear of a display cutout on the edges the list reaches (#354).
                class: "pt-[calc(var(--safe-area-inset-top)+0.5rem)] pr-[calc(env(safe-area-inset-right)+0.5rem)] pl-[calc(env(safe-area-inset-left)+0.5rem)]",
                class: "{place}",
                tabindex: "-1",
                onmounted: move |event: MountedEvent| {
                    let element = ElementRef::from_mounted(&event).ok();
                    if in_modal && let Some(element) = &element {
                        top_layer.set(into_top_layer(element));
                    }
                    list.set(element);
                },
                for toast in toasts {
                    Item {
                        key: "{toast.id.key()}",
                        toast,
                        in_modal: host != Host::Page,
                        on_escape: move |()| focus_list.call(()),
                    }
                }
            }
        }
    }
}

/// Puts the list in the top layer. Whether it went: a browser with no `popover`
/// leaves it where it is drawn.
fn into_top_layer(list: &ElementRef) -> bool {
    match popup::show(list) {
        Ok(Shown::TopLayer) => true,
        Ok(Shown::InPlace) => false,
        Err(error) => {
            warn!("the toast list cannot go to the top layer: {error}");
            false
        }
    }
}

#[component]
fn Item(toast: Toast, in_modal: bool, on_escape: EventHandler<()>) -> Element {
    let id = toast.id;
    let drag = Drag::new(id);
    rsx! {
        li {
            class: "popover flex w-fit items-center gap-2 rounded-sm p-2 text-body-sm touch-none select-none",
            // As on `main`: `motion`'s 200 ms, with 150 ms for the fade.
            class: "transition-[opacity,translate] duration-[150ms,200ms] ease-[ease-in-out] data-exiting:-translate-y-5 data-exiting:opacity-0",
            class: if !toast.moved { "starting:-translate-y-5 starting:opacity-0" },
            // On the page a click goes to what is under the toast. In a modal that
            // would be the backdrop, and close it. With reduced motion a leaving
            // toast is out of sight at once but stays for its exit, so then it
            // lets the click through.
            class: if in_modal { "pointer-events-auto motion-reduce:data-exiting:pointer-events-none" },
            // Not in a modal, as on `main`, whose focus trap keeps focus out of
            // the toasts. On its way out not focusable at all, not even by a
            // script or a screen reader: Safari says nothing when a focused node
            // is removed, so the region would hold every toast.
            tabindex: if toast.leaving { None } else if in_modal { Some("-1") } else { Some("0") },
            "data-exiting": toast.leaving.then_some("true"),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    // Or the key would also close the modal around the toast.
                    event.prevent_default();
                    event.stop_propagation();
                    on_escape.call(());
                    BOARD.write().dismiss(id);
                }
            },
            // A click leaves focus where it is, as `main`'s focus trap does.
            onmousedown: move |event| event.prevent_default(),
            // A drag to the right dismisses the toast, as on `main` (#394). Only a
            // toast in a modal takes a pointer, so only there can one be dragged.
            onmounted: move |event| drag.mounted(&event),
            onpointerdown: move |event| drag.pressed(&event),
            onpointermove: move |event| drag.moved(&event),
            onpointerup: move |event| drag.released(&event),
            onpointercancel: move |event| drag.cancelled(&event),
            Icon { kind: toast.kind, moved: toast.moved }
            div { class: "capitalize", "{toast.message}" }
        }
    }
}

#[component]
fn Icon(kind: Kind, moved: bool) -> Element {
    let (colour, strokes): (_, &[&str]) = match kind {
        Kind::Success => ("bg-success", &["M20 6 9 17l-5-5"]),
        Kind::Error => ("bg-error", &["M18 6 6 18", "m6 6 12 12"]),
    };
    rsx! {
        div {
            class: "rounded-full p-0.5",
            class: "{colour}",
            class: if !moved { "animate-[toast-icon-turn_600ms_ease-in-out,toast-icon-grow_600ms_ease-in-out]" },
            svg {
                fill: "none",
                height: "12",
                stroke: "currentColor",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                stroke_width: "2",
                view_box: "0 0 24 24",
                width: "12",
                xmlns: "http://www.w3.org/2000/svg",
                for stroke in strokes {
                    path { key: "{stroke}", d: *stroke }
                }
            }
        }
    }
}

#[component]
fn LiveNodes() -> Element {
    let announcements: Vec<_> = BOARD.read().announcements().collect();
    rsx! {
        for announcement in announcements {
            span {
                key: "{announcement.id.key()}",
                class: "sr-only",
                role: "status",
                "aria-live": "assertive",
                "{announcement.text}"
            }
        }
    }
}
