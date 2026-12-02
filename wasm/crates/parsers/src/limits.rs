//! Bounds on user-controlled input, so a parser returns an error instead of
//! overflowing the stack or allocating without limit.

/// How many levels of nesting a parser follows. This is the limit `serde_json`
/// applies to JSON it parses, so every format here accepts the same depth.
pub const MAX_DEPTH: usize = 128;

/// The widest indent `yaml_to_json` and `format_yaml` accept, in spaces.
pub const MAX_INDENT: u32 = 16;

pub fn too_deep() -> String {
    format!("Nesting is too deep (more than {MAX_DEPTH} levels)")
}

pub fn check_depth(depth: usize) -> Result<(), String> {
    if depth > MAX_DEPTH {
        Err(too_deep())
    } else {
        Ok(())
    }
}

pub fn check_indent(indent: u32) -> Result<(), String> {
    if indent > MAX_INDENT {
        Err(format!(
            "Indent must be between 0 and {MAX_INDENT} spaces, got {indent}"
        ))
    } else {
        Ok(())
    }
}
