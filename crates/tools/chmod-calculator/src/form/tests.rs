//! What `main`'s `ChmodCalculator.tsx` and its journeys
//! (`e2e/chmod-calculator.spec.ts`, `e2e/checkbox-focus.spec.ts`) do with the
//! two boxes, the grid and the presets.

use super::*;

/// A form that has had `octal` typed into its octal box.
fn typed_octal(octal: &str) -> Form {
    let mut form = Form::default();
    form.type_octal(octal.to_owned());
    form
}

fn typed_symbolic(symbolic: &str) -> Form {
    let mut form = Form::default();
    form.type_symbolic(symbolic.to_owned());
    form
}

/// Everything the page shows of a form: both boxes, the grid read as the
/// journey reads it (owner, group, other; read, write, execute), the error,
/// the description and the command.
fn shown(form: &Form) -> (String, String, String, Option<&'static str>) {
    let grid = Group::ALL
        .into_iter()
        .flat_map(|group| Bit::ALL.into_iter().map(move |bit| (group, bit)))
        .map(|(group, bit)| {
            if form.state().allows(group, bit) {
                '1'
            } else {
                '0'
            }
        })
        .collect();
    (
        form.octal().to_owned(),
        form.symbolic().to_owned(),
        grid,
        form.error(),
    )
}

#[test]
fn it_starts_as_755() {
    let form = Form::default();
    assert_eq!(
        shown(&form),
        (
            "755".to_owned(),
            "rwxr-xr-x".to_owned(),
            "111101101".to_owned(),
            None
        )
    );
    assert_eq!(
        form.description(),
        "Owner: read, write, execute | Group: read, execute | Other: read, execute"
    );
    assert_eq!(form.command(), "chmod 755 filename");
}

#[test]
fn octal_644_gives_rw_r_r_and_its_grid() {
    assert_eq!(
        shown(&typed_octal("644")),
        (
            "644".to_owned(),
            "rw-r--r--".to_owned(),
            "110100100".to_owned(),
            None
        )
    );
}

#[test]
fn symbolic_rw_r_r_gives_644_and_its_grid() {
    assert_eq!(
        shown(&typed_symbolic("rw-r--r--")),
        (
            "644".to_owned(),
            "rw-r--r--".to_owned(),
            "110100100".to_owned(),
            None
        )
    );
}

#[test]
fn unchecking_owner_execute_of_755_gives_655_and_rw_r_xr_x() {
    let mut form = Form::default();
    form.toggle(Group::Owner, Bit::Execute);
    assert_eq!(
        shown(&form),
        (
            "655".to_owned(),
            "rw-r-xr-x".to_owned(),
            "110101101".to_owned(),
            None
        )
    );
    form.toggle(Group::Owner, Bit::Execute);
    assert_eq!(shown(&form), shown(&Form::default()));
}

#[test]
fn a_checkbox_changes_the_octal_by_its_own_place() {
    let mut form = Form::default();
    form.toggle(Group::Group, Bit::Write);
    assert_eq!(form.octal(), "775");
    let mut form = Form::default();
    form.toggle(Group::Other, Bit::Write);
    assert_eq!(form.octal(), "757");
    form.toggle(Group::Other, Bit::Write);
    assert_eq!(form.octal(), "755");
}

#[test]
fn preset_777_checks_everything() {
    let mut form = Form::default();
    form.preset("777");
    assert_eq!(
        shown(&form),
        (
            "777".to_owned(),
            "rwxrwxrwx".to_owned(),
            "111111111".to_owned(),
            None
        )
    );
    form.toggle(Group::Other, Bit::Execute);
    assert_eq!(form.octal(), "776");
    assert_eq!(form.symbolic(), "rwxrwxrw-");
}

#[test]
fn preset_400_checks_owner_read_alone() {
    let mut form = Form::default();
    form.preset("400");
    assert_eq!(
        shown(&form),
        (
            "400".to_owned(),
            "r--------".to_owned(),
            "100000000".to_owned(),
            None
        )
    );
    assert_eq!(
        form.description(),
        "Owner: read | Group: none | Other: none"
    );
    assert_eq!(form.command(), "chmod 400 filename");
}

#[test]
fn every_preset_is_a_valid_mode_that_gives_back_itself() {
    assert_eq!(PRESETS, ["644", "755", "777", "600", "400"]);
    for preset in PRESETS {
        let mut form = Form::default();
        form.preset(preset);
        assert_eq!(form.octal(), preset);
        assert_eq!(form.error(), None);
    }
}

