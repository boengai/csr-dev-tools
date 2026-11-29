use std::fmt;

/// Why a Bridge facade call failed (ADR-0033 §2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeError {
    /// The bridge did not load. The Tool shows it in the status slot, and the
    /// next call tries again.
    Load(String),
    /// The Engine threw. Its message, unchanged.
    Engine(String),
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(message) | Self::Engine(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for BridgeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_is_the_message_unchanged() {
        let message = "Parse error on line 2:\n...";
        assert_eq!(BridgeError::Engine(message.to_owned()).to_string(), message);
        assert_eq!(BridgeError::Load(message.to_owned()).to_string(), message);
    }
}
