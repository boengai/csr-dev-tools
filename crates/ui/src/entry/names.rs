//! The `const` checks that tie [`tool_entry!`](crate::tool_entry)'s key to the
//! rest of the entry (ADR-0035 §4 and §7): the module is the key in snake
//! case, the entry is the key plus `Entry`, and the crate is the key's own
//! Tool crate, `tool-<key>`. The key is the `ToolKey` variant, and every
//! registry key is that variant in kebab case, so the checks need no strings
//! from `registry`.

/// Whether `target[start..]` is `key` (`PascalCase`) lowercased, with
/// `separator` before each word but the first.
const fn spells(key: &[u8], target: &[u8], start: usize, separator: u8) -> bool {
    let mut at = start;
    let mut index = 0;
    while index < key.len() {
        let byte = key[index];
        if byte.is_ascii_uppercase() && index > 0 {
            if at >= target.len() || target[at] != separator {
                return false;
            }
            at += 1;
        }
        if at >= target.len() || target[at] != byte.to_ascii_lowercase() {
            return false;
        }
        at += 1;
        index += 1;
    }
    at == target.len()
}

/// `HashGenerator` → `hash-generator`: the rule the other checks rest on,
/// which a test holds every registry key to.
#[cfg(test)]
pub(super) const fn is_kebab_key(key: &str, kebab: &str) -> bool {
    spells(key.as_bytes(), kebab.as_bytes(), 0, b'-')
}

/// The module is the key in snake case and the entry is the key plus `Entry`.
pub const fn names_match(key: &str, module: &str, entry: &str) -> bool {
    let (key, entry) = (key.as_bytes(), entry.as_bytes());
    if !spells(key, module.as_bytes(), 0, b'_') || entry.len() != key.len() + SUFFIX.len() {
        return false;
    }
    let mut index = 0;
    while index < entry.len() {
        let expected = if index < key.len() {
            key[index]
        } else {
            SUFFIX[index - key.len()]
        };
        if entry[index] != expected {
            return false;
        }
        index += 1;
    }
    true
}

const SUFFIX: &[u8] = b"Entry";

/// `ui` is the package of `ui`'s own tests and doctests. No Tool crate can
/// take that name, since the workspace already has it.
const UI: &[u8] = b"ui";
const TOOL: &[u8] = b"tool-";

/// The crate declaring the entry is the key's Tool crate, `tool-<key>`.
pub const fn package_matches(key: &str, package: &str) -> bool {
    let package = package.as_bytes();
    if package.len() == UI.len() && package[0] == UI[0] && package[1] == UI[1] {
        return true;
    }
    if package.len() < TOOL.len() {
        return false;
    }
    let mut index = 0;
    while index < TOOL.len() {
        if package[index] != TOOL[index] {
            return false;
        }
        index += 1;
    }
    spells(key.as_bytes(), package, TOOL.len(), b'-')
}
