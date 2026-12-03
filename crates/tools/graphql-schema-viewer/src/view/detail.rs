//! The type picked: its kind, description, interfaces, fields, input fields,
//! values and members. Whatever the SDL says, a description, a name or a reason
//! is a text node or an attribute value, so it is never read as markup.

use dioxus::prelude::*;
use logic_graphql_schema::{ArgInfo, EnumValueInfo, FieldInfo, TypeInfo};
use ui::components::schema_browser::KindBadge;

use super::kind;

/// A type's detail panel.
#[component]
pub(super) fn TypeDetail(info: TypeInfo, on_navigate: EventHandler<String>) -> Element {
    let badge = kind::badge(info.kind);
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex items-center gap-2",
                KindBadge {
                    glyph: badge.glyph,
                    label: badge.label,
                    tone: badge.tone,
                }
                h3 { class: "text-body-sm font-semibold text-gray-100", "{info.name}" }
                span { class: "text-body-xs text-gray-500", "{kind::label(info.kind)}" }
            }
            if let Some(description) = info.description.filter(|text| !text.is_empty()) {
                p { class: "text-body-xs text-gray-400", "{description}" }
            }
            if let Some(interfaces) = info.interfaces.filter(|names| !names.is_empty()) {
                div { class: "flex flex-wrap items-center gap-1 text-body-xs text-gray-500",
                    span { "Implements:" }
                    for (place, name) in interfaces.into_iter().enumerate() {
                        span { key: "{place}",
                            if place > 0 {
                                ", "
                            }
                            Reference { name, on_navigate }
                        }
                    }
                }
            }
            if let Some(fields) = info.fields.filter(|fields| !fields.is_empty()) {
                Section { title: "Fields",
                    Fields { fields, on_navigate }
                }
            }
            if let Some(fields) = info.input_fields.filter(|fields| !fields.is_empty()) {
                Section { title: "Input Fields",
                    Fields { fields, on_navigate }
                }
            }
            if let Some(values) = info.enum_values.filter(|values| !values.is_empty()) {
                Section { title: "Values",
                    Values { values }
                }
            }
            if let Some(names) = info.possible_types.filter(|names| !names.is_empty()) {
                Section { title: "Possible Types",
                    div { class: "flex flex-wrap gap-2",
                        for (place, name) in names.into_iter().enumerate() {
                            Reference { key: "{place}", name, on_navigate }
                        }
                    }
                }
            }
        }
    }
}

/// A titled part of the panel.
#[component]
fn Section(title: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            h4 { class: "text-body-xs font-medium text-gray-300", "{title}" }
            {children}
        }
    }
}

/// A type's name, which leads to it when pressed. `name` is the type as
/// written, `[Post!]!`, and so is what the button says and what it is named by.
#[component]
fn Reference(name: String, on_navigate: EventHandler<String>) -> Element {
    let label = format!("Navigate to type {name}");
    rsx! {
        button {
            class: "cursor-pointer text-primary hover:underline focus-visible:ring-2 focus-visible:ring-primary focus-visible:outline-none",
            r#type: "button",
            "aria-label": label,
            onclick: move |_| on_navigate.call(name.clone()),
            "{name}"
        }
    }
}

/// The small tag of a deprecated field or value.
#[component]
fn DeprecatedTag() -> Element {
    rsx! {
        span { class: "border-amber-800 bg-amber-900/50 text-amber-400 rounded border px-1.5 py-0.5 text-[10px] font-medium",
            "Deprecated"
        }
    }
}

/// What a field or a value says besides its name: its description, and why it
/// is deprecated.
#[component]
fn Notes(description: Option<String>, deprecation_reason: Option<String>) -> Element {
    rsx! {
        if let Some(description) = description.filter(|text| !text.is_empty()) {
            p { class: "text-body-xs text-gray-500", "{description}" }
        }
        if let Some(reason) = deprecation_reason.filter(|text| !text.is_empty()) {
            p { class: "text-amber-500/70 text-body-xs", "Deprecated: {reason}" }
        }
    }
}

#[component]
fn Fields(fields: Vec<FieldInfo>, on_navigate: EventHandler<String>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            for field in fields {
                div {
                    key: "{field.name}",
                    class: "flex flex-col gap-1 rounded border border-gray-800 bg-gray-950 px-3 py-2",
                    div { class: "flex flex-wrap items-center gap-2",
                        span { class: "font-mono text-body-xs font-medium text-gray-200",
                            "{field.name}"
                        }
                        if !field.args.is_empty() {
                            Args { args: field.args, on_navigate }
                        }
                        span { class: "text-body-xs text-gray-500", "→" }
                        span { class: "font-mono text-body-xs",
                            Reference { name: field.formatted_type, on_navigate }
                        }
                        if field.deprecation_reason.as_deref().is_some_and(|text| !text.is_empty()) {
                            DeprecatedTag {}
                        }
                    }
                    Notes {
                        description: field.description,
                        deprecation_reason: field.deprecation_reason,
                    }
                }
            }
        }
    }
}

/// A field's arguments, `(limit: Int = 10, after: ID)`.
#[component]
fn Args(args: Vec<ArgInfo>, on_navigate: EventHandler<String>) -> Element {
    rsx! {
        span { class: "font-mono text-body-xs text-gray-500",
            "("
            for (place, arg) in args.into_iter().enumerate() {
                span { key: "{arg.name}",
                    if place > 0 {
                        ", "
                    }
                    "{arg.name}: "
                    Reference { name: arg.formatted_type, on_navigate }
                    if let Some(default) = arg.default_value {
                        span { class: "text-gray-600", " = {default}" }
                    }
                }
            }
            ")"
        }
    }
}

#[component]
fn Values(values: Vec<EnumValueInfo>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            for value in values {
                div {
                    key: "{value.name}",
                    class: "flex flex-col gap-1 rounded border border-gray-800 bg-gray-950 px-3 py-2",
                    div { class: "flex items-center gap-2",
                        span { class: "font-mono text-body-xs font-medium text-gray-200",
                            "{value.name}"
                        }
                        if value.deprecation_reason.as_deref().is_some_and(|text| !text.is_empty()) {
                            DeprecatedTag {}
                        }
                    }
                    Notes {
                        description: value.description,
                        deprecation_reason: value.deprecation_reason,
                    }
                }
            }
        }
    }
}
