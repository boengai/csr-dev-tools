use super::*;

fn input(source: Source, px: &str, rem: &str) -> Input {
    Input {
        source,
        px: px.to_owned(),
        rem: rem.to_owned(),
        base: "16".to_owned(),
        last_edited: Side::Px,
    }
}

fn output(px: &str, rem: &str, base: &str) -> Output {
    Output {
        px: px.to_owned(),
        rem: rem.to_owned(),
        base: base.to_owned(),
    }
}

#[test]
fn converts_typed_px_to_rem_and_preserves_px() {
    assert_eq!(
        solve(&input(Source::Px, "32", "")),
        Ok(output("32", "2", "16"))
    );
}

#[test]
fn throws_invalid_px_msg_when_px_is_not_a_number() {
    let error = solve(&input(Source::Px, "abc", "")).unwrap_err();
    assert_eq!(error, Error::Px);
    assert!(error.message().contains("PX value"));
}

#[test]
fn uses_a_custom_base_for_px() {
    let given = Input {
        base: "20".to_owned(),
        ..input(Source::Px, "20", "")
    };
    assert_eq!(solve(&given), Ok(output("20", "1", "20")));
}

#[test]
fn converts_typed_rem_to_px_and_preserves_rem() {
    assert_eq!(
        solve(&input(Source::Rem, "", "0.5")),
        Ok(output("8", "0.5", "16"))
    );
}

#[test]
fn throws_invalid_rem_msg_when_rem_is_not_a_number() {
    let error = solve(&input(Source::Rem, "", "xyz")).unwrap_err();
    assert_eq!(error, Error::Rem);
    assert!(error.message().contains("REM value"));
}

#[test]
fn recomputes_rem_when_last_edited_is_px_and_px_is_non_empty() {
    let given = Input {
        base: "20".to_owned(),
        ..input(Source::Base, "20", "1")
    };
    assert_eq!(solve(&given), Ok(output("20", "1", "20")));
}

#[test]
fn recomputes_px_when_last_edited_is_rem_and_rem_is_non_empty() {
    let given = Input {
        base: "10".to_owned(),
        last_edited: Side::Rem,
        ..input(Source::Base, "16", "1")
    };
    assert_eq!(solve(&given), Ok(output("10", "1", "10")));
}

#[test]
fn leaves_px_and_rem_alone_when_both_are_empty() {
    let given = Input {
        base: "20".to_owned(),
        ..input(Source::Base, "", "")
    };
    assert_eq!(solve(&given), Ok(output("", "", "20")));
}

#[test]
fn leaves_the_non_last_edited_side_alone_when_it_is_empty() {
    let given = Input {
        base: "20".to_owned(),
        last_edited: Side::Rem,
        ..input(Source::Base, "", "")
    };
    assert_eq!(solve(&given), Ok(output("", "", "20")));
}

#[test]
fn throws_when_base_is_empty() {
    let given = Input {
        base: String::new(),
        ..input(Source::Px, "16", "")
    };
    let error = solve(&given).unwrap_err();
    assert_eq!(error, Error::Base);
    assert!(error.message().contains("Base font size"));
}

#[test]
fn throws_when_base_is_not_a_number() {
    let given = Input {
        base: "foo".to_owned(),
        ..input(Source::Px, "16", "")
    };
    assert_eq!(solve(&given), Err(Error::Base));
}

#[test]
fn throws_when_base_is_zero() {
    let given = Input {
        base: "0".to_owned(),
        ..input(Source::Px, "16", "")
    };
    assert_eq!(solve(&given), Err(Error::Base));
}

#[test]
fn throws_when_base_is_negative() {
    let given = Input {
        base: "-16".to_owned(),
        ..input(Source::Px, "16", "")
    };
    assert_eq!(solve(&given), Err(Error::Base));
}

/// The base is judged first, whichever box changed.
#[test]
fn a_bad_base_is_reported_before_a_bad_box() {
    for source in [Source::Px, Source::Rem, Source::Base] {
        let given = Input {
            base: " ".to_owned(),
            ..input(source, "abc", "abc")
        };
        assert_eq!(solve(&given), Err(Error::Base));
    }
}

/// A change of the base reads the box edited last, and only that one.
#[test]
fn a_new_base_reads_only_the_box_edited_last() {
    let given = Input {
        base: "8".to_owned(),
        ..input(Source::Base, "16", "abc")
    };
    assert_eq!(solve(&given), Ok(output("16", "2", "8")));
    let given = Input {
        base: "8".to_owned(),
        last_edited: Side::Rem,
        ..input(Source::Base, "abc", "2")
    };
    assert_eq!(solve(&given), Ok(output("16", "2", "8")));
}

#[test]
fn a_new_base_fails_on_the_box_edited_last_when_it_is_not_a_number() {
    let given = Input {
        base: "8".to_owned(),
        ..input(Source::Base, "abc", "2")
    };
    assert_eq!(solve(&given), Err(Error::Px));
    let given = Input {
        base: "8".to_owned(),
        last_edited: Side::Rem,
        ..input(Source::Base, "16", "xyz")
    };
    assert_eq!(solve(&given), Err(Error::Rem));
}

/// Whitespace is what `trim` removes, so a box of it is empty: left alone,
/// not read as 0.
#[test]
fn a_box_of_whitespace_is_empty_for_a_new_base() {
    let given = Input {
        base: "8".to_owned(),
        ..input(Source::Base, " \t", "3")
    };
    assert_eq!(solve(&given), Ok(output(" \t", "3", "8")));
}

#[test]
fn the_typed_box_is_kept_as_typed() {
    assert_eq!(
        solve(&input(Source::Px, " 1e1 ", "")),
        Ok(output(" 1e1 ", "0.625", "16"))
    );
}

#[test]
fn the_messages_are_mains() {
    assert_eq!(
        Error::Base.message(),
        "Base font size must be a positive number (e.g., 16)"
    );
    assert_eq!(Error::Px.message(), "Enter a valid PX value (e.g., 16)");
    assert_eq!(Error::Rem.message(), "Enter a valid REM value (e.g., 1)");
}

/// 2^33 and a 128th is halfway between two texts of 6 places, and they read
/// back as it, so it is written with the even digit, as Node 24 writes it.
#[test]
fn a_rounded_tie_past_2_pow_33_is_written_with_the_even_digit() {
    let given = Input {
        base: "1".to_owned(),
        ..input(Source::Px, "8589934592.0078125", "")
    };
    assert_eq!(
        solve(&given),
        Ok(output("8589934592.0078125", "8589934592.007812", "1"))
    );
}
