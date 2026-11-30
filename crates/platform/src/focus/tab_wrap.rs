//! [`wrap_tab`]: Tab kept inside a modal (ADR-0034 §3). A native modal
//! `<dialog>` makes the rest of the page inert, but in Chromium and in
//! `WebKit` Tab still leaves it for the browser's own controls.

use crate::events::Listener;
use crate::{ElementRef, Error};

/// Keeps Tab and Shift+Tab inside `root`, wrapping at both ends, until
/// the returned [`Listener`] is dropped. Shift+Tab on the root itself
/// goes to the last Tab stop, and with no stop inside, Tab does nothing.
///
/// A `keydown` already prevented is left alone, so a nested dialog or a code
/// editor that uses Tab wins. To win it must prevent the key in a native
/// listener on the root or below it. A Dioxus `onkeydown` handler runs
/// after this listener, so it cannot stop a wrap.
///
/// A control with Tab stops of its own, such as a date input or a media
/// player, counts as one stop, as in React's focus trap: at an end of the
/// root, Tab wraps from any part of it.
///
/// In a radio group with nothing checked, Tab and Shift+Tab reach the near
/// end of each run of its radios, whichever had focus last, where the
/// browser's own Tab would keep to that one. A radio inside a run of three
/// or more is for the arrow keys.
///
/// A Tab pressed while focus is on `<body>`, as after the focused element is
/// removed, never reaches `root`: it is the browser's own.
///
/// Not seen: stops inside a web component or an `<iframe>` (Tab can leave from
/// inside a frame), SVG elements, image-map areas, `<object>` and `<embed>`,
/// and scroll areas that a browser lets Tab reach by itself, which Tab skips
/// at an end. Safari, unless set to Tab to every control, passes over buttons
/// and radios, and the page cannot read that setting: with one of them at an
/// end, Tab can still leave.
pub fn wrap_tab(root: &ElementRef) -> Result<Listener, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let own = root.element().clone();
        Listener::add(root, "keydown", move |event| {
            page::on_keydown(&own, &event);
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = root;
        Err(Error::Unsupported)
    }
}

