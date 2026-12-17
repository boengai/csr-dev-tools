//! [`Button`], `main`'s `src/components/common/button/Button.tsx`.

use dioxus::prelude::*;

/// The colours. `Text` also has no padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Error,
    Info,
    Primary,
    Secondary,
    Success,
    Text,
    Warning,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => {
                "border border-primary bg-transparent text-white hover:bg-primary/90 hover:text-white"
            }
            Self::Error => {
                "border border-error bg-transparent text-error hover:bg-error/90 hover:text-white"
            }
            Self::Info => {
                "border border-info bg-transparent text-info hover:bg-info/90 hover:text-white"
            }
            Self::Primary => "border-none bg-primary text-white hover:bg-primary/90",
            Self::Secondary => "border-none bg-secondary text-black hover:bg-secondary/90",
            Self::Success => {
                "border border-success bg-transparent text-success hover:bg-success/90 hover:text-white"
            }
            // `!` beats the size's padding.
            Self::Text => "bg-transparent p-0! text-white hover:text-primary",
            Self::Warning => {
                "border border-warning bg-transparent text-warning hover:bg-warning/90 hover:text-white"
            }
        }
    }

    /// Where the rings of keyboard focus go, in the text's colour. Inside the
    /// button, so a parent that hides or scrolls its overflow cannot cut them
    /// off.
    fn focus_class(self) -> &'static str {
        match self {
            // It has no padding: inside, they would cross its glyphs.
            Self::Text => "",
            // Its black text is lost against the page.
            Self::Secondary => "focus-visible:ring-inset focus-visible:ring-white",
            _ => "focus-visible:ring-inset",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Large,
    Small,
}

impl ButtonSize {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "min-h-10 px-4 py-2",
            Self::Large => "min-h-12 px-6 py-3 text-body-lg",
            Self::Small => "min-h-8 px-3 py-1 text-body-sm",
        }
    }
}

/// The classes that make a button a [`Button`]: its shape, its hover and press,
/// the times of its transitions, and the variant's and size's. A control that
/// needs attributes `Button` does not take (the dropdown menu's trigger, which
/// says `aria-expanded`) wears them too.
pub(crate) fn classes(variant: ButtonVariant, size: ButtonSize) -> String {
    [
        "relative inline-flex shrink-0 items-center justify-center rounded-md font-medium disabled:pointer-events-none disabled:opacity-50",
        // The width of `CopyButton`'s focus rings; `focus_class` places them.
        "focus-visible:ring-2 focus-visible:outline-none",
        // Hover and press.
        "shadow-[0_4px_6px_-1px_rgb(0_0_0/0.1),0_2px_4px_-1px_rgb(0_0_0/0.06)] hover:translate-y-[-2px] hover:shadow-[0_10px_15px_-3px_rgb(0_0_0/0.1),0_4px_6px_-2px_rgb(0_0_0/0.05)] active:translate-y-0 active:scale-98",
        // CSS times a change by the state it goes to. Each list is in the
        // properties' order: three colours, then the box-shadow, translate and
        // scale. These are the times back to rest, fitted to `motion`'s
        // defaults on `main`.
        "transition-[color,background-color,border-color,box-shadow,translate,scale] duration-[150ms,150ms,150ms,300ms,150ms,150ms] ease-[cubic-bezier(0.4,0,0.2,1),cubic-bezier(0.4,0,0.2,1),cubic-bezier(0.4,0,0.2,1),cubic-bezier(0.25,0.1,0.35,1),ease-out,ease-out]",
        // Going to hover, and to pressed.
        "hover:duration-[150ms,150ms,150ms,200ms,200ms,150ms] hover:ease-[cubic-bezier(0.4,0,0.2,1),cubic-bezier(0.4,0,0.2,1),cubic-bezier(0.4,0,0.2,1),ease-out,ease-out,ease-out] active:duration-[150ms,150ms,150ms,200ms,100ms,100ms]",
        variant.class(),
        variant.focus_class(),
        size.class(),
    ]
    .join(" ")
}

/// A `type="button"` button: an icon, a label, or both. One with no label
/// needs an `aria_label`.
///
/// On hover it lifts and casts a larger one of its shadows, and a press
/// shrinks it. Keyboard focus, and not a click, draws focus rings, which `main`
/// does not (#321).
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::button::{Button, ButtonVariant};
/// fn download() -> Element {
///     rsx! {
///         Button { variant: ButtonVariant::Primary, on_click: move |()| {}, "Download" }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::components::button::Button;
/// fn download() -> Element {
///     rsx! {
///         Button { on_click: move |()| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    /// As wide as its container.
    #[props(default)]
    block: bool,
    #[props(default)] disabled: bool,
    icon: Option<Element>,
    aria_label: Option<String>,
    /// The `data-testid`.
    test_id: Option<String>,
    on_click: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "{classes(variant, size)}",
            class: if block { "w-full" },
            r#type: "button",
            // As on `main`, where `motion` adds it. Without it WebKit leaves a
            // button out of the Tab order and does not focus it on a click, so a
            // dialog could not hand focus back to it.
            tabindex: "0",
            disabled,
            "aria-label": aria_label,
            "data-testid": test_id,
            onclick: move |_| on_click.call(()),
            span { class: "flex items-center justify-center gap-x-2 [&>svg]:shrink-0",
                {icon}
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests;
