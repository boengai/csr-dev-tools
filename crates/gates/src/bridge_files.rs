//! How an Engine bridge's files are named, which is all that ties a file in a
//! build to its bridge: the byte check and the output check read it here.
//!
//! A bridge `<name>` emits `bridge-<name>.js`, and any further file as
//! `bridge-<name>.<part>.<ext>`. dx ships each as
//! `assets/bridge-<name>[.<part>]-dxh<hex>.<ext>`.
//!
//! A bridge that bundles packages also emits their licences file,
//! `bridge-<name>.LICENSES.txt`, which ships under that very name, since the
//! module's banner names it. No page fetches it, so [`bridge_of`] and
//! [`shipped_from`], which the byte check reads, do not know it.

/// What dx ships and the byte check measures. A bridge's output holds nothing else.
const EXTENSIONS: [&str; 4] = ["js", "mjs", "css", "wasm"];

/// The bridge an output file belongs to, if it is named as a bridge's file.
pub fn bridge_of(file: &str) -> Option<&str> {
    let (stem, extension) = file.strip_prefix("bridge-")?.rsplit_once('.')?;
    let (name, part) = match stem.split_once('.') {
        Some((name, part)) => (name, Some(part)),
        None => (stem, None),
    };
    let named = EXTENSIONS.contains(&extension)
        && is_bridge_name(name)
        && part.is_none_or(|part| !part.is_empty());
    named.then_some(name)
}

/// A bridge is named in kebab-case, as its `bridge(<name>)` PR is titled.
pub fn is_bridge_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The output file a file in a Dioxus build was shipped from, if it is a
/// bridge's: dx puts `-dxh<hex>` before the extension, under `assets/`.
pub fn shipped_from(path: &str) -> Option<String> {
    let file = path.strip_prefix("assets/").filter(|f| !f.contains('/'))?;
    let (stem, extension) = file.rsplit_once('.')?;
    let (stem, hash) = stem.rsplit_once("-dxh")?;
    let output = format!("{stem}.{extension}");
    (!hash.is_empty() && bridge_of(&output).is_some()).then_some(output)
}

const LICENCES_SUFFIX: &str = ".LICENSES.txt";

/// The name of a bridge's licences file.
pub fn licences_file(name: &str) -> String {
    format!("bridge-{name}{LICENCES_SUFFIX}")
}

/// The bridge a licences file belongs to, if it is named as one.
pub fn licences_of(file: &str) -> Option<&str> {
    let name = file
        .strip_prefix("bridge-")?
        .strip_suffix(LICENCES_SUFFIX)?;
    is_bridge_name(name).then_some(name)
}

/// A bridge's row in the ceiling file: the sum of the files it ships.
pub fn row_key(name: &str) -> String {
    format!("bridge:{name}")
}
