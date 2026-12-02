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

/// How many compiles a memoized result survives without being reused.
///
/// Typst memoizes layout in a global `comemo` cache that nothing empties by
/// itself, so a preview that recompiles on every edit grew memory with each
/// one. Results for paragraphs an edit left alone are hit again on the next
/// compile, so keeping the last few compiles' worth costs nothing a typing
/// user notices, while anything older goes. (Typst's own CLI keeps 10.)
const CACHE_MAX_AGE: usize = 5;

/// Prepend the fixed PREAMBLE to `typst_source`, compile the combined Typst
/// source, and return per-page SVG strings + PDF bytes.
pub(crate) fn compile(typst_source: &str) -> Result<(Vec<String>, Vec<u8>), String> {
    let result = compile_to_parts(typst_source);
    comemo::evict(CACHE_MAX_AGE);
    result
}

fn compile_to_parts(typst_source: &str) -> Result<(Vec<String>, Vec<u8>), String> {
    let document = layout(typst_source)?;

    let svgs: Vec<String> = document
        .pages
        .iter()
        .map(|page| escape_svg_hrefs(&typst_svg::svg(page)))
        .collect();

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

/// Escape the `&` in every link target of `svg`.
///
/// `typst-svg` writes a link target into `href="…"` escaping only the quote,
/// so a `&` came out bare and the page was not well-formed XML. A `<`, `>` or
/// `"` cannot reach here: `markdown::link_target` percent-encodes them, so
/// every `&` inside an attribute value is the target's own and the first `"`
/// after `href="` ends the value.
fn escape_svg_hrefs(svg: &str) -> String {
    const NEEDLE: &str = "href=\"";
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some((before, after)) = rest.split_once(NEEDLE) {
        out.push_str(before);
        out.push_str(NEEDLE);
        let (value, tail) = after.split_at(after.find('"').unwrap_or(after.len()));
        out.push_str(&value.replace('&', "&amp;"));
        rest = tail;
    }
    out.push_str(rest);
    out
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

    #[test]
    fn a_link_target_is_escaped_in_the_preview_svg() {
        let svg = escape_svg_hrefs(r##"<a href="http://x.com/?a=1&b=2"><use href="#g1"/></a>"##);
        assert_eq!(
            svg,
            r##"<a href="http://x.com/?a=1&amp;b=2"><use href="#g1"/></a>"##
        );
        assert_eq!(
            escape_svg_hrefs("no links & no quotes"),
            "no links & no quotes"
        );
        assert_eq!(escape_svg_hrefs(r#"href="a&b"#), r#"href="a&amp;b"#);
    }
}
