//! What the choice control draws.

use dioxus::core::{AttributeValue, Mutation};

use super::super::kind::Compute;
use super::super::run::use_transform;
use super::*;

const ALGORITHMS: Choice = Choice {
    name: "algorithm",
    options: &["MD5", "SHA-256"],
    initial: "SHA-256",
    result_label: |algorithm| format!("{algorithm} Hash"),
};

/// What a drawing sets: each attribute, and the text nodes, in order.
pub(in crate::shells::transformer) type Drawn = (Vec<(&'static str, String)>, Vec<String>);

/// What `edits` set.
pub(in crate::shells::transformer) fn drawn(edits: Vec<Mutation>) -> Drawn {
    let (mut attributes, mut texts) = (vec![], vec![]);
    for edit in edits {
        match edit {
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ..
            } => attributes.push((name, value)),
            Mutation::CreateTextNode { value, .. } => texts.push(value),
            _ => {}
        }
    }
    (attributes, texts)
}

/// The values `attributes` set under `name`, in order.
pub(in crate::shells::transformer) fn of<'a>(
    attributes: &'a [(&'static str, String)],
    name: &str,
) -> Vec<&'a str> {
    attributes
        .iter()
        .filter(|(set, _)| *set == name)
        .map(|(_, value)| value.as_str())
        .collect()
}

/// What drawing `row` sets, over a Tool that was typed `source` and has chosen
/// `chosen`. The host has no timers, so the source runs at once.
pub(in crate::shells::transformer) fn row_edits(
    row: &'static dyn Controls,
    chosen: &'static str,
    source: &'static str,
) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |(row, chosen, source): (&'static dyn Controls, &'static str, &'static str)| {
                let compute = Compute::Chosen(|source, _| Ok(source.to_uppercase()));
                let mut transform = use_transform(compute, chosen, None);
                transform.input(source.to_owned());
                row.draw(transform)
            },
            (row, chosen, source),
        )
        .rebuild_to_vec()
        .edits,
    )
}

/// What drawing `row` sets while `typed` waits for its run: the Tool ran
/// `ran`, and the output on screen is still its.
pub(in crate::shells::transformer) fn row_edits_mid_run(
    row: &'static dyn Controls,
    chosen: &'static str,
    ran: &'static str,
    typed: &'static str,
) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |(row, chosen, ran, typed): (
                &'static dyn Controls,
                &'static str,
                &'static str,
                &'static str,
            )| {
                let compute = Compute::Chosen(|source, _| Ok(source.to_uppercase()));
                let mut transform = use_transform(compute, chosen, None);
                transform.input(ran.to_owned());
                transform.hold(typed.to_owned());
                row.draw(transform)
            },
            (row, chosen, ran, typed),
        )
        .rebuild_to_vec()
        .edits,
    )
}

/// Runs `body` with a `Transform` in a mounted component, and says what the
/// source was after it.
pub(in crate::shells::transformer) fn after(body: fn(Transform)) -> String {
    thread_local! {
        static SOURCE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    let mut vdom = VirtualDom::new_with_props(
        |body: fn(Transform)| {
            let transform = use_transform(Compute::Fields(|_| Ok(Vec::new())), "", None);
            body(transform);
            SOURCE.with(|source| *source.borrow_mut() = transform.source());
            rsx! {}
        },
        body,
    );
    vdom.rebuild_in_place();
    SOURCE.with(|source| source.borrow().clone())
}

/// What drawing the control with `chosen` pressed sets.
fn control_edits(chosen: &'static str) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |chosen: &'static str| choice_controls(&ALGORITHMS, chosen, |_| {}),
            chosen,
        )
        .rebuild_to_vec()
        .edits,
    )
}

#[test]
fn the_control_has_a_button_for_each_option() {
    let (attributes, texts) = control_edits("MD5");
    assert_eq!(texts, ["MD5", "SHA-256"]);
    let pressed = attributes
        .iter()
        .filter(|(name, _)| *name == "aria-pressed");
    assert_eq!(pressed.count(), 2);
}

#[test]
fn each_button_is_named_for_its_option_and_only_the_chosen_one_is_pressed() {
    let (attributes, _) = control_edits("SHA-256");
    assert_eq!(
        of(&attributes, "aria-label"),
        ["Select MD5 algorithm", "Select SHA-256 algorithm"]
    );
    assert_eq!(of(&attributes, "aria-pressed"), ["false", "true"]);
}

#[test]
fn the_output_is_named_for_the_option() {
    assert_eq!((ALGORITHMS.result_label)("MD5"), "MD5 Hash");
}
