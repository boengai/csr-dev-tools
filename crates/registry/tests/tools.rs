//! The generated table, read through `ToolKey`. It checks what holds for any
//! `tool-routes.ts`, so a Tool added on `main` needs no edit here: the
//! renderer's spec pins the text and order on fixed routes.

use std::collections::BTreeSet;

use registry::{
    CATEGORY_ORDER, Category, HOME_HEAD, HomeHead, Layout, RENAMED_KEYS, SITE_ORIGIN, TOOLS,
    ToolKey,
};

#[test]
fn a_key_reads_as_tool_routes_spells_it() {
    assert_eq!(ToolKey::Base64Codec.as_str(), "base64-codec");
    assert_eq!(ToolKey::Base64Codec.tool().key, ToolKey::Base64Codec);
}

#[test]
fn every_key_finds_its_own_row_and_reads_uniquely() {
    let mut spellings = BTreeSet::new();
    for tool in &TOOLS {
        assert_eq!(tool.key.tool(), tool, "{}", tool.key.as_str());
        assert!(spellings.insert(tool.key.as_str()), "{}", tool.key.as_str());
    }
}

#[test]
fn every_custom_tool_names_its_opt_out_adr() {
    let custom = TOOLS.iter().filter(|tool| tool.layout == Layout::Custom);
    for tool in custom {
        assert!(
            tool.layout_opt_out_adr
                .is_some_and(|adr| adr.starts_with("ADR-")),
            "{}",
            tool.key.as_str()
        );
    }
}

#[test]
fn categories_and_layouts_read_as_tool_routes_spells_them() {
    assert_eq!(Category::Css.as_str(), "CSS");
    assert_eq!(Layout::FileProcessor.as_str(), "file-processor");
}

#[test]
fn the_category_order_lists_each_category_a_tool_uses_once() {
    for (index, category) in CATEGORY_ORDER.iter().enumerate() {
        assert!(
            !CATEGORY_ORDER[..index].contains(category),
            "{}",
            category.as_str()
        );
    }
    for tool in &TOOLS {
        assert!(
            CATEGORY_ORDER.contains(&tool.category),
            "{}",
            tool.key.as_str()
        );
    }
}

#[test]
fn a_renamed_key_is_no_longer_a_tool_key() {
    for (old, _) in RENAMED_KEYS {
        assert!(TOOLS.iter().all(|tool| tool.key.as_str() != old), "{old}");
    }
}

#[test]
fn the_site_origin_has_no_trailing_slash() {
    assert!(!SITE_ORIGIN.ends_with('/'), "{SITE_ORIGIN}");
}

#[test]
fn every_home_head_tag_has_text() {
    let HomeHead {
        title,
        description,
        og_title,
        og_description,
        og_url,
        twitter_title,
        twitter_description,
        canonical,
    } = HOME_HEAD;
    for text in [
        title,
        description,
        og_title,
        og_description,
        og_url,
        twitter_title,
        twitter_description,
        canonical,
    ] {
        assert_ne!(text.trim(), "");
    }
}
