#![doc = include_str!("menu.md")]

mod effects;
mod keys;
mod list;
mod state;
#[cfg(test)]
mod tests;
mod trigger;

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

use super::list_keys::Candidate;

use self::effects::use_effects;
use self::list::Layer;
use self::state::use_state;
use self::trigger::Trigger;

/// One entry of the menu: what the user reads, what it does, and whether it
/// shows as the current one.
#[derive(Clone, PartialEq)]
pub struct MenuItem {
    label: String,
    on_select: EventHandler<()>,
    active: bool,
    test_id: Option<String>,
}

impl MenuItem {
    /// An item that calls `on_select` when it is picked. The menu closes
    /// after the call and gives focus back to its trigger.
    ///
    /// Call it while a component renders, as the rest of the props are built:
    /// the handler belongs to that component.
    pub fn new(label: impl Into<String>, on_select: impl FnMut(()) + 'static) -> Self {
        Self {
            label: label.into(),
            on_select: EventHandler::new(on_select),
            active: false,
            test_id: None,
        }
    }

    /// Shows the item as the current one, in the primary colour.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The item's `data-testid`.
    #[must_use]
    pub fn test_id(mut self, test_id: impl Into<String>) -> Self {
        self.test_id = Some(test_id.into());
        self
    }
}

impl Candidate for MenuItem {
    fn label(&self) -> &str {
        &self.label
    }
}

/// What tells the menus' ids apart, as React's `useId` does.
static INSTANCES: AtomicU32 = AtomicU32::new(0);

/// A button that opens a menu of items, and the menu. The button is a small
/// default [`Button`](crate::components::button::Button) with a chevron after
/// its label, which is what the menu's one user on `main` passes as its
/// trigger. The items are picked by key, by click or by tapping.
///
/// A picked item's `on_select` is called, then the menu closes and focus goes
/// back to the trigger. The items may change while the menu is closed. While it
/// is open, a change of labels closes it, since its rows and highlight are
/// positions in the items it opened with; a change of `active` or `on_select`
/// does not.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::menu::{DropdownMenu, MenuItem};
/// fn import() -> Element {
///     let mut panel = use_signal(|| None::<&'static str>);
///     rsx! {
///         DropdownMenu {
///             label: "Import",
///             test_id: "import-dropdown-btn",
///             items: vec![
///                 MenuItem::new("Import SQL", move |()| panel.set(Some("sql")))
///                     .active(panel() == Some("sql"))
///                     .test_id("import-sql-btn"),
///                 MenuItem::new("Import JSON", move |()| panel.set(Some("json"))),
///             ],
///         }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::menu::DropdownMenu;
/// fn import() -> Element {
///     rsx! {
///         DropdownMenu { label: "Import", items: vec![], class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn DropdownMenu(
    /// The trigger's text. It names the trigger, and the menu is named by it.
    label: String,
    items: ReadSignal<Vec<MenuItem>>,
    /// The trigger's `data-testid`.
    test_id: Option<String>,
    #[props(default)] disabled: bool,
) -> Element {
    let instance = use_hook(|| INSTANCES.fetch_add(1, Ordering::Relaxed));
    let trigger_id = format!("menu-{instance}-trigger");
    let list_id = format!("menu-{instance}");

    let state = use_state(items);
    use_context_provider(|| state);
    use_effects(&state, disabled);

    rsx! {
        Trigger {
            id: trigger_id.clone(),
            list_id: list_id.clone(),
            label,
            test_id,
            disabled,
        }
        if (state.open)() {
            Layer { list_id, trigger_id }
        }
    }
}
