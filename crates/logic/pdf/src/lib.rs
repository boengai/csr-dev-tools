//! Markdown to PDF through Typst: the pages as SVG, and the PDF's bytes.

mod compile;
mod fonts;
mod markdown;
mod preamble;

use std::fmt;

/// A compiled document: one SVG for each page, and the PDF.
#[derive(Debug, Default)]
pub struct Compiled {
    pub svgs: Vec<String>,
    pub pdf: Vec<u8>,
}

/// Typst refused the translated document. It holds Typst's messages, one a line.
#[derive(Debug)]
pub struct CompileError(String);

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Typst compile failed: {}", self.0)
    }
}

impl std::error::Error for CompileError {}

/// Compiles a Markdown document. Blank input has no pages and no PDF.
pub fn compile_markdown(md: &str) -> Result<Compiled, CompileError> {
    if md.trim().is_empty() {
        return Ok(Compiled::default());
    }

    let typst_source = markdown::md_to_typst(md);
    let (svgs, pdf) = compile::compile(&typst_source).map_err(CompileError)?;

    Ok(Compiled { svgs, pdf })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_says_what_typst_said() {
        let error = CompileError("one\ntwo".to_owned());
        assert_eq!(error.to_string(), "Typst compile failed: one\ntwo");
    }
}
