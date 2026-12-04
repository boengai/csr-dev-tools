//! What `main`'s `ProtobufToJson.tsx` draws that the state decides.

use super::*;

mod page;

use page::{Args, render};

use crate::example::EXAMPLE_PROTO;

mod empty {
    use super::*;

    #[test]
    fn the_empty_tool_offers_the_editor_and_the_example() {
        let page = render(Args::default());
        assert_eq!(page.attrs("data-testid"), ["code-input-proto-input"]);
        assert!(page.says(
            "Paste a .proto definition to explore its message types and generate sample JSON"
        ));
        assert!(page.says("Load Example"));
    }

    #[test]
    fn the_editor_is_named_by_a_label_that_is_not_drawn() {
        let page = render(Args::default());
        let classes = page.attrs("class");
        let hiding = classes.iter().filter(|c| c.contains("[&_label]:sr-only"));
        assert_eq!(
            (page.says("Proto definition input"), hiding.count()),
            (true, 1)
        );
        // The editor holds its own placeholder.
        assert_eq!(page.attrs("placeholder"), [] as [&str; 0]);
    }
}

mod error {
    use super::*;

    #[test]
    fn an_error_is_the_status_and_nothing_else_is_shown() {
        let page = render(Args::reading("message M {\n  string a = ;\n}"));
        assert!(page.attrs("role").contains(&"alert"));
        assert!(
            page.texts
                .iter()
                // The parser names the line of the token after the one it refused.
                .any(|text| text.starts_with("Syntax error at line 3: "))
        );
        assert!(
            !page.says("Load Example"),
            "an error is not the empty state"
        );
        assert!(!page.names("M - Message type"));
    }

    #[test]
    fn a_fault_of_the_editor_is_the_status_too() {
        let page = render(Args {
            fault: Some("no browser to load a bridge in".to_owned()),
            ..Args::default()
        });
        assert!(page.says("no browser to load a bridge in"));
        assert!(!page.says("Load Example"));
    }
}

mod list {
    use super::*;

    #[test]
    fn every_message_and_enum_is_listed_with_its_kind() {
        let page = render(Args::reading(EXAMPLE_PROTO));
        for label in [
            "Person - Message type",
            "Address - Message type",
            "Order - Message type",
            "OrderItem - Message type",
            "Status - Enum type",
            "PaymentMethod - Enum type",
        ] {
            assert!(page.names(label), "{label}");
        }
        assert!(page.names("Message type") && page.names("Enum type"));
        assert!(!page.says("Load Example"));
    }

    #[test]
    fn no_entry_picked_asks_for_one() {
        let page = render(Args::reading(EXAMPLE_PROTO));
        assert!(page.says("Select a message from the list to view its JSON structure"));
        assert!(!page.names("Copy JSON to clipboard"));
    }

    #[test]
    fn a_schema_with_nothing_in_it_says_so() {
        let page = render(Args::reading("syntax = \"proto3\";"));
        assert!(page.says("No message types found"));
    }

    #[test]
    fn the_entry_picked_is_marked() {
        let page = render(Args::reading(EXAMPLE_PROTO).picking(".example.Order"));
        assert_eq!(page.attrs("aria-current"), ["true"]);
        assert_eq!(
            page.attrs("data-state")
                .iter()
                .filter(|state| **state == "active")
                .count(),
            1
        );
    }
}

mod detail {
    use super::*;

    #[test]
    fn a_message_is_its_sample_with_the_hints_and_a_copy_button() {
        let page = render(Args::reading(EXAMPLE_PROTO).picking(".example.Person"));
        assert!(page.says("Person"));
        assert!(page.names("Copy Copy JSON to clipboard"));
        let shown = page.texts.iter().find(|text| text.contains("\"status\""));
        let shown = shown.map_or("", String::as_str);
        assert!(
            shown.contains("\"status\": \"UNKNOWN\", // ACTIVE | INACTIVE | UNKNOWN"),
            "{shown}"
        );
        assert!(
            shown.contains("\"zipCode\"") || shown.contains("\"address\": {"),
            "{shown}"
        );
    }

    #[test]
    fn an_enum_is_its_name_and_values() {
        let page = render(Args::reading(EXAMPLE_PROTO).picking(".example.PaymentMethod"));
        assert!(page.says("PaymentMethod"));
        assert!(page.names("Copy Copy JSON to clipboard"));
        assert!(
            page.texts
                .iter()
                .any(|text| text.contains("\"CREDIT_CARD\": 0"))
        );
        assert!(!page.says("Select a message from the list to view its JSON structure"));
    }

    #[test]
    fn a_sample_that_cannot_be_made_leaves_the_entry_picked_and_the_detail_empty() {
        // Two fields of the next message at each of 30 levels: 2^30 leaves.
        let source = crate::tests::fan(30);
        let page = render(Args::reading(&source).picking(".M0"));
        assert_eq!(page.attrs("aria-current"), ["true"]);
        assert!(page.says("Output is too large (more than 64 MiB)"));
        assert!(!page.says("Select a message from the list to view its JSON structure"));
        assert!(
            !page.names("Copy Copy JSON to clipboard"),
            "nothing to copy"
        );
    }

    #[test]
    fn the_hints_in_the_view_are_not_in_what_copy_takes() {
        let schema = read(EXAMPLE_PROTO);
        let picked = pick(&schema, Some(".example.Person")).unwrap();
        let shown = picked.detail.unwrap();
        assert!(shown.display.contains("// "));
        assert!(!shown.copy.contains("//"));
        assert!(shown.copy.contains("\"status\": \"UNKNOWN\","));
    }

    #[test]
    fn what_a_source_says_is_text_never_markup() {
        let page = render(
            Args::reading("message M { string a = 1; } // <img src=x onerror=alert(1)>\n")
                .picking(".M"),
        );
        assert!(page.says("M"));
        assert_eq!(page.attrs("onerror"), [] as [&str; 0]);
    }
}
