//! #821 items 3 to 6, as `main` fixed them in #1025: a file read that is no
//! longer wanted, and a result copied or downloaded only for the inputs it was
//! made for. The host has no timers, so a pause is over at once.

use std::cell::Cell;

use dioxus::prelude::*;

use super::state_cases::{AB, ABC, done, in_a_state};
use super::{PERSON, PERSON_JSON};
use crate::codec::{Action, Outcome};
use crate::session::{self, Fields};

const HEX: &str = "0a05416c696365101e1801";

/// A schema whose only message has the field a whitespace source holds.
const D: &str = "message M { int32 d = 4; }";

#[test]
fn a_pb_upload_of_hex_text_is_binary_and_picking_hex_decodes_it() {
    in_a_state(Action::Decode, |state| {
        state.type_schema(PERSON);
        state.uploaded("payload.pb", HEX.as_bytes());
        let fields = state.fields.get();
        assert_eq!(fields.decode_format, "binary");
        assert_eq!(fields.decode_source, HEX);
        // The bytes of the text are not a message, so it says so.
        assert!(!matches!(*state.outcome.peek(), Outcome::Done(_)));
        state.pick_format("hex".to_owned());
        assert!(done(state).is_some_and(|json| json.contains("Alice")));
    });
}

#[test]
fn bytes_that_are_hex_digits_come_back_as_they_were_encoded() {
    in_a_state(Action::Decode, |state| {
        state.type_schema("message M { repeated int32 b = 6; }");
        // `{"b":[56,49]}` encodes to `30 38 30 31`: every byte a hex digit.
        let bytes = [0x30, 0x38, 0x30, 0x31];
        state.uploaded("encoded_M_1.pb", &bytes);
        assert_eq!(state.fields.get().decode_format, "binary");
        let json: serde_json::Value =
            serde_json::from_str(&done(state).unwrap_or_default()).unwrap_or_default();
        assert_eq!(json["b"], serde_json::json!([56, 49]));
    });
}

#[test]
fn a_pb_upload_gives_no_auto_detected_notice_and_a_txt_one_does() {
    use crate::upload::read_upload;
    let pb = read_upload(Action::Decode, "a.pb", HEX.as_bytes());
    assert!(
        pb.notice
            .is_some_and(|text| !text.contains("Auto-detected"))
    );
    let txt = read_upload(Action::Decode, "a.txt", HEX.as_bytes());
    assert_eq!(txt.notice.as_deref(), Some("Auto-detected format: hex"));
}

#[test]
fn a_source_of_whitespace_bytes_is_decoded_in_binary() {
    in_a_state(Action::Decode, |state| {
        state.type_schema(D);
        state.pick_format("binary".to_owned());
        state.type_source("  ".to_owned());
        assert!(done(state).is_some_and(|json| json.contains("\"d\": 32")));
        state.pick_format("hex".to_owned());
        assert_eq!(*state.outcome.peek(), Outcome::Empty);
    });
}

#[test]
fn a_result_of_zero_bytes_is_a_result_that_can_be_downloaded() {
    in_a_state(Action::Encode, |state| {
        state.type_schema(PERSON);
        state.type_source("{}".to_owned());
        assert_eq!(*state.outcome.peek(), Outcome::Done(String::new()));
        assert!(state.is_current());
    });
}

#[test]
fn a_read_that_a_later_upload_supersedes_does_nothing() {
    in_a_state(Action::Decode, |state| {
        state.type_schema(PERSON);
        let first = session::supersede_reads();
        let second = session::supersede_reads();
        state.landed(first, "a.txt", Ok::<_, String>(HEX.as_bytes().to_vec()));
        assert_eq!(state.fields.get().decode_source, "");
        assert_eq!(*state.outcome.peek(), Outcome::Empty);
        state.landed(
            second,
            "b.txt",
            Ok::<_, String>(b"CgVBbGljZRAeGAE=".to_vec()),
        );
        assert_eq!(state.fields.get().decode_source, "CgVBbGljZRAeGAE=");
    });
}

