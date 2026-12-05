//! The npm licence check (`docs/quality/gates.md` → "Dependencies"): every
//! package in `pnpm licenses list --json --prod` is under a licence
//! `deny.toml` allows.

use std::path::Path;

use gates::npm_licences::{
    Exception, allowed_licences, check_declared, check_licences, exceptions,
};

fn read(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

/// The repository's own list of exceptions.
fn pinned() -> Result<Vec<Exception>, String> {
    let json = read("npm-licence-exceptions.json").map_err(|error| error.to_string())?;
    exceptions(&json)
}

fn allowed() -> Result<Vec<String>, String> {
    let deny = read("../../deny.toml").map_err(|error| error.to_string())?;
    allowed_licences(&deny)
}

#[test]
fn the_allowed_list_is_deny_toml_s() {
    let allowed = allowed().unwrap();
    assert!(allowed.iter().any(|licence| licence == "MIT"));
    assert!(
        allowed
            .iter()
            .any(|licence| licence == "Apache-2.0 WITH LLVM-exception")
    );
    assert!(!allowed.iter().any(|licence| licence == "MPL-2.0"));
}

#[test]
fn the_fixture_fails_on_each_package_outside_the_list() {
    let found = check_licences(
        &read("fixtures/npm/licences.json").unwrap(),
        &allowed().unwrap(),
        &[],
    )
    .unwrap();
    let at: Vec<&str> = found.iter().map(|finding| finding.at.as_str()).collect();
    assert_eq!(
        at,
        vec![
            "bad-alternative@8.0.0",
            "bad-both@5.0.0",
            "bad-gpl@1.0.0, 1.1.0",
            "bad-unknown@6.0.0",
            "bad-unparsed@7.0.0",
        ],
        "{found:#?}"
    );
    assert!(
        found[0].message.contains("not a licence expression"),
        "{found:#?}"
    );
    assert!(found[1].message.contains("do not satisfy"), "{found:#?}");
}

#[test]
fn output_that_is_not_pnpm_s_shape_is_an_error() {
    let allowed = allowed().unwrap();
    for json in ["", "[]", r#"{"MIT": {}}"#, r#"{"MIT": [{"versions": []}]}"#] {
        assert!(
            check_licences(json, &allowed, &[]).is_err(),
            "read {json:?}"
        );
    }
    assert_eq!(check_licences("{}", &allowed, &[]).unwrap(), vec![]);
    // pnpm 10 prints this, not JSON, when there is nothing to list.
    assert_eq!(
        check_licences("No licenses in packages found\n", &allowed, &[]).unwrap(),
        vec![]
    );
}

#[test]
fn a_listing_without_a_declared_dependency_fails() {
    let package = r#"{"dependencies": {"left-pad": "1.3.0", "@scope/held": "1.0.0"},
        "devDependencies": {"dev-only": "1.0.0"}}"#;
    let listing = r#"{"MIT": [{"name": "@scope/held", "versions": ["1.0.0"]}]}"#;
    let found = check_declared(package, listing).unwrap();
    let at: Vec<&str> = found.iter().map(|finding| finding.at.as_str()).collect();
    assert_eq!(at, vec!["left-pad"]);

    // pnpm's answer for nothing, which a package with dependencies cannot get.
    let found = check_declared(package, "No licenses in packages found\n").unwrap();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(
        check_declared(r#"{"name": "none"}"#, "No licenses in packages found").unwrap(),
        vec![]
    );
    assert!(check_declared("[", "{}").is_err());
}

#[test]
fn the_repository_s_exceptions_are_the_three_the_maintainer_chose() {
    let found = pinned().unwrap();
    let at: Vec<String> = found
        .iter()
        .map(|exception| {
            format!(
                "{}@{} {}",
                exception.package, exception.version, exception.licence
            )
        })
        .collect();
    assert_eq!(
        at,
        vec![
            "elkjs@0.9.3 EPL-2.0",
            "robust-predicates@3.0.3 Unlicense",
            "khroma@2.1.0 MIT"
        ]
    );
    // khroma names no licence, so pnpm lists it as Unknown; the others are listed as they are.
    assert_eq!(found[2].listed_as, "Unknown");
    assert_eq!(found[0].listed_as, "EPL-2.0");
    for exception in &found {
        assert!(exception.reason.len() > 40, "{exception:#?}");
    }
}

/// An exception pins one package at one version: the real list over the real
/// listing of the bridges package, and then over a bump, a stranger and a
/// licence that is not the pinned one.
#[test]
fn an_exception_lets_through_its_exact_package_and_version_only() {
    let allowed = allowed().unwrap();
    let pinned = pinned().unwrap();
    let listing = r#"{
        "EPL-2.0": [{"name": "elkjs", "versions": ["0.9.3"]}],
        "Unlicense": [{"name": "robust-predicates", "versions": ["3.0.3"]}],
        "Unknown": [{"name": "khroma", "versions": ["2.1.0"]}]
    }"#;
    assert_eq!(check_licences(listing, &allowed, &pinned).unwrap(), vec![]);
    // Without the list, all three fail.
    assert_eq!(check_licences(listing, &allowed, &[]).unwrap().len(), 3);

    // A version bump fails until someone reviews it, and says what is pinned.
    let bumped = r#"{
        "EPL-2.0": [{"name": "elkjs", "versions": ["0.9.4"]}],
        "Unlicense": [{"name": "robust-predicates", "versions": ["3.0.4"]}],
        "Unknown": [{"name": "khroma", "versions": ["2.1.1"]}]
    }"#;
    let found = check_licences(bumped, &allowed, &pinned).unwrap();
    let at: Vec<&str> = found.iter().map(|finding| finding.at.as_str()).collect();
    assert_eq!(
        at,
        vec!["elkjs@0.9.4", "khroma@2.1.1", "robust-predicates@3.0.4"]
    );
    assert!(
        found[0].message.contains("pins only elkjs@0.9.3"),
        "{found:#?}"
    );

    // The pinned version beside a new one: only the new one is reported.
    let both = r#"{"EPL-2.0": [{"name": "elkjs", "versions": ["0.9.3", "0.10.0"]}]}"#;
    let found = check_licences(both, &allowed, &pinned).unwrap();
    let at: Vec<&str> = found.iter().map(|finding| finding.at.as_str()).collect();
    assert_eq!(at, vec!["elkjs@0.10.0"]);

    // An unknown package under the same licences still fails, at any version.
    let strangers = r#"{
        "EPL-2.0": [{"name": "other-epl", "versions": ["0.9.3"]}],
        "Unlicense": [{"name": "other-unlicense", "versions": ["3.0.3"]}],
        "Unknown": [{"name": "other-unknown", "versions": ["2.1.0"]}]
    }"#;
    let found = check_licences(strangers, &allowed, &pinned).unwrap();
    assert_eq!(found.len(), 3, "{found:#?}");

    // The pinned package listed under another licence than the pinned one
    // (a strong copyleft one, say) fails: the entry pins the licence too.
    let changed = r#"{
        "GPL-3.0-only": [{"name": "elkjs", "versions": ["0.9.3"]}],
        "AGPL-3.0-only": [{"name": "khroma", "versions": ["2.1.0"]}]
    }"#;
    let found = check_licences(changed, &allowed, &pinned).unwrap();
    assert_eq!(found.len(), 2, "{found:#?}");
}

