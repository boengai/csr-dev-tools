//! A result that arrives after something made its run stale is dropped, and the
//! run is dropped with it.

use std::rc::Rc;

use super::super::run::Behaviour;
use super::later::{GATED, PASSWORD, drive, mount_later, run, runs};

#[test]
fn a_result_that_arrives_after_a_newer_run_is_dropped() {
    let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| {
        codec.input("one".to_owned());
        codec.input("two".to_owned());
    });
    drive(&mut vdom);
    assert_eq!(runs(), 2);
    // The newer answers first, the older after it.
    run(1).2.open(Ok("TWO".to_owned()));
    drive(&mut vdom);
    run(0).2.open(Ok("ONE".to_owned()));
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("TWO")));
}

#[test]
fn a_result_that_arrives_after_a_keystroke_is_dropped_even_before_the_next_run() {
    let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
    vdom.in_runtime(|| codec.input("one".to_owned()));
    drive(&mut vdom);
    // The user types again: the source is blank, so there is no run to wait for.
    vdom.in_runtime(|| codec.input(String::new()));
    run(0).2.open(Ok("ONE".to_owned()));
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("")));
}

#[test]
fn a_result_that_arrives_after_a_switch_or_a_reset_or_a_failure_is_dropped() {
    for end in 0..3 {
        let (mut vdom, mut codec) = mount_later(GATED, Behaviour::default());
        vdom.in_runtime(|| codec.input("one".to_owned()));
        drive(&mut vdom);
        let expected = vdom.in_runtime(|| {
            match end {
                0 => codec.switch(1),
                1 => codec.reset(),
                _ => codec.fail("no editor".to_owned()),
            }
            codec.output()
        });
        run(0).2.open(Ok("ONE".to_owned()));
        drive(&mut vdom);
        assert_eq!(vdom.in_runtime(|| codec.output()), expected, "end {end}");
        assert_ne!(expected, Ok(Rc::from("ONE")));
    }
}

#[test]
fn a_change_of_password_makes_the_result_for_the_old_one_stale() {
    let (mut vdom, mut codec) = mount_later(GATED, PASSWORD);
    vdom.in_runtime(|| {
        codec.choose("one".to_owned());
        codec.input("abc".to_owned());
    });
    drive(&mut vdom);
    vdom.in_runtime(|| codec.choose("two".to_owned()));
    drive(&mut vdom);
    run(0).2.open(Ok("under one".to_owned()));
    drive(&mut vdom);
    assert_eq!(vdom.in_runtime(|| codec.output()), Ok(Rc::from("")));
    run(runs() - 1).2.open(Ok("under two".to_owned()));
    drive(&mut vdom);
    assert_eq!(
        vdom.in_runtime(|| codec.output()),
        Ok(Rc::from("under two"))
    );
}

/// A run that is stale is not left to finish: its future, and the source and
/// the password it holds, are dropped at once, not when the browser answers.
#[test]
fn a_run_made_stale_is_dropped_not_left_to_finish() {
    for end in 0..4 {
        let (mut vdom, mut codec) = mount_later(GATED, PASSWORD);
        vdom.in_runtime(|| codec.input("one".to_owned()));
        drive(&mut vdom);
        let gate = run(0).2;
        // The run's future holds one, and `RUNS` the other.
        assert_eq!(Rc::strong_count(&gate), 3, "the future is awaited");
        vdom.in_runtime(|| match end {
            0 => codec.input("two".to_owned()),
            1 => codec.reset(),
            2 => codec.fail("no editor".to_owned()),
            _ => codec.switch(1),
        });
        drive(&mut vdom);
        // `RUNS`, `gate` here, and a newer run's future if there is one.
        let newer = usize::from(end == 0);
        assert_eq!(
            Rc::strong_count(&gate),
            2,
            "end {end}: the future is dropped"
        );
        assert_eq!(runs(), 1 + newer);
    }
}
