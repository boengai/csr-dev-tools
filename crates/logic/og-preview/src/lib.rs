//! OG Preview's logic: the meta tags `main`'s `generateOgMetaTags`
//! (`src/utils/og-tags.ts`) writes for five fields, and the domain a card
//! shows, `getDomain` in `main`'s `OgPreview.tsx`.
//!
//! The hostname is the `url` crate's `quirks::hostname`, which is the `URL`
//! getter of the same name (the URL Parser's `logic-url` takes it the same way,
//! with the query's pairs and the path besides, which a card does not need).
//!
//! A field is "given" when it is not empty, as `main`'s `if (config.title)`
//! has it: a field of spaces is given. Each value goes into a tag escaped as
//! HTML, so that it cannot close the attribute it sits in.

use logic_string_escape::{Format, escape};
use url::{Url, quirks};

/// The five fields of the form, `main`'s `OgConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub description: String,
    pub image: String,
    pub site_name: String,
    pub title: String,
    pub url: String,
}

/// `<meta {kind}="{name}" content="{value}" />`, the value escaped.
fn tag(kind: &str, name: &str, value: &str) -> String {
    format!(
        "<meta {kind}=\"{name}\" content=\"{}\" />",
        escape(value, Format::Html)
    )
}

/// A field that has something in it, as `if (config.title)` takes it.
fn given(value: &str) -> Option<&str> {
    (!value.is_empty()).then_some(value)
}

/// `generateOgMetaTags`: the tags of the fields given, one to a line, with
/// `og:type` once a title, a description or an image is given and a Twitter
/// card sized by whether there is an image. `""` for a form with nothing in
/// it.
pub fn meta_tags(config: &Config) -> String {
    let (title, description) = (given(&config.title), given(&config.description));
    let (image, site_name, url) = (
        given(&config.image),
        given(&config.site_name),
        given(&config.url),
    );
    let mut tags = Vec::new();
    for (name, value) in [
        ("og:title", title),
        ("og:description", description),
        ("og:image", image),
        ("og:site_name", site_name),
        ("og:url", url),
    ] {
        tags.extend(value.map(|value| tag("property", name, value)));
    }
    if title.or(description).or(image).is_some() {
        tags.push(r#"<meta property="og:type" content="website" />"#.to_owned());
    }
    if image.is_some() {
        tags.push(r#"<meta name="twitter:card" content="summary_large_image" />"#.to_owned());
    } else if title.or(description).is_some() {
        tags.push(r#"<meta name="twitter:card" content="summary" />"#.to_owned());
    }
    for (name, value) in [
        ("twitter:title", title),
        ("twitter:description", description),
        ("twitter:image", image),
    ] {
        tags.extend(value.map(|value| tag("name", name, value)));
    }
    tags.join("\n")
}

/// `getDomain`: the hostname of the URL as `new URL(url).hostname` gives it
/// (`""` for a URL that has none, such as `file:///x`), or, for a text that
/// is no absolute URL, the text itself, or `example.com` for none.
pub fn domain(url: &str) -> String {
    match Url::parse(url) {
        Ok(parsed) => quirks::hostname(&parsed).to_owned(),
        Err(_) if url.is_empty() => "example.com".to_owned(),
        Err(_) => url.to_owned(),
    }
}

#[cfg(test)]
mod tests;
