//! How an Engine bridge's files are named, which is all that ties a file in a
//! build to its bridge: the byte check and the output check read it here.
//!
//! A bridge `<name>` emits `bridge-<name>.js`, and any further file as
//! `bridge-<name>.<part>.<ext>`. dx ships each as
//! `assets/bridge-<name>[.<part>]-dxh<hex>.<ext>`.
//!
//! A bridge that bundles packages also emits their licences file,
//! `bridge-<name>.LICENSES.txt`, which ships under that very name, since the
//! module's banner names it, as `licenses/bridge-<name>.LICENSES.txt`: not under
//! `assets/`, which the host caches as immutable. No page fetches it, so
//! [`bridge_of`] and [`shipped_from`], which the byte check reads, do not know it.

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

/// The JavaScript-built worker a `bridges.json` key names, if it is one: the
/// regex worker is `worker-regex` there, and no bridge may be named `worker-…`.
/// Its one output, `entry.js`, is built into its own folder (ADR-0040 §4).
pub fn worker_of_key(key: &str) -> Option<&str> {
    key.strip_prefix("worker-")
        .filter(|name| is_bridge_name(name))
}

/// A JS worker's output file in the facts and in `bridges.json`:
/// `worker-<name>/entry.js`. The build names the folder `worker-<name>-dxh<hash>`
/// (ADR-0040 §2), and the reader drops the hash, so the facts hold one key
/// whatever the files hash to.
pub fn worker_entry(name: &str) -> String {
    format!("worker-{name}/entry.js")
}

/// The worker and file of a path in the Dioxus build that is under a worker's
/// folder: `assets/worker-<name>-dxh<hex>/<file>`.
pub fn shipped_worker(path: &str) -> Option<(&str, &str)> {
    let (folder, file) = path.strip_prefix("assets/")?.split_once('/')?;
    let (name, hash) = folder.strip_prefix("worker-")?.rsplit_once("-dxh")?;
    let hashed = !hash.is_empty() && hash.bytes().all(|b| b.is_ascii_hexdigit());
    (hashed && is_bridge_name(name) && !file.is_empty()).then_some((name, file))
}

/// A bridge is named in kebab-case, as its `bridge(<name>)` PR is titled.
pub fn is_bridge_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The most hex digits of dx's content hash: it is a `u64`, written without leading zeros.
const HASH_DIGITS: usize = 16;

/// The output file a file in a Dioxus build was shipped from, if it is a
/// bridge's: dx puts `-dxh<hex>` before the extension, under `assets/`. What
/// follows `-dxh` is dx's hash only when it is one to sixteen hex digits, so a
/// name such as `bridge-a-dxhzz.js` is not a bridge's shipped file.
pub fn shipped_from(path: &str) -> Option<String> {
    let file = path.strip_prefix("assets/").filter(|f| !f.contains('/'))?;
    let (stem, extension) = file.rsplit_once('.')?;
    let (stem, hash) = stem.rsplit_once("-dxh")?;
    let output = format!("{stem}.{extension}");
    let hashed =
        (1..=HASH_DIGITS).contains(&hash.len()) && hash.bytes().all(|b| b.is_ascii_hexdigit());
    (hashed && bridge_of(&output).is_some()).then_some(output)
}

const LICENCES_SUFFIX: &str = ".LICENSES.txt";

/// The folder of the build that holds the licences files, from its root.
const LICENCES_DIR: &str = "licenses";

/// The name of a bridge's licences file.
pub fn licences_file(name: &str) -> String {
    format!("bridge-{name}{LICENCES_SUFFIX}")
}

/// The path a banner gives for a bridge's licences file: where the site serves
/// it. `build-dioxus.sh` moves the file to `licenses/` at the root of the build,
/// so the path is from the root, and the same for a module in `assets/`.
pub fn licences_path(name: &str) -> String {
    format!("/{LICENCES_DIR}/{}", licences_file(name))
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
