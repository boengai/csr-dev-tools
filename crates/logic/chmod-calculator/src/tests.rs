//! Every case in `main`'s `src/utils/chmod-calculator.spec.ts`, with its input
//! and its answer, and the edges of each conversion.

use super::*;

const fn permission(read: bool, write: bool, execute: bool) -> Permission {
    Permission {
        read,
        write,
        execute,
    }
}

const RWX: Permission = permission(true, true, true);
const RW: Permission = permission(true, true, false);
const RX: Permission = permission(true, false, true);
const R: Permission = permission(true, false, false);
const NONE: Permission = permission(false, false, false);

const fn state(owner: Permission, group: Permission, other: Permission) -> ChmodState {
    ChmodState {
        owner,
        group,
        other,
    }
}

#[test]
fn octal_755_is_rwx_rx_rx() {
    assert_eq!(octal_to_state("755"), Some(state(RWX, RX, RX)));
}

#[test]
fn octal_644_is_rw_r_r() {
    assert_eq!(octal_to_state("644"), Some(state(RW, R, R)));
}

#[test]
fn octal_000_is_all_false() {
    assert_eq!(octal_to_state("000"), Some(state(NONE, NONE, NONE)));
}

#[test]
fn octal_777_is_all_true() {
    assert_eq!(octal_to_state("777"), Some(state(RWX, RWX, RWX)));
}

#[test]
fn an_invalid_octal_has_no_state() {
    for input in [
        "888", "abc", "75", "7777", "", " 75", "75 ", "7 5", "+75", "-75",
    ] {
        assert_eq!(octal_to_state(input), None, "{input:?}");
    }
}

#[test]
fn octal_round_trips() {
    for octal in ["755", "000", "644", "777", "421", "007", "070", "700"] {
        let state = octal_to_state(octal).unwrap();
        assert_eq!(state_to_octal(&state), octal);
    }
}

#[test]
fn every_octal_round_trips() {
    for owner in 0..8 {
        for group in 0..8 {
            for other in 0..8 {
                let octal = format!("{owner}{group}{other}");
                assert_eq!(state_to_octal(&octal_to_state(&octal).unwrap()), octal);
            }
        }
    }
}

#[test]
fn symbolic_rwxr_xr_x_is_rwx_rx_rx() {
    assert_eq!(symbolic_to_state("rwxr-xr-x"), Some(state(RWX, RX, RX)));
}

#[test]
fn symbolic_rw_r_r_is_rw_r_r() {
    assert_eq!(symbolic_to_state("rw-r--r--"), Some(state(RW, R, R)));
}

#[test]
fn symbolic_dashes_is_all_false() {
    assert_eq!(
        symbolic_to_state("---------"),
        Some(state(NONE, NONE, NONE))
    );
}

#[test]
fn an_invalid_symbolic_has_no_state() {
    for input in [
        "rwxrwxrw",
        "abc",
        "rwx",
        "",
        "rwxrwxrwxx",
        "xwrxwrxwr",
        "rwxrwxrwX",
        "r-xr-xr-?",
        " rwxrwxrw",
        "rwxrwxrwx ",
    ] {
        assert_eq!(symbolic_to_state(input), None, "{input:?}");
    }
}

#[test]
fn symbolic_round_trips() {
    for symbolic in [
        "rwxr-xr-x",
        "---------",
        "rw-r--r--",
        "rwxrwxrwx",
        "r-x-w---x",
    ] {
        let state = symbolic_to_state(symbolic).unwrap();
        assert_eq!(state_to_symbolic(&state), symbolic);
    }
}

#[test]
fn the_description_of_755_names_what_each_may_do() {
    assert_eq!(
        state_to_description(&octal_to_state("755").unwrap()),
        "Owner: read, write, execute | Group: read, execute | Other: read, execute"
    );
}

