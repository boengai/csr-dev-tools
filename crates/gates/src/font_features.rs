//! The dependency features that embed fonts of their own (#897,
//! `docs/quality/gates.md` → "Font notices"): a font that no file of the
//! repository holds, so the walk over files cannot see it.

use std::collections::BTreeMap;
use std::path::Path;

use crate::Finding;
use crate::font_notices::NOTICE;

/// Dependency features that embed fonts of their own, with no font file in the
/// repository: `typst-assets`' `fonts` is Libertinus, `DejaVu` and New Computer
/// Modern Math, and `hayro`'s `embed-fonts` the Foxit standard fonts. Turning
/// one on needs notices for those, or this list's entry removed with a reason.
pub const FONT_FEATURES: [(&str, &str); 4] = [
    ("typst-assets", "fonts"),
    ("hayro", "embed-fonts"),
    ("hayro-interpret", "embed-fonts"),
    ("hayro-svg", "embed-fonts"),
];

/// The features a dependency has on that embed fonts: each package of
/// `enabled` (its name and the features cargo resolved for it) with one of
/// [`FONT_FEATURES`] on.
pub fn check_features(enabled: &[(String, Vec<String>)]) -> Vec<Finding> {
    FONT_FEATURES
        .iter()
        .flat_map(|(package, feature)| {
            enabled
                .iter()
                .filter(move |(name, features)| {
                    name == package && features.iter().any(|f| f == feature)
                })
                .map(move |_| {
                    let message =
                        format!("`{feature}` is on: it embeds fonts that {NOTICE} does not name");
                    Finding::new("font-feature", *package, 0, message)
                })
        })
        .collect()
}

/// The features cargo resolves for each package that the workspace builds for
/// `wasm32-unknown-unknown`, where every worker and the app run.
pub fn resolved_features(root: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let metadata = cargo_metadata::MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .other_options(vec![
            "--offline".to_owned(),
            "--filter-platform".to_owned(),
            "wasm32-unknown-unknown".to_owned(),
        ])
        .exec()
        .map_err(|error| format!("cannot resolve the dependencies: {error}"))?;
    let resolve = metadata.resolve.ok_or("cargo resolved no dependencies")?;
    let names: BTreeMap<_, _> = metadata
        .packages
        .iter()
        .map(|package| (&package.id, package.name.to_string()))
        .collect();
    Ok(resolve
        .nodes
        .iter()
        .filter_map(|node| {
            let name = names.get(&node.id)?;
            Some((
                name.clone(),
                node.features.iter().map(ToString::to_string).collect(),
            ))
        })
        .collect())
}
