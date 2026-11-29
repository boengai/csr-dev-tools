//! The Dioxus app. For now it renders an empty shell: the smallest code the
//! Dioxus build, byte and CSP gates can judge (ADR-0036, amended).

mod ported_tools;

use dioxus::prelude::*;

fn main() {
    // Referenced so the linker keeps the stylesheet; dx then links it in the
    // static head (ADR-0034 §5).
    std::hint::black_box(&ui::STYLESHEET);
    // `#root`, not dx's default `#main`: src/index.css styles `#root`, and
    // index.html holds it, since a missing id renders into a detached element.
    LaunchBuilder::new()
        .with_cfg(dioxus::web::Config::new().rootname("root"))
        .launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        main { id: "app-shell", class: "flex-1" }
    }
}