#[test]
fn a_preset_that_is_no_mode_changes_nothing() {
    let mut form = typed_octal("9");
    let before = form.clone();
    form.preset("999");
    assert_eq!(form, before);
}

#[test]
fn an_invalid_octal_is_kept_in_its_box_and_named_in_the_status_slot() {
    for typed in ["888", "75", "7777", "abc", "0755", " 75"] {
        let form = typed_octal(typed);
        assert_eq!(form.octal(), typed, "{typed:?}");
        assert_eq!(
            form.error(),
            Some("Enter a 3-digit octal number (each digit 0-7)"),
            "{typed:?}"
        );
        // The mode and the other box stay as they were.
        assert_eq!(form.symbolic(), "rwxr-xr-x", "{typed:?}");
        assert_eq!(form.state(), Form::default().state(), "{typed:?}");
        assert_eq!(form.command(), "chmod 755 filename", "{typed:?}");
    }
}

#[test]
fn an_invalid_symbolic_is_kept_in_its_box_and_named_in_the_status_slot() {
    for typed in ["rwx", "abcdefghi", "rwxrwxrw", "rwxrwxrwxr", "RWXRWXRWX"] {
        let form = typed_symbolic(typed);
        assert_eq!(form.symbolic(), typed, "{typed:?}");
        assert_eq!(
            form.error(),
            Some("Enter 9 characters using r, w, x, or - (e.g., rwxr-xr-x)"),
            "{typed:?}"
        );
        assert_eq!(form.octal(), "755", "{typed:?}");
        assert_eq!(form.state(), Form::default().state(), "{typed:?}");
    }
}

#[test]
fn an_empty_box_says_nothing_and_changes_nothing_else() {
    let mut form = typed_octal("9");
    form.type_octal(String::new());
    assert_eq!(form.error(), None);
    assert_eq!(form.octal(), "");
    assert_eq!(form.symbolic(), "rwxr-xr-x");
    assert_eq!(form.state(), Form::default().state());

    let mut form = typed_symbolic("r");
    form.type_symbolic(String::new());
    assert_eq!(form.error(), None);
    assert_eq!(form.symbolic(), "");
    assert_eq!(form.octal(), "755");
}

#[test]
fn a_valid_octal_clears_both_errors_and_the_other_box_follows() {
    let mut form = typed_symbolic("rwx");
    assert!(form.error().is_some());
    form.type_octal("600".to_owned());
    assert_eq!(form.error(), None);
    assert_eq!(form.symbolic(), "rw-------");
}

#[test]
fn a_valid_symbolic_clears_both_errors_and_the_other_box_follows() {
    let mut form = typed_octal("8");
    assert!(form.error().is_some());
    form.type_symbolic("r--r--r--".to_owned());
    assert_eq!(form.error(), None);
    assert_eq!(form.octal(), "444");
}

/// `main` keeps an error for each box, and shows the octal one first. An empty
/// octal box clears its own error only, so the symbolic one then shows.
#[test]
fn the_octal_error_is_read_before_the_symbolic_one() {
    let mut form = typed_symbolic("rwx");
    form.type_octal("9".to_owned());
    assert_eq!(
        form.error(),
        Some("Enter a 3-digit octal number (each digit 0-7)")
    );
    form.type_octal(String::new());
    assert_eq!(
        form.error(),
        Some("Enter 9 characters using r, w, x, or - (e.g., rwxr-xr-x)")
    );
    form.type_symbolic(String::new());
    assert_eq!(form.error(), None);
}

#[test]
fn a_checkbox_or_a_preset_clears_the_errors_and_rewrites_both_boxes() {
    let mut form = typed_octal("9");
    form.toggle(Group::Owner, Bit::Execute);
    assert_eq!(form.error(), None);
    assert_eq!((form.octal(), form.symbolic()), ("655", "rw-r-xr-x"));

    let mut form = typed_symbolic("zzz");
    form.preset("644");
    assert_eq!(form.error(), None);
    assert_eq!((form.octal(), form.symbolic()), ("644", "rw-r--r--"));
}

/// The command follows the mode, not a box that holds something else.
#[test]
fn the_command_and_the_description_follow_the_mode() {
    let form = typed_octal("600");
    assert_eq!(form.command(), "chmod 600 filename");
    assert_eq!(
        form.description(),
        "Owner: read, write | Group: none | Other: none"
    );
    let form = typed_symbolic("---------");
    assert_eq!(form.command(), "chmod 000 filename");
}
