//! The `markup` output: what the pane shows before the bridge answers, when it
//! cannot, and that nothing but sanitised markup is ever written as HTML.
//!
//! The host has no browser, so no bridge loads and no markup is sanitised
//! here: a [`SanitizedMarkup`] with content is made by the bridge in a browser,
//! which is where the shown markup is checked (the PR's proof).

use std::future::Future;
use std::task::{Context, Poll, Waker};

use super::*;
use crate::shells::transformer::Draw;
use crate::shells::transformer::kind::{Kind, LightMarkup, Markup};
use crate::test_support::templates::Templates;

mod shell;
mod sources;

/// Markup that would run script if it reached the page as it is.
pub(in crate::shells::transformer::markup) const PAYLOAD: &str =
    "<img src=x onerror=alert(1)><script>pwn()</script>";

/// What a render wrote: the templates it loaded and the edits it made.
pub(in crate::shells::transformer::markup) struct Drawn(pub(super) Templates);

impl Drawn {
    /// Draws `draw` over one row holding `raw` (none for an empty `raw`, as
    /// the shell keeps none for an error or a blank source): what the first
    /// render writes, and what the turns that settle it write.
    pub(in crate::shells::transformer::markup) fn of(draw: Draw, raw: &str) -> (Self, Self) {
        let rows: Rc<[Field]> = if raw.is_empty() {
            Rc::from([])
        } else {
            Rc::from([Field::new("", raw)])
        };
        let mut dom = VirtualDom::new_with_props(
            move |rows: Rc<[Field]>| draw("Preview", "Type something", &rows),
            rows,
        );
        let (mut first, mut settled) = (Templates::default(), Templates::default());
        dom.rebuild(&mut first);
        let mut context = Context::from_waker(Waker::noop());
        for _ in 0..4 {
            dom.render_immediate(&mut settled);
            match std::pin::pin!(dom.wait_for_work()).poll(&mut context) {
                Poll::Ready(()) | Poll::Pending => {}
            }
        }
        (Self(first), Self(settled))
    }

    /// The attribute `name`, fixed or set, in the order it was written.
    pub(in crate::shells::transformer::markup) fn attribute(&self, name: &str) -> Vec<String> {
        let fixed = self.0.attributes.iter().filter(|(set, _)| *set == name);
        let set = self.0.set.iter().filter(|(set, _)| *set == name);
        fixed
            .map(|(_, value)| (*value).to_owned())
            .chain(set.map(|(_, value)| value.clone()))
            .filter(|value| value != "none")
            .collect()
    }

    /// The text of the page: what its templates hold and what edits wrote.
    pub(in crate::shells::transformer::markup) fn texts(&self) -> Vec<String> {
        let fixed = self.0.texts.iter().map(|text| (*text).to_owned());
        fixed.chain(self.0.written.iter().cloned()).collect()
    }

    /// Everything the render wrote, as one string: an attribute, a text, a
    /// name. Markup that reached the page by any route is in it.
    pub(in crate::shells::transformer::markup) fn everything(&self) -> String {
        format!(
            "{:?}",
            (
                &self.0.texts,
                &self.0.attributes,
                &self.0.set,
                &self.0.written
            )
        )
    }
}

/// The markup the host's bridge makes: it cannot load, so the only markup it
/// makes is the empty markup it returns for no input, without loading.
fn empty_markup() -> SanitizedMarkup {
    let mut sanitising = std::pin::pin!(sanitize_markup("", ""));
    match sanitising
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(Ok(markup)) => markup,
        _ => unreachable!("the host sanitises empty markup at once"),
    }
}

/// A source with no markup shows the Tool's placeholder, and Copy cannot be
/// pressed. No markup is written, and no bridge asked: the placeholder is a
/// box of its own, and `data-has-value` is not there.
#[test]
fn no_markup_shows_the_placeholder() {
    for draw in [Markup::DRAW, LightMarkup::DRAW] {
        let (first, settled) = Drawn::of(draw, "");
        assert!(first.texts().contains(&"Type something".to_owned()));
        assert!(first.texts().contains(&"Preview".to_owned()));
        assert_eq!(first.attribute("disabled"), ["true"]);
        assert_eq!(first.attribute("data-has-value"), Vec::<String>::new());
        assert_eq!(first.attribute("data-output-kind"), ["markup"]);
        assert_eq!(
            first.attribute("data-slot"),
            ["tool-output", "output-placeholder"]
        );
        assert_eq!(
            first.attribute("dangerous_inner_html"),
            Vec::<String>::new()
        );
        assert!(
            settled.texts().is_empty(),
            "nothing is pending: {:?}",
            settled.texts()
        );
    }
}

