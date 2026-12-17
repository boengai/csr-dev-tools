//! How a Tool is shown (ADR-0029). `app` provides `Page` on a Tool's own
//! route. Without a provider it is `Dialog`, the dashboard's.

use dioxus::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToolPresentation {
    /// A tile whose triggers open the Tool in a dialog.
    #[default]
    Dialog,
    /// The Tool inline on its own page.
    Page {
        /// Takes the Tool's reset, for the page's close dot to run, and
        /// `None` when the Tool leaves the page.
        register_reset: Callback<Option<EventHandler<()>>>,
    },
}

pub fn use_tool_presentation() -> ToolPresentation {
    use_hook(|| try_consume_context().unwrap_or_default())
}

/// What an inline Tool's children are given: they see `Dialog` again, so a
/// dialog they open stays a real one.
#[component]
pub(crate) fn DialogPresentation(children: Element) -> Element {
    use_context_provider(ToolPresentation::default);
    rsx! {
        {children}
    }
}
