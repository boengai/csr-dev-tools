//! The one modal frame (ADR-0034 §3) that every modal is built on. It mounts
//! a `<dialog>`, shows it, delays its close until the exit has played, and
//! then unmounts it. [`lifecycle`] decides; [`screen`] does.

mod backdrop;
mod lifecycle;
mod screen;
#[cfg(test)]
pub(crate) mod stand_in;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use self::backdrop::BackdropPress;
use self::lifecycle::{Effect, Event, Lifecycle, Phase};
use self::screen::Screen;
use crate::primitives::dialog::DialogSize;
use crate::primitives::toast::{self, Host, ModalId, ToastOutlet};

/// What a modal looks like, and where focus goes as it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// A dialog in the middle of the screen. Focus goes to the dialog itself.
    Dialog(DialogSize),
    /// A dialog with a search field: focus goes to the field in it that has
    /// `autofocus`, as `showModal()` sends it.
    Search(DialogSize),
    /// The command palette, a fifth of the way down. Focus goes to the field
    /// in it that has `autofocus`, as `showModal()` sends it.
    Palette,
    /// A drawer from the left edge: the whole width of a phone. Focus goes to
    /// its first control, as `showModal()` sends it.
    Sheet,
}

impl Shape {
    /// Where it sits, how it is filled, and the exit and the entry it mirrors
    /// (ADR-0034 §6).
    fn class(self) -> &'static str {
        match self {
            Self::Dialog(_) | Self::Search(_) => {
                "top-1/2 left-1/2 -translate-1/2 bg-gray-900 shadow-[0_0_40px_12px] shadow-primary/30 transition-[opacity,scale,translate] duration-200 starting:open:-translate-y-[calc(50%+0.5rem)] starting:open:scale-95 starting:open:opacity-0 data-exiting:-translate-y-[calc(50%+0.5rem)] data-exiting:scale-95 data-exiting:opacity-0"
            }
            Self::Palette => {
                "top-[20%] left-1/2 -translate-x-1/2 bg-gray-950 shadow-xl transition-[opacity,scale,translate] duration-200 starting:open:-translate-y-2 starting:open:scale-95 starting:open:opacity-0 data-exiting:-translate-y-2 data-exiting:scale-95 data-exiting:opacity-0"
            }
            Self::Sheet => {
                "top-0 left-0 bg-gray-950 transition-[translate] duration-300 starting:open:-translate-x-full data-exiting:-translate-x-full"
            }
        }
    }

    fn size_class(self) -> &'static str {
        match self {
            Self::Dialog(size) | Self::Search(size) => size.class(),
            // `max-h-none` lifts the browser's `:modal` limit, as in `DialogSize`.
            // The palette is as wide as the screen less a margin on both sides, the
            // larger display-cutout inset of the two, so that it stays centred. With
            // no cutout the margin is 0.
            // It starts a fifth of the way down, so on a short landscape screen its
            // list reaches the bottom edge, where the home indicator is. With a bottom
            // inset it ends above it: `sign()` is 0 with no inset, which leaves the
            // 100000px that `max-h-none` stands for (the screens a browser lacks
            // `sign()` on keep `max-h-none`).
            // The palette is as wide as the screen less a margin on both sides, the
            // larger display-cutout inset of the two, so that it stays centred. With
            // no cutout the margin is 0.
            // It starts a fifth of the way down, so on a short landscape screen its
            // list reaches the bottom edge, where the home indicator is. With a bottom
            // inset it ends above it: `sign()` is 0 with no inset, which leaves the
            // 100000px that `max-h-none` stands for. A browser that lacks `sign()`
            // keeps `max-h-none`.
            Self::Palette => {
                "max-h-none supports-[height:calc(sign(1px)*1px)]:max-h-[calc(100000px-sign(env(safe-area-inset-bottom))*(100000px-80dvh+0.5rem+env(safe-area-inset-bottom)))] w-[calc(100%-2*max(env(safe-area-inset-left),env(safe-area-inset-right)))] max-w-lg rounded-card"
            }
            // The drawer's panel reaches the left edge of the screen, so it is that
            // much wider than 260px, and its content starts after the inset (the
            // navigation's padding, in `sheet.rs`).
            Self::Sheet => {
                "h-dvh max-h-none w-full max-w-none tablet:w-[calc(260px+env(safe-area-inset-left))]"
            }
        }
    }

    /// The edges of the panel inside.
    fn panel_class(self) -> &'static str {
        match self {
            Self::Dialog(_) | Self::Search(_) | Self::Palette => "border",
            Self::Sheet => "border-r",
        }
    }

    /// Whether focus goes to the modal itself as it opens, and not where
    /// `showModal()` puts it.
    fn focuses_itself(self) -> bool {
        matches!(self, Self::Dialog(_))
    }
}

