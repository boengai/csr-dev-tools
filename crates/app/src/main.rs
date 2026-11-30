//! The Dioxus app: for now the router in an otherwise empty shell.

mod head;
mod history;
mod pages;
mod ported_tools;
mod route;

use std::rc::Rc;

use dioxus::prelude::*;
use dioxus::web::WebHistory;

use crate::head::Metas;
use crate::history::PathHistory;
use crate::route::Route;

fn main() {
    // Referenced so the linker keeps the stylesheet; dx then links it in the
    // static head (ADR-0034 §5).
    std::hint::black_box(&ui::STYLESHEET);
    // Named so `platform` is linked: dx then ships the Engine bridges its
    // asset!() calls name.
    std::hint::black_box(&platform::bridges::PROBE);
    // `#root`, not dx's default `#main`: src/index.css styles `#root`, and
    // index.html holds it, since a missing id renders into a detached element.
    LaunchBuilder::new()
        .with_cfg(
            dioxus::web::Config::new()
                .rootname("root")
                .history(Rc::new(PathHistory::new(Rc::new(WebHistory::default())))),
        )
        .launch(App);
}

#[component]
fn App() -> Element {
    // Read here, above every page, so no page has edited the head yet.
    use_context_provider(Metas::read);
    rsx! {
        // `isolate` is a class React never uses: the CSP run checks it, to prove
        // Tailwind scans the Rust sources.
        main { id: "app-shell", class: "isolate", Router::<Route> {} }
    }
}
