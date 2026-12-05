//! The exceptions of the npm licence check (`docs/quality/gates.md` →
//! "Dependencies" → "Exceptions"): `npm-licence-exceptions.json`, which
//! `npm_licences.rs` judges a listing against.

/// One entry of `npm-licence-exceptions.json`: a package let through although
/// its licence is not on `deny.toml`'s list. It matches that package at that
/// version only, so a bump fails until someone reviews the new version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception {
    pub package: String,
    /// The one version it covers: exact, never a range.
    pub version: String,
    /// The licence the package is accepted under.
    pub licence: String,
    /// The expression pnpm lists the package under, when that is not `licence`:
    /// `Unknown` for a package whose `package.json` names no licence.
    pub listed_as: String,
    pub reason: String,
}

/// The exceptions of `npm-licence-exceptions.json`: an array of objects with
/// `package`, `version`, `licence`, `reason`, and optionally `listed_as`. An
/// entry with a missing or empty field, a version that is not exact, or a
/// repeat of an earlier package and version is an error, so none can widen
/// what passes by a slip.
pub fn exceptions(json: &str) -> Result<Vec<Exception>, String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| format!("npm-licence-exceptions.json is not JSON: {error}"))?;
    let entries = value
        .as_array()
        .ok_or("npm-licence-exceptions.json is not an array of exceptions")?;
    let mut found: Vec<Exception> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let object = entry
            .as_object()
            .ok_or_else(|| format!("exception {index} is not an object"))?;
        if let Some(unknown) = object.keys().find(|key| {
            !matches!(
                key.as_str(),
                "package" | "version" | "licence" | "listed_as" | "reason"
            )
        }) {
            return Err(format!(
                "exception {index} has an unknown field `{unknown}`"
            ));
        }
        let field = |name: &str| -> Result<String, String> {
            match object.get(name) {
                // Padding is refused, since a reader that does not trim would
                // never match the entry.
                Some(serde_json::Value::String(text))
                    if !text.is_empty() && text.trim() == text =>
                {
                    Ok(text.clone())
                }
                _ => Err(format!(
                    "exception {index} needs a `{name}` that is a non-empty string with no space around it"
                )),
            }
        };
        let package = field("package")?;
        let version = field("version")?;
        if !is_exact_version(&version) {
            return Err(format!(
                "exception {package}@{version} is not an exact version: a range would let a bump through unreviewed"
            ));
        }
        let licence = field("licence")?;
        let listed_as = if object.contains_key("listed_as") {
            field("listed_as")?
        } else {
            licence.clone()
        };
        let reason = field("reason")?;
        if found
            .iter()
            .any(|seen| seen.package == package && seen.version == version)
        {
            return Err(format!("exception {package}@{version} is listed twice"));
        }
        found.push(Exception {
            package,
            version,
            licence,
            listed_as,
            reason,
        });
    }
    Ok(found)
}

/// A semantic version as npm writes a release: `1.2.3`, with an optional
/// `-pre.release` and `+build`. Numbers have no leading zero, and no part is
/// empty. No range operator, wildcard or space.
fn is_exact_version(version: &str) -> bool {
    let (rest, build) = version
        .split_once('+')
        .map_or((version, None), |(rest, build)| (rest, Some(build)));
    let (core, pre) = rest
        .split_once('-')
        .map_or((rest, None), |(core, pre)| (core, Some(pre)));
    let numbers: Vec<&str> = core.split('.').collect();
    let identifier = |part: &str| {
        !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    let no_leading_zero = |part: &str| part == "0" || !part.starts_with('0');
    numbers.len() == 3
        && numbers
            .iter()
            .all(|n| n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() && no_leading_zero(n))
        && pre.is_none_or(|pre| {
            pre.split('.').all(|part| {
                identifier(part)
                    && (!part.chars().all(|c| c.is_ascii_digit()) || no_leading_zero(part))
            })
        })
        && build.is_none_or(|build| build.split('.').all(identifier))
}

/// The exception that pins `package` at `version`, listed by pnpm under
/// `expression`.
pub(crate) fn excepted<'a>(
    exceptions: &'a [Exception],
    package: &str,
    version: &str,
    expression: &str,
) -> Option<&'a Exception> {
    exceptions.iter().find(|exception| {
        exception.package == package
            && exception.version == version
            && exception.listed_as == expression
    })
}
