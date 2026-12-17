//! The cases of `main`'s `src/utils/og-tags.spec.ts`, in its order.

use super::*;

fn full() -> Config {
    Config {
        description: "A great page about awesome things".to_owned(),
        image: "https://example.com/image.png".to_owned(),
        site_name: "Example".to_owned(),
        title: "My Awesome Page".to_owned(),
        url: "https://example.com/page".to_owned(),
    }
}

#[test]
fn generates_all_og_and_twitter_tags_for_full_config() {
    let result = meta_tags(&full());
    assert!(result.contains(r#"content="My Awesome Page""#));
    assert!(result.contains(r#"content="A great page about awesome things""#));
    assert!(result.contains(r#"content="https://example.com/image.png""#));
    assert!(result.contains(r#"content="Example""#));
    assert!(result.contains(r#"content="https://example.com/page""#));
    assert!(result.contains(r#"property="og:type" content="website""#));
    assert!(result.contains(r#"name="twitter:card" content="summary_large_image""#));
    assert_eq!(result.split('\n').count(), 10);
}

#[test]
fn generates_only_provided_fields_for_partial_config() {
    let result = meta_tags(&Config {
        title: "Only Title".to_owned(),
        ..Config::default()
    });
    assert!(result.contains("og:title"));
    assert!(!result.contains("og:description"));
    assert!(!result.contains("og:image"));
    assert!(!result.contains("og:site_name"));
    assert!(!result.contains("og:url"));
}

#[test]
fn returns_empty_string_for_empty_config() {
    assert_eq!(meta_tags(&Config::default()), "");
}

#[test]
fn sets_twitter_card_to_summary_large_image_when_image_is_provided() {
    assert!(meta_tags(&full()).contains(r#"content="summary_large_image""#));
}

#[test]
fn sets_twitter_card_to_summary_when_no_image() {
    let result = meta_tags(&Config {
        image: String::new(),
        ..full()
    });
    assert!(result.contains(r#"content="summary""#));
    assert!(!result.contains("summary_large_image"));
}

#[test]
fn escapes_html_special_characters_in_values() {
    let result = meta_tags(&Config {
        description: r#"Tom & Jerry "show" <script>"#.to_owned(),
        title: "A & B".to_owned(),
        ..Config::default()
    });
    for entity in ["&amp;", "&quot;", "&lt;", "&gt;"] {
        assert!(result.contains(entity), "{entity}");
    }
}

#[test]
fn does_not_include_twitter_image_when_no_image_provided() {
    let result = meta_tags(&Config {
        image: String::new(),
        ..full()
    });
    assert!(!result.contains("twitter:image"));
}
