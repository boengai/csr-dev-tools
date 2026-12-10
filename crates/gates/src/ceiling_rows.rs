//! The ceiling file's row check (`docs/quality/gates.md` → "Byte ceilings"):
//! which rows a PR may add, change or remove. It runs in `pr-body`, next to the
//! path check, which sees only that the ceiling file changed.

use std::collections::BTreeSet;

use crate::Finding;
use crate::bridge_files::row_key;
use crate::bytes::Rows;
use crate::paths::{CEILING_FILE, tool_key};
use crate::pr_kind::Kind;
use crate::tool_rows::tool_rows;
use crate::worker_files;

/// The modules the app itself loads late: the home page's widgets, the
/// navigation drawer, the command palette and the settings (issues 222 to
/// 224), and the one over the default widgets' Tools (#994). They are no
/// Tool's, so the `app(…)` PR that first ships one sets its row.
const APP_MODULE_ROWS: [&str; 5] = [
    "wasm:DashboardEntry",
    "wasm:HomeWidgetsEntry",
    "wasm:PaletteEntry",
    "wasm:SettingsEntry",
    "wasm:SidebarEntry",
];

/// A `port` or `shell` PR only adds rows for its own Tool, a `bridge(<name>)`
/// PR only its bridge's, a `worker(<name>)` PR only its worker's and an
/// `app(…)` PR only those of [`APP_MODULE_ROWS`]; only a `gates` PR (or a sync) changes or removes one. `changed` are the PR's changed paths,
/// which name a `shell` PR's Tool.
pub fn check_ceiling_rows(kind: &Kind, changed: &[&str], base: &Rows, head: &Rows) -> Vec<Finding> {
    let own: BTreeSet<String> = match kind {
        Kind::Gates | Kind::Sync => return Vec::new(),
        Kind::Port { key } => tool_rows(key).into(),
        Kind::Shell { .. } => changed
            .iter()
            .filter_map(|path| tool_key(path))
            .flat_map(tool_rows)
            .collect(),
        Kind::Foundation { layer, part } if layer == "bridge" => [row_key(part)].into(),
        Kind::Foundation { layer, part } if layer == "worker" => {
            [worker_files::row_key(part)].into()
        }
        Kind::Foundation { layer, .. } if layer == "app" => {
            APP_MODULE_ROWS.map(str::to_owned).into()
        }
        _ => BTreeSet::new(),
    };
    let mut findings = Vec::new();
    for (key, before) in base {
        if head.get(key) != Some(before) {
            findings.push(Finding::new(
                "ceiling-rows",
                key,
                0,
                format!("only a `gates` PR changes or removes a row of {CEILING_FILE}"),
            ));
        }
    }
    for key in head.keys().filter(|key| !base.contains_key(*key)) {
        if !own.contains(key) {
            findings.push(Finding::new(
                "ceiling-rows",
                key,
                0,
                format!(
                    "a {} PR adds rows for its own Tool, bridge, worker or app module only",
                    kind.label()
                ),
            ));
        }
    }
    findings
}
