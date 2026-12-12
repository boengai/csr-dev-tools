//! The button that downloads the PDF a Tool compiled.

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use super::bytes::PdfBytes;
use crate::components::button::{ButtonSize, ButtonVariant, classes};
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;

/// `csr-dev-tools_<slug>_<time>.pdf`, `main`'s name for the file, with the
/// time in milliseconds.
fn file_name(slug: &str, time: i64) -> String {
    format!("csr-dev-tools_{slug}_{time}.pdf")
}

/// What a press says: `main`'s `useDownload` toast once the browser has the
/// file, or that it could not be saved.
fn report(name: &str, saved: Result<(), platform::Error>) {
    match saved {
        Ok(()) => toast::success(format!("Downloaded {name}")),
        Err(error) => {
            warn!("{name} could not be saved: {error}");
            toast::error(format!("Failed to download {name}"));
        }
    }
}

/// Saves `bytes` as a PDF file, named for the Tool by `filename_slug`. It is
/// disabled while `bytes` hold nothing.
///
/// `out_of_date` says `bytes` are not of what the Tool shows now. The button
/// stays, and is unavailable: it says so (`aria-disabled`), dims, ignores the
/// pointer and saves nothing, but it is not `disabled`, which would take
/// keyboard focus off it.
#[component]
pub fn DownloadPdfButton(
    bytes: PdfBytes,
    filename_slug: String,
    #[props(default)] out_of_date: bool,
) -> Element {
    let disabled = bytes.is_empty();
    rsx! {
        {
            press(
                disabled,
                out_of_date,
                move || {
                    let name = file_name(
                        &filename_slug,
                        platform::date::now().unwrap_or_default(),
                    );
                    let saved = platform::download::save_bytes(
                        bytes.as_slice(),
                        "application/pdf",
                        &name,
                    );
                    report(&name, saved);
                },
            )
        }
    }
}

/// The button, which wears [`Button`](crate::components::button::Button)'s
/// classes (`components::button::classes`) rather than being one: a prop for
/// `aria-disabled` on `Button` would grow the main module and every Tool's
/// module that holds a button, and these Tools alone need it (as the menu's
/// trigger wears them for its own attributes). `on_press` is not called while
/// `out_of_date`, a key press included. It is a plain closure, held by the DOM
/// listener and dropped with it when the next render replaces it: an
/// `EventHandler::new` in a component body is kept by the scope until it
/// unmounts, and would keep every superseded PDF buffer.
fn press(disabled: bool, out_of_date: bool, on_press: impl Fn() + 'static) -> Element {
    rsx! {
        button {
            class: "{classes(ButtonVariant::Primary, ButtonSize::Default)} aria-disabled:pointer-events-none aria-disabled:opacity-50",
            r#type: "button",
            // As `Button`'s: WebKit leaves a button out of the Tab order without it.
            tabindex: "0",
            disabled,
            "aria-disabled": out_of_date.then_some("true"),
            onclick: move |_| {
                if !out_of_date {
                    on_press();
                }
            },
            span { class: "flex items-center justify-center gap-x-2 [&>svg]:shrink-0",
                DownloadIcon {}
                "Download"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use dioxus::core::AttributeValue;

    use super::*;
    use crate::primitives::toast::Toaster;
    use crate::test_support::click::{click, click_listeners, with_clicks};
    use crate::test_support::templates::Templates;
    use crate::test_support::{attributes, text};

    fn download(bytes: Vec<u8>, out_of_date: bool) -> Element {
        rsx! {
            DownloadPdfButton {
                bytes: PdfBytes::new(bytes),
                filename_slug: "combined",
                out_of_date,
            }
        }
    }

    /// Presses the one button of a [`press`], `out_of_date` or not, and counts
    /// what its handler did.
    fn presses(out_of_date: bool) -> u32 {
        #[derive(Clone)]
        struct Count(Rc<Cell<u32>>);

        let count = Count(Rc::default());
        let mut dom = VirtualDom::new(move || {
            let Count(count) = use_context::<Count>();
            let out_of_date = use_context::<Rc<Cell<bool>>>().get();
            rsx! {
                {press(false, out_of_date, move || count.set(count.get() + 1))}
            }
        })
        .with_root_context(count.clone())
        .with_root_context(Rc::new(Cell::new(out_of_date)));
        with_clicks(|| {
            let [button] = click_listeners(&mut dom)[..] else {
                panic!("one button");
            };
            click(&mut dom, button);
        });
        count.0.get()
    }

    #[test]
    fn a_press_reaches_the_handler_unless_the_bytes_are_out_of_date() {
        assert_eq!(presses(false), 1);
        assert_eq!(presses(true), 0, "an out of date button saves nothing");
    }

    #[test]
    fn out_of_date_bytes_leave_the_button_on_screen_unavailable_and_focusable() {
        fn app() -> Element {
            download(vec![1], true)
        }
        let set = attributes(app);
        assert_eq!(set.get("aria-disabled"), Some(&text("true")));
        assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(false)));
    }

    #[test]
    fn the_button_dims_and_ignores_the_pointer_by_its_aria_disabled() {
        fn app() -> Element {
            download(vec![1], false)
        }
        let set = attributes(app);
        let Some(AttributeValue::Text(class)) = set.get("class") else {
            panic!("no class: {set:?}");
        };
        // Whole classes, in both states: they apply only under
        // `aria-disabled="true"`, which the other tests set and clear.
        for variant in [
            "aria-disabled:pointer-events-none",
            "aria-disabled:opacity-50",
        ] {
            assert!(
                class.split_whitespace().any(|one| one == variant),
                "{class}"
            );
        }
    }

    #[test]
    fn current_bytes_are_available() {
        fn app() -> Element {
            download(vec![1], false)
        }
        let set = attributes(app);
        assert!(matches!(
            set.get("aria-disabled"),
            None | Some(AttributeValue::None)
        ));
        assert_eq!(set.get("disabled"), Some(&AttributeValue::Bool(false)));
    }

    #[test]
    fn no_bytes_are_disabled() {
        fn app() -> Element {
            download(vec![], false)
        }
        assert_eq!(
            attributes(app).get("disabled"),
            Some(&AttributeValue::Bool(true))
        );
    }

    /// The toasts on the page after a press that saved `name` as `saved` says.
    fn toasts_after(name: &str, saved: Result<(), platform::Error>) -> Vec<String> {
        fn app() -> Element {
            rsx! {
                Toaster {}
            }
        }
        let mut dom = VirtualDom::new(app);
        let mut page = Templates::default();
        dom.rebuild(&mut page);
        dom.in_scope(ScopeId::APP, || report(name, saved));
        dom.render_immediate(&mut page);
        page.written
            .into_iter()
            .filter(|text| text.contains(name))
            .collect()
    }

    #[test]
    fn a_saved_file_is_said_once_as_main_says_it() {
        assert_eq!(toasts_after("a.pdf", Ok(())), ["Downloaded a.pdf"]);
        assert_eq!(
            toasts_after("a.pdf", Err(platform::Error::Unsupported)),
            ["Failed to download a.pdf"]
        );
    }

    #[test]
    fn the_file_is_named_for_the_tool_and_the_time() {
        assert_eq!(
            file_name("combined", 1_765_000_000_123),
            "csr-dev-tools_combined_1765000000123.pdf"
        );
    }
}
