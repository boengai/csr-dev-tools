//! Bounds on user-controlled input, so a parser returns an error instead of
//! overflowing the stack or allocating without limit.

/// How many levels of nesting a parser follows. This is the limit `serde_json`
/// applies to JSON it parses, so every format here accepts the same depth.
const MAX_DEPTH: usize = 128;

/// How many bytes of output a converter writes before it stops, in MiB. A key
/// is written twice for each item of an array under it (`json_to_xml`), and a
/// leaf is indented by its depth (every converter that writes JSON), so a small
/// document can ask for output many times its size.
const MAX_OUTPUT_MIB: usize = 64;

/// [`MAX_OUTPUT_MIB`] in bytes.
pub(crate) const MAX_OUTPUT_BYTES: usize = MAX_OUTPUT_MIB * 1024 * 1024;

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

pub(crate) fn too_large() -> String {
    format!("Output is too large (more than {MAX_OUTPUT_MIB} MiB)")
}

/// `written` bytes of output so far: an error once it is more than the limit.
pub(crate) fn check_output(written: usize) -> Result<(), String> {
    if written > MAX_OUTPUT_BYTES {
        Err(too_large())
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
    fn output_up_to_the_limit_is_fine() {
        assert_eq!(check_output(0), Ok(()));
        assert_eq!(check_output(64 * 1024 * 1024), Ok(()));
        assert_eq!(
            check_output(64 * 1024 * 1024 + 1),
            Err("Output is too large (more than 64 MiB)".to_string())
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
