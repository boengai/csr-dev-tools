//! The buttons, and what is drawn under and beside a diagram.

use super::*;

fn row() -> ExamplesRow {
    ExamplesRow {
        examples: Echo::EXAMPLES,
        result_label: "Preview",
    }
}

#[test]
fn the_row_holds_a_named_button_for_each_example() {
    let (attributes, texts) = drawn(
        VirtualDom::new(|| row().draw(pipeline()))
            .rebuild_to_vec()
            .edits,
    );
    assert_eq!(
        of(&attributes, "aria-label"),
        ["Use One example", "Use Two example"]
    );
    assert!(texts.contains(&"One".to_owned()), "{texts:?}");
}

thread_local! {
    static SOURCE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The source a press of the `nth` button `app` draws leaves.
fn source_after_press(app: fn() -> Element, nth: usize) -> String {
    with_clicks(|| {
        let mut dom = VirtualDom::new(app);
        let id = click_listeners(&mut dom)[nth];
        click(&mut dom, id);
    });
    SOURCE.with(|source| source.borrow().clone())
}

fn noted(transform: Transform) {
    SOURCE.with(|source| *source.borrow_mut() = transform.source());
}

#[test]
fn a_press_of_an_example_sets_the_source() {
    let app = || {
        let transform = pipeline();
        noted(transform);
        rsx! {
            {row().draw(transform)}
            p { "{transform.source()}" }
        }
    };
    assert_eq!(source_after_press(app, 1), "two");
}

#[test]
fn a_press_of_the_repair_sets_the_repaired_source() {
    let app = || {
        let mut transform = pipeline();
        use_hook(|| transform.input("bad".to_owned()));
        noted(transform);
        rsx! {
            {repair_button::<Echo>(transform, "oops")}
            p { "{transform.source()}" }
        }
    };
    assert_eq!(source_after_press(app, 0), "good");
}

#[test]
fn a_source_with_no_repair_offers_no_button() {
    let (_, texts) = drawn(
        VirtualDom::new(|| repair_button::<Echo>(pipeline(), "oops"))
            .rebuild_to_vec()
            .edits,
    );
    assert!(texts.is_empty(), "{texts:?}");
}

/// What drawing `source` writes, in a shell's status slot and in the output.
fn written_for(source: &'static str) -> (Vec<(&'static str, String)>, Vec<String>) {
    let mut dom = VirtualDom::new_with_props(
        |source: &'static str| {
            let mut transform = pipeline();
            use_hook(|| transform.input(source.to_owned()));
            let rows = use_hook(|| Rc::<[Field]>::from([Field::new("", source)]));
            let status = use_status(transform, None, &rows, None);
            rsx! {
                {status}
                Drawn {
                    label: "Preview",
                    placeholder: "Nothing yet",
                    form: Form::of::<Echo>(),
                    run: Run(rows),
                }
            }
        },
        source,
    );
    let mut edits = dom.rebuild_to_vec().edits;
    edits.extend(settle(&mut dom));
    edits.extend(settle(&mut dom));
    drawn(edits)
}

#[test]
fn a_diagram_is_shown_with_its_notices_and_its_files() {
    let (attributes, texts) = written_for("flow");
    assert!(texts.contains(&"drew flow".to_owned()), "{texts:?}");
    assert!(
        of(&attributes, "aria-label").contains(&"Download SVG"),
        "{attributes:?}"
    );
}

#[test]
fn a_refused_source_says_why_over_the_placeholder_and_offers_the_repair() {
    let (_, texts) = written_for("bad");
    assert!(texts.contains(&"no such diagram".to_owned()), "{texts:?}");
    assert!(
        texts.contains(&"Fix no such diagram".to_owned()),
        "{texts:?}"
    );
    assert!(texts.contains(&"Nothing yet".to_owned()), "{texts:?}");
}

/// An engine that did not load is no fault of the source, so nothing repairs
/// it.
#[test]
fn an_engine_that_did_not_load_is_said_with_no_repair() {
    let (_, texts) = written_for("offline");
    assert!(texts.contains(&"no engine".to_owned()), "{texts:?}");
    assert!(!texts.iter().any(|text| text.starts_with("Fix ")));
}

#[test]
fn without_a_source_there_is_the_placeholder_and_the_files_are_off() {
    let mut written = crate::test_support::templates::Templates::default();
    VirtualDom::new(|| diagram_output::<Echo>("Preview", "Nothing yet", &Rc::from([])))
        .rebuild(&mut written);
    assert!(
        written.written.contains(&"Nothing yet".to_owned()),
        "{:?}",
        written.written
    );
    assert!(
        written.set.contains(&("disabled", "true".to_owned())),
        "{:?}",
        written.set
    );
}
