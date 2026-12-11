//! What each thing the visitor does changes, apart from the drawing:
//! `main`'s `ProtobufCodec.dom.spec.tsx` and the upload handlers of its
//! profiles. The host has no timers, so a pause is over at once.

use std::cell::Cell;

use dioxus::prelude::*;

use super::{PERSON, PERSON_JSON};
use crate::codec::{Action, Outcome};
use crate::session;
use crate::state::{State, use_state};

/// What a test runs, and the direction it runs in.
type Job = (Action, fn(&mut State));

/// Runs `body` in the body of the Tool opened to `action`, which is where a
/// state is made. Dioxus catches a panic in a component, so a failed assertion
/// is taken out of the render and raised again here: it fails the test.
pub(super) fn in_a_state(action: Action, body: fn(&mut State)) {
    type Caught = Box<dyn std::any::Any + Send>;
    thread_local! {
        static BODY: Cell<Option<Job>> = const { Cell::new(None) };
        static FAILED: Cell<Option<Caught>> = const { Cell::new(None) };
    }
    fn app() -> Element {
        if let Some((action, body)) = BODY.with(Cell::take) {
            *session::ASKED.write() = action;
            let mut state = use_state(action);
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(&mut state)));
            if let Err(failure) = run {
                FAILED.with(|failed| failed.set(Some(failure)));
            }
        }
        VNode::empty()
    }
    BODY.with(|slot| slot.set(Some((action, body))));
    VirtualDom::new(app).rebuild_in_place();
    if let Some(failure) = FAILED.with(Cell::take) {
        std::panic::resume_unwind(failure);
    }
}

pub(super) const AB: &str = "message A { string x = 1; }\nmessage B { string y = 1; }";
pub(super) const ABC: &str =
    "message A { string x = 1; }\nmessage B { string y = 1; }\nmessage C { string z = 1; }";

pub(super) fn done(state: &State) -> Option<String> {
    match state.outcome.peek().clone() {
        Outcome::Done(text) => Some(text),
        _ => None,
    }
}

mod encoding {
    use super::*;

    #[test]
    fn a_schema_and_a_source_are_encoded() {
        in_a_state(Action::Encode, |state| {
            assert_eq!(*state.outcome.peek(), Outcome::Empty);
            state.type_schema(PERSON);
            assert_eq!(state.types.peek().names, ["Person"]);
            assert_eq!(*state.outcome.peek(), Outcome::Empty);
            state.type_source(PERSON_JSON.to_owned());
            assert_eq!(done(state).as_deref(), Some("CgVBbGljZRAeGAE="));
        });
    }

    #[test]
    fn a_format_picked_encodes_again_in_it() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(PERSON);
            state.type_source(PERSON_JSON.to_owned());
            state.pick_format("hex".to_owned());
            assert_eq!(done(state).as_deref(), Some("0a05416c696365101e1801"));
            assert_eq!(state.fields.get().encode_format, "hex");
            // The other direction's format is its own.
            assert_eq!(state.fields.get().decode_format, "base64");
        });
    }

    #[test]
    fn a_format_picked_with_no_source_runs_nothing() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(PERSON);
            state.pick_format("hex".to_owned());
            assert_eq!(*state.outcome.peek(), Outcome::Empty);
        });
    }

    #[test]
    fn a_source_that_is_cleared_clears_the_result() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(PERSON);
            state.type_source(PERSON_JSON.to_owned());
            state.type_source(String::new());
            assert_eq!(*state.outcome.peek(), Outcome::Empty);
        });
    }

    #[test]
    fn bad_input_is_an_error_and_a_good_one_after_it_clears_it() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(PERSON);
            state.type_source("{not json".to_owned());
            assert!(matches!(*state.outcome.peek(), Outcome::Failed(_)));
            state.type_source(PERSON_JSON.to_owned());
            assert!(done(state).is_some());
        });
    }

    #[test]
    fn the_fields_are_kept_as_typed() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(AB);
            state.type_source("{\"y\":\"hi\"}".to_owned());
            let fields = state.fields.get();
            assert_eq!(fields.schema, AB);
            assert_eq!(fields.encode_source, "{\"y\":\"hi\"}");
            assert_eq!(fields.decode_source, "");
        });
    }
}

/// `ProtobufCodec — schema edits` of the DOM spec.
mod schema_edits {
    use super::*;

