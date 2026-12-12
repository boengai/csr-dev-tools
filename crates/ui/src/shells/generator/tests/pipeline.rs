//! What the pipeline reads, generates and saves.

use super::*;

#[test]
fn it_opens_on_the_defaults_and_generates_nothing_until_asked() {
    let store = STORE.with(Rc::clone);
    let (vdom, generator) = mount();
    vdom.in_runtime(|| {
        assert_eq!(generator.options(), Bag::default());
        assert_eq!(generator.output(), None);
    });
    assert_eq!(RUNS.with(Cell::get), 0, "the tile alone generated");
    assert!(store.snapshot().is_empty(), "opening wrote something");
}

#[test]
fn it_opens_on_the_options_saved_and_writes_nothing() {
    let store = saved(r#"{"shout":true,"times":3}"#);
    let before = store.snapshot();
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        assert_eq!(
            generator.options(),
            Bag {
                shout: true,
                times: 3
            }
        );
        generator.generate();
        assert_eq!(generator.output(), Some(Ok(words(&["HI", "HI", "HI"]))));
    });
    assert_eq!(store.snapshot(), before, "opening wrote something");
}

/// The persistence journey: a part that is not as the Tool declares it takes
/// its default, and the rest is kept.
#[test]
fn a_part_that_is_damaged_or_absent_takes_its_default() {
    for (text, want) in [
        ("{}", Bag::default()),
        (r#"{"times":"many"}"#, Bag::default()),
        (
            r#"{"shout":1,"times":5}"#,
            Bag {
                shout: false,
                times: 5,
            },
        ),
        ("[1]", Bag::default()),
        ("{bad", Bag::default()),
    ] {
        saved(text);
        let (vdom, generator) = mount();
        vdom.in_runtime(|| assert_eq!(generator.options(), want, "{text}"));
    }
}

#[test]
fn generating_runs_the_tool_on_the_options_now() {
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        generator.generate();
        assert_eq!(generator.output(), Some(Ok(words(&["hi", "hi"]))));
        generator.generate();
    });
    assert_eq!(RUNS.with(Cell::get), 2, "Generate runs the Tool again");
}

/// `setFieldsImmediate`: the options are saved at once, and the Tool runs.
#[test]
fn an_option_set_is_saved_at_once_and_generates_again() {
    let store = saved(r#"{"times":2,"shout":false,"kept":"as it was"}"#);
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        generator.set_options(replace(Bag {
            shout: true,
            times: 2,
        }));
        assert_eq!(
            generator.options(),
            Bag {
                shout: true,
                times: 2
            }
        );
        assert_eq!(generator.output(), Some(Ok(words(&["HI", "HI"]))));
    });
    assert_eq!(
        store.snapshot()[KEY],
        r#"{"times":2,"shout":true,"kept":"as it was"}"#,
        "the stored order and the parts the Tool does not name are kept"
    );
}

/// A slider's number box sets the value it holds when it loses focus: the
/// passwords on show stay the ones the person was looking at.
#[test]
fn options_set_to_what_they_already_are_change_nothing() {
    let store = saved("{}");
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        generator.generate();
        let runs = RUNS.with(Cell::get);
        let written = store.snapshot();
        generator.set_options(replace(Bag::default()));
        assert_eq!(RUNS.with(Cell::get), runs, "the Tool ran again");
        assert_eq!(store.snapshot(), written, "something was written");
        generator.set_options(replace(Bag {
            shout: true,
            ..Bag::default()
        }));
        assert_eq!(RUNS.with(Cell::get), runs + 1);
    });
}

/// Two changes made before a redraw both hold: each is run on the options in
/// use, not on the ones the first was drawn with.
#[test]
fn two_edits_before_a_redraw_both_hold() {
    let store = saved("{}");
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        generator.set_options(Box::new(|bag: &mut Bag| bag.times = 5));
        generator.set_options(Box::new(|bag: &mut Bag| bag.shout = true));
        assert_eq!(
            generator.options(),
            Bag {
                shout: true,
                times: 5
            }
        );
        assert_eq!(generator.output(), Some(Ok(words(&["HI"; 5]))));
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":5}"#);
}

#[test]
fn options_the_tool_rejects_are_its_error_and_are_still_saved() {
    let store = saved("{}");
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        generator.set_options(replace(Bag {
            shout: false,
            times: 0,
        }));
        assert_eq!(
            generator.output(),
            Some(Err("Say it at least once".to_owned()))
        );
        generator.set_options(replace(Bag {
            shout: false,
            times: 4,
        }));
        assert_eq!(
            generator.output(),
            Some(Ok(words(&["hi", "hi", "hi", "hi"])))
        );
    });
    assert_eq!(store.snapshot()[KEY], r#"{"shout":false,"times":4}"#);
}

/// Closing drops the output, so an RSA private key does not linger, and keeps
/// the options. Opening again generates again.
#[test]
fn closing_drops_the_output_and_keeps_the_options() {
    let store = saved("{}");
    let (vdom, mut generator) = mount();
    vdom.in_runtime(|| {
        generator.set_options(replace(Bag {
            shout: true,
            times: 3,
        }));
        let written = store.snapshot();
        generator.clear();
        assert_eq!(generator.output(), None);
        assert_eq!(
            generator.options(),
            Bag {
                shout: true,
                times: 3
            }
        );
        assert_eq!(store.snapshot(), written, "closing wrote something");
        generator.generate();
        assert_eq!(generator.output(), Some(Ok(words(&["HI", "HI", "HI"]))));
    });
}

/// A store that cannot be read or written: the Tool keeps working, on the
/// options in memory (ADR-0032 §7).
#[test]
fn a_store_that_refuses_changes_nothing() {
    struct Refuses;
    impl Store for Refuses {
        fn get(&self, _: &str) -> Result<Option<String>, persist::ReadFailed> {
            Err(persist::ReadFailed)
        }
        fn set(&self, _: &str, _: &str) -> Result<(), persist::WriteFailed> {
            Err(persist::WriteFailed)
        }
        fn remove(&self, _: &str) -> Result<(), persist::WriteFailed> {
            Err(persist::WriteFailed)
        }
    }
    let (vdom, mut generator) = mount_in(|| Rc::new(Refuses));
    vdom.in_runtime(|| {
        assert_eq!(generator.options(), Bag::default());
        generator.set_options(replace(Bag {
            shout: true,
            times: 1,
        }));
        assert_eq!(
            generator.options(),
            Bag {
                shout: true,
                times: 1
            }
        );
        assert_eq!(generator.output(), Some(Ok(words(&["HI"]))));
    });
}
