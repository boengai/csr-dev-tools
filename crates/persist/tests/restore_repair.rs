//! Parts that are each fine alone and only together are not: the named ones
//! take their defaults, and the fields the type does not name stay where they
//! were, as React's `{ ...fields, ...declared }` keeps them.

use persist::{MemoryStore, Saved};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// What a write of the value as it was read leaves in storage.
fn written_back<T: Serialize + DeserializeOwned + Default>(stored: &str) -> String {
    let store: MemoryStore = [("k", stored)].into_iter().collect();
    let (mut saved, value) = Saved::<T>::read(&store, "k");
    assert_eq!(saved.write(&store, &value), Ok(()));
    store.snapshot().remove("k").unwrap_or_default()
}

/// At most one side is not 0.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(try_from = "Pair", into = "Pair")]
struct OneSided(Pair);

#[derive(Clone, Default, Serialize, Deserialize)]
struct Pair {
    a: u8,
    b: u8,
}

impl TryFrom<Pair> for OneSided {
    type Error = &'static str;
    fn try_from(pair: Pair) -> Result<Self, Self::Error> {
        let one = pair.a == 0 || pair.b == 0;
        one.then_some(Self(pair)).ok_or("both sides")
    }
}

impl From<OneSided> for Pair {
    fn from(one: OneSided) -> Self {
        one.0
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Holder {
    one: OneSided,
    n: u8,
}

#[test]
fn the_whole_value_and_a_part_of_it_keep_their_unnamed_fields_when_reset() {
    assert_eq!(
        written_back::<OneSided>(r#"{"c":7,"a":1,"b":1,"d":[1]}"#),
        r#"{"c":7,"a":0,"b":0,"d":[1]}"#
    );
    assert_eq!(
        written_back::<Holder>(r#"{"later":2,"one":{"c":7,"a":1,"b":1},"n":4}"#),
        r#"{"later":2,"one":{"c":7,"a":0,"b":0},"n":4}"#
    );
}

/// An end is allowed only while the start is 0, and there is one end at most.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(try_from = "Ends", into = "Ends")]
struct Span(Ends);

#[derive(Clone, Default, Serialize, Deserialize)]
struct Ends {
    start: Start,
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last: Option<u8>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Start {
    n: u8,
}

impl TryFrom<Ends> for Span {
    type Error = &'static str;
    fn try_from(ends: Ends) -> Result<Self, Self::Error> {
        let single = ends.end.is_none() || ends.last.is_none();
        let open = ends.start.n == 0 || ends.end.is_none();
        (single && open).then_some(Self(ends)).ok_or("two ends")
    }
}

impl From<Span> for Ends {
    fn from(span: Span) -> Self {
        span.0
    }
}

#[test]
fn a_reset_part_keeps_unnamed_fields_at_every_depth_and_the_optional_ones_that_still_fit() {
    assert_eq!(
        written_back::<Span>(r#"{"start":{"deep":true,"n":1},"end":3,"later":1}"#),
        r#"{"start":{"deep":true,"n":0},"end":3,"later":1}"#
    );
    // Of two optional fields that disagree, the later one is dropped.
    assert_eq!(
        written_back::<Span>(r#"{"last":4,"end":3,"later":1,"start":{"n":0}}"#),
        r#"{"last":4,"later":1,"start":{"n":0}}"#
    );
}