    #[test]
    fn the_output_is_cleared_when_the_schema_stops_yielding_message_types() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(AB);
            state.type_source("{\"x\":\"hi\"}".to_owned());
            assert!(done(state).is_some());
            state.type_schema("syntax = \"proto3\";");
            assert_eq!(*state.outcome.peek(), Outcome::Empty);
            assert_eq!(state.types.peek().names, Vec::<String>::new());
        });
    }

    #[test]
    fn the_message_type_picked_stays_and_encodes_with_the_new_schema() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(AB);
            state.type_source("{\"y\":\"hi\"}".to_owned());
            state.pick_type("B".to_owned());
            assert_eq!(state.message_type(), "B");
            let before = done(state);
            assert!(before.is_some());
            state.type_schema(ABC);
            assert_eq!(state.message_type(), "B");
            assert_eq!(done(state), before);
        });
    }

    #[test]
    fn the_first_message_type_stands_in_when_the_one_picked_is_gone() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(AB);
            state.pick_type("B".to_owned());
            state.type_schema("message A { string x = 1; }");
            assert_eq!(state.message_type(), "A");
        });
    }

    #[test]
    fn a_schema_that_does_not_parse_has_no_types() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(AB);
            state.type_source("{\"x\":\"hi\"}".to_owned());
            state.type_schema("message M { string a = ; }");
            assert!(state.types.peek().error.is_some());
            assert_eq!(state.types.peek().names, Vec::<String>::new());
            assert_eq!(*state.outcome.peek(), Outcome::Empty);
        });
    }

    #[test]
    fn the_message_type_picked_runs_the_codec_at_once() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(AB);
            state.type_source("{\"y\":\"hi\"}".to_owned());
            let first = done(state);
            state.pick_type("B".to_owned());
            assert_ne!(done(state), first);
        });
    }
}

mod uploads {
    use super::*;

    #[test]
    fn an_encode_upload_is_the_source_as_text() {
        in_a_state(Action::Encode, |state| {
            state.type_schema(PERSON);
            state.uploaded("person.json", PERSON_JSON.as_bytes());
            assert_eq!(state.fields.get().encode_source, PERSON_JSON);
            assert_eq!(done(state).as_deref(), Some("CgVBbGljZRAeGAE="));
        });
    }

    #[test]
    fn a_decode_upload_of_base64_text_sets_the_format_and_the_source() {
        in_a_state(Action::Decode, |state| {
            state.type_schema(PERSON);
            state.pick_format("hex".to_owned());
            state.uploaded("payload.txt", b"CgVBbGljZRAeGAE=");
            let fields = state.fields.get();
            assert_eq!(fields.decode_format, "base64");
            assert_eq!(fields.decode_source, "CgVBbGljZRAeGAE=");
            assert!(done(state).is_some());
        });
    }

    #[test]
    fn a_decode_upload_of_hex_text_sets_hex() {
        in_a_state(Action::Decode, |state| {
            state.type_schema(PERSON);
            state.uploaded("payload.txt", b"0a05416c696365101e1801");
            assert_eq!(state.fields.get().decode_format, "hex");
            assert!(done(state).is_some());
        });
    }

    /// The source of a binary upload is one character a byte, not the UTF-8
    /// text of it.
    #[test]
    fn a_decode_upload_of_bytes_is_one_character_a_byte() {
        in_a_state(Action::Decode, |state| {
            state.type_schema(PERSON);
            let bytes = [
                0x0a, 0x05, b'A', b'l', b'i', b'c', b'e', 0x10, 0x1e, 0x18, 0x01,
            ];
            state.uploaded("payload.pb", &bytes);
            let fields = state.fields.get();
            assert_eq!(fields.decode_format, "binary");
            let units: Vec<u32> = fields.decode_source.chars().map(u32::from).collect();
            assert_eq!(units, bytes.map(u32::from));
            assert!(done(state).is_some());
        });
    }

    #[test]
    fn a_decode_upload_with_a_high_byte_keeps_it() {
        in_a_state(Action::Decode, |state| {
            state.uploaded("payload.bin", &[0x0a, 0xff, 0xfe, 0x80]);
            let units: Vec<u32> = state
                .fields
                .get()
                .decode_source
                .chars()
                .map(u32::from)
                .collect();
            assert_eq!(units, [0x0a, 0xff, 0xfe, 0x80]);
        });
    }
}

mod opening {
    use super::*;

    #[test]
    fn the_tiles_buttons_open_each_direction() {
        in_a_state(Action::Encode, |_| {
            session::opened_by(1);
            assert_eq!(session::asked(), Action::Decode);
            assert_eq!(session::asked().title(), "Protobuf Decode");
            session::opened_by(0);
            assert_eq!(session::asked(), Action::Encode);
            assert_eq!(session::asked().title(), "Protobuf Encode");
        });
    }
}
