//! The Tool's entry, and where its tests are.

use super::*;

mod codec_cases;
mod page;
mod read_cases;
mod state_cases;
mod upload_cases;
mod view_cases;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    thread_local! {
        static DRAWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    fn app() -> Element {
        DRAWN.with(|drawn| drawn.set(ProtobufCodecEntry(()).into_element().is_ok()));
        VNode::empty()
    }
    VirtualDom::new(app).rebuild_in_place();
    assert!(DRAWN.with(std::cell::Cell::get));
}

/// `main`'s e2e sample.
pub(crate) const PERSON: &str = r#"syntax = "proto3";

message Person {
  string name = 1;
  int32 age = 2;
  bool active = 3;
}"#;

pub(crate) const PERSON_JSON: &str = r#"{"name": "Alice", "age": 30, "active": true}"#;
