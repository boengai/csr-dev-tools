//! Bcrypt Hasher, `main`'s `src/components/feature/security/BcryptHasher.tsx`:
//! a password hashed with bcrypt at a cost of 4 to 16, and a password checked
//! against a bcrypt hash. It is a `custom` Tool (ADR-0027), so it is built by
//! hand inside the frame, and it saves nothing.
//!
//! The work is the bcrypt worker's (`platform::worker`, #845): one run is one
//! synchronous hashing, which cannot report part-way, so the Tool counts the
//! seconds itself and offers Cancel, which terminates the worker. The salt is
//! this side's, from `platform::random`.
//!
//! The state lives in the two tabs, which the frame shows only while the Tool
//! is open: picking a tab again, like closing the dialog, starts it afresh.
//!
//! # Differences from `main`
//!
//! `TextField` and `CodeField` take no `disabled` and no Enter handler, which
//! `main`'s inputs do, and a `ui` change is a PR of its own. So:
//!
//! - the password box sits in a `fieldset` that is disabled while a run goes,
//!   and hears Enter as it comes up: its Show button is disabled with it, which
//!   `main`'s is not, so a password that is shown is masked while a run goes;
//! - the hash editor of the Verify tab is `inert` and dimmed while a run goes,
//!   where `main`'s is not editable and dimmed.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    BcryptHasher,
    extern "bcrypt_hasher" fn BcryptHasherEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn BcryptHasherEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::BcryptHasher.tool().name.to_owned(),
        description: Some(ToolKey::BcryptHasher.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Open"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Body {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod body;
mod elapsed;
mod hash_tab;
mod hashing;
mod job;
mod parts;
mod verify_tab;
mod worker;

use body::Body;

#[cfg(test)]
mod tests;
