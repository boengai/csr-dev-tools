//! The names the results are saved under, and the ZIP of them.

use super::runs::{names, process};
use super::*;

/// Two inputs can share a name, and none overwrites another in the ZIP.
#[test]
fn results_of_one_name_are_each_kept_under_a_name_of_their_own() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![png("a.png"), png("a.png"), png("A.PNG")],
    );
    process(&mut vdom, run);
    for index in 1..=3 {
        answer(index, Ok(webp(index)));
        settle(&mut vdom);
    }
    assert_eq!(
        names(run),
        [
            Some("a.webp".to_owned()),
            Some("a-1.webp".to_owned()),
            // `A.PNG` is not `.png`, so the Tool leaves it, and a case-folding
            // file system would still take it for `a.png`.
            Some("A.PNG".to_owned())
        ]
    );
}

/// A name the Tool gives can name a path; the shell does not let it.
#[test]
fn a_name_that_climbs_out_of_the_archive_is_made_safe() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![png("../../evil.png"), png("c:\\x.png")],
    );
    process(&mut vdom, run);
    answer(1, Ok(webp(1)));
    settle(&mut vdom);
    answer(2, Ok(webp(1)));
    settle(&mut vdom);
    assert_eq!(
        names(run),
        [
            Some(".._.._evil.webp".to_owned()),
            Some("c__x.webp".to_owned())
        ]
    );
}

/// Download ZIP hands the shell's names and the results' own bytes to the Tool's
/// archive; a failure to make or save it is a toast, not a panic.
#[test]
fn download_zip_zips_the_results_that_were_made() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![png("a.png"), png("a.png"), png("b.png")],
    );
    process(&mut vdom, run);
    answer(1, Ok(webp(10)));
    settle(&mut vdom);
    answer(2, Ok(webp(20)));
    settle(&mut vdom);
    answer(3, Err("No".to_owned()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.download_all());
    assert_eq!(
        zipped(),
        [[("a.webp".to_owned(), 10), ("a-1.webp".to_owned(), 20)]]
    );
    // Neither the archive's failing nor the host's saving takes the page down.
    ZIP_FAILS.with(|fails| fails.set(true));
    vdom.in_scope(ScopeId::APP, || run.download_all());
    assert_eq!(zipped().len(), 2);
    vdom.in_scope(ScopeId::APP, || {
        let results = run.s().results.cloned();
        crate::shells::file_processor::batch::save::save_one(results[0].made().unwrap());
    });
}
