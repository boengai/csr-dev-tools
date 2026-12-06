//! The dialog's body: the two tabs, which cannot be left while one of them
//! runs.

use dioxus::prelude::*;
use ui::primitives::tabs::{TabItem, Tabs};

use crate::hash_tab::HashTab;
use crate::verify_tab::VerifyTab;
use crate::worker;

/// The frame shows the body only while the Tool is open, so closing it drops
/// the body, and a hash still running goes with it: its worker is terminated,
/// or a high cost would keep a core busy after the visitor has left.
#[component]
pub(crate) fn Body() -> Element {
    let processing = use_signal(|| false);
    use_drop(worker::cancel);
    let busy = processing();
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            Tabs {
                items: vec![
                    TabItem::new(
                            "hash",
                            "Hash",
                            rsx! {
                                HashTab { processing }
                            },
                        )
                        .disabled(busy),
                    TabItem::new(
                            "verify",
                            "Verify",
                            rsx! {
                                VerifyTab { processing }
                            },
                        )
                        .disabled(busy),
                ],
            }
        }
    }
}
