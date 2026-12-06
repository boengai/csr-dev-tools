//! The compile: what it runs on, and what it keeps.

use std::cell::{Cell, RefCell};
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Waker};

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

use super::super::{Compile, Compiled, PdfBytes, use_pdf_compile};

/// The signal the test component's compile reads, and its compile.
#[derive(Clone, Copy)]
struct Parts {
    input: Signal<Vec<u8>>,
    compile: Compile,
}

/// The inputs the Tool's `compute` was given, in order.
type Computed = Rc<RefCell<Vec<Vec<u8>>>>;

#[derive(Clone, Default)]
struct Kept {
    parts: Rc<Cell<Option<Parts>>>,
    computed: Computed,
}

/// `compute` fails for `[9]`, and otherwise makes the input its own PDF.
fn mount() -> (VirtualDom, Parts, Computed) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let input = use_signal(Vec::<u8>::new);
        let computed = use_context::<Kept>().computed;
        let compile = use_pdf_compile(
            move || input.read().clone(),
            Vec::is_empty,
            move |bytes: Vec<u8>| {
                computed.borrow_mut().push(bytes.clone());
                async move {
                    if bytes == [9] {
                        Err("boom".to_owned())
                    } else {
                        Ok(Compiled {
                            bytes: PdfBytes::new(bytes),
                            skipped: vec!["locked.pdf".to_owned()],
                        })
                    }
                }
            },
        );
        use_context::<Kept>()
            .parts
            .set(Some(Parts { input, compile }));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    (vdom, kept.parts.get().unwrap(), kept.computed)
}

/// Lets the tasks that are ready run, and the renders they ask for. The host
/// has no timers, so a compile is ready the moment its input is.
fn settle(vdom: &mut VirtualDom) {
    for _ in 0..8 {
        let ready = {
            let mut wait = pin!(vdom.wait_for_work());
            wait.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_ready()
        };
        vdom.render_immediate(&mut NoOpMutations);
        if !ready {
            break;
        }
    }
}

#[test]
fn an_input_with_cards_is_compiled_and_gives_its_bytes_and_skipped_names() {
    let (mut vdom, Parts { mut input, compile }, computed) = mount();
    vdom.in_runtime(|| input.set(vec![1, 2]));
    settle(&mut vdom);
    vdom.in_runtime(|| {
        assert_eq!(compile.bytes().as_slice(), [1, 2]);
        assert_eq!(compile.skipped(), ["locked.pdf"]);
        assert_eq!(compile.error(), None);
    });
    assert_eq!(*computed.borrow(), [vec![1, 2]]);
}

#[test]
fn no_cards_run_nothing_and_leave_no_result() {
    let (mut vdom, Parts { mut input, compile }, computed) = mount();
    settle(&mut vdom);
    vdom.in_runtime(|| {
        assert!(compile.bytes().is_empty());
        assert_eq!(compile.error(), None);
        input.set(vec![1]);
    });
    settle(&mut vdom);
    vdom.in_runtime(|| input.set(vec![]));
    settle(&mut vdom);
    vdom.in_runtime(|| {
        assert!(compile.bytes().is_empty());
        assert_eq!(compile.skipped().len(), 0);
    });
    assert_eq!(
        *computed.borrow(),
        [vec![1]],
        "nothing ran for the empty input"
    );
}

#[test]
fn a_failed_compile_is_the_error_and_the_last_good_bytes_stay_under_it() {
    let (mut vdom, Parts { mut input, compile }, _) = mount();
    vdom.in_runtime(|| input.set(vec![1]));
    settle(&mut vdom);
    vdom.in_runtime(|| input.set(vec![9]));
    settle(&mut vdom);
    vdom.in_runtime(|| {
        assert_eq!(compile.error().as_deref(), Some("boom"));
        assert_eq!(compile.bytes().as_slice(), [1]);
    });
    vdom.in_runtime(|| input.set(vec![2]));
    settle(&mut vdom);
    vdom.in_runtime(|| {
        assert_eq!(compile.error(), None);
        assert_eq!(compile.bytes().as_slice(), [2]);
    });
}

#[test]
fn emptying_the_cards_clears_an_error_too() {
    let (mut vdom, Parts { mut input, compile }, _) = mount();
    vdom.in_runtime(|| input.set(vec![9]));
    settle(&mut vdom);
    vdom.in_runtime(|| {
        assert_eq!(compile.error().as_deref(), Some("boom"));
        input.set(vec![]);
    });
    settle(&mut vdom);
    vdom.in_runtime(|| assert_eq!(compile.error(), None));
}
