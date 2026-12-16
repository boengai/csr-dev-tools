use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Mutation;
use dioxus::prelude::*;
use registry::{Category, TOOLS, ToolKey};

use super::overlay::{LazyPart, Part};
use super::picker::matching;
use super::*;
use crate::components::code_field::tests::settle;
use crate::primitives::toast::Toaster;
use crate::test_support::click::{click, with_clicks};
use crate::test_support::templates::Templates;

/// What a first render and what it sets off draw.
fn drawn(dom: &mut VirtualDom) -> Templates {
    let mut found = Templates::default();
    dom.rebuild(&mut found);
    for _ in 0..4 {
        dom.render_immediate(&mut found);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let work = std::pin::pin!(dom.wait_for_work());
        // Pending when it has nothing left to do, which is as good as ready.
        match std::future::Future::poll(work, &mut context) {
            std::task::Poll::Ready(()) | std::task::Poll::Pending => {}
        }
    }
    found
}

fn count<T: PartialEq<U>, U: ?Sized>(items: &[T], wanted: &U) -> usize {
    items.iter().filter(|item| **item == *wanted).count()
}

/// The widgets reach both sides of the screen, so the grid keeps its 1.5rem or
/// the display cutout's inset there, whichever is more. With no cutout that is 1.5rem.
#[test]
fn the_grid_keeps_the_widgets_clear_of_a_display_cutout() {
    let found = drawn(&mut VirtualDom::new(|| {
        rsx! {
            DashboardLoading {}
        }
    }));
    for wanted in [
        "pl-[max(1.5rem,env(safe-area-inset-left))]",
        "pr-[max(1.5rem,env(safe-area-inset-right))]",
    ] {
        assert!(
            found.has_class(wanted),
            "no {wanted}: {:?}",
            found.attributes
        );
    }
}

/// From 80rem up two rows of widgets and the header fill the screen. The header
/// is taller by the top inset (#1128), so each row is shorter by half of it.
#[test]
fn a_widget_gives_up_half_the_top_inset_so_two_rows_still_fit() {
    let found = drawn(&mut VirtualDom::new(|| {
        rsx! {
            DashboardLoading {}
        }
    }));
    let wanted = "laptop:h-[calc(50dvh-3.75rem-var(--safe-area-inset-top)/2)]";
    assert!(
        found.has_class(wanted),
        "no {wanted}: {:?}",
        found.attributes
    );
}

#[test]
fn the_loading_grid_has_a_robot_in_each_of_the_six_widgets() {
    let found = drawn(&mut VirtualDom::new(|| {
        rsx! {
            DashboardLoading {}
        }
    }));
    assert_eq!(count(&found.tags, &"section"), 6, "{:?}", found.tags);
    let robots = found
        .set
        .iter()
        .filter(|(name, value)| *name == "alt" && value == "robot")
        .count();
    assert_eq!(robots, 6, "{:?}", found.set);
}

/// Stands for a Tool's view: its key, as text.
fn view(tool: ToolKey) -> Option<Element> {
    (!tool.as_str().is_empty()).then(|| rsx! { "view of {tool.as_str()}" })
}

fn dashboard() -> Element {
    use_context_provider(Dashboard::unopened);
    rsx! {
        LazyDashboard { views: ToolViews(view) }
    }
}

fn listeners(edits: &[Mutation]) -> Vec<dioxus::core::ElementId> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "click" => Some(*id),
            _ => None,
        })
        .collect()
}

fn texts(edits: &[Mutation]) -> Vec<&str> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                Some(value.as_str())
            }
            _ => None,
        })
        .collect()
}

