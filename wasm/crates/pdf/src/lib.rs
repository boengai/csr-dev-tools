use logic_pdf::Compiled;
use wasm_bindgen::prelude::*;

/// Opaque handle returned from `compile_markdown`.
#[wasm_bindgen]
#[derive(Debug)]
pub struct CompileResult {
    compiled: Compiled,
}

#[wasm_bindgen]
impl CompileResult {
    #[wasm_bindgen(getter)]
    pub fn page_count(&self) -> usize {
        self.compiled.svgs.len()
    }

    pub fn page_svg(&self, index: usize) -> Option<String> {
        self.compiled.svgs.get(index).cloned()
    }

    #[wasm_bindgen(getter)]
    pub fn pdf(&self) -> Vec<u8> {
        self.compiled.pdf.clone()
    }
}

/// Compile a Markdown string to SVG pages + PDF bytes.
#[wasm_bindgen]
pub fn compile_markdown(md: &str) -> Result<CompileResult, JsError> {
    let compiled = logic_pdf::compile_markdown(md).map_err(|e| JsError::new(&e.to_string()))?;
    Ok(CompileResult { compiled })
}

// `JsError::new` panics off wasm32, so only the success path runs natively.
// logic-pdf's tests cover what is refused.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_returns_empty_result() {
        let result = compile_markdown("").unwrap();
        assert_eq!(result.page_count(), 0);
        assert_eq!(result.page_svg(0), None);
        assert_eq!(result.pdf(), Vec::<u8>::new());
    }

    #[test]
    fn returns_every_page_and_the_pdf_of_the_logic_crate() {
        // Long enough for a second page.
        let md = "A line of text.\n\n".repeat(60);
        let result = compile_markdown(&md).unwrap();
        let compiled = logic_pdf::compile_markdown(&md).unwrap();

        assert_eq!(compiled.svgs.len(), 2);
        assert_eq!(result.page_count(), 2);
        assert_eq!(result.page_svg(0).as_ref(), compiled.svgs.first());
        assert_eq!(result.page_svg(1).as_ref(), compiled.svgs.get(1));
        assert_eq!(result.page_svg(2), None);
        assert_eq!(result.pdf(), compiled.pdf);
    }
}
