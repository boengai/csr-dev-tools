use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::NoOpMutations;

use super::*;
use crate::frame::presentation::{ToolPresentation, use_tool_presentation};
use crate::primitives::stand_in::StandInBrowser;

/// What the page and the Tool's body saw, in order.
#[derive(Clone, Default)]
struct Log(Rc<RefCell<Vec<&'static str>>>);

impl Log {
    fn add(&self, line: &'static str) {
        self.0.borrow_mut().push(line);
    }

    fn take(&self) -> Vec<&'static str> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

/// A Tool's body: says when it mounts, what presentation it sees, and when
/// it goes.
#[component]
fn Body() -> Element {
    let log = use_context::<Log>();
    let presentation = use_tool_presentation();
    use_hook(|| {
        log.add(match presentation {
            ToolPresentation::Dialog => "body sees dialog",
            ToolPresentation::Page { .. } => "body sees page",
        });
    });
    use_drop(move || log.add("body gone"));
    rsx! { "the body" }
}

#[derive(Clone, Default)]
struct Shown(Rc<Cell<bool>>);

/// Runs the effects, and the renders they ask for.
fn settle(dom: &mut VirtualDom) {
    for _ in 0..3 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn mount(app: fn() -> Element) -> (VirtualDom, Log, Shown) {
    let (log, shown) = (Log::default(), Shown::default());
    shown.0.set(true);
    let mut dom = VirtualDom::new(app)
        .with_root_context(log.clone())
        .with_root_context(shown.clone());
    dom.rebuild_in_place();
    settle(&mut dom);
    (dom, log, shown)
}

fn tile() -> Element {
    rsx! {
        ToolFrame { title: "Hashes", triggers: vec!["Hash It"], Body {} }
    }
}

#[test]
fn on_the_dashboard_the_body_waits_for_the_dialog_to_open() {
    let (_dom, log, _) = mount(tile);
    assert_eq!(log.take(), Vec::<&str>::new());
}

fn resettable_tile() -> Element {
    let log = use_context::<Log>();
    rsx! {
        ToolFrame {
            title: "Hashes",
            triggers: vec!["Hash It"],
            on_reset: move |()| log.add("input cleared"),
            Body {}
        }
    }
}

#[test]
fn a_dismissed_dialog_clears_the_input_once_after_its_exit() {
    let browser = StandInBrowser::default();
    let log = Log::default();
    let mut dom = VirtualDom::new(resettable_tile)
        .with_root_context(log.clone())
        .with_root_context(browser.clone());
    dom.rebuild_in_place();
    settle(&mut dom);

    browser.press_first_trigger(&dom);
    settle(&mut dom);
    browser.dialog_mounted(&dom);
    settle(&mut dom);
    assert_eq!(log.take(), ["body sees dialog"]);

    browser.user_dismisses(&dom);
    settle(&mut dom);
    assert_eq!(
        log.take(),
        Vec::<&str>::new(),
        "cleared now, the dialog would blank while it fades"
    );

    browser.exit_ends(&dom);
    settle(&mut dom);
    let mut after_exit = log.take();
    after_exit.sort_unstable();
    assert_eq!(after_exit, ["body gone", "input cleared"]);

    // The timeout after the transitionend, or the other way round.
    browser.exit_ends(&dom);
    settle(&mut dom);
    assert_eq!(log.take(), Vec::<&str>::new());
}

/// A page that takes the frame's reset, as `app`'s Tool route will, and
/// removes the frame when `Shown` says so.
fn page() -> Element {
    let log = use_context::<Log>();
    let shown = use_context::<Shown>();
    let registered = log.clone();
    let register_reset = use_callback(move |reset: Option<EventHandler<()>>| match reset {
        Some(reset) => {
            registered.add("reset registered");
            reset.call(());
        }
        None => registered.add("reset unregistered"),
    });
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        if shown.0.get() {
            ToolFrame {
                title: "Hashes",
                triggers: vec!["Hash It"],
                on_reset: move |()| log.add("input cleared"),
                Body {}
            }
        }
    }
}

#[test]
fn on_its_page_the_tool_renders_inline_and_its_children_see_dialog_again() {
    let (_dom, log, _) = mount(page);
    let seen = log.take();
    assert!(seen.contains(&"body sees dialog"), "{seen:?}");
}

#[test]
fn on_its_page_the_frame_hands_its_reset_to_the_page_and_takes_it_back() {
    let (mut dom, log, shown) = mount(page);
    assert_eq!(
        log.take(),
        ["body sees dialog", "reset registered", "input cleared"]
    );

    shown.0.set(false);
    dom.mark_dirty(ScopeId::APP);
    settle(&mut dom);
    let mut gone = log.take();
    gone.sort_unstable();
    assert_eq!(gone, ["body gone", "reset unregistered"]);
}

/// The trigger a Codec renames when its mode changes is the one focus comes
/// back to, so the rename may not replace the button.
#[test]
fn a_trigger_renamed_stays_the_same_button() {
    use dioxus::core::Mutation;

    let label = Rc::new(Cell::new("URL Encode"));
    let mut dom = VirtualDom::new(|| {
        let label = use_context::<Rc<Cell<&'static str>>>();
        rsx! {
            ToolFrame { title: "Codec", triggers: vec![label.get()], Body {} }
        }
    })
    .with_root_context(label.clone())
    .with_root_context(Log::default());
    dom.rebuild_in_place();
    label.set("URL Decode");
    dom.mark_dirty(ScopeId::APP);
    let edits = dom.render_immediate_to_vec().edits;
    assert!(
        edits
            .iter()
            .any(|edit| matches!(edit, Mutation::SetText { value, .. } if value == "URL Decode")),
        "the label was not renamed: {edits:?}"
    );
    assert!(
        !edits.iter().any(|edit| matches!(
            edit,
            Mutation::Remove { .. }
                | Mutation::ReplaceWith { .. }
                | Mutation::CreateTextNode { .. }
        )),
        "the button was replaced: {edits:?}"
    );
}
