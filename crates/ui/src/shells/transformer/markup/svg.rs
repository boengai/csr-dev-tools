//! The SVG output, `main`'s SVG Viewer pane: React's `compute` runs
//! `DOMPurify` with its SVG profile on the source, fails when no `<svg>`
//! is left, and the pane then runs the markup pass over that. A Dioxus
//! `compute` is synchronous and cannot call the bridge, so this kind does both
//! in the pane: the SVG-only pass ([`sanitize_svg`]), the check, then the
//! markup pass. Download saves the SVG-only pass, as `main`'s does, and Copy
//! takes what is shown.
//!
//! The error is an input error, so it goes to the status slot
//! ([`use_late_report`]) and the pane shows the Tool's placeholder, as `main`'s
//! does for a `compute` that threw.

use std::rc::Rc;

use bridges::dompurify::{sanitize_markup, sanitize_svg};
use bridges::{BridgeError, SanitizedMarkup};
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use super::pane::{failure, pending, region_with};
use super::shadow::Shown;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field_list::Field;
use crate::components::icons::DownloadIcon;
use crate::primitives::toast;
use crate::shells::transformer::late::use_late_report;
use crate::shells::transformer::output::{placeholder_box, text_of};
use crate::text::is_js_whitespace;

/// What `main`'s SVG Viewer says of a source with no `<svg>` in it.
const NO_SVG: &str = "No <svg> element found — paste SVG markup that starts with <svg";
const FILENAME: &str = "image.svg";
const MIME_TYPE: &str = "image/svg+xml";

/// What the two passes made: the SVG-only pass, which Download saves, and the
/// markup pass over it, which is shown and copied.
#[derive(Clone, Debug, PartialEq)]
struct Passed {
    svg: SanitizedMarkup,
    shown: SanitizedMarkup,
}

#[derive(Clone, Debug, PartialEq)]
enum Problem {
    /// The source has no `<svg>` once the SVG-only pass is done.
    NoSvg,
    Bridge(BridgeError),
}

/// Whether `svg` has an `<svg` start tag: `/<svg[\s>]/i`.
fn has_svg_tag(svg: &str) -> bool {
    svg.match_indices('<').any(|(at, _)| {
        let tag = &svg.as_bytes()[at + 1..];
        tag.len() > 3
            && tag[..3].eq_ignore_ascii_case(b"svg")
            && (tag[3] == b'>'
                || svg
                    .get(at + 4..)
                    .is_some_and(|rest| rest.starts_with(is_js_whitespace)))
    })
}

async fn pass(raw: &str) -> Result<Passed, Problem> {
    let url = platform::bridges::DOMPURIFY.to_string();
    let svg = sanitize_svg(&url, raw).await.map_err(Problem::Bridge)?;
    if !has_svg_tag(svg.as_str()) {
        return Err(Problem::NoSvg);
    }
    let shown = sanitize_markup(&url, svg.as_str())
        .await
        .map_err(Problem::Bridge)?;
    Ok(Passed { svg, shown })
}

pub(in crate::shells::transformer) fn svg_output(
    label: &str,
    placeholder: &str,
    rows: &Rc<[Field]>,
) -> Element {
    let raw = text_of(rows);
    if raw.is_empty() {
        return region_with(
            label,
            String::new(),
            false,
            placeholder_box(placeholder),
            rsx! {
                SvgDownload { svg: None::<String> }
            },
        );
    }
    rsx! {
        Sanitised {
            label: label.to_owned(),
            placeholder: placeholder.to_owned(),
            raw: raw.to_owned(),
        }
    }
}

/// Runs both passes over `raw`, and draws what comes of them. A run still
/// waiting when `raw` changes is dropped.
#[component]
fn Sanitised(label: String, placeholder: String, raw: String) -> Element {
    let answer = use_resource(use_reactive!(|raw| async move { pass(&raw).await }));
    let finished = answer.finished();
    let answer = answer.value();
    let answer = answer.read();
    use_late_report(matches!(answer.as_ref(), Some(Err(Problem::NoSvg))).then_some(NO_SVG));
    match answer.as_ref() {
        Some(Ok(Passed { svg, shown })) => region_with(
            &label,
            shown.as_str().to_owned(),
            true,
            rsx! {
                Shown { markup: shown.clone(), light: true }
            },
            rsx! {
                SvgDownload { svg: Some(svg.as_str().to_owned()) }
            },
        ),
        Some(Err(Problem::NoSvg)) => no_value(&label, placeholder_box(&placeholder)),
        Some(Err(Problem::Bridge(error))) if finished => no_value(&label, failure(error)),
        _ => no_value(&label, pending()),
    }
}

/// The region with nothing to copy or download.
fn no_value(label: &str, body: Element) -> Element {
    region_with(
        label,
        String::new(),
        false,
        body,
        rsx! {
            SvgDownload { svg: None::<String> }
        },
    )
}

/// `main`'s Download icon button, "Download SVG": disabled while there is no
/// SVG. The toast says how it went, as `main`'s does.
#[component]
fn SvgDownload(svg: Option<String>) -> Element {
    rsx! {
        Button {
            size: ButtonSize::Small,
            variant: ButtonVariant::Text,
            disabled: svg.is_none(),
            icon: rsx! {
                DownloadIcon { size: 14 }
            },
            aria_label: "Download SVG",
            on_click: move |()| {
                let Some(svg) = &svg else { return };
                let saved = platform::download::save_bytes(svg.as_bytes(), MIME_TYPE, FILENAME)
                    .inspect_err(|error| warn!("{FILENAME} could not be saved: {error}"))
                    .is_ok();
                if saved {
                    toast::success(format!("Downloaded {FILENAME}"));
                } else {
                    toast::error(format!("Failed to download {FILENAME}"));
                }
            },
        }
    }
}

#[cfg(test)]
mod tests;
