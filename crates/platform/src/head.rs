//! The head tags: the title, and the `content` of `<meta>` tags. A tag the
//! head already has is edited in place, so a write never adds a second one.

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

    /// The CSS selector that finds the tag in the head.
    fn selector(self) -> String {
        let (attribute, value) = self.attribute();
        // Unescaped, a backslash would find no tag, and each write would add
        // another one.
        let value = value.replace('\\', r"\\").replace('"', r#"\""#);
        format!("head meta[{attribute}=\"{value}\"]")
    }
}

/// Sets the document's title: the text of its `<title>`, which the browser
/// adds to the head if there is none.
pub fn set_title(title: &str) -> Result<(), Error> {
    #[cfg(target_arch = "wasm32")]
    {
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
        Ok(find(meta)?.map(|tag| tag.get_attribute("content").unwrap_or_default()))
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
        match find(meta)? {
            Some(tag) => set_attribute(&tag, "content", content),
            None => add(meta, content),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (meta, content);
        Err(Error::Unsupported)
    }
}

#[cfg(target_arch = "wasm32")]
fn find(meta: Meta) -> Result<Option<web_sys::Element>, Error> {
    crate::globals::document()?
        .query_selector(&meta.selector())
        .map_err(Error::thrown("Document.querySelector"))
}

#[cfg(target_arch = "wasm32")]
fn add(meta: Meta, content: &str) -> Result<(), Error> {
    let document = crate::globals::document()?;
    let tag = document
        .create_element("meta")
        .map_err(Error::thrown("Document.createElement"))?;
    let (attribute, value) = meta.attribute();
    set_attribute(&tag, attribute, value)?;
    set_attribute(&tag, "content", content)?;
    // `Document::head` would need another `web-sys` feature, for its type.
    document
        .query_selector("head")
        .map_err(Error::thrown("Document.querySelector"))?
        .ok_or(Error::Unsupported)?
        .append_child(&tag)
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
    fn each_kind_of_meta_is_found_in_the_head_by_its_own_attribute() {
        assert_eq!(
            Meta::Name("description").selector(),
            r#"head meta[name="description"]"#
        );
        assert_eq!(
            Meta::Property("og:title").selector(),
            r#"head meta[property="og:title"]"#
        );
    }

    #[test]
    fn a_quote_or_backslash_stays_inside_the_selector_value() {
        assert_eq!(
            Meta::Name(r#"a"b\c"#).selector(),
            r#"head meta[name="a\"b\\c"]"#
        );
    }
}
