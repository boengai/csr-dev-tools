//! What `Dashboard::open_tools` says, and the default layout it starts from.

use super::*;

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
