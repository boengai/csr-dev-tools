//! What the pipeline reads, runs and saves.

use super::*;

#[test]
fn it_opens_in_the_first_mode_with_nothing_saved_and_writes_nothing() {
    let store = saved(&[]);
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| {
        assert_eq!((codec.mode(), codec.source()), (0, String::new()));
        assert_eq!(codec.output(), Ok(Rc::from("")));
    });
    assert!(store.snapshot().is_empty(), "opening wrote something");
}

/// `main` reads the mode and its source on the first render.
#[test]
fn it_opens_in_the_saved_mode_and_runs_its_saved_source() {
    let store = saved(&[
        (MODE_KEY, r#""down""#),
        (SOURCE_KEYS[0], r#""not shown""#),
        (SOURCE_KEYS[1], r#""Saved TEXT""#),
    ]);
    let before = store.snapshot();
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| {
        assert_eq!(codec.mode(), 1);
        assert_eq!(codec.source(), "Saved TEXT");
        assert_eq!(codec.output(), Ok(Rc::from("saved text")));
    });
    assert_eq!(store.snapshot(), before, "opening wrote something");
}

/// The persistence journey: a mode the Tool does not have opens the first.
#[test]
fn a_saved_mode_the_tool_does_not_have_opens_the_first_with_its_source() {
    for damaged in [r#""sideways""#, "7", "null", "{bad", r#"["down"]"#, ""] {
        let store = saved(&[(MODE_KEY, damaged), (SOURCE_KEYS[0], r#""kept""#)]);
        let (vdom, codec) = mount(SAVING);
        vdom.in_runtime(|| {
            assert_eq!(codec.mode(), 0, "{damaged}");
            assert_eq!(codec.source(), "kept", "{damaged}");
        });
        assert_eq!(
            store.snapshot()[MODE_KEY],
            damaged,
            "the stored mode is left alone"
        );
        store.remove(MODE_KEY).unwrap();
    }
}

#[test]
fn a_saved_source_that_is_not_text_opens_empty() {
    saved(&[(SOURCE_KEYS[0], "42")]);
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| assert_eq!(codec.source(), ""));
}

#[test]
fn a_source_typed_is_saved_at_once_and_run() {
    let store = saved(&[]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        // The host has no timers, so the run is at once too.
        codec.input("hello \"world\"".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("HELLO \"WORLD\"")));
    });
    assert_eq!(
        store.snapshot()[SOURCE_KEYS[0]],
        r#""hello \"world\"""#,
        "a bare JSON string, as `main` writes it"
    );
    assert!(!store.snapshot().contains_key(MODE_KEY), "no mode switch");
}

#[test]
fn a_blank_source_is_the_empty_state_and_saved_blank() {
    let store = saved(&[(SOURCE_KEYS[0], r#""was""#)]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.input(" \n\t".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("")));
        assert_eq!(codec.source(), " \n\t");
    });
    assert_eq!(store.snapshot()[SOURCE_KEYS[0]], r#"" \n\t""#);
}

#[test]
fn a_source_the_mode_rejects_says_why() {
    saved(&[]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.switch(1);
        codec.input("hey!".to_owned());
        assert_eq!(codec.output(), Err("no bangs".to_owned()));
        codec.input("hey".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("hey")));
    });
}

/// A mode switch saves the mode, and each mode shows its own source.
#[test]
fn a_switch_saves_the_mode_and_brings_back_that_modes_source() {
    let store = saved(&[(SOURCE_KEYS[1], r#""Other SIDE""#)]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.input("mine".to_owned());
        codec.switch(1);
        assert_eq!(codec.mode(), 1);
        assert_eq!(codec.source(), "Other SIDE");
        assert_eq!(codec.output(), Ok(Rc::from("other side")));
        codec.switch(0);
        assert_eq!((codec.mode(), codec.source()), (0, "mine".to_owned()));
        assert_eq!(codec.output(), Ok(Rc::from("MINE")));
    });
    let after = store.snapshot();
    assert_eq!(after[MODE_KEY], r#""up""#);
    assert_eq!(after[SOURCE_KEYS[0]], r#""mine""#);
    assert_eq!(after[SOURCE_KEYS[1]], r#""Other SIDE""#, "untouched");
}

/// `main` reads the source again when the mode opens, so a change made since
/// (another tab, another Tool on the key) shows.
#[test]
fn a_switch_reads_the_source_saved_then() {
    let store = saved(&[(SOURCE_KEYS[1], r#""first""#)]);
    let (vdom, mut codec) = mount(SAVING);
    store.set(SOURCE_KEYS[1], r#""changed""#).unwrap();
    vdom.in_runtime(|| {
        codec.switch(1);
        assert_eq!(codec.source(), "changed");
    });
}

#[test]
fn a_switch_to_the_open_mode_does_nothing() {
    let store = saved(&[]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.input("x".to_owned());
        let before = store.snapshot();
        codec.switch(0);
        assert_eq!(codec.source(), "x");
        assert_eq!(store.snapshot(), before);
    });
}

/// The frame runs it when the Tool closes: the source goes, the mode stays,
/// and storage is left as it is.
#[test]
fn a_reset_clears_the_source_and_keeps_the_mode_and_what_is_saved() {
    let store = saved(&[]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.switch(1);
        codec.input("typed".to_owned());
        let before = store.snapshot();
        codec.reset();
        assert_eq!((codec.mode(), codec.source()), (1, String::new()));
        assert_eq!(codec.output(), Ok(Rc::from("")));
        assert_eq!(store.snapshot(), before);
    });
}

/// AES's plaintext and ciphertext are never written, under any key.
#[test]
fn a_mode_with_no_source_key_never_writes_its_source() {
    let store = saved(&[(SOURCE_KEYS[0], r#""not mine""#)]);
    let (vdom, mut codec) = mount(SECRET);
    vdom.in_runtime(|| {
        assert_eq!(codec.source(), "", "no saved source is restored");
        codec.input("secret".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("SECRET")));
        codec.switch(1);
        assert_eq!(codec.source(), "", "each mode starts empty");
        codec.input("more".to_owned());
        codec.switch(0);
        assert_eq!(codec.source(), "");
    });
    let after = store.snapshot();
    assert_eq!(after[MODE_KEY], r#""up""#, "the mode is saved");
    assert_eq!(after[SOURCE_KEYS[0]], r#""not mine""#, "no source written");
    assert_eq!(after.len(), 2);
}

#[test]
fn a_failure_of_the_field_is_the_output_whatever_the_source_holds() {
    saved(&[(SOURCE_KEYS[0], r#""fine""#)]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.fail("the editor did not load".to_owned());
        assert_eq!(codec.output(), Err("the editor did not load".to_owned()));
    });
}

/// A store that cannot be read or written, as the host's `localStorage` is,
/// leaves the Tool working in memory (ADR-0032 §7).
#[test]
fn a_store_that_cannot_be_read_or_written_leaves_the_tool_working() {
    let (vdom, mut codec) = mount_in(SAVING, super::super::saved::open_local);
    vdom.in_runtime(|| {
        assert_eq!((codec.mode(), codec.source()), (0, String::new()));
        codec.input("abc".to_owned());
        assert_eq!(codec.output(), Ok(Rc::from("ABC")));
        codec.switch(1);
        assert_eq!((codec.mode(), codec.source()), (1, String::new()));
        codec.switch(0);
        // The store took nothing, so the source typed is the one that comes back.
        assert_eq!((codec.mode(), codec.source()), (0, "abc".to_owned()));
    });
}

/// The shell renders on every keystroke, before the run: reading the output
/// then must not copy it.
#[test]
fn reading_the_output_shares_its_text_rather_than_copying_it() {
    saved(&[]);
    let (vdom, mut codec) = mount(SAVING);
    vdom.in_runtime(|| {
        codec.input("shared".to_owned());
        let (first, second) = (codec.output().unwrap(), codec.output().unwrap());
        assert_eq!(&*first, "SHARED");
        assert!(Rc::ptr_eq(&first, &second));
    });
}
