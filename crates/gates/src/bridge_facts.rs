//! What `scripts/read-bridges.mjs` read of the Engine bridges, which
//! `bridge_outputs` judges. A key it does not know is an error, so a fact the
//! script renames cannot drop out of the check unseen.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

/// What one JavaScript or TypeScript file loads, read from its syntax tree.
#[derive(Debug, Default)]
pub struct Loads {
    /// Static `import`s. A source file's type-only ones are left out.
    pub imports: Vec<String>,
    /// `export … from`.
    pub reexports: Vec<String>,
    /// `import()` of a fixed string.
    pub fixed_imports: Vec<String>,
    /// `import()` of anything else, as written.
    pub computed_imports: Vec<String>,
    /// The fixed string of each `new URL('…', import.meta.url)`.
    pub meta_urls: Vec<String>,
    /// What Vite may turn into files of a bundle, leaving nothing for the lists
    /// above, as written. Only a source file's are judged.
    pub expansions: Vec<String>,
}

/// One bridge of `bridges.json`.
#[derive(Debug)]
pub struct Declared {
    pub entry: String,
    /// The exact files its build emits.
    pub files: Vec<String>,
}

/// One file of the bridge build's output.
#[derive(Debug)]
pub struct Output {
    pub sha256: String,
    /// Empty for a stylesheet or a wasm file, which are not parsed.
    pub loads: Loads,
    /// Each comment a minifier must keep (one that opens with `!`, or holds
    /// `@license` or `@preserve`), without its delimiters. Empty for a file that is not parsed.
    pub legal_comments: Vec<String>,
    /// The content of a licences file. No other file's is read.
    pub text: Option<String>,
    /// The folder a JavaScript worker's build wrote the file into. A bridge's has none.
    pub folder: Option<String>,
    /// What the script dx ships from that folder loads. dx re-minifies it, so it is
    /// parsed itself. None for a bridge's file, and for a worker's that did not ship.
    pub shipped_loads: Option<Loads>,
}

/// A package a bridge bundles, as the reader found it.
#[derive(Debug)]
pub struct Bundled {
    /// The licence id its `package.json` names.
    pub licence: Option<String>,
    /// The text of every licence and notice file it holds. A package whose
    /// files could not be read has none.
    pub texts: Vec<String>,
    /// Whether only an optional dependency or peer leads to it. The check asks
    /// for its section only when its own legal comment is in the module.
    pub optional: bool,
}

/// The notice of code that a bundled package holds from elsewhere, from the
/// bridges package's `embedded-licences.json`.
#[derive(Debug)]
pub struct Embedded {
    /// The licence id of that code.
    pub licence: String,
    /// The text of its licence file, as committed beside the table.
    pub text: String,
}

/// The packages a bridge bundles, each by `<name>@<version>`.
pub type Packages = BTreeMap<String, Bundled>;

#[derive(Debug)]
pub struct Facts {
    pub manifest: BTreeMap<String, Declared>,
    /// The `dependencies` of the bridges package.
    pub dependencies: Vec<String>,
    /// Each source file that may ship, by its path in the bridges package.
    pub sources: BTreeMap<String, Loads>,
    /// Each symlink in the bridges package, `node_modules` aside.
    pub symlinks: Vec<String>,
    /// Each file the bridge build wrote.
    pub outputs: BTreeMap<String, Output>,
    /// What each bridge bundles, by bridge name. The reader follows the
    /// sources and each `package.json`, so the build has no say in it.
    pub notices: BTreeMap<String, Packages>,
    /// Each entry of the bridges package's `embedded-licences.json`, by the
    /// name its code's legal comment opens with.
    pub embedded: BTreeMap<String, Embedded>,
    /// The sha256 of each file under the Dioxus build's `assets/`, by path.
    pub shipped: BTreeMap<String, String>,
}

impl Facts {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let value: Value =
            serde_json::from_str(text).map_err(|error| format!("is not JSON: {error}"))?;
        let part = |name: &str| value.get(name).ok_or_else(|| format!("has no `{name}`"));
        Ok(Self {
            manifest: map(part("manifest")?, "manifest", declared)?,
            dependencies: strings(part("dependencies")?, "dependencies")?,
            sources: map(part("sources")?, "sources", |at, value| {
                loads(at, object(value, at)?, &[])
            })?,
            symlinks: strings(part("symlinks")?, "symlinks")?,
            outputs: map(part("outputs")?, "outputs", output)?,
            notices: map(part("notices")?, "notices", |at, value| {
                map(value, at, bundled)
            })?,
            embedded: map(part("embedded")?, "embedded", embedded)?,
            shipped: map(part("shipped")?, "shipped", |at, value| string(value, at))?,
        })
    }
}

