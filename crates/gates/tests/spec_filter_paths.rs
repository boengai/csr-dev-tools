//! Which PR may change the Dioxus spec filter, and how its lines are combined
//! (`docs/quality/gates.md` → "The Dioxus spec filter").

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

/// The filter decides which journeys run, but how its lines become the run's
/// filter decides what CI accepts, so only a `gates` PR changes that.
#[test]
fn a_port_changes_the_filter_but_not_how_it_is_combined() {
    let rules = |title: &str, path: &str| -> Vec<&str> {
        let kind = parse_title(title).unwrap();
        let files = [ChangedFile::new(path, 1, 0)];
        check_paths(&kind, &files, &PathContext::default())
            .iter()
            .map(|finding| finding.rule)
            .collect()
    };
    let port = "port(hash-generator): x";
    assert_eq!(
        rules(port, "e2e/parity/dioxus-filter.ts"),
        Vec::<&str>::new()
    );
    assert_eq!(
        rules(port, "e2e/parity/dioxus-journeys.ts"),
        vec!["gate-file-mixing"]
    );
    assert_eq!(
        rules("gates: x", "e2e/parity/dioxus-journeys.ts"),
        Vec::<&str>::new()
    );
}
