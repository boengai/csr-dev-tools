//! Every case of `main`'s `src/utils/svg-optimize.spec.ts`, with its input and
//! its expectation, then what the nine replacements do at their edges. The
//! differential test against `main`'s own function is `tests/javascript.rs`.

use super::*;

mod spec {
    use super::*;

    #[test]
    fn it_removes_the_xml_declaration() {
        let optimized =
            optimize("<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg><rect/></svg>").optimized;
        assert!(!optimized.contains("<?xml"));
    }

    #[test]
    fn it_removes_comments() {
        let optimized = optimize("<svg><!-- comment --><rect/></svg>").optimized;
        assert!(!optimized.contains("comment"));
    }

    #[test]
    fn it_removes_metadata() {
        let optimized =
            optimize("<svg><metadata><rdf:RDF>data</rdf:RDF></metadata><rect/></svg>").optimized;
        assert!(!optimized.contains("metadata"));
    }

    #[test]
    fn it_removes_empty_attributes() {
        let optimized = optimize("<svg><rect class=\"\" id=\"\" fill=\"red\"/></svg>").optimized;
        assert!(!optimized.contains("class=\"\""));
        assert!(optimized.contains("fill=\"red\""));
    }

    #[test]
    fn it_collapses_whitespace() {
        assert_eq!(
            optimize("<svg>   <rect/>   </svg>").optimized,
            "<svg><rect/></svg>"
        );
    }

    #[test]
    fn it_reports_correct_sizes_and_savings() {
        let result = optimize("<?xml version=\"1.0\"?>\n<svg>  <!-- comment -->  <rect/>  </svg>");
        assert!(result.original_size > result.optimized_size);
        assert!(result.savings.contains("bytes"));
        assert!(result.savings.contains('%'));
    }

    #[test]
    fn it_handles_an_empty_string() {
        let result = optimize("");
        assert_eq!(result.optimized, "");
        assert_eq!(result.original_size, 0);
        assert_eq!(result.optimized_size, 0);
        assert_eq!(result.savings, "0 bytes (0.0%)");
    }
}

/// What the Tool says beside the source it made.
#[test]
fn the_note_is_the_sizes_and_the_savings() {
    let result = optimize("<svg>  <rect/>  </svg>");
    assert_eq!(
        result.to_string(),
        "Optimized: 22 B → 18 B (saved 4 bytes (18.2%))"
    );
}

/// Sizes are the UTF-8 bytes of the text, as a `Blob` counts them.
#[test]
fn sizes_are_bytes_not_characters() {
    let result = optimize("<svg><text>é  é</text></svg>");
    assert_eq!(result.original_size, "<svg><text>é  é</text></svg>".len());
    assert_eq!(result.optimized, "<svg><text>é é</text></svg>");
    assert_eq!(result.original_size - result.optimized_size, 1);
}

mod edges {
    use super::*;

    #[test]
    fn an_xml_declaration_takes_the_white_space_after_it() {
        assert_eq!(
            optimize("<?xml version=\"1.0\"?>\n\n  <svg/>").optimized,
            "<svg/>"
        );
        assert_eq!(optimize("<?XML a?><svg/>").optimized, "<svg/>");
    }

    /// `[^?]*` cannot cross a `?`, so a declaration with one inside is no
    /// declaration, and a later one is still found.
    #[test]
    fn a_declaration_with_a_question_mark_inside_stays() {
        assert_eq!(optimize("<?xml a?b?><svg/>").optimized, "<?xml a?b?><svg/>");
        assert_eq!(
            optimize("<?xml a?b?><?xml c?><svg/>").optimized,
            "<?xml a?b?><svg/>"
        );
        assert_eq!(optimize("<?xml a<svg/>").optimized, "<?xml a<svg/>");
    }

