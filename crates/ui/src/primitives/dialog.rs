#![doc = include_str!("dialog.md")]

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

use crate::components::close_dot::CloseDot;
use crate::primitives::modal_frame::{ModalFrame, Shape, use_modal_close};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    /// As wide and as high as its content, up to most of the viewport. As on
    /// `main`, its minimum width wins on a screen too narrow for it, such as a
    /// 320 px phone, where it runs 20 px past each edge.
    #[default]
    Fit,
    Small,
    /// The whole viewport on a phone, most of it from a tablet up.
    Screen,
}

impl DialogSize {
    /// `max-w-none` and `max-h-none` lift the browser's `:modal` limits
    /// (ADR-0034 §3).
    ///
    /// A dialog that floats keeps clear of a display cutout by a margin on both
    /// sides, the larger inset of the two so that it stays centred: its width is
    /// at most the screen's less twice that. With no cutout the inset is 0, and
    /// each width is what it was.
    pub(crate) fn class(self) -> &'static str {
        match self {
            Self::Fit => {
                "max-h-[90dvh] w-auto max-w-[min(90dvw,calc(100dvw-2*max(env(safe-area-inset-left),env(safe-area-inset-right))))] min-w-90 rounded-card"
            }
            Self::Small => {
                "max-h-[90dvh] w-90 max-w-[min(90dvw,calc(100dvw-2*max(env(safe-area-inset-left),env(safe-area-inset-right))))] rounded-card"
            }
            Self::Screen => {
                "h-dvh max-h-none w-dvw max-w-none rounded-none tablet:h-[95dvh] tablet:w-[min(95dvw,calc(100dvw-2*max(env(safe-area-inset-left),env(safe-area-inset-right))))] tablet:rounded-card"
            }
        }
    }

    /// More side padding, for the title row and the body. On a phone `Screen` fills
    /// the whole screen, so its content keeps clear of a display cutout by the
    /// larger of the cutout's inset and the padding it has; its background still
    /// reaches the edges. Every other dialog floats clear of the cutout already
    /// (see [`Self::class`]), and with no cutout the inset is 0.
    pub(crate) fn edge_class(self) -> &'static str {
        match self {
            Self::Screen => {
                "max-tablet:pl-[max(1rem,env(safe-area-inset-left))] max-tablet:pr-[max(1rem,env(safe-area-inset-right))]"
            }
            Self::Fit | Self::Small => "",
        }
    }
}

/// A modal dialog with a title and a close dot. The owner holds `open`: it
/// sets it to `false` when `on_close_request` asks.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::dialog::Dialog;
/// fn settings() -> Element {
///     rsx! {
///         Dialog { open: true, title: "Settings", on_close_request: move |()| {} }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::dialog::Dialog;
/// fn settings() -> Element {
///     rsx! {
///         Dialog { open: true, title: "Settings", on_close_request: move |()| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Dialog(
    open: bool,
    title: String,
    #[props(default)] size: DialogSize,
    /// Focus goes to the field in the dialog that has `autofocus`, not to the
    /// dialog itself. For a dialog that opens on a search field.
    #[props(default)]
    autofocus_field: bool,
    on_close_request: EventHandler<()>,
    /// Runs once the exit of a close the user asked for has finished, so a
    /// reset here does not blank the dialog while it fades.
    on_after_close: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    static INSTANCES: AtomicU32 = AtomicU32::new(0);
    let instance = use_hook(|| INSTANCES.fetch_add(1, Ordering::Relaxed));
    let title_id = format!("dialog-{instance}-title");
    let description_id = format!("dialog-{instance}-description");

    rsx! {
        ModalFrame {
            open,
            shape: if autofocus_field { Shape::Search(size) } else { Shape::Dialog(size) },
            labelled_by: title_id.clone(),
            described_by: Some(description_id.clone()),
            on_close_request,
            on_after_close: move |()| {
                if let Some(report) = on_after_close {
                    report.call(());
                }
            },
            Header {
                title,
                title_id,
                description_id,
                size,
            }
            div {
                class: "flex size-full grow flex-col overflow-y-auto p-4 pb-[calc(var(--safe-area-inset-bottom)+1rem)]",
                class: "{size.edge_class()}",
                {children}
            }
        }
    }
}

#[component]
fn Header(title: String, title_id: String, description_id: String, size: DialogSize) -> Element {
    let close = use_modal_close();
    rsx! {
        div {
            class: "flex w-full shrink-0 items-center gap-3 border-b border-gray-800 px-4 py-2 pt-[calc(var(--safe-area-inset-top)+0.5rem)]",
            class: "{size.edge_class()}",
            CloseDot { on_click: move |()| close.call(()) }
            h2 {
                id: title_id,
                class: "grow truncate text-body-sm text-gray-400",
                "{title}"
            }
            p { id: description_id, class: "hidden", "{title}" }
        }
    }
}

#[cfg(test)]
mod tests;
