//! The frame's header on each kind of page.

use std::rc::Rc;

use dioxus::history::{History, MemoryHistory};
use dioxus::prelude::*;

use crate::App;
use crate::history::PathHistory;
use crate::test_dom::click::click;
use crate::test_dom::{Dom, ROOT};

fn at(url: &str) -> (VirtualDom, Dom) {
    let browser: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(url));
    let history: Rc<dyn History> = Rc::new(PathHistory::new(browser));
    let mut vdom = VirtualDom::new(App).with_root_context(history);
    let mut dom = Dom::new();
    vdom.rebuild(&mut dom);
    settle(&mut vdom, &mut dom);
    (vdom, dom)
}

fn settle(vdom: &mut VirtualDom, dom: &mut Dom) {
    for _ in 0..3 {
        vdom.render_immediate(dom);
    }
}

/// The header's links, by their accessible names.
fn links(dom: &Dom) -> Vec<String> {
    let header = dom.find(ROOT, "header").expect("the header is drawn");
    let mut nodes = vec![header];
    let mut names = Vec::new();
    while let Some(node) = nodes.pop() {
        if dom.describe(node) == "a" {
            names.extend(dom.attribute(node, "aria-label").map(str::to_owned));
        }
        nodes.extend(dom.elements(node).into_iter().rev());
    }
    names
}

#[test]
fn only_a_tools_page_links_back_home() {
    let (_, home) = at("/");
    assert_eq!(links(&home), ["GitHub repository"]);

    let (_, tool) = at("/tools/url-parser");
    assert_eq!(links(&tool), ["Back to home", "GitHub repository"]);
}

#[test]
fn the_menu_button_says_whether_the_drawer_is_open() {
    let (mut vdom, mut dom) = at("/");
    let button = dom.find(ROOT, "button").expect("the menu button is drawn");
    assert_eq!(
        dom.attribute(button, "aria-label"),
        Some("Toggle navigation")
    );
    assert_eq!(dom.attribute(button, "aria-expanded"), Some("false"));

    click(&vdom, &dom, button);
    settle(&mut vdom, &mut dom);
    assert_eq!(dom.attribute(button, "aria-expanded"), Some("true"));
}

/// The header reaches both sides of the screen, so it keeps its 1rem or the display
/// cutout's inset there, whichever is more. With no cutout that is 1rem.
#[test]
fn the_header_keeps_its_controls_clear_of_a_display_cutout() {
    let (_, dom) = at("/tools/url-parser");
    let header = dom.find(ROOT, "header").expect("the header is drawn");
    let classes = dom.attribute(header, "class").expect("its classes");
    for wanted in [
        "pl-[max(1rem,env(safe-area-inset-left))]",
        "pr-[max(1rem,env(safe-area-inset-right))]",
    ] {
        assert!(
            classes.split_whitespace().any(|class| class == wanted),
            "no {wanted} in {classes}"
        );
    }
}

/// The header pads itself by the top inset (the app installed to a home screen),
/// so its height is 3rem plus that inset: a fixed 3rem would lose the inset from
/// the buttons' room (#1128). With no inset it is 3rem.
#[test]
fn the_header_is_3rem_below_the_top_inset() {
    let (_, dom) = at("/tools/url-parser");
    let header = dom.find(ROOT, "header").expect("the header is drawn");
    let classes = dom.attribute(header, "class").expect("its classes");
    for wanted in [
        "h-[calc(3rem+var(--safe-area-inset-top))]",
        "pt-(--safe-area-inset-top)",
    ] {
        assert!(
            classes.split_whitespace().any(|class| class == wanted),
            "no {wanted} in {classes}"
        );
    }
}

#[test]
fn every_page_has_the_search_button() {
    for url in ["/", "/tools/url-parser"] {
        let (_, dom) = at(url);
        let header = dom.find(ROOT, "header").expect("the header is drawn");
        assert!(dom.button(header, "Search").is_some(), "{url}");
    }
}

#[test]
fn the_settings_button_says_whether_the_dialog_is_open() {
    let (mut vdom, mut dom) = at("/tools/url-parser");
    let header = dom.find(ROOT, "header").expect("the header is drawn");
    let button = *dom
        .elements(header)
        .iter()
        .flat_map(|&node| dom.elements(node))
        .collect::<Vec<_>>()
        .last()
        .expect("the header ends with the settings button");
    assert_eq!(dom.attribute(button, "aria-label"), Some("Settings"));
    assert_eq!(dom.attribute(button, "aria-haspopup"), Some("dialog"));
    assert_eq!(dom.attribute(button, "aria-expanded"), Some("false"));

    click(&vdom, &dom, button);
    settle(&mut vdom, &mut dom);
    assert_eq!(dom.attribute(button, "aria-expanded"), Some("true"));
}