/// Reads from the page what [`tab_press`](super::tab_order::tab_press)
/// decides from, and does what it decides.
#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::JsCast;
    use web_sys::{Element, HtmlElement, HtmlFormElement, HtmlInputElement, Node};

    use crate::Error;
    use crate::focus::tab_order::{Candidate, Focus, Press, Radio, State, is_css_inert, tab_press};

    /// Every element that could be a Tab stop.
    const CANDIDATES: &str = "a[href], button, input, select, textarea, iframe, \
        details > summary:first-of-type, audio[controls], video[controls], \
        [tabindex], [contenteditable]";

    /// What the radios of one group share: their name and their form.
    type RadioGroup = (String, Option<HtmlFormElement>);

    pub(super) fn on_keydown(root: &Element, event: &web_sys::Event) {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
            return;
        };
        let modified = key.alt_key() || key.ctrl_key() || key.meta_key();
        if key.key() != "Tab" || modified || event.default_prevented() {
            return;
        }
        // Without the page there is nothing to decide from: the browser's own
        // Tab goes on.
        let Ok(elements) = candidate_elements(root) else {
            return;
        };
        let mut groups = Vec::new();
        let candidates: Vec<Candidate> = elements
            .iter()
            .map(|element| candidate(root, element, &mut groups))
            .collect();
        match tab_press(&candidates, focus_in(root, &elements), key.shift_key()) {
            Press::Browser => {}
            Press::Block => event.prevent_default(),
            Press::Wrap(to) | Press::Step(to) => {
                event.prevent_default();
                if let Some(element) = elements.get(to) {
                    move_to(element);
                }
            }
        }
    }

    /// The elements matching [`CANDIDATES`], in document order.
    fn candidate_elements(root: &Element) -> Result<Vec<HtmlElement>, Error> {
        let nodes = root
            .query_selector_all(CANDIDATES)
            .map_err(Error::thrown("Element.querySelectorAll"))?;
        Ok((0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .filter_map(|node| node.dyn_into().ok())
            .collect())
    }

    fn focus_in(root: &Element, elements: &[HtmlElement]) -> Focus {
        let active = crate::globals::document()
            .ok()
            .and_then(|document| document.active_element())
            .filter(|active| active != root);
        let Some(active) = active else {
            return Focus::Container;
        };
        match elements
            .iter()
            .position(|element| AsRef::<Element>::as_ref(element) == &active)
        {
            Some(on) => Focus::On(on),
            None => Focus::Between {
                before: elements
                    .iter()
                    .take_while(|element| {
                        active.compare_document_position(element)
                            & Node::DOCUMENT_POSITION_PRECEDING
                            != 0
                    })
                    .count(),
            },
        }
    }

    fn candidate(root: &Element, element: &HtmlElement, groups: &mut Vec<RadioGroup>) -> Candidate {
        Candidate {
            tab_index: element.tab_index(),
            has_tabindex_attribute: element.has_attribute("tabindex"),
            tabbable_by_default: is_editing_host(element) || has_media_controls(element),
            state: State {
                shown: is_shown(element),
                disabled: element.matches(":disabled").unwrap_or(false),
                inert: is_inert(root, element),
            },
            radio: radio(element, groups),
        }
    }

    fn is_editing_host(element: &HtmlElement) -> bool {
        let editable = element
            .get_attribute("contenteditable")
            .is_some_and(|value| {
                ["", "true", "plaintext-only"]
                    .iter()
                    .any(|on| value.eq_ignore_ascii_case(on))
            });
        let inside_one = element
            .parent_element()
            .and_then(|parent| parent.dyn_into::<HtmlElement>().ok())
            .is_some_and(|parent| parent.is_content_editable());
        editable && !inside_one
    }

    fn has_media_controls(element: &HtmlElement) -> bool {
        element
            .matches("audio[controls], video[controls]")
            .unwrap_or(false)
    }

    /// Whether the element is rendered and can be seen. A box alone is not
    /// enough: one in a closed `<details>`, under `content-visibility:
    /// hidden`, or with `visibility: hidden`, still has one.
    /// `Element.checkVisibility` would say, but the locked `web-sys` does not
    /// have it.
    fn is_shown(element: &HtmlElement) -> bool {
        element.get_client_rects().length() > 0
            && computed(element, "visibility").as_deref() == Some("visible")
            && !is_in_skipped_contents(element)
            && !is_in_closed_details(element)
    }

    fn computed(element: &Element, property: &str) -> Option<String> {
        let style = crate::globals::window()
            .ok()?
            .get_computed_style(element)
            .ok()??;
        style.get_property_value(property).ok()
    }

    /// `content-visibility: hidden` skips what is in an element, not the
    /// element itself, and the property is not inherited.
    fn is_in_skipped_contents(element: &Element) -> bool {
        std::iter::successors(element.parent_element(), |above| above.parent_element())
            .any(|above| computed(&above, "content-visibility").as_deref() == Some("hidden"))
    }

    /// Only the first `<summary>` of a closed `<details>` is shown.
    fn is_in_closed_details(element: &Element) -> bool {
        let mut from = element.parent_element();
        while let Some(Ok(Some(details))) = from.map(|from| from.closest("details:not([open])")) {
            let in_summary = details
                .query_selector(":scope > summary")
                .ok()
                .flatten()
                .is_some_and(|summary| summary.contains(Some(element)));
            if !in_summary {
                return true;
            }
            from = details.parent_element();
        }
        false
    }

    /// An `inert` above the root does not count: a modal dialog escapes it.
    /// That goes for CSS `interactivity` too, so it is read no higher than the
    /// root.
    fn is_inert(root: &Element, element: &Element) -> bool {
        let by_attribute = element
            .closest("[inert]")
            .ok()
            .flatten()
            .is_some_and(|inert| root.contains(Some(&inert)));
        let up_to_root = std::iter::successors(Some(element.clone()), |from| {
            from.parent_element().filter(|_| from != root)
        });
        by_attribute || is_css_inert(up_to_root.filter_map(|from| computed(&from, "interactivity")))
    }

    fn radio(element: &HtmlElement, groups: &mut Vec<RadioGroup>) -> Option<Radio> {
        let input = element
            .dyn_ref::<HtmlInputElement>()
            .filter(|input| input.type_() == "radio" && !input.name().is_empty())?;
        // Its form owner, which a `form` attribute can set from outside the form.
        let key = (input.name(), input.form());
        let group = groups
            .iter()
            .position(|known| *known == key)
            .unwrap_or_else(|| {
                groups.push(key);
                groups.len() - 1
            });
        Some(Radio {
            group,
            checked: input.checked(),
        })
    }

    /// Focuses the element as Tab would: scrolled into view, and with a text
    /// field's text selected, as React's focus trap also does.
    fn move_to(element: &HtmlElement) {
        // A focus that throws leaves focus where it was, inside the root.
        if element.focus().is_ok()
            && let Some(input) = element.dyn_ref::<HtmlInputElement>()
        {
            input.select();
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn wrap_tab_is_unsupported_on_the_host() {
        assert!(wrap_tab(&ElementRef::host()).is_err_and(|e| e == Error::Unsupported));
    }
}
