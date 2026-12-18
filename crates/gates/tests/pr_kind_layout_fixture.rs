//! A `port` PR may change its Tool's layout fixture, and no other kind may
//! (`docs/quality/gates.md` → "PR kinds").

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

fn rules(title: &str, paths: &[&str]) -> Result<Vec<&'static str>, gates::Finding> {
    let kind = parse_title(title)?;
    let files: Vec<ChangedFile> = paths.iter().map(|p| ChangedFile::new(*p, 1, 0)).collect();
    Ok(check_paths(&kind, &files, &PathContext::default())
        .into_iter()
        .map(|f| f.rule)
        .collect())
}

#[test]
fn a_port_may_change_its_layout_fixture_and_only_a_gates_pr_besides() {
    let fixtures = "e2e/parity/layout-fixtures.ts";
    assert_eq!(
        rules("port(uuid-generator): UUID Generator", &[fixtures]).unwrap(),
        Vec::<&str>::new()
    );
    for title in ["ui(button): Button", "docs: a note"] {
        assert_eq!(
            rules(title, &[fixtures]).unwrap(),
            vec!["pr-paths"],
            "{title}"
        );
    }
    // The harness is the `gates` kind's: anything under e2e/.
    assert_eq!(
        rules("gates: a rule", &[fixtures]).unwrap(),
        Vec::<&str>::new()
    );
}
