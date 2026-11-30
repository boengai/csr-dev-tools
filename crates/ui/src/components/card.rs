//! [`Card`], `main`'s `src/components/common/card/Card.tsx` as a Tool's page
//! shows it (`variant="page"`). The dashboard's tile is the home page's to add.

use dioxus::prelude::*;

use crate::components::close_dot::{CloseDot, Closes};

/// A titled card that fills its container: the name as the page's heading,
/// with the close dot before it. It fades and grows in as it mounts.
#[component]
pub fn Card(title: String, on_close: EventHandler<()>, children: Element) -> Element {
    rsx! {
        article {
            class: "relative flex size-full grow flex-col overflow-hidden rounded-card border border-gray-800 bg-gray-900",
            // `motion`'s entry on `main`: from 95%, 10 px lower and clear, over 0.3 s.
            class: "transition-[opacity,scale,translate] duration-300 ease-[cubic-bezier(0.4,0,0.2,1)] starting:translate-y-[10px] starting:scale-95 starting:opacity-0",
            div { class: "flex w-full shrink-0 items-center gap-3 border-b border-gray-800 px-4 py-2",
                CloseDot { closes: Closes::Card, on_click: on_close }
                h1 { class: "grow truncate text-body-sm text-gray-400", "{title}" }
            }
            div { class: "flex size-full grow flex-col overflow-y-auto p-4", {children} }
        }
    }
}
