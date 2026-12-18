//! What the banner of a bridge's file names, part of the bridge output check
//! (`docs/quality/gates.md` → "Engine bridges" → "Notices"): a path of the
//! build, from the site's root.

use crate::Finding;
use crate::bridge_facts::Facts;

const RULE: &str = "bridge-shipped";

/// Each banner of each output, a worker's file and a copied one included, names
/// a path of the build: from its root, as the site serves it. A banner that names
/// the file with no folder points at nothing, since the module is in `assets/` and
/// the file in `licenses/`.
pub(crate) fn check_banner_paths(facts: &Facts) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (file, output) in &facts.outputs {
        for comment in &output.legal_comments {
            let Some(path) = comment.trim().strip_prefix("! Licences:").map(str::trim) else {
                continue;
            };
            // Under `licenses/`, which no cache rule reaches, as `licences_path` says.
            let served = path.strip_prefix('/').is_some_and(|rest| {
                rest.starts_with("licenses/") && facts.shipped.contains_key(rest)
            });
            if !served {
                let message = format!(
                    "its banner names `{path}`, which the build does not ship under licenses/: a banner names the path from the site's root"
                );
                findings.push(Finding::new(RULE, file, 0, message));
            }
        }
    }
    findings
}
