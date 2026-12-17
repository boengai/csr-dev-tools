//! The modifier key a shortcut's hint names, `main`'s `MOD_KEY_LABEL`: `⌘` on
//! an Apple platform and `Ctrl` elsewhere.

/// Whether the user agent is an Apple platform's, as `main` tests it.
pub(crate) fn is_apple(agent: &str) -> bool {
    let agent = agent.to_ascii_lowercase();
    ["mac", "iphone", "ipad"]
        .iter()
        .any(|name| agent.contains(name))
}

/// Whether this browser says it is on an Apple platform. `false` when it says
/// nothing.
pub(crate) fn on_apple() -> bool {
    platform::navigator::user_agent().is_ok_and(|agent| is_apple(&agent))
}