/// Asks the modal it is rendered in to close, as the user.
#[derive(Clone, Copy)]
struct ModalClose(Callback<()>);

/// For a control inside a modal frame that closes it, such as the close dot.
pub(crate) fn use_modal_close() -> Callback<()> {
    use_context::<ModalClose>().0
}

#[derive(Clone, Copy)]
struct Frame {
    /// This frame as a toast host.
    toast_host: ModalId,
    lifecycle: Signal<Lifecycle>,
    screen: CopyValue<Rc<RefCell<Screen>>>,
    send: Callback<Event>,
}

fn use_frame(
    shape: Shape,
    on_close_request: EventHandler<()>,
    on_after_close: EventHandler<()>,
) -> Frame {
    let mut lifecycle = use_signal(Lifecycle::default);
    let toast_host = use_hook(ModalId::new);
    // Unmounted while open, the frame reaches no `Finish`.
    use_drop(move || toast::modal_gone(toast_host));
    let screen = use_hook(|| CopyValue::new(Rc::new(RefCell::new(Screen::default()))));
    // The listeners `Screen` sets call back into `send`, which runs `Screen`.
    let myself = use_hook(|| Rc::new(Cell::new(None::<Callback<Event>>)));
    let send = use_callback({
        let myself = myself.clone();
        move |event: Event| {
            let mut queue = VecDeque::from([event]);
            while let Some(event) = queue.pop_front() {
                // `peek`: an effect that sends must not come to subscribe here.
                let mut next = *lifecycle.peek();
                let effects = next.step(event);
                // Only a change: the frame's effect runs again on each one.
                if next != *lifecycle.peek() {
                    lifecycle.set(next);
                }
                for effect in effects {
                    let screen = screen.read().clone();
                    match effect {
                        Effect::AskToClose => on_close_request.call(()),
                        Effect::ReportAfterClose => on_after_close.call(()),
                        Effect::Show => {
                            if let Some(send) = myself.get() {
                                let shown = screen.borrow_mut().show(send, shape.focuses_itself());
                                match shown {
                                    Ok(()) => toast::modal_shown(toast_host),
                                    Err(error) => {
                                        warn!("the modal cannot be shown: {error}");
                                        queue.push_back(Event::ShowFailed);
                                    }
                                }
                            }
                        }
                        Effect::StartExit => {
                            if let Some(send) = myself.get() {
                                queue.extend(screen.borrow_mut().start_exit(send));
                            }
                        }
                        Effect::CancelExit => screen.borrow_mut().cancel_exit(),
                        Effect::Finish => {
                            screen.borrow_mut().take_down();
                            // After `close`: until then the page is inert.
                            toast::modal_gone(toast_host);
                        }
                    }
                }
            }
        }
    });
    myself.set(Some(send));
    #[cfg(test)]
    if let Some(browser) = try_consume_context::<stand_in::StandInBrowser>() {
        screen.read().borrow_mut().stand_in();
        browser.render_frame(send);
    }
    Frame {
        toast_host,
        lifecycle,
        screen,
        send,
    }
}

