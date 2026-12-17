use super::*;

fn base() -> Input {
    Input {
        source: Source::Width,
        width: String::new(),
        height: String::new(),
        ratio: String::new(),
        locked: None,
        last_edited: Dimension::Width,
    }
}

fn input(source: Source, width: &str, height: &str, ratio: &str) -> Input {
    Input {
        source,
        width: width.to_owned(),
        height: height.to_owned(),
        ratio: ratio.to_owned(),
        ..base()
    }
}

fn output(width: &str, height: &str, ratio: &str) -> Output {
    Output {
        width: width.to_owned(),
        height: height.to_owned(),
        ratio: ratio.to_owned(),
    }
}

mod source_width {
    use super::*;

    #[test]
    fn uses_ratio_when_set_width_1920_ratio_16_9_gives_height_1080() {
        let given = input(Source::Width, "1920", "", "16:9");
        assert_eq!(solve(&given), Ok(output("1920", "1080", "16:9")));
    }

    #[test]
    fn derives_ratio_when_height_is_set_and_ratio_is_empty() {
        let given = input(Source::Width, "1920", "1080", "");
        assert_eq!(solve(&given), Ok(output("1920", "1080", "16:9")));
    }

    #[test]
    fn leaves_bag_unchanged_when_neither_ratio_nor_height_is_set() {
        let given = input(Source::Width, "1920", "", "");
        assert_eq!(solve(&given), Ok(output("1920", "", "")));
    }

    #[test]
    fn throws_invalid_width_msg_when_width_is_not_a_number() {
        let given = input(Source::Width, "abc", "", "");
        let error = solve(&given).unwrap_err();
        assert_eq!(error, Error::InvalidWidth);
        assert!(error.message().to_lowercase().contains("width"));
    }

    #[test]
    fn throws_invalid_width_msg_when_width_is_zero() {
        let given = input(Source::Width, "0", "", "");
        assert_eq!(solve(&given), Err(Error::InvalidWidth));
    }

    #[test]
    fn leaves_height_alone_when_ratio_is_set_but_unparseable() {
        let given = input(Source::Width, "1920", "500", "foo");
        assert_eq!(solve(&given), Ok(output("1920", "500", "foo")));
    }

    #[test]
    fn leaves_the_boxes_alone_when_the_other_is_no_number_to_make_a_ratio_of() {
        for height in ["abc", "0", "-5", "  "] {
            let given = input(Source::Width, "1920", height, "");
            assert_eq!(solve(&given), Ok(output("1920", height, "")), "{height:?}");
        }
    }

    #[test]
    fn a_ratio_of_only_spaces_is_no_ratio() {
        let given = input(Source::Width, "1920", "1080", "  ");
        assert_eq!(solve(&given), Ok(output("1920", "1080", "16:9")));
    }

    #[test]
    fn the_height_is_rounded_and_written_as_a_number_is() {
        let given = input(Source::Width, "100", "", "1.778");
        assert_eq!(solve(&given), Ok(output("100", "56", "1.778")));
        let given = input(Source::Width, "1e21", "", "1:1");
        assert_eq!(solve(&given), Ok(output("1e21", "1e+21", "1:1")));
        let given = input(Source::Width, "Infinity", "", "16:9");
        assert_eq!(solve(&given), Ok(output("Infinity", "Infinity", "16:9")));
    }

    #[test]
    fn an_infinite_width_and_a_height_exceed_the_call_stack() {
        let given = input(Source::Width, "Infinity", "1080", "");
        assert_eq!(solve(&given), Err(Error::CallStackExceeded));
    }
}

mod source_height {
    use super::*;

    #[test]
    fn uses_ratio_when_set_height_1080_ratio_16_9_gives_width_1920() {
        let given = input(Source::Height, "", "1080", "16:9");
        assert_eq!(solve(&given), Ok(output("1920", "1080", "16:9")));
    }

    #[test]
    fn derives_ratio_when_width_is_set_and_ratio_is_empty() {
        let given = input(Source::Height, "1920", "1080", "");
        assert_eq!(solve(&given), Ok(output("1920", "1080", "16:9")));
    }

