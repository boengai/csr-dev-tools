//! [`TextareaField`], `main`'s `FieldForm` with a `textarea` input: a field
//! under its label that takes the height of the pane it sits in.

use std::sync::atomic::Ordering;

use dioxus::prelude::*;

use super::text_field::NEXT_ID;

/// A [`TextField`](super::text_field::TextField) of several lines. `main`'s
/// `TextAreaInput` takes the pane's height, from `rows` (four unless it says)
/// up to `90dvh`, and scrolls past it: hence `h-auto` and no `items-center`.
///
/// A field with no label text and no `label_extra` draws no label, as `main`'s
/// `FieldForm` draws none for a falsy `label`: its textarea is then named by its
/// placeholder, as a textarea with no label is.
///
/// A `disabled` field shows a value that is not to be typed over, as `main`'s
/// `FieldForm` does with `disabled`. `label_extra` is drawn in the label after
/// its text, such as a Copy button.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::textarea_field::TextareaField;
/// fn output(uri: String) -> Element {
///     rsx! {
///         TextareaField {
///             label: "Data URI",
///             name: "data-uri-output",
///             placeholder: "",
///             value: uri,
///             on_input: move |_| {},
///             disabled: true,
///         }
///     }
/// }
/// ```
#[component]
pub fn TextareaField(
    label: String,
    /// The textarea's `name`, which the specs find it by.
    name: &'static str,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    #[props(default = 4)] rows: u32,
    #[props(default)] disabled: bool,
    label_extra: Option<Element>,
) -> Element {
    let id = use_hook(|| format!("field-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let labelled = !label.is_empty() || label_extra.is_some();
    rsx! {
        fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
            if labelled {
                label {
                    class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                    r#for: "{id}",
                    id: "{id}-label",
                    "{label}"
                    {label_extra}
                }
            }
            div {
                class: "flex h-auto max-h-[90dvh] min-h-0 w-full grow cursor-pointer flex-col gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)] data-[disabled=true]:cursor-not-allowed data-[disabled=true]:opacity-50",
                "data-disabled": disabled.then_some("true"),
                textarea {
                    class: "w-full grow resize-none",
                    id: "{id}",
                    name,
                    rows,
                    disabled,
                    autocomplete: "off",
                    autocorrect: "off",
                    spellcheck: "false",
                    placeholder,
                    value,
                    oninput: move |event| on_input.call(event.value()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
