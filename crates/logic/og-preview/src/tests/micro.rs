//! What each part of the tags and of the domain does, one part at a time.

use super::*;

fn only(field: fn(&mut Config) -> &mut String, value: &str) -> Config {
    let mut config = Config::default();
    *field(&mut config) = value.to_owned();
    config
}

#[test]
fn each_field_alone_writes_its_own_tags_in_main_s_order() {
    let title = meta_tags(&only(|c| &mut c.title, "T"));
    assert_eq!(
        title,
        [
            r#"<meta property="og:title" content="T" />"#,
            r#"<meta property="og:type" content="website" />"#,
            r#"<meta name="twitter:card" content="summary" />"#,
            r#"<meta name="twitter:title" content="T" />"#,
        ]
        .join("\n")
    );
    let image = meta_tags(&only(|c| &mut c.image, "I"));
    assert_eq!(
        image,
        [
            r#"<meta property="og:image" content="I" />"#,
            r#"<meta property="og:type" content="website" />"#,
            r#"<meta name="twitter:card" content="summary_large_image" />"#,
            r#"<meta name="twitter:image" content="I" />"#,
        ]
        .join("\n")
    );
}

#[test]
fn the_site_name_and_the_url_write_one_tag_and_no_type_or_card() {
    assert_eq!(
        meta_tags(&only(|c| &mut c.site_name, "S")),
        r#"<meta property="og:site_name" content="S" />"#
    );
    assert_eq!(
        meta_tags(&only(|c| &mut c.url, "https://a.b")),
        r#"<meta property="og:url" content="https://a.b" />"#
    );
}

#[test]
fn a_field_of_spaces_is_given() {
    let tags = meta_tags(&only(|c| &mut c.description, " "));
    assert!(tags.contains(r#"property="og:description" content=" ""#));
    assert!(tags.contains(r#"name="twitter:card" content="summary""#));
}

#[test]
fn a_quote_cannot_close_the_attribute_and_an_apostrophe_is_39() {
    let tags = meta_tags(&only(|c| &mut c.title, r#"x" onload="y' z"#));
    assert!(
        tags.starts_with(r#"<meta property="og:title" content="x&quot; onload=&quot;y&#39; z" />"#)
    );
}

#[test]
fn an_entity_the_text_holds_is_escaped_again() {
    let tags = meta_tags(&only(|c| &mut c.title, "&amp;"));
    assert!(tags.contains(r#"content="&amp;amp;""#));
}

#[test]
fn the_domain_of_a_url_is_its_hostname() {
    assert_eq!(domain("https://example.com/page"), "example.com");
    assert_eq!(
        domain("https://User:pw@Sub.Example.COM:8080/a?b#c"),
        "sub.example.com"
    );
    assert_eq!(domain("http://[::1]:3000/"), "[::1]");
}

#[test]
fn a_url_with_no_host_has_the_empty_domain() {
    assert_eq!(domain("file:///etc/hosts"), "");
    assert_eq!(domain("mailto:a@b.c"), "");
}

#[test]
fn text_that_is_no_absolute_url_is_its_own_domain() {
    assert_eq!(domain("example.com/page"), "example.com/page");
    assert_eq!(domain("not a url"), "not a url");
    assert_eq!(domain(" "), " ");
}

#[test]
fn no_text_is_example_com() {
    assert_eq!(domain(""), "example.com");
}
