//! `platform`'s wasm32 paths, run in a headless browser by
//! `wasm-bindgen-test-runner` (docs/quality/gates.md → "Browser tests"). The
//! host has no browser, and its tests only see `Unsupported`.

#![cfg(target_arch = "wasm32")]

use platform::head::{self, Meta};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn the_title_is_written_to_the_document() {
    assert_eq!(head::set_title("browser test"), Ok(()));
    assert_eq!(
        web_sys::window()
            .and_then(|window| window.document())
            .map(|document| document.title()),
        Some("browser test".to_owned())
    );
}

#[wasm_bindgen_test]
fn a_meta_tag_is_added_once_and_then_edited_in_place() {
    let description = Meta::Name("description");
    assert_eq!(head::meta_content(description), Ok(None));

    assert_eq!(head::set_meta_content(description, "first"), Ok(()));
    assert_eq!(head::set_meta_content(description, "second"), Ok(()));

    assert_eq!(
        head::meta_content(description),
        Ok(Some("second".to_owned()))
    );
    let tags = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.query_selector_all("meta[name=description]").ok())
        .map(|tags| tags.length());
    assert_eq!(tags, Some(1));
}
