use std::fmt;

/// Why a platform call did not happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// There is no browser to call: the host target, or a page with no
    /// `window`, `document`, root element or `<head>`, or a renderer other
    /// than the web.
    Unsupported,
    /// The element is not the kind the call works on, for example
    /// `show_modal` on something other than a `<dialog>`.
    WrongElement { expected: &'static str },
    /// A part of the call was refused before the browser saw it, for example
    /// a name that is not a plain identifier. `what` says which.
    Invalid { what: &'static str },
    /// The browser threw. `call` names the Web API, `message` is the
    /// exception's name and message.
    Browser { call: &'static str, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("no browser to call"),
            Self::WrongElement { expected } => write!(f, "expected {expected}"),
            Self::Invalid { what } => write!(f, "refused {what}"),
            Self::Browser { call, message } => write!(f, "{call} threw: {message}"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(target_arch = "wasm32")]
impl Error {
    /// Turns what a `web-sys` call threw into [`Error::Browser`].
    pub(crate) fn thrown(call: &'static str) -> impl FnOnce(wasm_bindgen::JsValue) -> Self {
        use wasm_bindgen::JsCast;
        move |value| {
            let message = match value.dyn_ref::<web_sys::DomException>() {
                Some(exception) => format!("{}: {}", exception.name(), exception.message()),
                None => format!("{value:?}"),
            };
            Self::Browser { call, message }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_the_cause() {
        assert_eq!(Error::Unsupported.to_string(), "no browser to call");
        assert_eq!(
            Error::WrongElement {
                expected: "a <dialog>"
            }
            .to_string(),
            "expected a <dialog>"
        );
        assert_eq!(
            Error::Invalid { what: "a bad name" }.to_string(),
            "refused a bad name"
        );
        assert_eq!(
            Error::Browser {
                call: "showModal",
                message: "InvalidStateError: not connected".into()
            }
            .to_string(),
            "showModal threw: InvalidStateError: not connected"
        );
    }
}
