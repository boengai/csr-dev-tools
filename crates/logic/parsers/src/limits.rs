//! Bounds on user-controlled input, so a parser returns an error instead of
//! overflowing the stack or allocating without limit.

/// How many levels of nesting a parser follows. This is the limit `serde_json`
/// applies to JSON it parses, so every format here accepts the same depth.
const MAX_DEPTH: usize = 128;

/// The widest indent `yaml_to_json` and `format_yaml` accept, in spaces.
const MAX_INDENT: u32 = 16;

pub(crate) fn check_depth(depth: usize) -> Result<(), String> {
    if depth > MAX_DEPTH {
        Err(format!(
            "Nesting is too deep (more than {MAX_DEPTH} levels)"
        ))
    } else {
        Ok(())
    }
}

pub(crate) fn check_indent(indent: u32) -> Result<(), String> {
    if indent > MAX_INDENT {
        Err(format!(
            "Indent must be between 0 and {MAX_INDENT} spaces, got {indent}"
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_up_to_the_limit_is_fine() {
        assert_eq!(check_depth(MAX_DEPTH), Ok(()));
        assert_eq!(
            check_depth(MAX_DEPTH + 1),
            Err("Nesting is too deep (more than 128 levels)".to_string())
        );
    }

    #[test]
    fn indent_up_to_the_limit_is_fine() {
        assert_eq!(check_indent(MAX_INDENT), Ok(()));
        assert_eq!(
            check_indent(MAX_INDENT + 1),
            Err("Indent must be between 0 and 16 spaces, got 17".to_string())
        );
    }
}
