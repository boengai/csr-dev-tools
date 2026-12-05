//! The npm licence check (`docs/quality/gates.md` → "Dependencies"). npm
//! packages are held to the licences `deny.toml` allows for crates.
//! `scripts/npm-licences.sh` has pnpm print one package directory's
//! (`pnpm licenses list --json --prod`, filtered to it); this judges them.
//! A package outside the allowed list is let through only by an entry of
//! `npm-licence-exceptions.json` that pins its exact name, version and licence.

use crate::Finding;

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
                Some(serde_json::Value::String(text)) if !text.trim().is_empty() => {
                    Ok(text.trim().to_owned())
                }
                _ => Err(format!(
                    "exception {index} needs a `{name}` that is a non-empty string"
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

/// `1.2.3`, with an optional `-pre.release` and `+build`: no range operator,
/// no wildcard, no space.
fn is_exact_version(version: &str) -> bool {
    let (core, rest) = version
        .split_once(['-', '+'])
        .map_or((version, None), |(core, rest)| (core, Some(rest)));
    let numbers: Vec<&str> = core.split('.').collect();
    numbers.len() == 3
        && numbers
            .iter()
            .all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        && rest.is_none_or(|rest| {
            !rest.is_empty()
                && rest
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
        })
}

/// The exception that pins `package` at `version`, listed by pnpm under
/// `expression`.
fn excepted<'a>(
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

/// `deny.toml`'s `[licenses] allow` list.
pub fn allowed_licences(deny_toml: &str) -> Result<Vec<String>, String> {
    let table: toml::Table =
        toml::from_str(deny_toml).map_err(|error| format!("deny.toml does not parse: {error}"))?;
    table
        .get("licenses")
        .and_then(|licences| licences.get("allow"))
        .and_then(toml::Value::as_array)
        .ok_or("deny.toml has no [licenses] allow list")?
        .iter()
        .map(|licence| {
            licence
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("deny.toml allows {licence}, which is not a string"))
        })
        .collect()
}

/// pnpm 10 prints this line instead of `{}`, even with `--json`.
const NOTHING_LISTED: &str = "No licenses in packages found";

/// One finding per `dependencies` entry of `package_json` that pnpm did not
/// list: a listing that lacks them would be judged in their place.
pub fn check_declared(package_json: &str, pnpm_json: &str) -> Result<Vec<Finding>, String> {
    let package: serde_json::Value = serde_json::from_str(package_json)
        .map_err(|error| format!("package.json is not JSON: {error}"))?;
    let declared = package
        .get("dependencies")
        .and_then(serde_json::Value::as_object);
    let listing: serde_json::Value = if pnpm_json.trim() == NOTHING_LISTED {
        serde_json::Value::Object(serde_json::Map::new())
    } else {
        serde_json::from_str(pnpm_json).map_err(|error| format!("is not JSON: {error}"))?
    };
    let listed: Vec<&str> = listing
        .as_object()
        .into_iter()
        .flat_map(serde_json::Map::values)
        .filter_map(serde_json::Value::as_array)
        .flatten()
        .filter_map(|package| package.get("name")?.as_str())
        .collect();
    Ok(declared
        .into_iter()
        .flatten()
        .filter(|(name, spec)| !listed.contains(&listed_name(name, spec)))
        .map(|(name, _)| {
            Finding::new(
                "npm-licence",
                name,
                0,
                "is a declared dependency that pnpm's listing lacks, so its licence was not judged",
            )
        })
        .collect())
}

/// The name pnpm lists a `dependencies` entry under: its own, or for an alias
/// (`npm:<name>[@<range>]`) that of the package it installs.
fn listed_name<'a>(name: &'a str, spec: &'a serde_json::Value) -> &'a str {
    let Some(target) = spec.as_str().and_then(|spec| spec.strip_prefix("npm:")) else {
        return name;
    };
    match target.rfind('@') {
        // At the start it is a scope's, with no range after the name.
        Some(at) if at > 0 => target.get(..at).unwrap_or(target),
        _ => target,
    }
}

/// One finding per package whose licence expression the allowed list does
/// not satisfy, sorted by package, unless an exception pins that package at
/// that version (a package at two versions is judged for each). pnpm groups
/// packages by expression.
pub fn check_licences(
    pnpm_json: &str,
    allowed: &[String],
    exceptions: &[Exception],
) -> Result<Vec<Finding>, String> {
    if pnpm_json.trim() == NOTHING_LISTED {
        return Ok(Vec::new());
    }
    let value: serde_json::Value =
        serde_json::from_str(pnpm_json).map_err(|error| format!("is not JSON: {error}"))?;
    let groups = value
        .as_object()
        .ok_or("is not pnpm's object of licences")?;
    let mut findings = Vec::new();
    for (expression, packages) in groups {
        let packages = packages
            .as_array()
            .ok_or_else(|| format!("{expression} does not hold a list of packages"))?;
        let verdict = match satisfies(expression, allowed) {
            Some(true) => None,
            Some(false) => Some(format!(
                "is under {expression}, which deny.toml's allowed licences do not satisfy"
            )),
            None => Some(format!(
                "is under {expression}, which is not a licence expression the check can read"
            )),
        };
        for package in packages {
            let name = package
                .get("name")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| format!("a package under {expression} has no name"))?;
            let Some(message) = &verdict else {
                continue;
            };
            let versions: Vec<&str> = package
                .get("versions")
                .and_then(serde_json::Value::as_array)
                .map_or_else(Vec::new, |versions| {
                    versions
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .collect()
                });
            let uncovered: Vec<&str> = versions
                .iter()
                .copied()
                .filter(|version| excepted(exceptions, name, version, expression).is_none())
                .collect();
            if uncovered.is_empty() && !versions.is_empty() {
                continue;
            }
            let pinned: Vec<String> = exceptions
                .iter()
                .filter(|exception| exception.package == name)
                .map(|exception| format!("{}@{}", exception.package, exception.version))
                .collect();
            let message = if pinned.is_empty() {
                message.clone()
            } else {
                format!(
                    "{message}; npm-licence-exceptions.json pins only {}, so this version needs a review",
                    pinned.join(", ")
                )
            };
            let at = format!("{name}@{}", uncovered.join(", "));
            findings.push(Finding::new("npm-licence", at, 0, message));
        }
    }
    findings.sort_by(|a, b| a.at.cmp(&b.at));
    Ok(findings)
}