    #[test]
    fn throws_invalid_height_msg_when_height_is_not_a_number() {
        let given = input(Source::Height, "", "xyz", "");
        let error = solve(&given).unwrap_err();
        assert_eq!(error, Error::InvalidHeight);
        assert!(error.message().to_lowercase().contains("height"));
    }

    #[test]
    fn leaves_the_boxes_alone_with_no_ratio_and_no_width() {
        let given = input(Source::Height, "", "1080", "");
        assert_eq!(solve(&given), Ok(output("", "1080", "")));
        let given = input(Source::Height, "abc", "1080", "");
        assert_eq!(solve(&given), Ok(output("abc", "1080", "")));
    }

    #[test]
    fn leaves_width_alone_when_ratio_is_set_but_unparseable() {
        let given = input(Source::Height, "500", "1080", "foo");
        assert_eq!(solve(&given), Ok(output("500", "1080", "foo")));
    }
}

mod source_ratio {
    use super::*;

    #[test]
    fn throws_invalid_ratio_msg_for_unparseable_ratio() {
        let given = input(Source::Ratio, "", "", "abc:def");
        let error = solve(&given).unwrap_err();
        assert_eq!(error, Error::InvalidRatio);
        assert!(error.message().to_lowercase().contains("ratio"));
    }

    #[test]
    fn locked_width_recomputes_height_leaves_width() {
        let given = Input {
            locked: Some(Dimension::Width),
            ..input(Source::Ratio, "1920", "", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("1920", "1440", "4:3")));
    }

    #[test]
    fn locked_height_recomputes_width_leaves_height() {
        let given = Input {
            locked: Some(Dimension::Height),
            ..input(Source::Ratio, "", "1080", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("1440", "1080", "4:3")));
    }

    #[test]
    fn no_lock_last_edited_width_with_width_set_recomputes_height() {
        let given = input(Source::Ratio, "1920", "", "4:3");
        assert_eq!(solve(&given), Ok(output("1920", "1440", "4:3")));
    }

    #[test]
    fn no_lock_last_edited_height_with_height_set_recomputes_width() {
        let given = Input {
            last_edited: Dimension::Height,
            ..input(Source::Ratio, "", "1080", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("1440", "1080", "4:3")));
    }

    #[test]
    fn no_lock_last_edited_side_is_empty_leaves_both_sides_alone() {
        let given = input(Source::Ratio, "", "", "4:3");
        assert_eq!(solve(&given), Ok(output("", "", "4:3")));
    }

    #[test]
    fn silently_skips_recompute_when_dependent_side_is_invalid_no_throw() {
        let given = input(Source::Ratio, "0", "", "4:3");
        assert_eq!(solve(&given), Ok(output("0", "", "4:3")));
    }

    /// A lock on a side with nothing in it falls through to the box
    /// edited last.
    #[test]
    fn a_lock_on_an_empty_side_falls_back_to_the_box_edited_last() {
        let given = Input {
            locked: Some(Dimension::Height),
            ..input(Source::Ratio, "1920", "", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("1920", "1440", "4:3")));
        let given = Input {
            locked: Some(Dimension::Width),
            last_edited: Dimension::Height,
            ..input(Source::Ratio, "", "1080", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("1440", "1080", "4:3")));
    }

    /// The lock wins over the box edited last.
    #[test]
    fn the_lock_wins_over_the_box_edited_last() {
        let given = Input {
            locked: Some(Dimension::Width),
            last_edited: Dimension::Height,
            ..input(Source::Ratio, "1920", "1080", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("1920", "1440", "4:3")));
    }

    #[test]
    fn a_side_that_is_not_a_number_is_left_alone_with_either_lock() {
        let given = Input {
            locked: Some(Dimension::Height),
            ..input(Source::Ratio, "abc", "1080x", "4:3")
        };
        assert_eq!(solve(&given), Ok(output("abc", "1080x", "4:3")));
    }
}
