use std::sync::OnceLock;

use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::layout::PagedDocument;
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

use crate::fonts::Fonts;
use crate::preamble::PREAMBLE;

/// World impl with no filesystem access — everything (source, fonts, library)
/// is in-memory.
struct InMemoryWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
}

impl InMemoryWorld {
    fn new(source_text: String) -> Self {
        static FONTS: OnceLock<Fonts> = OnceLock::new();
        let f = FONTS.get_or_init(Fonts::load);

        Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(f.book.clone()),
            fonts: f.fonts.clone(),
            main: Source::detached(source_text),
        }
    }
}

impl World for InMemoryWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::NotFound(id.vpath().as_rootless_path().into()))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(id.vpath().as_rootless_path().into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        None
    }
}

/// Prepend the fixed PREAMBLE to `typst_source`, compile the combined Typst
/// source, and return per-page SVG strings + PDF bytes.
pub(crate) fn compile(typst_source: &str) -> Result<(Vec<String>, Vec<u8>), String> {
    let document = layout(typst_source)?;

    let svgs: Vec<String> = document.pages.iter().map(typst_svg::svg).collect();

    let pdf = typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default()).map_err(|errs| {
        errs.iter()
            .map(|e| e.message.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    })?;

    Ok((svgs, pdf))
}

/// Prepend the fixed PREAMBLE to `typst_source` and lay it out into pages.
pub(crate) fn layout(typst_source: &str) -> Result<PagedDocument, String> {
    let full_source = format!("{PREAMBLE}{typst_source}");
    let world = InMemoryWorld::new(full_source);

    typst::compile(&world).output.map_err(|errs| {
        errs.iter()
            .map(|e| e.message.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_typst_returns_err() {
        // `#unclosed_block(` is invalid Typst.
        assert_eq!(error_of("#unclosed_block("), "unclosed delimiter");
    }

    #[test]
    fn the_document_cannot_read_files() {
        assert_eq!(
            error_of("#read(\"notes.txt\")"),
            "file not found (searched at notes.txt)"
        );
    }

    #[test]
    fn the_document_cannot_read_the_date() {
        assert_eq!(
            error_of("#datetime.today().display()"),
            "unable to get the current date"
        );
    }

    // What the translator made of `**a**b\n\n**c**d` before #350: strong text
    // that ends inside a word, which Typst never closes.
    #[test]
    fn each_message_is_a_line_of_its_own() {
        assert_eq!(
            error_of("*a*b\n\n*c*d\n\n"),
            "unclosed delimiter\nunclosed delimiter"
        );
    }

    fn error_of(typst_source: &str) -> String {
        compile(typst_source).err().unwrap_or_default()
    }
}