/// Whether an SPDX expression (`OR`, `AND`, `WITH`, parentheses) holds with
/// only the allowed licences, or `None` when it does not parse.
fn satisfies(expression: &str, allowed: &[String]) -> Option<bool> {
    let spaced = expression.replace('(', " ( ").replace(')', " ) ");
    let tokens: Vec<&str> = spaced.split_whitespace().collect();
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        allowed,
    };
    let result = parser.or_expr()?;
    (parser.pos == tokens.len()).then_some(result)
}

struct Parser<'a> {
    tokens: &'a [&'a str],
    pos: usize,
    allowed: &'a [String],
}

impl Parser<'_> {
    fn eat(&mut self, token: &str) -> bool {
        let found = self.tokens.get(self.pos) == Some(&token);
        if found {
            self.pos += 1;
        }
        found
    }

    /// `a OR b OR …`
    fn or_expr(&mut self) -> Option<bool> {
        let mut result = self.and_expr()?;
        while self.eat("OR") {
            result |= self.and_expr()?;
        }
        Some(result)
    }

    /// `a AND b AND …`
    fn and_expr(&mut self) -> Option<bool> {
        let mut result = self.term()?;
        while self.eat("AND") {
            result &= self.term()?;
        }
        Some(result)
    }

    /// `( … )`, or a licence with an optional `WITH` exception.
    fn term(&mut self) -> Option<bool> {
        if self.eat("(") {
            let result = self.or_expr()?;
            return self.eat(")").then_some(result);
        }
        let mut licence = self.atom()?.to_owned();
        if self.eat("WITH") {
            licence = format!("{licence} WITH {}", self.atom()?);
        }
        Some(self.allowed.contains(&licence))
    }

    /// An SPDX licence or exception id (letters, digits, `.`, `-`, a trailing
    /// `+`). Anything else makes the whole expression unreadable, so `MIT OR
    /// ???` cannot pass on its `MIT`.
    fn atom(&mut self) -> Option<&str> {
        let token = *self.tokens.get(self.pos)?;
        let id = token.strip_suffix('+').unwrap_or(token);
        let is_id = !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'));
        if !is_id || matches!(token, "OR" | "AND" | "WITH") {
            return None;
        }
        self.pos += 1;
        Some(token)
    }
}
