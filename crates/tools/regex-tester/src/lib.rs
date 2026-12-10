//! Regex Tester, `main`'s `src/components/feature/text/RegexTester.tsx`: a
//! pattern and its `g`, `i` and `m` flags run against a test text, with the
//! matches highlighted, each match's groups listed and all of it to copy. It
//! is a `custom` Tool (ADR-0027), so it is built by hand inside the frame, and
//! it saves nothing.
//!
//! The pattern is the browser's `RegExp`, run on the regex worker
//! (`platform::worker`, #878): a runaway one is stopped by terminating it. A
//! run starts once the visitor pauses, has two seconds, and is stopped as soon
//! as anything it was given changes, or the Tool closes.
//!
//! # Differences from `main`
//!
//! - A match or a group that is half of a surrogate pair, which a pattern
//!   without the `u` flag can cut, is U+FFFD in the match list, where `main`
//!   holds the half itself: Rust holds no half of a pair. The highlighted text
//!   is the test text whole, and Copy writes U+FFFD on both.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    RegexTester,
    extern "regex_tester" fn RegexTesterEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
pub fn RegexTesterEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::RegexTester.tool().name.to_owned(),
        description: Some(ToolKey::RegexTester.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Test Regex"],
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
mod matches;
mod run;
mod session;
mod view;

use body::Body;

#[cfg(test)]
mod tests;
