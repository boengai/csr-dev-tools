//! What each page's head tags hold after a navigation, as React leaves them.
//! The app never edits the Twitter tags or the canonical link: React leaves
//! them as the document loaded, and issue 26 keeps that. Each page writes all
//! of what it owns, so nothing is restored when a page leaves, and the order in
//! which Dioxus creates the new page and drops the old one does not matter.

use registry::{HOME_HEAD, SITE_ORIGIN, Tool};

/// The `content` of each meta tag the app edits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Metas {
    pub(crate) description: String,
    pub(crate) og_title: String,
    pub(crate) og_description: String,
    pub(crate) og_url: String,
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
            description: description.clone(),
            og_title: title,
            og_description: description,
            og_url: format!("{SITE_ORIGIN}/tools/{}", tool.key.as_str()),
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

#[cfg(test)]
mod tests {
    use registry::ToolKey;

    use super::*;

    fn loaded() -> Metas {
        Metas {
            description: "loaded description".to_owned(),
            og_title: "loaded og:title".to_owned(),
            og_description: "loaded og:description".to_owned(),
            og_url: "loaded og:url".to_owned(),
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
                    description: description.to_owned(),
                    og_title: "Base64 Codec - CSR Dev Tools".to_owned(),
                    og_description: description.to_owned(),
                    og_url: "https://csr-dev-tools.pages.dev/tools/base64-codec".to_owned(),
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
}