#[test]
fn the_description_of_000_is_none_for_each() {
    assert_eq!(
        state_to_description(&octal_to_state("000").unwrap()),
        "Owner: none | Group: none | Other: none"
    );
}

#[test]
fn the_description_of_400_is_read_for_the_owner_alone() {
    assert_eq!(
        state_to_description(&octal_to_state("400").unwrap()),
        "Owner: read | Group: none | Other: none"
    );
}

#[test]
fn the_description_lists_write_alone_and_execute_alone() {
    assert_eq!(
        state_to_description(&octal_to_state("201").unwrap()),
        "Owner: write | Group: none | Other: execute"
    );
}

#[test]
fn valid_octals() {
    for input in ["000", "755", "644", "777"] {
        assert!(is_valid_octal(input), "{input:?}");
    }
}

#[test]
fn invalid_octals() {
    for input in [
        "888", "9", "abc", "", "0755", "78a", "a78", "7a8", "٧٧٧", "77\n",
    ] {
        assert!(!is_valid_octal(input), "{input:?}");
    }
}

#[test]
fn valid_symbolics() {
    for input in ["rwxrwxrwx", "---------", "rw-r--r--"] {
        assert!(is_valid_symbolic(input), "{input:?}");
    }
}

#[test]
fn invalid_symbolics() {
    for input in [
        "rwx",
        "abcdefghi",
        "",
        "rwxrwxrw",
        "rwxrwxrwxr",
        "wrxwrxwrx",
        "rwxrwxrw\n",
    ] {
        assert!(!is_valid_symbolic(input), "{input:?}");
    }
}

#[test]
fn a_permission_is_a_digit() {
    assert_eq!(permission_to_digit(RWX), 7);
    assert_eq!(permission_to_digit(R), 4);
    assert_eq!(permission_to_digit(NONE), 0);
    assert_eq!(permission_to_digit(permission(false, true, false)), 2);
    assert_eq!(permission_to_digit(permission(false, false, true)), 1);
    assert_eq!(permission_to_digit(RW), 6);
    assert_eq!(permission_to_digit(RX), 5);
}

#[test]
fn a_digit_is_a_permission() {
    assert_eq!(digit_to_permission(7), RWX);
    assert_eq!(digit_to_permission(5), RX);
    assert_eq!(digit_to_permission(4), R);
    assert_eq!(digit_to_permission(0), NONE);
    assert_eq!(digit_to_permission(2), permission(false, true, false));
    assert_eq!(digit_to_permission(1), permission(false, false, true));
}

#[test]
fn a_digit_above_7_keeps_its_low_three_bits() {
    assert_eq!(digit_to_permission(8), NONE);
    assert_eq!(digit_to_permission(15), RWX);
}

#[test]
fn a_toggle_flips_one_permission_of_one_group_and_no_other() {
    let start = octal_to_state("755").unwrap();
    for group in Group::ALL {
        for bit in Bit::ALL {
            let flipped = start.toggled(group, bit);
            for other_group in Group::ALL {
                for other_bit in Bit::ALL {
                    let same = (group, bit) != (other_group, other_bit);
                    assert_eq!(
                        flipped.allows(other_group, other_bit)
                            == start.allows(other_group, other_bit),
                        same,
                        "{group:?} {bit:?} against {other_group:?} {other_bit:?}"
                    );
                }
            }
            assert_eq!(flipped.toggled(group, bit), start);
        }
    }
}

#[test]
fn unchecking_owner_execute_of_755_gives_655() {
    let flipped = octal_to_state("755")
        .unwrap()
        .toggled(Group::Owner, Bit::Execute);
    assert_eq!(state_to_octal(&flipped), "655");
    assert_eq!(state_to_symbolic(&flipped), "rw-r-xr-x");
}

#[test]
fn the_names_are_main_s_keys() {
    assert_eq!(Group::ALL.map(Group::name), ["owner", "group", "other"]);
    assert_eq!(Bit::ALL.map(Bit::name), ["read", "write", "execute"]);
}