#[test]
fn a_read_that_typing_in_the_source_supersedes_does_nothing() {
    in_a_state(Action::Decode, |state| {
        state.type_schema(PERSON);
        let ticket = session::supersede_reads();
        state.type_source("CgVBbGljZRAeGAE=".to_owned());
        state.landed(ticket, "a.txt", Ok::<_, String>(HEX.as_bytes().to_vec()));
        let fields = state.fields.get();
        assert_eq!(fields.decode_source, "CgVBbGljZRAeGAE=");
        assert_eq!(fields.decode_format, "base64");
    });
}

#[test]
fn a_read_that_ends_wanted_is_applied_to_the_schema_and_type_as_they_are_now() {
    in_a_state(Action::Encode, |state| {
        state.type_schema(AB);
        let ticket = session::supersede_reads();
        // Edited during the read.
        state.type_schema(ABC);
        state.pick_type("C".to_owned());
        state.landed(
            ticket,
            "a.json",
            Ok::<_, String>(b"{\"z\":\"hi\"}".to_vec()),
        );
        assert_eq!(state.message_type(), "C");
        assert!(done(state).is_some());
        assert!(state.is_current());
    });
}

#[test]
fn a_read_that_ended_in_an_error_and_is_stale_has_no_effect() {
    in_a_state(Action::Decode, |state| {
        state.type_schema(PERSON);
        let ticket = session::supersede_reads();
        session::supersede_reads();
        state.landed(ticket, "a.pb", Err::<Vec<u8>, _>("denied".to_owned()));
        assert_eq!(state.fields.get().decode_source, "");
    });
}

#[test]
fn closing_the_dialog_makes_a_read_under_way_stale() {
    thread_local! {
        static TICKET: Cell<u64> = const { Cell::new(0) };
    }
    in_a_state(Action::Decode, |_| {
        TICKET.with(|ticket| ticket.set(session::supersede_reads()));
        assert!(session::is_wanted(TICKET.with(Cell::get)));
    });
    // The VirtualDom is gone with the body and its hooks.
    assert!(!session::is_wanted(TICKET.with(Cell::get)));
}

#[test]
fn the_result_is_current_only_for_the_inputs_it_was_made_for() {
    in_a_state(Action::Encode, |state| {
        state.type_schema(PERSON);
        assert!(!state.is_current() || *state.outcome.peek() == Outcome::Empty);
        state.type_source(PERSON_JSON.to_owned());
        assert!(state.is_current());
        // The source was typed and its pause is not over.
        let fields = state.fields.get();
        state
            .fields
            .set(fields.clone().with_source(Action::Encode, "{}".to_owned()));
        assert!(!state.is_current());
        // The inputs return to what the result was made for.
        state.fields.set(fields);
        assert!(state.is_current());
    });
}

#[test]
fn a_format_or_a_message_type_picked_makes_it_current_again_when_the_result_lands() {
    in_a_state(Action::Encode, |state| {
        state.type_schema(AB);
        state.type_source("{\"y\":\"hi\"}".to_owned());
        assert!(state.is_current());
        state.pick_format("hex".to_owned());
        assert!(state.is_current());
        state.pick_type("B".to_owned());
        assert!(state.is_current());
    });
}

/// The edited schema is not parsed yet, so the message types are still the
/// previous schema's: whatever the codec computes meanwhile is not current.
#[test]
fn nothing_is_current_while_the_schema_waits_to_be_read() {
    in_a_state(Action::Encode, |state| {
        state.type_schema(AB);
        state.type_source("{\"y\":\"hi\"}".to_owned());
        state.pick_type("B".to_owned());
        // The typed schema is saved at once and read after a pause.
        let fields = state.fields.get();
        state.fields.set(Fields {
            schema: "message A { string x = 1; }".to_owned(),
            ..fields
        });
        state.pick_format("hex".to_owned());
        assert!(!state.is_current());
        state.type_schema("message A { string x = 1; }");
        assert!(state.is_current());
    });
}

#[test]
fn an_edit_that_ends_in_an_error_or_nothing_leaves_nothing_to_act_on() {
    in_a_state(Action::Encode, |state| {
        state.type_schema(PERSON);
        state.type_source(PERSON_JSON.to_owned());
        state.type_source("{not json".to_owned());
        assert!(matches!(*state.outcome.peek(), Outcome::Failed(_)));
        state.type_source(String::new());
        assert_eq!(*state.outcome.peek(), Outcome::Empty);
    });
}
