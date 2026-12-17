use dioxus::prelude::*;

/// What a [`CloseDot`] closes. Each is named and drawn as on `main`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Closes {
    /// Named "Close dialog", with an X that shows on hover and on keyboard
    /// focus.
    #[default]
    Dialog,
    /// Named "Close", with no X, and dimmed on hover.
    Card,
}

/// The red dot that closes what it sits in. The `before` box makes the target
/// larger than the dot.
#[component]
pub(crate) fn CloseDot(#[props(default)] closes: Closes, on_click: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "group relative size-3 shrink-0 rounded-full bg-error transition-transform duration-150 ease-out outline-none before:absolute before:inset-[-12px] before:content-[''] hover:scale-115 focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-gray-900 active:scale-90",
            class: if closes == Closes::Card { "hover:opacity-80" },
            r#type: "button",
            // As on `main`, where `motion` adds it. Without it WebKit leaves the
            // dot out of the Tab order.
            tabindex: "0",
            title: if closes == Closes::Dialog { "Close" },
            "aria-label": if closes == Closes::Dialog { "Close dialog" },
            onclick: move |_| on_click.call(()),
            match closes {
                Closes::Dialog => rsx! {
                    Cross {}
                },
                Closes::Card => rsx! {
                    span { class: "sr-only", "Close" }
                },
            }
        }
    }
}

#[component]
fn Cross() -> Element {
    rsx! {
        span {
            class: "absolute inset-0 flex items-center justify-center text-white opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-visible:opacity-100",
            "aria-hidden": "true",
            svg {
                fill: "none",
                height: "10",
                stroke: "currentColor",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                stroke_width: "2",
                view_box: "0 0 24 24",
                width: "10",
                xmlns: "http://www.w3.org/2000/svg",
                path { d: "M18 6 6 18" }
                path { d: "m6 6 12 12" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::core::{AttributeValue, Mutation};

    use super::*;

    /// The attribute values set on what `app` renders, by name.
    fn set(app: fn() -> Element, name: &str) -> Vec<AttributeValue> {
        VirtualDom::new(app)
            .rebuild_to_vec()
            .edits
            .into_iter()
            .filter_map(|edit| match edit {
                Mutation::SetAttribute {
                    name: set, value, ..
                } if set == name => Some(value),
                _ => None,
            })
            .collect()
    }

    fn text(value: &str) -> AttributeValue {
        AttributeValue::Text(value.to_owned())
    }

    #[test]
    fn a_dialogs_dot_is_named_close_dialog_and_titled_close() {
        fn app() -> Element {
            rsx! {
                CloseDot { on_click: move |()| {} }
            }
        }
        assert_eq!(set(app, "aria-label"), [text("Close dialog")]);
        assert_eq!(set(app, "title"), [text("Close")]);
    }

    /// Its name, "Close", is the text inside it, as on `main`.
    #[test]
    fn a_cards_dot_has_no_label_or_title() {
        fn app() -> Element {
            rsx! {
                CloseDot { closes: Closes::Card, on_click: move |()| {} }
            }
        }
        for name in ["aria-label", "title"] {
            assert!(
                set(app, name)
                    .iter()
                    .all(|value| matches!(value, AttributeValue::None)),
                "{name}"
            );
        }
    }
}
