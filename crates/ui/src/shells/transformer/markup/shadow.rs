//! The preview of sanitised markup, drawn in a shadow root (maintainer decision
//! 2026-12-05). The sanitiser keeps `<style>`, as `main`'s does, so markup such
//! as `<style>*{display:none}</style>` would style the whole page if it were
//! written into it. Inside a root its rules reach the root and nothing else,
//! and SVG class styles still style the SVG.
//!
//! The page's rules do not reach the root either, so [`RULES`] is the pane's
//! own stylesheet, adopted once: `main`'s `prose` over the elements markup
//! holds, and the `[&_svg]` scale-down. The colours are `prose`'s own custom
//! properties, which pass into the root from the host. The whole sheet is one
//! cascade layer, [`RULES`]'s `@layer csr-pane-defaults`: a rule outside any
//! layer, as a plain rule of a `<style>` in the markup is, beats a layered one
//! whatever its specificity and whichever sheet comes later. Without the layer, an adopted
//! sheet is drawn after the root's own `<style>`, so on a specificity tie (a
//! pasted `:where(svg) { … }` or `:host { … }`) the defaults would win. Every
//! rule is also inside `:where()`, so the defaults do not outweigh one another.
//! The sheet is still built with `replaceSync` and adopted (ADR-0034 §11), and
//! the layer is the root's own: layers are per tree, so nothing of the page's
//! is ordered by it. Its name is not one markup would pick. Markup that puts
//! its own rules in a layer is ordered before it, since a root draws its adopted
//! sheet after its `<style>`, so only its unlayered rules are certain to win.
//!
//! What markup does to the host: the host sits inside a wrapper that clips
//! its paint and is the containing block of whatever it positions (`contain:
//! paint`), so `position: fixed` and `:host { … !important }` in markup reach
//! the pane's edge and no further.
//!
//! This is the one place markup reaches the page. It is written with
//! [`Shadow::set_html`](platform::shadow::Shadow::set_html), from a
//! [`SanitizedMarkup`], which only the bridge's facades can make, and from
//! nothing else: a test reads the sources and fails on any other use.

use bridges::SanitizedMarkup;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::shadow::Shadow;

/// The pane's stylesheet, for the root.
const RULES: &str = r"
@layer csr-pane-defaults {
:host { display: block }
:where(svg, img, video, canvas) { display: block; vertical-align: middle }
:where(svg) { margin-inline: auto; height: auto; max-width: 100% }
:where(img, video) { max-width: 100%; height: auto }
:where(p, ul, ol, pre, blockquote, table, figure) { margin-block: 1.25em }
:where(h1, h2, h3, h4) { color: var(--tw-prose-headings); font-weight: 700; line-height: 1.3 }
:where(h1) { font-size: 2.25em; font-weight: 800; line-height: 1.1; margin: 0 0 0.9em }
:where(h2) { font-size: 1.5em; margin: 2em 0 1em }
:where(h3) { font-size: 1.25em; margin: 1.6em 0 0.6em }
:where(h4) { margin: 1.5em 0 0.5em }
:where(a) { color: var(--tw-prose-links); font-weight: 500; text-decoration: underline }
:where(strong, b) { color: var(--tw-prose-bold); font-weight: 600 }
:where(ul) { list-style: disc; padding-inline-start: 1.625em }
:where(ol) { list-style: decimal; padding-inline-start: 1.625em }
:where(li) { margin-block: 0.5em }
:where(li)::marker { color: var(--tw-prose-counters) }
:where(blockquote) { border-inline-start: 0.25rem solid var(--tw-prose-quote-borders); color: var(--tw-prose-quotes); font-weight: 500; padding-inline-start: 1em }
:where(hr) { border: 0; border-top: 1px solid var(--tw-prose-hr); margin-block: 3em }
:where(code) { color: var(--tw-prose-code); font-size: 0.875em; font-weight: 600 }
:where(pre) { background-color: var(--tw-prose-pre-bg); border-radius: 0.375rem; color: var(--tw-prose-pre-code); font-size: 0.875em; line-height: 1.7; overflow-x: auto; padding: 0.86em 1.14em }
:where(pre code) { background: none; color: inherit; font-size: inherit; font-weight: 400 }
:where(table) { border-collapse: collapse; font-size: 0.875em; width: 100% }
:where(th) { border-bottom: 1px solid var(--tw-prose-th-borders); color: var(--tw-prose-headings); font-weight: 600; padding: 0.57em 0.86em; text-align: start }
:where(td) { border-bottom: 1px solid var(--tw-prose-td-borders); padding: 0.57em 0.86em }
}
";

/// The sanitised `markup` on the ground the Tool names, inside a shadow root.
/// The first render makes the root, and each new markup is written into it. If
/// the root cannot be made, or written, the pane says so and shows nothing.
#[component]
pub(super) fn Shown(markup: SanitizedMarkup, light: bool) -> Element {
    let mut root = use_signal(|| None::<Result<Shadow, platform::Error>>);
    let mut failed = use_signal(|| None::<String>);
    use_effect(use_reactive!(|markup| {
        if let Some(Ok(shadow)) = root.read().as_ref() {
            let written = shadow.set_html(markup.as_str());
            if let Err(error) = &written {
                warn!("the preview could not be written: {error}");
            }
            failed.set(written.err().map(|error| error.to_string()));
        }
    }));
    let (ground, text) = if light {
        ("bg-white", "prose")
    } else {
        ("bg-gray-950", "prose prose-invert")
    };
    let problem = failed.cloned().or_else(|| match &*root.read() {
        Some(Err(error)) => Some(error.to_string()),
        _ => None,
    });
    rsx! {
        div {
            class: "min-h-0 grow overflow-auto rounded-sm border border-gray-800 p-4 [contain:paint] {ground}",
            "data-slot": "markup-preview",
            if let Some(error) = problem {
                p {
                    class: "text-body-sm whitespace-pre-line text-error",
                    role: "alert",
                    "The preview could not be drawn: {error}"
                }
            }
            div {
                class: "{text} max-w-none",
                onmounted: move |event| {
                    root.set(
                        Some(
                            ElementRef::from_mounted(&event)
                                .and_then(|host| Shadow::attach(&host, RULES)),
                        ),
                    );
                },
            }
        }
    }
}

#[cfg(test)]
mod tests;
