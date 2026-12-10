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

/// What `open_tools` says, as the text a render of it draws, one Tool a line.
/// `open` loads the layout first, as the home page does; `change` is a widget
/// closed (`None`) or given a Tool.
fn open_tools_drawn(open: bool, change: Option<(u32, Option<ToolKey>)>) -> Vec<String> {
    #[component]
    fn Listed(open: bool, change: Option<(u32, Option<ToolKey>)>) -> Element {
        use_context_provider(Dashboard::unopened);
        let dashboard = if open {
            layout::use_dashboard()
        } else {
            use_context::<Dashboard>()
        };
        use_hook(|| {
            if let Some((position, tool)) = change {
                dashboard.set(position, tool);
            }
        });
        rsx! {
            for tool in dashboard.open_tools() {
                "open {tool.as_str()}"
            }
        }
    }
    let mut dom = VirtualDom::new_with_props(Listed, ListedProps { open, change });
    let drawn = dom.rebuild_to_vec().edits;
    texts(&drawn).into_iter().map(str::to_owned).collect()
}

#[test]
fn the_open_tools_are_the_saved_layouts_in_position_order() {
    let defaults: Vec<String> = DEFAULTS
        .iter()
        .map(|tool| format!("open {}", tool.as_str()))
        .collect();
    assert_eq!(open_tools_drawn(true, None), defaults);

    // A closed widget is no open Tool, and the others keep their order.
    let mut without_first = defaults.clone();
    without_first.remove(0);
    assert_eq!(open_tools_drawn(true, Some((0, None))), without_first);

    // A Tool put in a widget takes that widget's place in the order, not its key's.
    let mut replaced = defaults;
    replaced[2] = "open hash-generator".to_owned();
    assert_eq!(
        open_tools_drawn(true, Some((2, Some(ToolKey::HashGenerator)))),
        replaced
    );
}

/// A list that reads `open_tools` follows the layout: it is drawn again when a
/// widget closes after it was first drawn.
#[test]
fn a_drawn_list_of_open_tools_follows_the_layout() {
    #[component]
    fn Count() -> Element {
        use_context_provider(Dashboard::unopened);
        let dashboard = layout::use_dashboard();
        use_effect(move || dashboard.set(0, None));
        rsx! { "{dashboard.open_tools().len()} open" }
    }
    let found = drawn(&mut VirtualDom::new(Count));
    let position = |wanted: &str| found.written.iter().position(|text| text == wanted);
    let six = position("6 open");
    let five = position("5 open");
    assert!(
        six.is_some() && five.is_some() && six < five,
        "{:?}",
        found.written
    );
}

#[test]
fn no_tool_is_open_until_the_home_page_loads_the_layout() {
    assert_eq!(open_tools_drawn(false, None), Vec::<String>::new());
}

#[test]
fn the_default_layout_is_one_tool_for_each_of_the_six_widgets() {
    assert_eq!(DEFAULTS.len(), widgets::WIDGETS as usize);
    let keys: std::collections::BTreeSet<&str> = DEFAULTS.iter().map(|t| t.as_str()).collect();
    assert_eq!(keys.len(), DEFAULTS.len(), "no Tool twice");
}
