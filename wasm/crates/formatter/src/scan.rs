/// The most levels a line is indented by. Nesting deeper is still read, and its
/// lines go no further in: the output would otherwise grow with the square of
/// the depth.
pub(crate) const MAX_INDENT_DEPTH: usize = 64;

/// Write `unit` once for each level of `depth`, up to `MAX_INDENT_DEPTH`.
pub(crate) fn push_indent(out: &mut String, unit: &str, depth: usize) {
    out.extend(std::iter::repeat_n(unit, depth.min(MAX_INDENT_DEPTH)));
}
