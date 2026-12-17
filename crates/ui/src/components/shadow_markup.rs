//! [`use_shadow_markup`]: the one place markup reaches the page. It is written
//! with [`Shadow::set_html`](platform::shadow::Shadow::set_html), into a shadow
//! root of the caller's element, from a [`SanitizedMarkup`], which only the
//! bridge's facades can make, and from nothing else: a test reads the sources
//! and fails on any other use. The transformer shells' markup pane and the
//! markup-to-PDF preview are its callers.

use bridges::SanitizedMarkup;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::shadow::Shadow;

/// The shadow root of one element. It is a handle to signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub(crate) struct ShadowMarkup {
    root: Signal<Option<Result<Shadow, platform::Error>>>,
    failed: Signal<Option<String>>,
    rules: &'static str,
}

impl ShadowMarkup {
    /// The `onmounted` of the element that holds the markup, which has no
    /// children of its own.
    pub(crate) fn mount(mut self, event: &MountedEvent) {
        self.root.set(Some(
            ElementRef::from_mounted(event).and_then(|host| Shadow::attach(&host, self.rules)),
        ));
    }

    /// Why the root could not be made or written, for the caller to say.
    pub(crate) fn problem(self) -> Option<String> {
        self.failed.cloned().or_else(|| match &*self.root.read() {
            Some(Err(error)) => Some(error.to_string()),
            _ => None,
        })
    }
}

/// Writes `markup` into the shadow root of the element given to
/// [`ShadowMarkup::mount`], and again when it changes. The root adopts `rules`,
/// its own stylesheet: the page's rules do not reach into it.
///
/// ```ignore
/// let shadow = use_shadow_markup(&markup, ":host { display: block }");
/// rsx! { div { onmounted: move |event| shadow.mount(&event) } }
/// ```
pub(crate) fn use_shadow_markup(markup: &SanitizedMarkup, rules: &'static str) -> ShadowMarkup {
    let root = use_signal(|| None::<Result<Shadow, platform::Error>>);
    let mut failed = use_signal(|| None::<String>);
    let markup = markup.clone();
    use_effect(use_reactive!(|markup| {
        if let Some(Ok(shadow)) = root.read().as_ref() {
            let written = shadow.set_html(markup.as_str());
            if let Err(error) = &written {
                warn!("the markup could not be written: {error}");
            }
            failed.set(written.err().map(|error| error.to_string()));
        }
    }));
    ShadowMarkup {
        root,
        failed,
        rules,
    }
}
