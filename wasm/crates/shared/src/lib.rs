//! The path `hash` and `hmac` reach `logic-shared` by until each is split
//! (ADR-0035 §5). It has nothing to export to JavaScript.

pub use logic_shared::{bytes_to_hex, sha256, sha384, sha512};
