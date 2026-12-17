//! The browser's own yes-or-no prompt. It is not part of [`crate::dialog`],
//! the `<dialog>` element the modal frame is built on: a Tool asks a question
//! here and may not name that one.

use crate::Error;

/// Asks `message` in the browser's own prompt, with OK and Cancel, and waits
/// for the answer: nothing else on the page runs until it is closed. `true` is
/// OK. A browser that shows no prompt (a sandboxed frame, or a user who told it
/// to stop asking) answers `false` at once, so the caller does nothing.
pub fn confirm(message: &str) -> Result<bool, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::globals::window()?
            .confirm_with_message(message)
            .map_err(Error::thrown("Window.confirm"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = message;
        Err(Error::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_is_unsupported_on_the_host() {
        assert_eq!(confirm("Delete?"), Err(Error::Unsupported));
    }
}
