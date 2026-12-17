//! The head tags: the title, and the `content` of `<meta>` tags. A tag the
//! head already has is edited in place, so a write never adds a second one.
//!
//! Only the document's own head counts: the `<head>` that is a child of the
//! root element. Tags are matched by comparing attribute values, not through
//! a CSS selector, so no tag name can be misread as selector syntax.

use crate::Error;

/// A `<meta>` tag, by the attribute that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meta {
    /// `<meta name="…">`.
    Name(&'static str),
    /// `<meta property="…">`, as Open Graph tags are.
    Property(&'static str),
}

#[cfg(any(target_arch = "wasm32", test))]
impl Meta {
    /// The attribute that names the tag, and its value.
    fn attribute(self) -> (&'static str, &'static str) {
        match self {
            Self::Name(name) => ("name", name),
            Self::Property(property) => ("property", property),
        }
    }

    /// Whether an element with this tag name and these attributes is this
    /// tag. `attribute_value` reads one attribute of the element.
    fn is(self, tag_name: &str, attribute_value: impl Fn(&str) -> Option<String>) -> bool {
        let (attribute, value) = self.attribute();
        tag_name.eq_ignore_ascii_case("meta")
            && attribute_value(attribute).as_deref() == Some(value)
    }
}

/// Sets the document's title: the text of its `<title>`, which the browser
/// adds to the head if there is none. A document with no head is
/// `Unsupported`, since the browser would silently skip the write.
pub fn set_title(title: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        head()?;
        crate::globals::document()?.set_title(title);
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = title;
        Err(Error::Unsupported)
    }
}

/// The tag's `content`, or `None` when the head has no such tag. A tag with
/// no `content` attribute reads as empty.
pub fn meta_content(meta: Meta) -> Result<Option<String>, Error> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(find(&head()?, meta).map(|tag| tag.get_attribute("content").unwrap_or_default()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = meta;
        Err(Error::Unsupported)
    }
}

/// Sets the tag's `content` in place. A missing tag is added at the end of
/// the head.
pub fn set_meta_content(meta: Meta, content: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
        let head = head()?;
        match find(&head, meta) {
            Some(tag) => set_attribute(&tag, "content", content),
            None => add(&head, meta, content),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (meta, content);
        Err(Error::Unsupported)
    }
}

/// The document's own head, the `<head>` child of the root element.
/// `Document::head` would need another `web-sys` feature, for its type.
#[cfg(target_arch = "wasm32")]
fn head() -> Result<web_sys::Element, Error> {
    crate::globals::document()?
        .query_selector(":root > head")
        .map_err(Error::thrown("Document.querySelector"))?
        .ok_or(Error::Unsupported)
}

/// The first of the head's child elements that is this tag.
#[cfg(target_arch = "wasm32")]
fn find(head: &web_sys::Element, meta: Meta) -> Option<web_sys::Element> {
    let mut child = head.first_element_child();
    while let Some(element) = child {
        if meta.is(&element.tag_name(), |name| element.get_attribute(name)) {
            return Some(element);
        }
        child = element.next_element_sibling();
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn add(head: &web_sys::Element, meta: Meta, content: &str) -> Result<(), Error> {
    let tag = crate::globals::document()?
        .create_element("meta")
        .map_err(Error::thrown("Document.createElement"))?;
    let (attribute, value) = meta.attribute();
    set_attribute(&tag, attribute, value)?;
    set_attribute(&tag, "content", content)?;
    head.append_child(&tag)
        .map_err(Error::thrown("Node.appendChild"))?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn set_attribute(tag: &web_sys::Element, name: &str, value: &str) -> Result<(), Error> {
    tag.set_attribute(name, value)
        .map_err(Error::thrown("Element.setAttribute"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn attributes(
        pairs: &'static [(&'static str, &'static str)],
    ) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn every_call_is_unsupported_on_the_host() {
        let description = Meta::Name("description");
        assert_eq!(set_title("CSR Dev Tools"), Err(Error::Unsupported));
        assert_eq!(meta_content(description), Err(Error::Unsupported));
        assert_eq!(
            set_meta_content(description, "Hash a string"),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn each_kind_of_meta_is_matched_by_its_own_attribute() {
        let og_title = attributes(&[("property", "og:title"), ("content", "x")]);
        assert!(Meta::Property("og:title").is("META", &og_title));
        assert!(!Meta::Name("og:title").is("META", &og_title));
        assert!(Meta::Name("description").is("meta", attributes(&[("name", "description")])));
    }

    #[test]
    fn only_a_meta_element_with_the_exact_value_matches() {
        let description = Meta::Name("description");
        assert!(!description.is("LINK", attributes(&[("name", "description")])));
        assert!(!description.is("META", attributes(&[("name", "Description")])));
        assert!(!description.is("META", attributes(&[])));
    }

    #[test]
    fn a_name_with_selector_syntax_is_compared_as_text() {
        let odd = Meta::Name("a\"b\\c\nd]");
        assert!(odd.is("META", attributes(&[("name", "a\"b\\c\nd]")])));
        assert!(!odd.is("META", attributes(&[("name", "a\"b\\c\u{FFFD}d]")])));
    }
}
