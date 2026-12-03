//! Every case of `main`'s `src/utils/flexbox.spec.ts`, and what the handlers of
//! `FlexboxPlayground.tsx` do. The differential test against `main`'s own
//! function is `tests/javascript.rs`.

use super::*;

/// A state with the gap typed in, as the slider hands it over.
fn gap(text: &str) -> Flexbox {
    let mut flexbox = Flexbox::default();
    flexbox.set_gap(text);
    flexbox
}

/// Item `index`'s field, typed with `text` as its slider hands it over.
fn item(flexbox: &mut Flexbox, index: usize, field: Field, text: &str) {
    flexbox.set_item(index, field, text);
}

mod css;
mod items;
mod state;
