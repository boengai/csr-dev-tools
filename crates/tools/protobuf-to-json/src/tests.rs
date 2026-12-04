//! The Tool's entry.

use super::*;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    assert!(ProtobufToJsonEntry(()).into_element().is_ok());
}

/// `n` messages that each have two fields of the next: a sample of 2^n leaves.
pub(crate) fn fan(n: usize) -> String {
    let each = |level: usize| {
        format!(
            "message M{level} {{ M{} a = 1; M{} b = 2; }}\n",
            level + 1,
            level + 1
        )
    };
    let messages = (0..n).map(each).collect::<Vec<String>>().concat();
    format!("{messages}message M{n} {{ int32 x = 1; }}")
}

mod reading_cases {
    use super::fan;
    use crate::example::EXAMPLE_PROTO;
    use crate::reading::{Reading, pick, read};

    const PERSON: &str = ".example.Person";

    #[test]
    fn a_blank_source_reads_as_nothing() {
        for source in ["", "  \n\t ", "\u{feff}"] {
            assert_eq!(read(source), Reading::Blank, "{source:?}");
        }
    }

    #[test]
    fn a_source_is_a_schema_or_an_error() {
        let schema = read(EXAMPLE_PROTO);
        assert!(schema.error().is_none());
        assert!(matches!(schema, Reading::Understood(_)));
        let refused = read("message M { string a = ; }");
        assert_eq!(
            refused.error(),
            Some("Syntax error at line 1: Expected integer, found Semicolon at line 1")
        );
        assert_eq!(Reading::Blank.error(), None);
    }

    #[test]
    fn two_reads_of_one_source_are_two_schemas() {
        let first = read(EXAMPLE_PROTO);
        let again = read(EXAMPLE_PROTO);
        assert_eq!(first, first.clone());
        assert_ne!(first, again);
        assert_ne!(first, Reading::Blank);
    }

    /// `main`: keeps the selection (and its JSON) across a reparse.
    #[test]
    fn the_pick_holds_across_a_reparse() {
        let before = pick(&read(EXAMPLE_PROTO), Some(PERSON)).unwrap();
        let edited = format!("{EXAMPLE_PROTO}\n// edited");
        let after = pick(&read(&edited), Some(PERSON)).unwrap();
        assert_eq!(before, after);
        assert!(
            after
                .detail
                .unwrap()
                .display
                .contains("\"status\": \"UNKNOWN\"")
        );
    }

    /// `main`: the sample is annotated with the schema it was made from, so a
    /// reparse in which the message gains an enum field shows its hint at once.
    #[test]
    fn a_reparse_that_changes_the_message_changes_its_sample() {
        let without = "enum Color { RED = 0; } message Person { string name = 1; }";
        let with = "enum Color { RED = 0; BLUE = 1; } message Person { string name = 1; Color color = 2; }";
        let before = pick(&read(without), Some(".Person"))
            .unwrap()
            .detail
            .unwrap();
        assert!(!before.display.contains("//"));
        let after = pick(&read(with), Some(".Person")).unwrap().detail.unwrap();
        assert!(
            after.display.contains("\"color\": \"RED\" // BLUE | RED"),
            "{}",
            after.display
        );
    }

    /// `main`: a late sample of a message does not show once an enum is picked.
    #[test]
    fn an_enum_is_shown_as_its_values_not_as_the_message_before_it() {
        let reading = read(EXAMPLE_PROTO);
        let message = pick(&reading, Some(PERSON)).unwrap();
        let color = pick(&reading, Some(".example.PaymentMethod")).unwrap();
        assert_ne!(message.detail, color.detail);
        let shown = color.detail.unwrap();
        assert!(shown.display.contains("\"name\": \"PaymentMethod\""));
        assert_eq!(shown.display, shown.copy);
    }

    /// `main`: the entry stays picked when its sample fails, and the sample of an
    /// earlier schema does not stay to be copied.
    #[test]
    fn a_failed_sample_leaves_the_entry_picked_with_no_detail() {
        let fan = fan(30);
        let picked = pick(&read(&fan), Some(".M0")).unwrap();
        assert_eq!((picked.id.as_str(), picked.name.as_str()), (".M0", "M0"));
        assert_eq!(
            picked.detail,
            Err("Output is too large (more than 64 MiB)".to_owned())
        );
        // The small ones of the same schema have theirs.
        assert!(pick(&read(&fan), Some(".M29")).unwrap().detail.is_ok());
    }

    #[test]
    fn nothing_is_picked_without_a_schema_or_a_name_it_has() {
        assert_eq!(pick(&read(""), Some(PERSON)), None);
        assert_eq!(pick(&read("message M {"), Some(PERSON)), None);
        assert_eq!(pick(&read(EXAMPLE_PROTO), None), None);
        assert_eq!(pick(&read(EXAMPLE_PROTO), Some(".example.Gone")), None);
    }

    /// Two messages of one name are two entries, each with its own sample.
    #[test]
    fn messages_that_share_a_name_have_their_own_samples() {
        let reading = read(
            "message A { message Item { string inner = 1; } } message Item { string outer = 1; }",
        );
        let inner = pick(&reading, Some(".A.Item")).unwrap().detail.unwrap();
        let outer = pick(&reading, Some(".Item")).unwrap().detail.unwrap();
        assert!(inner.copy.contains("inner") && !inner.copy.contains("outer"));
        assert!(outer.copy.contains("outer") && !outer.copy.contains("inner"));
    }

    /// The page draws again on every keystroke and hands the pick on: a copy of
    /// it shares the sample, not copies it.
    #[test]
    fn a_copy_of_a_pick_shares_its_sample() {
        let picked = pick(&read(EXAMPLE_PROTO), Some(PERSON)).unwrap();
        let again = picked.clone();
        let (Ok(first), Ok(second)) = (&picked.detail, &again.detail) else {
            panic!("a sample");
        };
        assert!(std::rc::Rc::ptr_eq(first, second));
    }

    /// `main`'s dom spec: the sample of an earlier schema does not stay once
    /// regenerating it fails, so it cannot be copied.
    #[test]
    fn a_reparse_that_fails_the_sample_drops_the_one_shown_before() {
        let before = pick(&read(&fan(10)), Some(".M0")).unwrap();
        assert!(before.detail.is_ok());
        let after = pick(&read(&fan(30)), Some(".M0")).unwrap();
        assert_eq!((after.id.as_str(), after.detail.is_err()), (".M0", true));
    }

    /// A sample is shown up to 4 MiB of text: more is a reason, not a page.
    #[test]
    fn a_sample_too_large_to_show_is_a_reason() {
        let large = pick(&read(&fan(16)), Some(".M0")).unwrap();
        assert_eq!(
            large.detail,
            Err("Sample is too large to show (more than 4 MiB)".to_owned())
        );
        // 2^12 leaves are far under the limit.
        assert!(pick(&read(&fan(12)), Some(".M0")).unwrap().detail.is_ok());
    }

    #[test]
    fn a_sample_is_shown_up_to_the_limit_and_not_past_it() {
        use crate::reading::shown;
        use logic_parsers::Detail;
        let sample = |bytes: usize| Detail {
            display: "x".repeat(bytes),
            copy: String::new(),
        };
        assert!(shown(sample(4 * 1024 * 1024)).is_ok());
        assert!(shown(sample(4 * 1024 * 1024 + 1)).is_err());
    }
}
