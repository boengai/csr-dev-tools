//! [`TextField`], `main`'s `FieldForm` with a `text` input: a one-line field
//! under its label, with what `main`'s `label` node and `suffix` hold.

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// What tells the fields' ids apart, as React's `useId` does. The textarea
/// field draws from it too: two kinds on a page must not both be `field-0`.
pub(super) static NEXT_ID: AtomicU32 = AtomicU32::new(0);

/// What a [`TextField`]'s input takes, `main`'s `FieldForm` `type`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldType {
    /// Any text.
    #[default]
    Text,
    /// A day, which the browser gives as `YYYY-MM-DD`, or `""` while it is
    /// incomplete.
    Date,
    /// A time of day, which the browser gives as `HH:MM`, or `""` while it is
    /// incomplete.
    Time,
    /// A secret: what is typed shows as dots (`type="password"`).
    Password,
    /// A number: the browser takes only a number, a spinner steps it, and it
    /// gives `""` while what is typed is not one (`type="number"`).
    Number,
}

impl FieldType {
    /// The `type` of the `<input>`.
    fn input_type(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Date => "date",
            Self::Time => "time",
            Self::Password => "password",
            Self::Number => "number",
        }
    }
}

/// A labelled one-line field. A shell draws its source with it, and a `custom`
/// Tool, which has no shell, draws each of its inputs with it. It takes no
/// class (ADR-0034 §5): a width or a font is set on the element around it.
///
/// `field_type` is the input's `type`, `text` unless it is a date, a time, a
/// password or a number.
///
/// `label_extra` is drawn in the label after its text, and `suffix` in the
/// field's box after the input: `main`'s `label` as a node, and its `suffix`.
/// A field with neither draws what it drew before.
///
/// A field with no label text and no `label_extra` draws no label, as `main`'s
/// `FieldForm` draws none for a falsy `label`, and `aria_label` names its input
/// instead.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::text_field::TextField;
/// fn octal() -> Element {
///     let mut octal = use_signal(|| "755".to_owned());
///     rsx! {
///         TextField {
///             label: "Octal",
///             name: "octal-input",
///             placeholder: "755",
///             value: octal(),
///             on_input: move |text| octal.set(text),
///         }
///     }
/// }
/// ```
#[component]
pub fn TextField(
    label: String,
    /// The input's `name`, which the specs find it by.
    name: &'static str,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    #[props(default)] field_type: FieldType,
    label_extra: Option<Element>,
    suffix: Option<Element>,
    /// The input's `aria-label`, for a field whose label is not drawn.
    aria_label: Option<String>,
) -> Element {
    let id = use_hook(|| format!("field-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let labelled = !label.is_empty() || label_extra.is_some();
    rsx! {
        fieldset { class: "flex w-full flex-col gap-1",
            if labelled {
                label {
                    class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                    r#for: "{id}",
                    id: "{id}-label",
                    "{label}"
                    {label_extra}
                }
            }
            div { class: "flex w-full grow cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]",
                input {
                    class: "w-full grow",
                    id: "{id}",
                    name,
                    "aria-label": aria_label,
                    r#type: field_type.input_type(),
                    autocomplete: "off",
                    autocorrect: "off",
                    spellcheck: "false",
                    placeholder,
                    value,
                    oninput: move |event| on_input.call(event.value()),
                }
                {suffix}
            }
        }
    }
}

#[cfg(test)]
mod tests;
