//! What `main`'s `BcryptHasher` draws that the state decides: its spec and
//! `e2e/bcrypt-hasher.spec.ts` find the Tool by these names.

use std::time::Duration;

use dioxus::prelude::*;

use super::HASH;
use super::page::render;
use crate::body::Body;
use crate::hash_tab::{Hash, HashTab};
use crate::parts::{hundredths, tenths};
use crate::verify_tab::{Verdict, VerifyTab};
use crate::worker::{Hashed, Verified};

mod hash {
    use super::*;

    fn tab() -> Element {
        let processing = use_signal(|| false);
        rsx! {
            HashTab { processing }
        }
    }

    #[test]
    fn the_tab_is_a_masked_password_a_cost_and_a_button() {
        let page = render(tab);
        assert!(page.names("Password to hash"));
        assert!(page.names("Cost factor"));
        assert!(
            page.attrs("placeholder")
                .contains(&"Enter password to hash...")
        );
        assert!(page.attrs("type").contains(&"password"));
        assert!(page.names("Show password"));
        assert!(page.says("Hash Password"));
        // The cost starts at `main`'s 10, which is read off the trigger.
        assert!(page.says("10 (default)"));
        // No run: no Cancel, no timer, no result.
        assert!(!page.says("Cancel"));
        assert!(!page.says("Hashing..."));
        assert!(!page.names("Copy hash to clipboard"));
    }

    #[test]
    fn the_password_is_named_by_its_aria_label_with_no_label_drawn() {
        let page = render(tab);
        assert!(!page.says("Password to hash"));
    }

    #[test]
    fn a_hash_has_its_copy_button_its_breakdown_and_its_time() {
        fn done() -> Element {
            rsx! {
                Hash {
                    done: Hashed {
                        hash: HASH.to_owned(),
                        elapsed: Duration::from_millis(1234),
                    },
                }
            }
        }
        let page = render(done);
        assert!(page.says(HASH));
        assert!(page.names("Copy hash to clipboard"));
        for text in [
            "Version: ",
            "Rounds: ",
            "Salt: ",
            "2b",
            "10",
            "xOQ2fOG3VOOh7LJ5KpoI8e",
        ] {
            assert!(page.says(text), "{text}");
        }
        assert!(page.says("Generated in 1.23s"));
        // The hash is the first thing set in `font-mono`, where the journeys read it.
        let monos: Vec<_> = page
            .attrs("class")
            .into_iter()
            .filter(|class| class.contains("font-mono"))
            .collect();
        assert!(monos[0].contains("break-all"));
    }
}

mod verify {
    use super::*;

    fn tab() -> Element {
        let processing = use_signal(|| false);
        rsx! {
            VerifyTab { processing }
        }
    }

    #[test]
    fn the_tab_is_a_masked_password_a_code_editor_and_a_button() {
        let page = render(tab);
        assert!(page.names("Password to verify"));
        assert!(page.attrs("placeholder").contains(&"Enter password..."));
        assert!(page.attrs("type").contains(&"password"));
        assert!(
            page.attrs("data-testid")
                .contains(&"code-input-verify-hash")
        );
        assert!(page.says("Bcrypt hash to verify"));
        assert!(page.says("Verify Password"));
        assert!(!page.says("Cancel"));
        assert!(!page.says("Password matches hash"));
    }

    #[test]
    fn the_editor_is_named_by_a_label_that_is_not_drawn() {
        let page = render(tab);
        let hiding = page
            .attrs("class")
            .into_iter()
            .filter(|class| class.contains("[&_label]:sr-only"));
        assert_eq!(hiding.count(), 1);
    }

    #[test]
    fn the_editor_is_not_inert_while_nothing_runs() {
        // `inert="false"` would still make it so: the attribute is there or it is not.
        let page = render(tab);
        assert_eq!(page.attrs("inert"), Vec::<&str>::new());
    }

    #[test]
    fn a_match_and_a_mismatch_are_said_with_the_time_they_took() {
        fn matching() -> Element {
            rsx! {
                Verdict {
                    done: Verified {
                        matched: true,
                        elapsed: Duration::from_millis(40),
                    },
                }
            }
        }
        fn mismatching() -> Element {
            rsx! {
                Verdict {
                    done: Verified {
                        matched: false,
                        elapsed: Duration::from_millis(2500),
                    },
                }
            }
        }
        let page = render(matching);
        assert!(page.says("Password matches hash"));
        assert!(!page.says("Password does not match"));
        assert!(page.says("Verified in 0.04s"));
        let page = render(mismatching);
        assert!(page.says("Password does not match"));
        assert!(!page.says("Password matches hash"));
        assert!(page.says("Verified in 2.50s"));
    }
}

#[test]
fn the_body_has_a_hash_tab_and_a_verify_tab() {
    fn body() -> Element {
        rsx! {
            Body {}
        }
    }
    let page = render(body);
    assert_eq!(
        page.attrs("role")
            .iter()
            .filter(|role| **role == "tab")
            .count(),
        2
    );
    assert!(page.says("Hash") && page.says("Verify"));
}

#[test]
fn seconds_are_shown_as_to_fixed_shows_them() {
    assert_eq!(tenths(0.0), "0.0");
    assert_eq!(tenths(1.234), "1.2");
    assert_eq!(tenths(9.96), "10.0");
    assert_eq!(hundredths(0.0), "0.00");
    assert_eq!(hundredths(1.234), "1.23");
    // Of two as near, the larger: Rust's own formatting would give 0.12.
    assert_eq!(hundredths(0.125), "0.13");
    assert_eq!(tenths(0.25), "0.3");
    assert_eq!(hundredths(0.375), "0.38");
}