#[test]
fn a_malformed_list_of_exceptions_is_an_error() {
    let fine = r#"[{"package": "p", "version": "1.0.0", "licence": "EPL-2.0", "reason": "why"}]"#;
    assert_eq!(exceptions(fine).unwrap().len(), 1);
    assert_eq!(exceptions("[]").unwrap(), vec![]);
    for (what, json) in [
        ("not JSON", "["),
        ("not an array", "{}"),
        ("an entry that is no object", r#"["p@1.0.0"]"#),
        (
            "no reason",
            r#"[{"package": "p", "version": "1.0.0", "licence": "EPL-2.0"}]"#,
        ),
        (
            "a blank reason",
            r#"[{"package": "p", "version": "1.0.0", "licence": "EPL-2.0", "reason": " "}]"#,
        ),
        (
            "no licence",
            r#"[{"package": "p", "version": "1.0.0", "reason": "why"}]"#,
        ),
        (
            "no version",
            r#"[{"package": "p", "licence": "EPL-2.0", "reason": "why"}]"#,
        ),
        (
            "no package",
            r#"[{"version": "1.0.0", "licence": "EPL-2.0", "reason": "why"}]"#,
        ),
        (
            "a field it does not know",
            r#"[{"package": "p", "version": "1.0.0", "licence": "EPL-2.0", "reason": "why", "versions": "*"}]"#,
        ),
        (
            "a repeated package and version",
            r#"[
            {"package": "p", "version": "1.0.0", "licence": "EPL-2.0", "reason": "why"},
            {"package": "p", "version": "1.0.0", "licence": "EPL-2.0", "reason": "again"}]"#,
        ),
    ] {
        assert!(exceptions(json).is_err(), "accepted {what}");
    }
    // Only an exact version pins one package version.
    for version in [
        "^1.0.0",
        "~1.0.0",
        "1.x",
        "*",
        ">=1.0.0",
        "1.0.0 || 2.0.0",
        "1.0",
        "1",
        "latest",
        "v1.0.0",
        "1.0.0-",
    ] {
        let json = format!(
            r#"[{{"package": "p", "version": "{version}", "licence": "EPL-2.0", "reason": "why"}}]"#
        );
        assert!(exceptions(&json).is_err(), "version {version:?}");
    }
    for version in [
        "0.9.3",
        "10.20.30",
        "1.0.0-rc.1",
        "1.0.0+build.5",
        "1.0.0-beta.2+exp.sha.5",
    ] {
        let json = format!(
            r#"[{{"package": "p", "version": "{version}", "licence": "EPL-2.0", "reason": "why"}}]"#
        );
        assert!(exceptions(&json).is_ok(), "version {version:?}");
    }
}