#[component]
pub(crate) fn ModalFrame(
    open: bool,
    shape: Shape,
    labelled_by: String,
    #[props(default)] described_by: Option<String>,
    /// The user asked to close: the owner sets `open` to `false`.
    on_close_request: EventHandler<()>,
    /// A close the user asked for has finished.
    on_after_close: EventHandler<()>,
    children: Element,
) -> Element {
    let frame = use_frame(shape, on_close_request, on_after_close);
    use_effect(use_reactive!(|open| {
        // Read, so that this runs again after each change of the frame: by
        // then the owner has answered a request to close, by `open` or by the
        // lack of a change (`Event::Wanted`).
        drop(frame.lifecycle.read());
        frame.send.call(Event::Wanted(open));
    }));
    let ask = use_callback(move |()| frame.send.call(Event::UserAsked));
    use_context_provider(|| ModalClose(ask));
    let mut backdrop_press = use_signal(BackdropPress::default);

    let phase = frame.lifecycle.read().phase();
    let (shape_class, size_class) = (shape.class(), shape.size_class());
    let panel_class = shape.panel_class();
    if phase == Phase::Closed {
        return rsx! {};
    }
    rsx! {
        dialog {
            // Tailwind's preflight drops the browser's `margin: auto`, so the
            // frame places itself (ADR-0034 §3). `open:flex`, never `flex`:
            // a closed <dialog> must stay hidden. `overflow-visible`, over the
            // browser's `auto`, so the toasts are not clipped to the dialog:
            // the panel inside clips the content.
            class: "fixed right-auto bottom-auto m-0 flex-col overflow-visible text-[14px] leading-[1.6] tracking-normal outline-none ease-out open:flex",
            class: "backdrop:bg-black/50 backdrop:backdrop-blur-sm backdrop:transition-opacity backdrop:duration-200 backdrop:ease-out starting:open:backdrop:opacity-0 data-exiting:backdrop:opacity-0",
            class: "{shape_class}",
            class: "{size_class}",
            role: "dialog",
            tabindex: "-1",
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            "data-exiting": (phase == Phase::Exiting).then_some("true"),
            onmounted: move |event| {
                frame.screen.read().borrow_mut().mounted(&event);
                frame.send.call(Event::Mounted);
            },
            onpointerdown: move |_| backdrop_press.write().down_on_backdrop(),
            onclick: move |_| {
                if backdrop_press.write().click() {
                    ask.call(());
                }
            },
            div {
                class: "flex w-full grow flex-col overflow-hidden rounded-[inherit] border-gray-800",
                class: "{panel_class}",
                onpointerdown: move |event| {
                    event.stop_propagation();
                    backdrop_press.write().down_in_panel();
                },
                onclick: move |event| event.stop_propagation(),
                {children}
                // In the panel, so a press on a toast is not one on the backdrop,
                // and after the content, so the toasts are read last.
                ToastOutlet { host: Host::Modal(frame.toast_host) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_dialog_takes_focus_from_its_autofocus_field() {
        assert!(Shape::Dialog(DialogSize::default()).focuses_itself());
        assert!(!Shape::Search(DialogSize::default()).focuses_itself());
        assert!(!Shape::Palette.focuses_itself());
        assert!(!Shape::Sheet.focuses_itself());
    }

    /// The palette and the drawer reach the sides of the screen, and each keeps
    /// clear of a display cutout; with no cutout every inset is 0.
    #[test]
    fn the_palette_and_the_drawer_keep_clear_of_a_display_cutout() {
        let palette = Shape::Palette.size_class();
        assert!(
            palette.split_whitespace().any(|c| c
                == "w-[calc(100%-2*max(env(safe-area-inset-left),env(safe-area-inset-right)))]"),
            "{palette}"
        );
        assert!(
            palette.split_whitespace().any(|c| c.starts_with(
                "supports-[height:calc(sign(1px)*1px)]:max-h-[calc(100000px-sign(env(safe-area-inset-bottom))*"
            )),
            "{palette}"
        );
        let sheet = Shape::Sheet.size_class();
        assert!(
            sheet
                .split_whitespace()
                .any(|c| c == "tablet:w-[calc(260px+env(safe-area-inset-left))]"),
            "{sheet}"
        );
    }
}
