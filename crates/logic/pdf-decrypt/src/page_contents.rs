//! Pages whose content lopdf dropped.

use std::collections::HashSet;

use lopdf::{Document, Object};

/// Whether a page's `/Contents` is not made of streams the document holds: a
/// reference to a stream, or an array of them (directly, or as a reference to
/// the array). lopdf drops a stream it can't read as one (an IV holding
/// `endobj` ends the object there), and may keep only its dictionary (an
/// `endobj` in a comment before `stream` does that). The page would merge
/// blank, with nothing to measure. Anything else in `/Contents` is not a
/// stream either, and is refused. A page with no `/Contents` (or a null one, or
/// a reference to a null object) is just empty, and so is a null array entry.
/// Only an encrypted file is checked: a plain one is written as it was read.
pub(crate) fn has_page_content_missing(doc: &Document) -> bool {
    page_content_missing(doc, &mut 0)
}

/// [`has_page_content_missing`], counting in `inspected` each `/Contents` entry
/// it looks at, so a test can bound the work.
fn page_content_missing(doc: &Document, inspected: &mut usize) -> bool {
    // A stream, or a null: an object the file holds as `null` is no content, as
    // a direct one is. An object the document doesn't hold may be a stream
    // lopdf dropped.
    let is_not_content = |object: &Object| match object {
        Object::Null => false,
        Object::Reference(id) => {
            !matches!(doc.objects.get(id), Some(Object::Stream(_) | Object::Null))
        }
        _ => true,
    };
    // Pages often share one array. Each is checked once, whatever the page.
    let mut checked_arrays = HashSet::new();
    let array_has_other = |items: &[Object], inspected: &mut usize| {
        *inspected += items.len();
        items.iter().any(is_not_content)
    };
    doc.get_pages().values().any(|page| {
        let Some(contents) = doc
            .get_dictionary(*page)
            .ok()
            .and_then(|dict| dict.get(b"Contents").ok())
        else {
            return false;
        };
        match contents {
            Object::Null => false,
            Object::Array(items) => array_has_other(items, inspected),
            Object::Reference(id) => match doc.objects.get(id) {
                Some(Object::Stream(_) | Object::Null) => false,
                // Only a clean array is remembered: a bad one ends the check.
                Some(Object::Array(items)) => {
                    !checked_arrays.contains(id) && {
                        let bad = array_has_other(items, inspected);
                        if !bad {
                            checked_arrays.insert(*id);
                        }
                        bad
                    }
                }
                _ => true,
            },
            _ => true,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Dictionary, Stream};

    #[test]
    fn reports_a_page_whose_contents_array_names_a_missing_stream() {
        let mut doc = Document::with_version("1.5");
        let stream = doc.add_object(Stream::new(Dictionary::new(), b"q Q".to_vec()));
        let pages = doc.new_object_id();
        let page = doc.add_object(lopdf::dictionary! {
            "Type" => "Page",
            "Parent" => pages,
            "Contents" => vec![Object::Reference(stream), Object::Reference((99, 0))]
        });
        doc.objects.insert(
            pages,
            lopdf::dictionary! {
                "Type" => "Pages",
                "Kids" => vec![Object::Reference(page)],
                "Count" => 1
            }
            .into(),
        );
        let catalog = doc.add_object(lopdf::dictionary! { "Type" => "Catalog", "Pages" => pages });
        doc.trailer.set("Root", catalog);
        assert!(has_page_content_missing(&doc));
        doc.objects.remove(&page);
        doc.objects.insert(
            page,
            lopdf::dictionary! {
                "Type" => "Page",
                "Parent" => pages,
                "Contents" => vec![Object::Reference(stream)]
            }
            .into(),
        );
        assert!(!has_page_content_missing(&doc));
    }

    /// A document of `pages` pages that all have `/Contents` as `contents`
    /// builds it from references to `count` streams.
    fn document_with_contents(
        pages: usize,
        count: usize,
        contents: impl Fn(&mut Document, Vec<Object>) -> Object,
    ) -> Document {
        let mut doc = Document::with_version("1.5");
        let streams: Vec<Object> = (0..count)
            .map(|_| {
                Object::Reference(doc.add_object(Stream::new(Dictionary::new(), b"q Q".to_vec())))
            })
            .collect();
        let contents = contents(&mut doc, streams);
        let pages_id = doc.new_object_id();
        let kids: Vec<Object> = (0..pages)
            .map(|_| {
                Object::Reference(doc.add_object(lopdf::dictionary! {
                    "Type" => "Page",
                    "Parent" => pages_id,
                    "Contents" => contents.clone()
                }))
            })
            .collect();
        doc.objects.insert(
            pages_id,
            lopdf::dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => i64::try_from(pages).unwrap()
            }
            .into(),
        );
        let catalog =
            doc.add_object(lopdf::dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", catalog);
        doc
    }

    #[test]
    fn treats_content_that_is_an_existing_null_object_as_an_empty_page() {
        // A direct null is an empty page, and so is a reference to a null
        // object the file holds, whole or as an array entry. A reference to an
        // object the document doesn't hold may be a stream lopdf dropped.
        let indirect = document_with_contents(1, 1, |doc, _| {
            Object::Reference(doc.add_object(Object::Null))
        });
        assert!(!has_page_content_missing(&indirect));
        let in_array = document_with_contents(1, 1, |doc, mut streams| {
            streams.push(Object::Reference(doc.add_object(Object::Null)));
            streams.push(Object::Null);
            Object::Array(streams)
        });
        assert!(!has_page_content_missing(&in_array));
        let by_reference = document_with_contents(1, 1, |doc, mut streams| {
            streams.push(Object::Reference(doc.add_object(Object::Null)));
            Object::Reference(doc.add_object(Object::Array(streams)))
        });
        assert!(!has_page_content_missing(&by_reference));
        let missing = document_with_contents(1, 1, |_, _| Object::Reference((99_999, 0)));
        assert!(has_page_content_missing(&missing));
        let direct = document_with_contents(1, 1, |_, _| Object::Null);
        assert!(!has_page_content_missing(&direct));
    }

    #[test]
    fn checks_a_content_array_the_pages_share_once() {
        // 400 pages naming one array of 2,000 streams: the array is checked
        // once, so the work follows the file's size, not pages times streams.
        let doc = document_with_contents(400, 2_000, |doc, streams| {
            Object::Reference(doc.add_object(Object::Array(streams)))
        });
        let mut inspected = 0;
        assert!(!page_content_missing(&doc, &mut inspected));
        assert!(inspected <= 2_000 + 400, "inspected {inspected} entries");
        // ...and it is counted: the array's 2,000 entries are all looked at.
        assert!(inspected >= 2_000, "inspected {inspected} entries");
        // A bad entry in the shared array still fails the file.
        let bad = document_with_contents(400, 2_000, |doc, mut streams| {
            streams.push(Object::Reference((99_999, 0)));
            Object::Reference(doc.add_object(Object::Array(streams)))
        });
        assert!(has_page_content_missing(&bad));
    }
}
