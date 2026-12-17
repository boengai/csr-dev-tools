//! What a `bridge(<name>)` PR may change in `pnpm-lock.yaml`, which the root
//! package's tree shares (docs/quality/gates.md → "PR kinds"). The fixture
//! lockfiles name React's packages as that tree's, from when it was React's.

use gates::bridge_lockfile::check_bridge_lockfile;

/// The base the cases below edit.
const BASE: &str = include_str!("../fixtures/lockfile/base.yaml");

/// `text` with each `from`, which it must hold once, made `to`.
fn edited(text: &str, edits: &[(&str, &str)]) -> String {
    edits.iter().fold(text.to_owned(), |text, (from, to)| {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text.replace(from, to)
    })
}

/// Where each finding is, for the base fixture made into `head`.
fn found(head: &str) -> Vec<String> {
    check_bridge_lockfile(BASE, head)
        .into_iter()
        .map(|finding| {
            assert_eq!(finding.rule, "bridge-lockfile");
            finding.at
        })
        .collect()
}

#[test]
fn a_bridge_changes_its_importer_and_what_only_it_reaches() {
    assert_eq!(found(BASE), Vec::<String>::new());
    // A new dependency, with an entry of its own in both lists.
    let added = edited(
        BASE,
        &[
            (
                "        version: 6.0.0\n",
                "        version: 6.0.0\n      '@editor/lint':\n        specifier: 6.1.0\n        version: 6.1.0\n",
            ),
            (
                "\n  react-dom@19.3.0:\n",
                "\n  '@editor/lint@6.1.0':\n    resolution: {integrity: sha512-lint}\n\n  react-dom@19.3.0:\n",
            ),
            (
                "\n  react-dom@19.3.0(react@19.3.0):\n",
                "\n  '@editor/lint@6.1.0': {}\n\n  react-dom@19.3.0(react@19.3.0):\n",
            ),
        ],
    );
    assert_eq!(found(&added), Vec::<String>::new());
    // An upgrade drops the old entries and what only they pulled in.
    let upgraded = edited(
        BASE,
        &[
            (
                "        specifier: 6.0.0\n        version: 6.0.0\n",
                "        specifier: 6.2.0\n        version: 6.2.0\n",
            ),
            (
                "  '@editor/view@6.0.0':\n    resolution: {integrity: sha512-view}\n",
                "  '@editor/view@6.2.0':\n    resolution: {integrity: sha512-view2}\n",
            ),
            (
                "  '@editor/view@6.0.0':\n    dependencies:\n      style-mod: 4.0.0\n",
                "  '@editor/view@6.2.0': {}\n",
            ),
            (
                "  style-mod@4.0.0:\n    resolution: {integrity: sha512-style-mod}\n\n",
                "",
            ),
            ("  style-mod@4.0.0: {}\n\n", ""),
        ],
    );
    assert_eq!(found(&upgraded), Vec::<String>::new());
}

#[test]
fn a_bridge_leaves_what_react_resolves_to() {
    // The committed must-fail case: React's tree gets another scheduler.
    assert_eq!(
        found(include_str!("../fixtures/lockfile/react-changed.yaml")),
        vec![
            "scheduler@0.28.0",
            "react-dom@19.3.0(react@19.3.0)",
            "scheduler@0.28.0"
        ]
    );
    for (from, to, at) in [
        // the same version from other bytes
        ("sha512-react}", "sha512-other}", "react@19.3.0"),
        // behind a peer suffix, an alias and an optional edge
        ("sha512-react-dom}", "sha512-other}", "react-dom@19.3.0"),
        ("sha512-width}", "sha512-other}", "width@4.0.0"),
        ("    optional: true\n", "", "width@4.0.0"),
        // React's own importer
        (
            "        version: wrap@7.0.0\n",
            "        version: wrap@7.1.0\n",
            ".",
        ),
    ] {
        assert_eq!(found(&edited(BASE, &[(from, to)])), vec![at], "{from}");
    }
}

