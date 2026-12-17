//! The row above the status slot: the expression, Load sample beside it, and
//! the cheatsheet under them.

use dioxus::prelude::*;

use super::super::controls::Controls;
use super::super::run::Transform;
use super::{Query, SourceButton};
use crate::components::button::{Button, ButtonSize};
use crate::components::disclosure_panel::DisclosurePanel;
use crate::components::text_field::TextField;

/// What runs when the Tool closes. Two Tools never share one.
#[derive(Clone, Copy)]
pub(super) struct OnClose(pub(super) fn());

impl PartialEq for OnClose {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

pub(super) struct QueryRow {
    pub(super) query: Query,
    pub(super) closed: OnClose,
    pub(super) result_label: &'static str,
}

impl Controls for QueryRow {
    fn initial(&self) -> String {
        self.query.initial.to_owned()
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        rsx! {
            Row { query: self.query, transform, closed: self.closed }
        }
    }
}

/// A component, so that it is there for as long as the Tool and can say when
/// the Tool closes.
#[component]
fn Row(query: Query, transform: Transform, closed: OnClose) -> Element {
    use_drop(move || (closed.0)());
    rsx! {
        div { class: "flex flex-wrap items-end gap-4",
            div { class: "w-full font-mono sm:flex-1",
                TextField {
                    label: query.label,
                    name: query.name,
                    placeholder: query.placeholder,
                    value: transform.choice(),
                    on_input: move |expression| {
                        let mut transform = transform;
                        transform.choose_later(expression);
                    },
                }
            }
            Button {
                size: ButtonSize::Small,
                on_click: move |()| load(transform, query.sample),
                "{query.sample.label}"
            }
            div { class: "w-full",
                DisclosurePanel { label: query.cheatsheet_label, {cheatsheet(query.cheatsheet, transform)} }
            }
        }
    }
}

/// The source becomes the sample, which runs the Tool and is saved at once.
pub(super) fn load(mut transform: Transform, sample: SourceButton) {
    if let Some(source) = (sample.source)() {
        transform.replace(source);
    }
}

/// The table of expressions. A press of one puts it in the field, which runs
/// the Tool and is saved at once.
fn cheatsheet(entries: &'static [(&'static str, &'static str)], transform: Transform) -> Element {
    rsx! {
        table { class: "w-full text-body-xs",
            thead {
                tr { class: "border-b border-gray-800",
                    th { class: "px-3 py-2 text-left font-semibold text-gray-300",
                        "Expression"
                    }
                    th { class: "px-3 py-2 text-left font-semibold text-gray-300",
                        "Description"
                    }
                }
            }
            tbody {
                for (expression, description) in entries.iter().copied() {
                    tr {
                        key: "{expression}",
                        class: "border-b border-gray-800/50 last:border-0",
                        td { class: "px-3 py-1.5",
                            button {
                                class: "cursor-pointer font-mono text-primary hover:underline focus-visible:ring-2 focus-visible:ring-primary focus-visible:outline-none",
                                r#type: "button",
                                "aria-label": "Use expression: {expression}",
                                onclick: move |_| {
                                    let mut transform = transform;
                                    transform.choose(expression.to_owned());
                                },
                                "{expression}"
                            }
                        }
                        td { class: "px-3 py-1.5 text-gray-400", "{description}" }
                    }
                }
            }
        }
    }
}
