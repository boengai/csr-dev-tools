//! The controls a pane draws from, and the edits it makes.

use dioxus::prelude::*;

use super::super::context::{FileControls, provide, use_file_controls};
use super::super::run::FileRun;
use super::*;
use crate::components::code_field::tests::settle;
use crate::shells::file_processor::tests::page::page;

#[component]
fn Pane() -> Element {
    let controls = use_file_controls::<Quality>();
    rsx! {
        p { "Pane quality {controls.get().0}" }
    }
}

#[test]
fn a_pane_the_shell_draws_reads_the_controls() {
    let page = page(
        |()| {
            provide(&use_file_run(&tool()));
            rsx! {
                Pane {}
            }
        },
        (),
    );
    assert!(page.has_text("Pane quality 80"), "{:?}", page.texts);
}

#[test]
fn a_pane_edits_the_controls_and_the_tool_runs_again() {
    type Kept = Rc<Cell<Option<(FileRun<Quality>, FileControls<Quality>)>>>;
    RUNS.with(|runs| runs.borrow_mut().clear());
    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let run = use_file_run(&tool());
        provide(&run);
        use_context::<Kept>().set(Some((run, use_file_controls::<Quality>())));
        rsx! {}
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let (mut run, controls) = kept.get().unwrap();
    vdom.in_scope(ScopeId::APP, || run.start_from(Some(png("a.png"))));
    assert_eq!(runs(), [("a.png".to_owned(), 80)]);
    vdom.in_scope(ScopeId::APP, || {
        controls.edit(Box::new(|quality: &mut Quality| quality.0 = 5));
        assert_eq!(controls.get(), Quality(5));
        assert_eq!(run.controls(), Quality(5), "the row and the pane share one");
    });
    settle(&mut vdom);
    assert_eq!(runs().last(), Some(&("a.png".to_owned(), 5)));
}