/// pnpm 10.11.0 lists an npm alias under the name of the package it installs.
#[test]
fn an_alias_is_listed_under_its_real_name() {
    let package = r#"{"dependencies": {
        "plain": "npm:left-pad@1.3.0",
        "scoped": "npm:@codemirror/state@^6.5.0",
        "unversioned": "npm:@scope/unversioned",
        "bare": "npm:bare"}}"#;
    let listing = r#"{"MIT": [{"name": "left-pad"}, {"name": "@codemirror/state"},
        {"name": "@scope/unversioned"}, {"name": "bare"}]}"#;
    assert_eq!(check_declared(package, listing).unwrap(), vec![]);

    // The alias's own name in the listing is some other package.
    let listing = r#"{"MIT": [{"name": "plain"}, {"name": "scoped"},
        {"name": "unversioned"}, {"name": "bare"}]}"#;
    let found = check_declared(package, listing).unwrap();
    let mut at: Vec<&str> = found.iter().map(|finding| finding.at.as_str()).collect();
    at.sort_unstable();
    assert_eq!(at, vec!["plain", "scoped", "unversioned"], "{found:#?}");
}

/// CI's licence check over one directory's npm packages, which
/// `scripts/npm-licences.sh` runs:
///
/// - `GATES_NPM_LICENCES`: a file holding `pnpm licenses list --json --prod`,
///   filtered to the directory;
/// - `GATES_NPM_PACKAGE`: the directory's `package.json`.
///
/// `#[ignore]`d so a plain `cargo test` skips it; a missing variable fails.
#[test]
#[ignore = "CI runs it over pnpm's listing"]
fn npm_licence_check() {
    let read_var = |name: &str| {
        let path = std::env::var(name)
            .map_err(|_| format!("{name} is not set; npm-licences.sh sets it"))
            .unwrap();
        std::fs::read_to_string(path).unwrap()
    };
    let listing = read_var("GATES_NPM_LICENCES");
    let mut findings = check_declared(&read_var("GATES_NPM_PACKAGE"), &listing).unwrap();
    findings.extend(check_licences(&listing, &allowed().unwrap(), &pinned().unwrap()).unwrap());
    let report: Vec<String> = findings.iter().map(ToString::to_string).collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
}
