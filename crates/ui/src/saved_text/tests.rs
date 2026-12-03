//! What a Tool's saved text reads and writes. The 300 ms pause cannot be waited
//! on here: the host has no timers, so a typed text is written at once, as it is
//! where `platform` cannot start one.

use std::cell::Cell;

use persist::{MemoryStore, ReadFailed, WriteFailed};

use super::*;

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
        let text = use_saved_text_in(KEY, store);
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
    store.remove(KEY);
    saving.flush();
    assert!(store.snapshot().is_empty(), "nothing held, nothing written");
}

/// A write that fails is swallowed (ADR-0032 §7) and kept, so the flush on
/// unmount or `pagehide` writes it once the store works again.
#[test]
fn a_failed_write_is_tried_again_by_the_next_flush() {
    struct Flaky {
        inner: MemoryStore,
        failing: Cell<bool>,
    }
    impl Store for Flaky {
        fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
            self.inner.get(key)
        }
        fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
            if self.failing.get() {
                Err(WriteFailed)
            } else {
                self.inner.set(key, text)
            }
        }
        fn remove(&self, key: &str) {
            self.inner.remove(key);
        }
    }
    let flaky = Rc::new(Flaky {
        inner: MemoryStore::default(),
        failing: Cell::new(true),
    });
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
    struct Closed;
    impl Store for Closed {
        fn get(&self, _: &str) -> Result<Option<String>, ReadFailed> {
            Err(ReadFailed)
        }
        fn set(&self, _: &str, _: &str) -> Result<(), WriteFailed> {
            Err(WriteFailed)
        }
        fn remove(&self, _: &str) {}
    }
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
