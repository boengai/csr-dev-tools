//! The Platform layer (ADR-0035 §8): the only Rust code that touches the
//! browser. One module per capability. The public API hands out opaque
//! types only, never a `web-sys` or `js-sys` type.
//!
//! On the host target every call returns [`Error::Unsupported`], so `ui`
//! and Tools build and run native tests. Browser behaviour is checked by
//! the Playwright suites.

#[cfg(target_arch = "wasm32")]
mod blob;
pub mod bridges;
pub mod clipboard;
pub mod clock;
pub mod console;
pub mod crypto;
pub mod date;
pub mod dialog;
pub mod download;
mod element;
mod error;
pub mod events;
pub mod file;
pub mod file_input;
pub mod focus;
#[cfg(target_arch = "wasm32")]
mod globals;
pub mod head;
pub mod image;
pub mod intl;
pub mod locale;
pub mod location;
pub mod navigator;
pub mod object_url;
pub mod pointer;
pub mod popup;
#[cfg(any(target_arch = "wasm32", test))]
mod promise;
pub mod prompt;
pub mod random;
#[cfg(target_arch = "wasm32")]
mod reflect;
pub mod scroll;
pub mod scroll_lock;
pub mod shadow;
pub mod storage;
pub mod stylesheet;
pub mod tab;
pub mod timers;
pub mod worker;
pub mod workers;

pub use element::ElementRef;
pub use error::Error;
