//! What a Tool's saved text reads and writes. The 300 ms pause cannot be waited
//! on here: the host has no timers, so a typed text is written at once, as it is
//! where `platform` cannot start one.

use std::cell::Cell;

use persist::MemoryStore;
use serde::{Deserialize, Serialize};

use super::*;
use crate::test_support::stores::{Closed, Flaky};

const KEY: &str = "csr-dev-tools-test";

thread_local! {
    /// The store the test's Tool saves in: each test runs on its own thread.
    static STORE: Rc<MemoryStore> = Rc::default();
}

fn store() -> Rc<dyn Store> {
    STORE.with(Rc::clone)
}

/// Where the test component leaves its text.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<SavedText>>>);

/// A mounted component that saves its text in [`STORE`] under [`KEY`].
fn mount(saved: Option<&str>) -> (VirtualDom, SavedText) {
    if let Some(saved) = saved {
        STORE.with(|store| store.set(KEY, saved).unwrap());
    }
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let text = use_saved_value_in::<String>(KEY, store);
        use_context::<Kept>().0.set(Some(text));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let text = kept.0.get().unwrap();
    (vdom, text)
}

fn written() -> Option<String> {
    STORE.with(|store| store.snapshot().get(KEY).cloned())
}

/// A text saved is the text the Tool starts with, and reading it writes nothing.
#[test]
fn the_text_saved_is_the_text_it_starts_with() {
    let (vdom, text) = mount(Some(r#""type Query { a: Int }""#));
    vdom.in_runtime(|| assert_eq!(text.get(), "type Query { a: Int }"));
    assert_eq!(written().as_deref(), Some(r#""type Query { a: Int }""#));
}

/// Nothing saved, a value that is not a string and one that is not JSON all
/// read as an empty text (ADR-0032), and none is overwritten by the reading.
#[test]
fn an_unreadable_value_is_an_empty_text_and_stays_as_it_is() {
    for saved in [None, Some("42"), Some("{}"), Some("not json")] {
        let (vdom, text) = mount(saved);
        vdom.in_runtime(|| assert_eq!(text.get(), ""));
        assert_eq!(written().as_deref(), saved);
    }
}

/// What is typed is kept, and written as a bare JSON string.
#[test]
fn typed_text_is_kept_and_written() {
    let (vdom, mut text) = mount(None);
    vdom.in_runtime(|| {
        text.typed("a \"quoted\"\nline".to_owned());
        assert_eq!(text.get(), "a \"quoted\"\nline");
    });
    assert_eq!(written().as_deref(), Some(r#""a \"quoted\"\nline""#));
}

/// A text the Tool sets is kept and written at once, an empty one too.
#[test]
fn set_text_is_kept_and_written_at_once() {
    let (vdom, mut text) = mount(Some(r#""old""#));
    vdom.in_runtime(|| {
        text.set("new".to_owned());
        assert_eq!(text.get(), "new");
        assert_eq!(written().as_deref(), Some(r#""new""#));
        text.set(String::new());
        assert_eq!(text.get(), "");
    });
    assert_eq!(written().as_deref(), Some(r#""""#));
}

/// The timer, the unmount and `pagehide` all flush: a text held since the last
/// write is written by the first, and the others find nothing.
#[test]
fn a_flush_writes_the_held_text_once() {
    let store = Rc::new(MemoryStore::default());
    let (saving, restored) = Saving::open(store.clone(), KEY);
    assert_eq!(restored, "");
    saving.hold("first".to_owned());
    saving.hold("second".to_owned());
    assert!(store.snapshot().is_empty(), "held, not written");
    saving.flush();
    assert_eq!(store.snapshot()[KEY], r#""second""#);
    store.remove(KEY).unwrap();
    saving.flush();
    assert!(store.snapshot().is_empty(), "nothing held, nothing written");
}

/// A write that fails is swallowed (ADR-0032 §7) and kept, so the flush on
/// unmount or `pagehide` writes it once the store works again.
#[test]
fn a_failed_write_is_tried_again_by_the_next_flush() {
    let flaky = Rc::new(Flaky::failing());
    let (saving, _) = Saving::open(flaky.clone(), KEY);
    saving.hold("kept".to_owned());
    saving.flush();
    assert!(flaky.inner.snapshot().is_empty());
    flaky.failing.set(false);
    saving.flush();
    assert_eq!(flaky.inner.snapshot()[KEY], r#""kept""#);
}

/// Storage that cannot be read starts the Tool on an empty text.
#[test]
fn unreadable_storage_starts_on_an_empty_text() {
    let (saving, text) = Saving::open(Rc::new(Closed), KEY);
    assert_eq!(text, "");
    saving.hold("x".to_owned());
    saving.flush();
}

/// Closing the Tool writes the text a timer had not yet written.
#[test]
fn closing_the_tool_writes_the_held_text() {
    let (vdom, text) = mount(None);
    vdom.in_runtime(|| text.saving.peek().hold("held when closed".to_owned()));
    assert_eq!(written(), None);
    drop(vdom);
    assert_eq!(written().as_deref(), Some(r#""held when closed""#));
}

/// A value of fields, as the Codec saves its five: a JSON object, in the order
/// the struct declares.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Fields {
    format: String,
    source: String,
}

/// Where the test component leaves its fields.
#[derive(Clone, Default)]
struct KeptFields(Rc<Cell<Option<SavedValue<Fields>>>>);

fn mount_fields(saved: Option<&str>) -> (VirtualDom, SavedValue<Fields>) {
    if let Some(saved) = saved {
        STORE.with(|store| store.set(KEY, saved).unwrap());
    }
    let kept = KeptFields::default();
    let mut vdom = VirtualDom::new(|| {
        let fields = use_saved_value_in::<Fields>(KEY, store);
        use_context::<KeptFields>().0.set(Some(fields));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let fields = kept.0.get().unwrap();
    (vdom, fields)
}

/// What is saved is laid over the defaults: a field that is absent or of the
/// wrong type takes its default, and reading writes nothing.
#[test]
fn saved_fields_are_laid_over_the_defaults() {
    for (saved, format, source) in [
        (r#"{"format":"hex","source":"0801"}"#, "hex", "0801"),
        (r#"{"source":"0801"}"#, "", "0801"),
        (r#"{"format":3,"source":"0801"}"#, "", "0801"),
        ("{}", "", ""),
        ("[]", "", ""),
        ("not json", "", ""),
    ] {
        let (vdom, fields) = mount_fields(Some(saved));
        let want = Fields {
            format: format.to_owned(),
            source: source.to_owned(),
        };
        vdom.in_runtime(|| assert_eq!(fields.get(), want, "{saved}"));
        assert_eq!(written().as_deref(), Some(saved), "{saved}");
    }
}

/// A write puts the fields back in the order the struct declares, keeps a
/// field the struct does not name, and happens at once when the Tool sets it.
#[test]
fn set_fields_are_written_at_once_and_keep_what_they_do_not_name() {
    let (vdom, mut fields) = mount_fields(Some(r#"{"source":"a","other":[1],"format":"hex"}"#));
    vdom.in_runtime(|| {
        fields.set(Fields {
            format: "binary".to_owned(),
            source: "b".to_owned(),
        });
        assert_eq!(fields.get().source, "b");
    });
    assert_eq!(
        written().as_deref(),
        Some(r#"{"source":"b","other":[1],"format":"binary"}"#)
    );
}

/// With nothing saved, the first write is the whole struct, in its order.
#[test]
fn fields_typed_with_nothing_saved_are_written_whole() {
    let (vdom, mut fields) = mount_fields(None);
    vdom.in_runtime(|| {
        fields.typed(Fields {
            format: "hex".to_owned(),
            source: "x".to_owned(),
        });
    });
    assert_eq!(
        written().as_deref(),
        Some(r#"{"format":"hex","source":"x"}"#)
    );
}
