//! What a Tool's page shows when the Tool fails to render, such as a Tool
//! whose module did not download (issue 371). `main` shows `TanStack`
//! Router's default error component in place of the page until the user
//! navigates away: this is it, with its inline styles as classes.

use dioxus::prelude::*;

/// "Something went wrong!", and a button that shows or hides the error.
#[component]
pub(crate) fn Crash(errors: ErrorContext) -> Element {
    let mut shown = use_signal(|| false);
    let message = errors
        .error()
        .map_or_else(String::new, |error| error.to_string());
    rsx! {
        div { class: "max-w-full p-2",
            div { class: "flex items-center gap-2",
                strong { class: "text-[1rem]", "Something went wrong!" }
                button {
                    class: "appearance-none rounded-[0.25rem] border px-[0.2rem] py-[0.1rem] text-[0.6em] font-bold",
                    r#type: "button",
                    onclick: move |_| shown.toggle(),
                    if shown() {
                        "Hide Error"
                    } else {
                        "Show Error"
                    }
                }
            }
            div { class: "h-1" }
            if shown() {
                div {
                    pre { class: "overflow-auto rounded-[0.25rem] border border-[red] p-[0.3rem] text-[0.7em] text-[red]",
                        code { "{message}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::core::CapturedError;
    use dioxus::prelude::*;

    use super::Crash;
    use crate::test_dom::click::click;
    use crate::test_dom::{Dom, ROOT};

    #[component]
    fn Failing() -> Element {
        Err(CapturedError::from_display(
            "Failed to load wasm-split module",
        ))?
    }

    #[test]
    fn a_failed_part_replaces_what_the_boundary_holds() {
        let mut vdom = VirtualDom::new(|| {
            rsx! {
                ErrorBoundary {
                    handle_error: |errors| rsx! {
                        Crash { errors }
                    },
                    main { "the app" }
                    Failing {}
                }
            }
        });
        let mut dom = Dom::new();
        vdom.rebuild(&mut dom);
        for _ in 0..3 {
            vdom.render_immediate(&mut dom);
        }
        assert_eq!(dom.count_text(ROOT, "Something went wrong!"), 1);
        assert_eq!(dom.count_text(ROOT, "Show Error"), 1);
        assert_eq!(dom.count_text(ROOT, "the app"), 0);
        // Shown only once the button asks for it.
        assert_eq!(dom.count_text(ROOT, "Failed to load wasm-split module"), 0);

        let show = dom.button(ROOT, "Show Error").unwrap();
        click(&vdom, &dom, show);
        vdom.render_immediate(&mut dom);
        assert_eq!(dom.count_text(ROOT, "Failed to load wasm-split module"), 1);
        assert_eq!(dom.count_text(ROOT, "Show Error"), 0);

        let hide = dom.button(ROOT, "Hide Error").unwrap();
        click(&vdom, &dom, hide);
        vdom.render_immediate(&mut dom);
        assert_eq!(dom.count_text(ROOT, "Failed to load wasm-split module"), 0);
        assert_eq!(dom.count_text(ROOT, "Show Error"), 1);
    }
}