fn object<'a>(value: &'a Value, at: &str) -> Result<&'a Map<String, Value>, String> {
    value
        .as_object()
        .ok_or_else(|| format!("{at} is not an object"))
}

fn map<T>(
    value: &Value,
    at: &str,
    read: impl Fn(&str, &Value) -> Result<T, String>,
) -> Result<BTreeMap<String, T>, String> {
    object(value, at)?
        .iter()
        .map(|(key, value)| Ok((key.clone(), read(key, value)?)))
        .collect()
}

fn string(value: &Value, at: &str) -> Result<String, String> {
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{at} is not a string"))
}

fn strings(value: &Value, at: &str) -> Result<Vec<String>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{at} is not a list"))?
        .iter()
        .map(|item| string(item, at))
        .collect()
}

fn declared(name: &str, value: &Value) -> Result<Declared, String> {
    let field = |key: &str| {
        value
            .get(key)
            .ok_or_else(|| format!("{name} declares no `{key}`"))
    };
    Ok(Declared {
        entry: string(field("entry")?, name)?,
        files: strings(field("files")?, name)?,
    })
}

fn bundled(package: &str, value: &Value) -> Result<Bundled, String> {
    let mut licence = None;
    let mut texts = None;
    let mut optional = false;
    for (key, value) in object(value, package)? {
        match key.as_str() {
            "licence" => licence = Some(string(value, package)?),
            "texts" => texts = Some(strings(value, package)?),
            "optional" => {
                optional = value
                    .as_bool()
                    .ok_or_else(|| format!("{package}'s `optional` is not a flag"))?;
            }
            other => return Err(format!("{package} holds an unknown `{other}`")),
        }
    }
    let texts = texts.ok_or_else(|| format!("{package} has no `texts`"))?;
    Ok(Bundled {
        licence,
        texts,
        optional,
    })
}

fn embedded(name: &str, value: &Value) -> Result<Embedded, String> {
    let fields = object(value, name)?;
    if let Some(other) = fields
        .keys()
        .find(|key| !["licence", "text"].contains(&key.as_str()))
    {
        return Err(format!("{name} holds an unknown `{other}`"));
    }
    let field = |key: &str| {
        let value = fields
            .get(key)
            .ok_or_else(|| format!("{name} has no `{key}`"))?;
        string(value, name)
    };
    Ok(Embedded {
        licence: field("licence")?,
        text: field("text")?,
    })
}

/// `fields`' lists, each empty when absent. `others` are the keys the caller reads.
fn loads(at: &str, fields: &Map<String, Value>, others: &[&str]) -> Result<Loads, String> {
    let mut loads = Loads::default();
    for (key, value) in fields {
        let list = match key.as_str() {
            "imports" => &mut loads.imports,
            "reexports" => &mut loads.reexports,
            "fixedImports" => &mut loads.fixed_imports,
            "computedImports" => &mut loads.computed_imports,
            "metaUrls" => &mut loads.meta_urls,
            "expansions" => &mut loads.expansions,
            other if others.contains(&other) => continue,
            other => return Err(format!("{at} holds an unknown `{other}`")),
        };
        *list = strings(value, at)?;
    }
    Ok(loads)
}

fn output(name: &str, value: &Value) -> Result<Output, String> {
    let fields = object(value, name)?;
    let sha256 = fields
        .get("sha256")
        .ok_or_else(|| format!("{name} has no `sha256`"))?;
    let legal_comments = fields
        .get("legalComments")
        .map(|comments| strings(comments, name))
        .transpose()?;
    let text = fields
        .get("text")
        .map(|text| string(text, name))
        .transpose()?;
    let folder = fields
        .get("folder")
        .map(|folder| string(folder, name))
        .transpose()?;
    let shipped_loads = fields
        .get("shippedLoads")
        .map(|shipped| loads(name, object(shipped, name)?, &[]))
        .transpose()?;
    let others = ["sha256", "legalComments", "text", "folder", "shippedLoads"];
    Ok(Output {
        sha256: string(sha256, name)?,
        loads: loads(name, fields, &others)?,
        legal_comments: legal_comments.unwrap_or_default(),
        text,
        folder,
        shipped_loads,
    })
}
