//! `CodecShell`, `main`'s `src/components/common/codec/` (the spec,
//! `docs/ux/codec.md`): input converted in one of several directions, output
//! as you type. Built so far: the `code` source, the `text` output, a Tool
//! that saves its mode and each mode's source, or only its mode, and the
//! controls row with a select, a checkbox or a password, and a conversion that
//! warns, its notices beside the output. Each other kind lands in its own
//! `ui(codec)` PR (ADR-0038 §3).
//!
//! The shell is the one thing every Codec Tool shares, and a Tool is its
//! [`CodecMode`]s: each has its own labels, its own saved source and its own
//! conversion, so no Tool matches on a mode. A Tool with a control has
//! [`ChosenMode`]s, whose conversion is also handed the control's value, and a
//! Tool whose conversion warns has [`NotedMode`]s, whose conversion also
//! returns its [`Noted`] notices.

mod controls;
mod mode;
mod run;
mod runs;
mod saved;

use std::rc::Rc;

use dioxus::prelude::*;

pub use self::controls::{
    CHECKED, CodecCheckbox, CodecCheckboxProps, CodecPassword, CodecPasswordProps, CodecSelect,
    CodecSelectProps, SelectChoice, UNCHECKED,
};
use self::controls::{Controls, Row};
pub use self::mode::{
    AsyncMode, ChosenMode, CodecMode, CodecProps, Convert, ConvertAsync, ConvertNoted, ConvertWith,
    Convertible, Mode, Noted, NotedMode, Run, Waiting,
};
use self::run::use_codec_with;
use self::saved::{Open, open_local};
use crate::components::code_field::CodeField;
use crate::components::split_panel::SplitPanel;
use crate::components::toggle_button::ToggleButton;
use crate::entry::{Codec as CodecLayout, ToolView};
use crate::frame::tool_frame::ToolFrame;
use crate::shells::text_output::text_block;

/// What the shell draws: a Tool's props, where it saves, and its controls row.
#[derive(Props, Clone, Copy)]
struct ShellProps<F: Convertible + Row> {
    tool: CodecProps<F>,
    open: Open,
    controls: Option<Controls>,
}

impl<F: Convertible + Row> PartialEq for ShellProps<F> {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool
            && std::ptr::fn_addr_eq(self.open, other.open)
            && self.controls == other.controls
    }
}

impl ToolView<CodecLayout> {
    /// A Codec Tool's view. It saves the open mode under
    /// [`CodecProps::mode_key`], and each mode's source under the mode's
    /// `source_key`, at once as it changes. Opening it reads them, and writes
    /// nothing. A page whose URL has `?mode=<mode>`, a mode of the Tool, opens
    /// it in that mode over the saved one, as `main` does, for that opening
    /// alone.
    pub fn codec(tool: CodecProps) -> Self {
        Self::new(rsx! {
            CodecShell::<Convert> { tool, open: open_local as Open, controls: None }
        })
    }

    /// [`codec`](Self::codec) for a Tool whose conversion warns, `main`'s
    /// `notices`: what the conversion says of the source shows in the status
    /// slot beside the output, as a status for assistive technology, and never
    /// beside an error. It is shown at the same time as the output, and goes
    /// with it.
    pub fn codec_noted(tool: CodecProps<ConvertNoted>) -> Self {
        Self::new(rsx! {
            CodecShell::<ConvertNoted> { tool, open: open_local as Open, controls: None }
        })
    }

    /// [`codec`](Self::codec) for a Tool with a select, `main`'s
    /// `sourceToolbarSlot` with a `SelectInput`: it shows between the mode
    /// buttons and the status slot, the value chosen goes to the open mode's
    /// conversion, and a choice runs the Tool at once. The choice is not saved.
    pub fn codec_select(tool: CodecSelectProps) -> Self {
        let controls = Controls(tool.select);
        Self::new(rsx! {
            CodecShell::<ConvertWith> { tool: tool.tool(), open: open_local as Open, controls }
        })
    }