/// With nothing saved, the six widgets hold `main`'s six Tools. A closed one
/// offers to add; the picker names its widget, and a pick fills it.
#[test]
fn a_closed_widget_is_filled_again_from_the_picker() {
    let mut dom = VirtualDom::new(dashboard);
    let mut first = dom.rebuild_to_vec().edits;
    first.extend(settle(&mut dom));
    let shown = texts(&first);
    for tool in [
        "json-formatter",
        "uuid-generator",
        "base64-codec",
        "jwt-decoder",
        "unix-timestamp",
        "regex-tester",
    ] {
        let view = format!("view of {tool}");
        assert!(shown.contains(&view.as_str()), "{shown:?}");
    }

    with_clicks(|| {
        // Each tile's close dot, in the order the widgets are drawn.
        let closes = listeners(&first);
        assert_eq!(closes.len(), 6, "a close dot for each widget");
        let closed = click(&mut dom, closes[0]);
        let add = listeners(&closed);
        assert_eq!(add.len(), 1, "the add button takes the tile's place");

        let opened = click(&mut dom, add[0]);
        let shown = texts(&opened);
        assert!(shown.contains(&"Select App for Widget#1"), "{shown:?}");
        // A button for each Tool, and the dialog's own three listeners, so
        // the one in the middle is a Tool's.
        let choices = listeners(&opened);
        assert_eq!(choices.len(), TOOLS.len() + 3);

        let picked = click(&mut dom, choices[choices.len() / 2]);
        let shown = texts(&picked);
        assert!(
            shown.iter().any(|text| text.starts_with("view of ")),
            "{shown:?}"
        );
    });
}

#[test]
fn the_picker_finds_a_tool_by_its_name_or_its_key_within_its_category() {
    let found = |category, query: &str| -> Vec<&str> {
        matching(category, query)
            .iter()
            .map(|tool| tool.key.as_str())
            .collect()
    };
    let of_uuid = ToolKey::UuidGenerator.tool().category;
    assert_eq!(found(of_uuid, "uuid gen"), ["uuid-generator"]);
    assert_eq!(found(of_uuid, "uuid-gen"), ["uuid-generator"]);
    assert_eq!(found(of_uuid, "no such tool"), Vec::<&str>::new());
    let other = if of_uuid == Category::Css {
        Category::Code
    } else {
        Category::Css
    };
    assert_eq!(found(other, "uuid"), Vec::<&str>::new());
}

#[test]
fn the_palette_lists_every_tool_in_the_registrys_order() {
    let ids: Vec<&str> = palette::items().iter().map(|item| item.id).collect();
    let keys: Vec<&str> = TOOLS.iter().map(|tool| tool.key.as_str()).collect();
    assert_eq!(ids, keys);
}

#[derive(Clone, Default)]
struct Asked(Rc<Cell<u32>>);

/// A module that fails to download is not a control that does nothing.
#[test]
fn a_part_that_fails_to_download_says_so_and_asks_to_close() {
    fn app() -> Element {
        let asked = use_context::<Asked>();
        rsx! {
            LazyPart {
                part: Part::Broken,
                open: true,
                on_close: move |()| asked.0.set(asked.0.get() + 1),
            }
            Toaster {}
        }
    }
    let asked = Asked::default();
    let found = drawn(&mut VirtualDom::new(app).with_root_context(asked.clone()));
    assert_eq!(asked.0.get(), 1);
    assert!(
        found
            .written
            .iter()
            .any(|text| text == Part::Broken.failure()),
        "{:?}",
        found.written
    );
}

#[derive(Clone, Routable, PartialEq)]
enum Shows {
    #[route("/")]
    Drawer {},
}

#[component]
fn Drawer() -> Element {
    rsx! {
        LazySidebar { open: true, on_close: move |()| {} }
    }
}

#[test]
fn the_drawer_links_home_and_to_every_tool_under_its_category() {
    fn app() -> Element {
        rsx! {
            Router::<Shows> {}
        }
    }
    let found = drawn(&mut VirtualDom::new(app));
    assert!(found.tags.contains(&"nav"), "{:?}", found.tags);
    let links: Vec<&str> = found
        .set
        .iter()
        .filter(|(name, _)| *name == "href")
        .map(|(_, to)| to.as_str())
        .collect();
    assert_eq!(links.len(), TOOLS.len() + 1, "{links:?}");
    assert!(links.contains(&"/tools/uuid-generator"), "{links:?}");
    assert!(links.contains(&"/"), "{links:?}");
}

mod open_tools;