/// An entry no importer reaches is unreachable from any build, so nothing ships
/// from it, but a bridge PR may change or remove only what the bridges importer
/// reaches: the check holds an orphan to the same rule.
#[test]
fn a_bridge_leaves_an_entry_no_importer_reaches() {
    for (from, to, at) in [
        ("sha512-lint-orphan}", "sha512-other}", "@orphan/lint@1.0.0"),
        (
            "  '@orphan/lint@1.0.0': {}\n\n",
            "  '@orphan/lint@1.0.0':\n    optional: true\n\n",
            "@orphan/lint@1.0.0",
        ),
    ] {
        assert_eq!(found(&edited(BASE, &[(from, to)])), vec![at], "{from}");
    }
    // Removed from both lists, as pnpm does when it prunes.
    let pruned = edited(
        BASE,
        &[
            (
                "  '@orphan/lint@1.0.0':\n    resolution: {integrity: sha512-lint-orphan}\n\n",
                "",
            ),
            ("  '@orphan/lint@1.0.0': {}\n\n", ""),
        ],
    );
    assert_eq!(
        found(&pruned),
        vec!["@orphan/lint@1.0.0", "@orphan/lint@1.0.0"]
    );
}

#[test]
fn a_bridge_leaves_the_rest_of_the_lockfile() {
    for (from, to, at) in [
        (
            "  autoInstallPeers: true\n",
            "  autoInstallPeers: false\n",
            "settings",
        ),
        (
            "\nimporters:\n",
            "\noverrides:\n  scheduler: 0.1.0\n\nimporters:\n",
            "overrides",
        ),
        (
            "\npackages:\n",
            "\n  crates/other:\n    dependencies: {}\n\npackages:\n",
            "crates/other",
        ),
    ] {
        assert_eq!(found(&edited(BASE, &[(from, to)])), vec![at], "{from}");
    }
}

#[test]
fn a_lockfile_the_check_cannot_read_fails() {
    for (from, to) in [
        ("lockfileVersion: '9.0'", "lockfileVersion: '10.0'"),
        // an entry written twice, a stray indent, a section written inline
        (
            "  react@19.3.0: {}\n",
            "  react@19.3.0: {}\n\n  react@19.3.0: {}\n",
        ),
        ("  react@19.3.0: {}\n", "   react@19.3.0: {}\n"),
        ("\nsnapshots:\n", "\nsnapshots: {}\n"),
        (
            "  react@19.3.0: {}\n",
            "  react@19.3.0: {dependencies: {a: 1.0.0}}\n",
        ),
    ] {
        let head = edited(BASE, &[(from, to)]);
        assert_eq!(found(&head), vec!["pnpm-lock.yaml"], "{to}");
    }
    // The base's edges say what React reaches, so one the walk cannot follow,
    // or a dependency list in a shape it does not know, fails too.
    for (from, to) in [
        ("      scheduler: 0.28.0\n", "      scheduler: 0.99.0\n"),
        (
            "    optionalDependencies:\n      width-cjs: width@4.0.0\n",
            "    optionalDependencies: {width-cjs: width@4.0.0}\n",
        ),
        (
            "        specifier: 19.3.0\n        version: 19.3.0\n",
            "        specifier: 19.3.0\n",
        ),
    ] {
        let unreadable = edited(BASE, &[(from, to)]);
        let findings = check_bridge_lockfile(&unreadable, &unreadable);
        assert_eq!(findings.len(), 1, "{to}: {findings:#?}");
        assert_eq!(findings[0].at, "pnpm-lock.yaml");
    }
    assert_eq!(check_bridge_lockfile("", BASE).len(), 1);
}

/// Every edge of the real tree resolves, so the check can judge it.
#[test]
fn the_real_lockfile_is_one_the_check_reads() {
    let real = include_str!("../../../pnpm-lock.yaml");
    assert_eq!(check_bridge_lockfile(real, real), vec![]);

    // What the root package resolves to, deep in its own tree, is protected:
    // `xmlchars` is reached only through jsdom.
    let leaf = real
        .lines()
        .find(|line| line.starts_with("  xmlchars@") && line.ends_with(": {}"))
        .unwrap();
    let changed = real.replace(leaf, &leaf.replace(": {}", ":\n    optional: true"));
    assert_eq!(check_bridge_lockfile(real, &changed).len(), 1);
}
