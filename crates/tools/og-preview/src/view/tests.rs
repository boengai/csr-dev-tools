//! What `main`'s `OgPreview.tsx` draws that a config decides.

use dioxus::core::{AttributeValue, Mutation};

use cards::{NO_DESCRIPTION, NO_IMAGE, NO_SITE, NO_TITLE};

use super::*;

mod page;

use page::render;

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
fn the_page_has_the_five_fields_with_their_labels_names_and_placeholders() {
    let page = render(Config::default());
    for label in [
        "og:title",
        "og:description",
        "og:image",
        "og:site_name",
        "og:url",
    ] {
        assert_eq!(page.count(label), 1, "{label}");
    }
    assert_eq!(
        page.attrs("name"),
        [
            "og-title",
            "og-description",
            "og-image",
            "og-site-name",
            "og-url"
        ]
    );
    assert_eq!(
        page.attrs("placeholder"),
        [
            "My Awesome Page",
            "A great page about awesome things",
            "https://example.com/image.png",
            "Example",
            "https://example.com/page"
        ]
    );
}

#[test]
fn each_field_shows_what_was_typed_in_it() {
    assert_eq!(
        render(Config::default()).attrs("value"),
        ["", "", "", "", ""]
    );
    assert_eq!(
        render(full()).attrs("value"),
        [
            "My Awesome Page",
            "A great page about awesome things",
            "https://example.com/image.png",
            "Example",
            "https://example.com/page"
        ]
    );
}

#[test]
fn the_page_has_a_heading_for_each_of_the_three_cards() {
    let page = render(Config::default());
    for heading in ["Twitter Card", "Facebook", "LinkedIn"] {
        assert_eq!(page.count(heading), 1, "{heading}");
    }
}

#[test]
fn an_empty_form_draws_each_card_with_its_stand_ins() {
    let page = render(Config::default());
    assert_eq!(page.count(NO_IMAGE), 3);
    assert_eq!(page.count(NO_TITLE), 3);
    assert_eq!(page.count(NO_DESCRIPTION), 2);
    assert_eq!(page.count(NO_SITE), 1);
    // The Twitter and the Facebook card name the domain.
    assert_eq!(page.count("example.com"), 2);
}

#[test]
fn a_full_form_draws_what_was_typed_on_the_cards_that_show_it() {
    let page = render(full());
    assert_eq!(page.count("My Awesome Page"), 3);
    assert_eq!(page.count("A great page about awesome things"), 2);
    assert_eq!(page.count("https://example.com/image.png"), 3);
    assert_eq!(page.count("Example"), 1);
    assert_eq!(page.count("example.com"), 2);
    assert_eq!(
        page.count(NO_TITLE) + page.count(NO_IMAGE) + page.count(NO_SITE),
        0
    );
}

#[test]
fn the_title_of_the_journey_shows_on_the_cards() {
    let config = Config {
        title: "My Test Page".to_owned(),
        ..Config::default()
    };
    assert_eq!(render(config).count("My Test Page"), 3);
}

#[test]
fn the_domain_of_text_that_is_no_url_is_the_text() {
    let config = Config {
        url: "not a url".to_owned(),
        ..Config::default()
    };
    assert_eq!(render(config).count("not a url"), 2);
}

#[test]
fn no_meta_tags_block_is_drawn_for_an_empty_form() {
    let page = render(Config::default());
    assert_eq!(page.attrs("aria-label"), Vec::<&str>::new());
}

#[test]
fn a_site_name_or_url_alone_has_a_tag_so_the_block_is_drawn() {
    for (site_name, url) in [("S", ""), ("", "https://a.b")] {
        let config = Config {
            site_name: site_name.to_owned(),
            url: url.to_owned(),
            ..Config::default()
        };
        let page = render(config.clone());
        assert_eq!(page.attrs("aria-label"), ["Copy meta tags to clipboard"]);
        assert_eq!(page.count(&meta_tags(&config)), 1);
    }
}

#[test]
fn the_meta_tags_block_has_the_tags_and_a_copy_button() {
    let page = render(full());
    assert_eq!(page.attrs("aria-label"), ["Copy meta tags to clipboard"]);
    assert_eq!(page.count(&meta_tags(&full())), 1);
}

#[test]
fn typed_markup_is_a_text_node_and_is_escaped_in_the_tags() {
    let config = Config {
        title: r#"<script>alert(1)</script>" onload="x"#.to_owned(),
        image: "javascript:alert(1)".to_owned(),
        ..Config::default()
    };
    let page = render(config.clone());
    assert_eq!(page.count(&config.title), 3);
    assert!(page.count("javascript:alert(1)") >= 3);
    let tags = meta_tags(&config);
    assert!(tags.contains("&lt;script&gt;alert(1)&lt;/script&gt;&quot; onload=&quot;x"));
    assert_eq!(page.count(&tags), 1);
}

#[test]
fn nothing_the_page_sets_on_a_render_loads_an_address() {
    let page = render(full());
    for name in ["src", "srcset", "href", "style"] {
        assert_eq!(page.attrs(name), Vec::<&str>::new(), "{name}");
    }
}

/// `render` sees only the attributes that vary, so a fixed `src` or `style` in
/// a template would pass the test above. The page's sources are read for them
/// as well: they draw no image, link or inline style, as `main`'s cards don't.
#[test]
fn no_element_of_the_page_is_an_image_a_link_or_an_inline_style() {
    for source in [include_str!("../view.rs"), include_str!("cards.rs")] {
        for needle in [
            "img {",
            "picture {",
            "a {",
            "src:",
            "srcset:",
            "href:",
            "style:",
            "background",
        ] {
            assert!(!source.contains(needle), "{needle}");
        }
    }
}