    /// [`codec_select`](Self::codec_select) for a Tool with a checkbox, `main`'s
    /// `sourceToolbarSlot` with a `CheckboxInput`: the conversion is handed
    /// [`CHECKED`] or [`UNCHECKED`], and a change runs the Tool at once. The
    /// state is not saved.
    pub fn codec_checkbox(tool: CodecCheckboxProps) -> Self {
        let controls = Controls(tool.checkbox);
        Self::new(rsx! {
            CodecShell::<ConvertWith> { tool: tool.tool(), open: open_local as Open, controls }
        })
    }

    /// [`codec_select`](Self::codec_select) for a Tool with a password, `main`'s
    /// `sourceToolbarSlot` with a password `FieldForm`: the value typed reaches
    /// the open mode's conversion as text, and the conversion waits for the
    /// browser, as AES's does for `crypto.subtle`. A change runs the Tool once
    /// the user pauses, the password is dropped when the Tool resets, and it
    /// is never saved.
    pub fn codec_password(tool: CodecPasswordProps) -> Self {
        let controls = Controls(tool.password);
        Self::new(rsx! {
            CodecShell::<ConvertAsync> { tool: tool.tool(), open: open_local as Open, controls }
        })
    }
}

#[expect(non_snake_case, reason = "a component, named as one")]
fn CodecShell<F: Convertible + Row>(props: ShellProps<F>) -> Element {
    let ShellProps {
        tool,
        open,
        controls,
    } = props;
    let mut codec = use_codec_with(
        tool,
        open,
        controls.map_or("", |row| row.initial()),
        controls.map_or_default(|row| row.behaviour()),
    );
    let on_input = use_callback(move |source: String| codec.input(source));
    let on_switch = use_callback(move |place: usize| codec.switch(place));
    let on_fault = use_callback(move |message: String| codec.fail(message));
    let active = tool.modes[codec.mode()];
    let (text, error) = match codec.output() {
        Ok(text) => (text, None),
        // A stale result beside an error would read as valid output.
        Err(error) => (Rc::from(""), Some(error)),
    };
    rsx! {
        ToolFrame {
            title: active.label.to_owned(),
            description: tool.description.map(str::to_owned),
            triggers: vec![active.label],
            // Clears the source and keeps the mode.
            on_reset: move |()| codec.reset(),
            div { class: "flex w-full grow flex-col gap-4",
                if tool.modes.len() > 1 {
                    ModeButtons {
                        modes: tool.modes,
                        active: codec.mode(),
                        on_switch,
                    }
                }
                {F::row(&codec, controls, active.key)}
                {F::status(&codec, error)}
                SplitPanel {
                    input: rsx! {
                        // One editor for each mode: its undo history, which
                        // would bring back another mode's text, and its
                        // placeholder are the mode's own. A key counts among
                        // siblings only, so the field is a list of one.
                        for key in [active.key] {
                            CodeField {
                                key: "{key}",
                                label: active.source_label.to_owned(),
                                name: "dialog-source",
                                placeholder: active.source_placeholder.to_owned(),
                                value: codec.source(),
                                on_input,
                                on_fault,
                            }
                        }
                    },
                    output: text_block(active.result_label, "result", active.result_placeholder, &text),
                }
            }
        }
    }
}

/// The row of a button for each mode, the open one pressed.
#[component]
fn ModeButtons<F: Convertible>(
    modes: &'static [Mode<F>],
    active: usize,
    on_switch: Callback<usize>,
) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            span { class: "text-body-xs text-gray-400", "Mode" }
            for (place, mode) in modes.iter().enumerate() {
                ToggleButton {
                    key: "{mode.key}",
                    aria_label: format!("{} mode", mode.label),
                    pressed: place == active,
                    on_click: move |()| on_switch.call(place),
                    "{mode.label}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
