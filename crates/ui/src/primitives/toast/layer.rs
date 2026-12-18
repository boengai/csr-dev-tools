//! The toast list in the top layer (#348).

use dioxus::logger::tracing::warn;
use platform::ElementRef;
use platform::popup::{self, Shown};

/// Puts the list in the top layer. Whether it went: a browser with no `popover`
/// leaves it where it is drawn.
pub(super) fn into_top_layer(list: &ElementRef) -> bool {
    match popup::show(list) {
        Ok(Shown::TopLayer) => true,
        Ok(Shown::InPlace) => false,
        Err(error) => {
            warn!("the toast list cannot go to the top layer: {error}");
            false
        }
    }
}
