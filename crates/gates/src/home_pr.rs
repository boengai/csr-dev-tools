//! The `app(home)` PR's one reach beyond `crates/app` (`docs/quality/gates.md` →
//! "PR kinds"). `pr_kind` asks it for each changed file.

use crate::paths::{BUNDLE_MEMBER, HOME_BUNDLE, HOME_STAMPER_FILES, home_widget_entry_file};
use crate::pr_kind::PathContext;

/// What the `app(home)` PR changes outside `crates/app`: the bundle crate, the
/// workspace glob it comes under, the stamper's early-fetch lines and, in each
/// default widget's Tool, the one `fn` → `pub fn` line of its entry, and no
/// other file. The last is judged by the diff, which `ctx` holds.
pub(crate) fn file(path: &str, ctx: &PathContext) -> bool {
    path.starts_with(HOME_BUNDLE)
        || (path == "Cargo.toml" && ctx.added_member.as_deref() == Some(BUNDLE_MEMBER))
        || HOME_STAMPER_FILES.contains(&path)
        || (home_widget_entry_file(path) && ctx.pub_only_entries.contains(path))
}
