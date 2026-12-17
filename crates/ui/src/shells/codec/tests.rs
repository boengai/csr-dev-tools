//! The pipeline a Codec Tool runs, and what the shell draws for its modes.

mod checkbox;
mod controls;
mod drawing;
mod later;
mod linked;
mod noted;
mod password;
mod pipeline;
mod stale;
mod switching;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use persist::{MemoryStore, Store};
use registry::StorageKey;

use super::mode::{CodecMode, CodecProps};
use super::run::{Codec, use_codec};
use super::saved::{Open, Opening};

thread_local! {
    /// The store a test's Tool saves in: each test runs on its own thread.
    pub(super) static STORE: Rc<MemoryStore> = Rc::default();
    /// The mode the page's link names: none, unless the test says.
    static LINKED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What a test's Tool opens with.
fn open_test() -> Opening {
    Opening {
        store: STORE.with(Rc::clone),
        linked: LINKED.with_borrow(Clone::clone),
    }
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a mode's conversion is a function of this type"
)]
fn upper(source: &str) -> Result<String, String> {
    Ok(source.to_uppercase())
}

fn lower(source: &str) -> Result<String, String> {
    if source.contains('!') {
        Err("no bangs".to_owned())
    } else {
        Ok(source.to_lowercase())
    }
}

const KEYS: [StorageKey; 2] = [
    StorageKey::URL_ENCODER_ENCODE_SOURCE,
    StorageKey::URL_ENCODER_DECODE_SOURCE,
];
const MODE_KEY: &str = "csr-dev-tools-url-encoder-mode";
const SOURCE_KEYS: [&str; 2] = [
    "csr-dev-tools-url-encoder-encode-source",
    "csr-dev-tools-url-encoder-decode-source",
];

const fn mode(
    key: &'static str,
    source_key: Option<StorageKey>,
    convert: super::Convert,
) -> CodecMode {
    CodecMode {
        key,
        label: key,
        source_label: "Source",
        source_placeholder: "a source",
        result_label: "Result",
        result_placeholder: "a result",
        source_key,
        convert,
    }
}

/// Two modes, each saving its source.
const SAVING: &[CodecMode] = &[
    mode("up", Some(KEYS[0]), upper),
    mode("down", Some(KEYS[1]), lower),
];

/// Two modes that save no source, as AES's.
const SECRET: &[CodecMode] = &[mode("up", None, upper), mode("down", None, lower)];

fn props(modes: &'static [CodecMode]) -> CodecProps {
    CodecProps {
        description: None,
        mode_key: StorageKey::URL_ENCODER_MODE,
        modes,
    }
}

/// Where the test component leaves its `Codec`.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Codec>>>);

/// A `Codec` of `modes`, in a mounted component.
fn mount(modes: &'static [CodecMode]) -> (VirtualDom, Codec) {
    mount_in(modes, open_test)
}

/// [`mount`] for a Tool that saves where `open` says.
fn mount_in(modes: &'static [CodecMode], open: Open) -> (VirtualDom, Codec) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let modes = use_context::<&'static [CodecMode]>();
        let codec = use_codec(props(modes), use_context::<Open>(), "");
        use_context::<Kept>().0.set(Some(codec));
        rsx! {}
    })
    .with_root_context(kept.clone())
    .with_root_context(modes)
    .with_root_context(open);
    vdom.rebuild_in_place();
    let codec = kept.0.get().unwrap();
    (vdom, codec)
}

/// Saves `text` under `key`, as a Tool that was closed left it.
fn saved(entries: &[(&str, &str)]) -> Rc<MemoryStore> {
    let store = STORE.with(Rc::clone);
    for (key, text) in entries {
        store.set(key, text).unwrap();
    }
    store
}
