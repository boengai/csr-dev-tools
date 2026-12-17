//! The registry checks: `layoutOptOutAdr` names an ADR file that exists, and
//! ADR-0035's four sets of ported Tools agree.

use std::collections::BTreeSet;
use std::path::Path;

use gates::registry::{
    ToolSets, check_every_tool_ported, check_opt_out_adrs, check_tool_sets, parse_ported_list,
    parse_tool_routes, registry_tools,
};

fn fixture_routes() -> std::io::Result<Vec<gates::registry::Route>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/registry/tool-routes.ts");
    Ok(parse_tool_routes(&std::fs::read_to_string(path)?))
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn routes_are_read_in_order_with_their_layout() {
    let routes = fixture_routes().unwrap();
    let keys: Vec<(&str, &str, Option<&str>)> = routes
        .iter()
        .map(|r| {
            (
                r.key.as_str(),
                r.layout.as_str(),
                r.layout_opt_out_adr.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        keys,
        vec![
            ("alpha", "custom", Some("ADR-0001")),
            ("beta", "custom", Some("ADR-9999")),
            ("gamma", "custom", None),
            ("delta", "transformer", None),
        ]
    );
}

#[test]
fn the_opt_out_fixture_fails_on_a_missing_adr_and_a_custom_tool_without_one() {
    let adrs = vec!["0001-tool-computation-pipeline.md".to_owned()];
    let found: Vec<String> = check_opt_out_adrs(&fixture_routes().unwrap(), &adrs)
        .iter()
        .map(|f| f.at.clone())
        .collect();
    assert_eq!(found, vec!["beta", "gamma"]);
}

#[test]
fn the_four_sets_must_agree() {
    let agree = ToolSets {
        directories: set(&["hash-generator"]),
        app_dependencies: set(&["hash-generator"]),
        ported_list: set(&["hash-generator"]),
        registry_keys: set(&["hash-generator", "uuid-generator"]),
    };
    assert_eq!(check_tool_sets(&agree), vec![]);

    let drift = ToolSets {
        directories: set(&["hash-generator", "uuid-generator"]),
        app_dependencies: set(&["hash-generator"]),
        ported_list: set(&["hash-generator", "not-a-tool"]),
        registry_keys: set(&["hash-generator", "uuid-generator"]),
    };
    let found: Vec<String> = check_tool_sets(&drift)
        .iter()
        .map(|f| f.message.clone())
        .collect();
    assert_eq!(found.len(), 3, "{found:#?}");
    assert!(
        found
            .iter()
            .any(|m| m.contains("uuid-generator") && m.contains("app's dependencies"))
    );
    assert!(
        found
            .iter()
            .any(|m| m.contains("uuid-generator") && m.contains("ported-Tool list"))
    );
    assert!(
        found
            .iter()
            .any(|m| m.contains("not-a-tool") && m.contains("no Tool crate"))
    );

    let unknown = ToolSets {
        directories: set(&["ghost"]),
        app_dependencies: set(&["ghost"]),
        ported_list: set(&["ghost"]),
        registry_keys: set(&["hash-generator"]),
    };
    let found = check_tool_sets(&unknown);
    assert_eq!(found.len(), 1);
    assert!(found[0].message.contains("registry key"));
}

fn dropped(tools: &BTreeSet<String>, ported: &BTreeSet<String>) -> Vec<String> {
    check_every_tool_ported(tools, ported)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_dropped_tool_fixture_fails_on_the_tool_it_leaves_out() {
    let tools = fixture_routes()
        .unwrap()
        .into_iter()
        .map(|route| route.key)
        .collect();
    let ported = parse_ported_list(include_str!("../fixtures/registry/ported_tools.rs")).unwrap();
    assert_eq!(
        dropped(&tools, &ported),
        vec!["[every-tool-ported] gamma: is a registry Tool but is not in the ported-Tool list"]
    );
    assert_eq!(dropped(&tools, &tools), Vec::<String>::new());
}

/// The registry the check reads is the app's own: taking one Tool off a
/// complete list must fail on that Tool, so an empty read cannot pass.
#[test]
fn a_registry_tool_off_the_list_fails() {
    let tools = registry_tools();
    let mut ported = tools.clone();
    assert!(ported.remove("url-parser"));
    assert_eq!(
        dropped(&tools, &ported),
        vec![
            "[every-tool-ported] url-parser: is a registry Tool but is not in the ported-Tool list"
        ]
    );
}

/// The checks above call the judge; this one goes through the run CI makes.
#[test]
fn a_tree_with_an_unlisted_tool_fails_the_tree_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/workspaces/dropped-tool");
    let dropped: Vec<String> = gates::tree::check_tree(&root)
        .unwrap()
        .into_iter()
        .filter(|finding| finding.rule == "every-tool-ported")
        .map(|finding| finding.at)
        .collect();
    assert_eq!(dropped, registry_tools().into_iter().collect::<Vec<_>>());
}

#[test]
fn an_entry_without_a_key_or_layout_fails() {
    let routes = parse_tool_routes("  {\n    key: 'a',\n  },\n  {\n    layout: 'custom',\n  },\n");
    let found: Vec<String> = gates::registry::check_routes_read(&routes)
        .iter()
        .map(|f| f.message.clone())
        .collect();
    assert_eq!(found.len(), 2, "{found:#?}");
}

#[test]
fn the_ported_list_is_read_from_its_macro() {
    let text = "ported_tools![\n    \"hash-generator\",\n    \"uuid-generator\",\n];\n";
    assert_eq!(
        parse_ported_list(text).unwrap(),
        set(&["hash-generator", "uuid-generator"])
    );
    assert_eq!(parse_ported_list("ported_tools![];").unwrap(), set(&[]));
}

#[test]
fn a_ported_list_the_reader_cannot_read_fails() {
    for text in [
        "",
        "fn main() {}",
        "ported_tools![hash_generator];",
        "ported_tools![\"a\"];\nported_tools![\"b\"];",
        "ported_tools![\"a\", \"a\"];",
    ] {
        assert!(parse_ported_list(text).is_err(), "read {text:?}");
    }
}
