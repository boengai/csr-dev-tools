//! What each page's head tags hold after a navigation, as React leaves them.
//! The app never edits the Twitter tags or the canonical link: React leaves
//! them as the document loaded, and issue 26 keeps that. Each page writes all
//! of what it owns, so nothing is restored when a page leaves, and the order in
//! which Dioxus creates the new page and drops the old one does not matter.

use dioxus::logger::tracing::warn;
use platform::head::{Meta, meta_content, set_meta_content, set_title};
use registry::{HOME_HEAD, SITE_ORIGIN, Tool};

const DESCRIPTION: Meta = Meta::Name("description");
const OG_TITLE: Meta = Meta::Property("og:title");
const OG_DESCRIPTION: Meta = Meta::Property("og:description");
const OG_URL: Meta = Meta::Property("og:url");

/// The `content` of each meta tag the app edits. `None` is a tag the document
/// loaded without.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Metas {
    pub(crate) description: Option<String>,
    pub(crate) og_title: Option<String>,
    pub(crate) og_description: Option<String>,
    pub(crate) og_url: Option<String>,
}

impl Metas {
    /// What the document holds now. Read it before the first [`apply`].
    pub(crate) fn read() -> Self {
        let read = |meta| meta_content(meta).ok().flatten();
        Self {
            description: read(DESCRIPTION),
            og_title: read(OG_TITLE),
            og_description: read(OG_DESCRIPTION),
            og_url: read(OG_URL),
        }
    }

    fn tags(&self) -> [(Meta, Option<&str>); 4] {
        [
            (DESCRIPTION, self.description.as_deref()),
            (OG_TITLE, self.og_title.as_deref()),
            (OG_DESCRIPTION, self.og_description.as_deref()),
            (OG_URL, self.og_url.as_deref()),
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Head {
    pub(crate) title: String,
    pub(crate) metas: Metas,
}

pub(crate) fn tool_head(tool: &Tool) -> Head {
    let title = tool.seo.title.to_owned();
    let description = tool.seo.description.to_owned();
    Head {
        title: title.clone(),
        metas: Metas {
            description: Some(description.clone()),
            og_title: Some(title),
            og_description: Some(description),
            // The page's canonical, which the stamper writes with the slash Pages serves it at
            // (`/tools/<key>` is a 308 to it), so a client-side visit names the same URL.
            og_url: Some(format!("{SITE_ORIGIN}/tools/{}/", tool.key.as_str())),
        },
    }
}

/// `loaded` is what the document held before the app's first edit.
pub(crate) fn home_head(loaded: Metas) -> Head {
    Head {
        title: HOME_HEAD.title.to_owned(),
        metas: loaded,
    }
}

/// Writes a page's head into the document, editing its tags in place.
pub(crate) fn apply(head: &Head) {
    if let Err(error) = write(head) {
        warn!("the head tags were not updated: {error}");
    }
}

fn write(head: &Head) -> Result<(), platform::Error> {
    set_title(&head.title)?;
    for (meta, wanted) in head.metas.tags() {
        if let Some(content) = content_to_write(wanted, meta_content(meta)?.is_some()) {
            set_meta_content(meta, content)?;
        }
    }
    Ok(())
}

/// A tag the document loaded without stays missing, unless a Tool page has
/// added it since: React leaves that one empty.
fn content_to_write(wanted: Option<&str>, in_head: bool) -> Option<&str> {
    wanted.or_else(|| in_head.then_some(""))
}

#[cfg(test)]
mod tests {
    use registry::ToolKey;

    use super::*;

    fn loaded() -> Metas {
        Metas {
            description: Some("loaded description".to_owned()),
            og_title: Some("loaded og:title".to_owned()),
            og_description: Some("loaded og:description".to_owned()),
            og_url: Some("loaded og:url".to_owned()),
        }
    }

    /// React's `useToolSeo` writes these five. The expected text is
    /// `tool-routes.ts`'s for this Tool.
    #[test]
    fn a_tool_page_writes_its_own_title_description_and_open_graph_tags() {
        let description = "Encode and decode Base64 strings online. Convert text to Base64 and back instantly in your browser.";
        assert_eq!(
            tool_head(ToolKey::Base64Codec.tool()),
            Head {
                title: "Base64 Codec - CSR Dev Tools".to_owned(),
                metas: Metas {
                    description: Some(description.to_owned()),
                    og_title: Some("Base64 Codec - CSR Dev Tools".to_owned()),
                    og_description: Some(description.to_owned()),
                    og_url: Some("https://csr-dev-tools.pages.dev/tools/base64-codec/".to_owned()),
                },
            }
        );
    }

    /// React's home page sets its title alone, and leaving a Tool page puts
    /// the other tags back to what the document loaded with: on a stamped Tool
    /// page, that Tool's text (issue 26 keeps this).
    #[test]
    fn home_has_its_own_title_and_the_metas_the_document_loaded_with() {
        assert_eq!(
            home_head(loaded()),
            Head {
                title: "CSR - Free Web Developer Tools Collection | Color Converter, Base64 Codec, Image Tools".to_owned(),
                metas: loaded(),
            }
        );
    }

    #[test]
    fn each_value_goes_to_the_tag_react_writes_it_to() {
        assert_eq!(
            loaded().tags(),
            [
                (Meta::Name("description"), Some("loaded description")),
                (Meta::Property("og:title"), Some("loaded og:title")),
                (
                    Meta::Property("og:description"),
                    Some("loaded og:description")
                ),
                (Meta::Property("og:url"), Some("loaded og:url")),
            ]
        );
    }

    /// React's home page adds no tag. Leaving a Tool page, it puts back the
    /// empty content of a tag that page had to add.
    #[test]
    fn a_tag_the_document_loaded_without_is_not_added_but_is_blanked_once_there() {
        assert_eq!(content_to_write(None, false), None);
        assert_eq!(content_to_write(None, true), Some(""));
        assert_eq!(content_to_write(Some("text"), false), Some("text"));
        assert_eq!(content_to_write(Some("text"), true), Some("text"));
    }
}