/// The bridge has not answered: the pane says it is preparing, shows none of
/// the Tool's markup, and Copy cannot be pressed.
#[test]
fn markup_waiting_for_the_bridge_is_not_shown() {
    let (first, _) = Drawn::of(Markup::DRAW, PAYLOAD);
    assert_eq!(first.texts(), ["Preparing the preview…", "Preview"]);
    assert_eq!(first.attribute("role"), ["status"]);
    assert_eq!(first.attribute("aria-busy"), ["true"]);
    assert_eq!(first.attribute("disabled"), ["true"]);
    assert_eq!(first.attribute("data-has-value"), Vec::<String>::new());
    assert_eq!(
        first.attribute("dangerous_inner_html"),
        Vec::<String>::new()
    );
    assert!(
        !first.everything().contains("onerror"),
        "{first:?}",
        first = first.everything()
    );
    assert!(!first.everything().contains("<script"));
}

/// The bridge cannot load: an error takes the preview's place, with the
/// reason, as an alert, and the Tool's markup is nowhere in the page. Copy
/// cannot be pressed.
#[test]
fn markup_whose_bridge_fails_shows_an_error_and_never_the_markup() {
    let (_, settled) = Drawn::of(Markup::DRAW, PAYLOAD);
    let everything = settled.everything();
    assert!(
        settled
            .texts()
            .iter()
            .any(|text| text.contains("The preview could not be made")),
        "{everything}"
    );
    assert_eq!(settled.attribute("role"), ["alert"]);
    assert_eq!(settled.attribute("data-slot"), ["output-error"]);
    assert_eq!(
        settled.attribute("dangerous_inner_html"),
        Vec::<String>::new()
    );
    assert!(!everything.contains("onerror"), "{everything}");
    assert!(!everything.contains("<script"), "{everything}");
    assert!(!everything.contains("pwn"), "{everything}");
}

#[test]
fn a_failure_is_shown_only_once_the_run_is_over() {
    let failed = Some(Err(BridgeError::Load("offline".to_owned())));
    assert_eq!(preview(failed.as_ref(), false), Preview::Pending);
    assert_eq!(
        preview(failed.as_ref(), true),
        Preview::Failed(&BridgeError::Load("offline".to_owned()))
    );
    assert_eq!(preview(None, false), Preview::Pending);
    assert_eq!(preview(None, true), Preview::Pending);
}

/// What the last run made is kept while the next is pending: it was sanitised.
#[test]
fn an_earlier_answer_stays_while_the_next_is_pending() {
    let made = Some(Ok(empty_markup()));
    let Some(Ok(markup)) = &made else {
        unreachable!("made above")
    };
    assert_eq!(preview(made.as_ref(), false), Preview::Ready(markup));
    assert_eq!(preview(made.as_ref(), true), Preview::Ready(markup));
}

/// What is drawn for the markup the bridge made: a pane whose host holds no
/// child of its own, because the markup is written into the host's shadow
/// root in the browser (the PR's proof) and is never an attribute or a node
/// the page owns. The host can make only the empty markup, so this checks the
/// pane around it.
#[test]
fn the_sanitised_markup_is_drawn_in_a_host_with_no_html_of_its_own() {
    for (light, ground, text) in [
        (false, "bg-gray-950", "prose prose-invert"),
        (true, "bg-white", "prose"),
    ] {
        let mut written = Templates::default();
        VirtualDom::new_with_props(
            move |(markup, light): (SanitizedMarkup, bool)| {
                rsx! {
                    Shown { markup, light }
                }
            },
            (empty_markup(), light),
        )
        .rebuild(&mut written);
        let drawn = Drawn(written);
        assert_eq!(
            drawn.attribute("dangerous_inner_html"),
            Vec::<String>::new()
        );
        assert_eq!(drawn.attribute("data-slot"), ["markup-preview"]);
        let classes = drawn.attribute("class");
        assert!(classes[0].contains(ground), "{classes:?}");
        assert!(classes[0].contains("[contain:paint]"), "{classes:?}");
        assert!(classes[1].starts_with(text), "{classes:?}");
    }
}
