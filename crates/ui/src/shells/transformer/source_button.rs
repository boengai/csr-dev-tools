//! The source button: one button above the status slot that sets the source
//! and runs the Tool at once, `main`'s `renderControls` with
//! `setFieldsImmediate({ source })` ("Use my UA"; Load sample is the same
//! kind).
//!
//! A Tool's module holds the control only if the Tool has one: the shell
//! reaches [`source_button_control`] through a function pointer, as it does a
//! source and an output.

use dioxus::prelude::*;

use super::tool::Tool;
use crate::components::button::{Button, ButtonSize};

/// A button that gives the source a new text.
#[derive(Clone, Copy)]
pub struct SourceButton {
    /// What the button says, which is also its name.
    pub label: &'static str,
    /// The text the source becomes when the button is pressed, or `None` when
    /// there is none to give, which leaves the source as it is.
    pub source: fn() -> Option<String>,
}

impl PartialEq for SourceButton {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && std::ptr::fn_addr_eq(self.source, other.source)
    }
}

/// Draws the control: the button, and what a press does.
pub(super) type DrawSourceButton = fn(&SourceButton, Callback<()>) -> Element;

/// The row above the status slot, holding the button.
pub(super) fn source_button_control(button: &SourceButton, on_press: Callback<()>) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-end gap-4",
            Button {
                size: ButtonSize::Small,
                on_click: move |()| on_press.call(()),
                "{button.label}"
            }
        }
    }
}

/// A [`SourceButton`] and the function that draws it.
#[derive(Clone, Copy)]
pub(super) struct SourceControl {
    pub(super) button: SourceButton,
    pub(super) draw: DrawSourceButton,
}

impl PartialEq for SourceControl {
    fn eq(&self, other: &Self) -> bool {
        self.button == other.button && std::ptr::fn_addr_eq(self.draw, other.draw)
    }
}

impl Tool {
    /// This Tool with a [`SourceButton`] above its status slot.
    pub(super) fn with_source_button(self, button: SourceButton) -> Self {
        Self {
            source_button: Some(SourceControl {
                button,
                draw: source_button_control,
            }),
            ..self
        }
    }
}
