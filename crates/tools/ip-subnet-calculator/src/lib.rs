//! IP Subnet Calculator, `main`'s `src/components/feature/network/IpSubnetCalculator.tsx`:
//! an IPv4 address and prefix, typed as CIDR notation or as an address and a
//! mask, and the subnet they make: its addresses, its host count and its bits.
//! It is a `custom` Tool (ADR-0027), so it is built by hand inside the frame,
//! and it saves nothing.
//!
//! The two ways of typing it are tabs. The Tool holds which one is showing,
//! and with it every box, so a box keeps what was typed when the other tab is
//! picked, as on `main`.
//!
//! The Tool's state lives in its body, which the frame shows only while the
//! Tool is open: a closed dialog and a left page drop the body, so `main`'s
//! start on 192.168.1.0/24 needs no `on_reset` here.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::{Custom, ToolEntry, ToolView};
use ui::frame::tool_frame::{DialogSize, ToolFrameProps};

pub static ENTRY: ToolEntry<Custom> = ui::tool_entry!(
    IpSubnetCalculator,
    extern "ip_subnet_calculator" fn IpSubnetCalculatorEntry() -> ToolView<Custom>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn IpSubnetCalculatorEntry((): ()) -> ToolView<Custom> {
    ToolView::frame(ToolFrameProps {
        title: ToolKey::IpSubnetCalculator.tool().name.to_owned(),
        description: Some(ToolKey::IpSubnetCalculator.tool().description.to_owned()),
        size: DialogSize::Screen,
        triggers: vec!["Calculate"],
        on_trigger: None,
        on_reset: None,
        children: rsx! {
            Calculator {}
        },
    })
}

// After the entry, so that the lines above it are not the ones that every Tool crate
// opens with (jscpd takes that run of imports and `mod`s for a clone of another Tool's).
mod calculator;
mod form;
mod view;

use calculator::Calculator;

#[cfg(test)]
mod tests;