    #[test]
    fn a_comment_ends_at_the_first_close() {
        assert_eq!(
            optimize("<a><!-- x --><b/><!-- y --></a>").optimized,
            "<a><b/></a>"
        );
        assert_eq!(
            optimize("<a><!-- x <b/></a>").optimized,
            "<a><!-- x <b/></a>"
        );
        // The close cannot overlap the open: `<!-->` is not a whole comment.
        assert_eq!(optimize("<a><!--></a>").optimized, "<a><!--></a>");
        assert_eq!(optimize("<a><!---->x</a>").optimized, "<a>x</a>");
    }

    #[test]
    fn metadata_title_and_desc_go_in_any_case_with_what_is_inside() {
        assert_eq!(
            optimize("<svg><TITLE>t</Title><Desc>d</DESC><METADATA>m</metadata><g/></svg>")
                .optimized,
            "<svg><g/></svg>"
        );
    }

    /// The expressions have no word boundary, so a longer name goes too.
    #[test]
    fn a_name_that_starts_with_one_goes_as_well() {
        assert_eq!(
            optimize("<svg><description>x</desc><g/></svg>").optimized,
            "<svg><g/></svg>"
        );
        assert_eq!(
            optimize("<svg><title>x</svg>").optimized,
            "<svg><title>x</svg>"
        );
    }

    #[test]
    fn an_empty_attribute_goes_with_the_white_space_before_it() {
        assert_eq!(
            optimize("<a  b=\"\"  c=\"1\" d=\"\"/>").optimized,
            "<a c=\"1\"/>"
        );
        assert_eq!(optimize("<a b=\"\"c=\"\"/>").optimized, "<ac=\"\"/>");
        assert_eq!(optimize("<a b='' c=\"x\"/>").optimized, "<a b='' c=\"x\"/>");
        assert_eq!(optimize("<a =\"\"/>").optimized, "<a =\"\"/>");
        assert_eq!(optimize("<a é=\"\"/>").optimized, "<a é=\"\"/>");
        assert_eq!(optimize("<a  _9=\"\"/>").optimized, "<a/>");
    }

    #[test]
    fn white_space_is_what_javascript_calls_it() {
        assert_eq!(optimize("<a>\u{a0}\u{feff}x</a>").optimized, "<a> x</a>");
        assert_eq!(
            optimize("<a>\u{85}\u{85}x</a>").optimized,
            "<a>\u{85}\u{85}x</a>"
        );
        assert_eq!(optimize("\u{feff}<a/>\u{2028}").optimized, "<a/>");
    }

    #[test]
    fn a_single_white_space_character_is_kept() {
        assert_eq!(optimize("<a>x\ny</a>").optimized, "<a>x\ny</a>");
        assert_eq!(optimize("<a>x\n\ty</a>").optimized, "<a>x y</a>");
    }

    #[test]
    fn white_space_between_tags_goes_even_a_single_one() {
        assert_eq!(optimize("<a> <b/> </a>").optimized, "<a><b/></a>");
        assert_eq!(optimize("<a>x <b/></a>").optimized, "<a>x <b/></a>");
    }

    /// `toFixed(1)` takes the larger of two equally near numbers.
    #[test]
    fn a_percent_that_is_halfway_rounds_up() {
        assert_eq!(percent(1, 400), "0.3");
        assert_eq!(percent(3, 400), "0.8");
        assert_eq!(percent(1, 8), "12.5");
        assert_eq!(percent(0, 7), "0.0");
        assert_eq!(percent(1, 3), "33.3");
        assert_eq!(percent(2, 3), "66.7");
        assert_eq!(percent(7, 7), "100.0");
    }

    /// Not every `.x5` is a tie: 7 of 2000 is 0.35000000000000003 as a double,
    /// and `toFixed` of it is 0.4, which it also is by `{:.1}`.
    #[test]
    fn a_percent_that_only_looks_halfway_is_rounded_as_it_is() {
        assert_eq!(percent(7, 20), "35.0");
        assert_eq!(percent(7, 2000), "0.4");
    }
}
