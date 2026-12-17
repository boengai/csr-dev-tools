//! The differential test: each function against what `main`'s
//! `src/utils/ip-subnet.ts` answered in Node, and `IpSubnetCalculator.tsx`'s
//! mode change and preset handlers, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. It covers where hand-written
//! JavaScript and Rust differ: leading zeros, which characters are a digit,
//! lengths and huge numbers, whitespace and line breaks, and the edge prefixes.

use logic_ip_subnet::{
    Computation, Mode, bits_note, calculate_subnet, group_digits, ip_to_binary, ip_to_number,
    mask_to_prefix, number_to_ip, parse_cidr, prefix_to_mask, split_binary, validate_ipv4,
    validate_prefix_length, validate_subnet_mask,
};
use serde_json::Value;

#[path = "javascript/shapes.rs"]
mod shapes;

use shapes::Corpus;

/// The corpus, read in the test that holds it to account.
macro_rules! corpus {
    () => {
        serde_json::from_str::<Corpus>(include_str!("javascript/corpus.json")).unwrap()
    };
}
#[test]
fn every_address_is_read_as_javascript_reads_it() {
    let corpus = corpus!();
    assert!(corpus.addresses.len() > 1500, "the corpus lost its inputs");
    for answer in corpus.addresses {
        let input = &answer.input;
        assert_eq!(validate_ipv4(input), answer.valid, "validity of {input:?}");
        if answer.valid {
            assert_eq!(
                Some(ip_to_number(input)),
                answer.number,
                "number of {input:?}"
            );
            assert_eq!(
                Some(ip_to_binary(input)),
                answer.binary,
                "binary of {input:?}"
            );
        }
    }
}

#[test]
fn every_mask_is_read_as_javascript_reads_it() {
    let corpus = corpus!();
    assert!(corpus.masks.len() > 1000, "the corpus lost its inputs");
    for answer in corpus.masks {
        let input = &answer.input;
        assert_eq!(
            validate_subnet_mask(input),
            answer.valid,
            "validity of {input:?}"
        );
        if answer.valid {
            assert_eq!(
                Some(mask_to_prefix(input)),
                answer.prefix,
                "prefix of {input:?}"
            );
        }
    }
}

#[test]
fn every_prefix_length_is_judged_as_javascript_judges_it() {
    let corpus = corpus!();
    assert!(corpus.prefixes.len() > 20, "the corpus lost its inputs");
    for answer in corpus.prefixes {
        let prefix = match &answer.prefix {
            Value::String(text) => match text.as_str() {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                _ => f64::NEG_INFINITY,
            },
            number => number.as_f64().expect("a number"),
        };
        assert_eq!(validate_prefix_length(prefix), answer.valid, "{prefix}");
    }
}

#[test]
fn every_prefix_has_its_mask_and_every_number_its_address() {
    let corpus = corpus!();
    assert_eq!(corpus.mask_of.len(), 33);
    for answer in corpus.mask_of {
        assert_eq!(
            prefix_to_mask(answer.prefix),
            answer.mask,
            "{}",
            answer.prefix
        );
    }
    assert!(corpus.numbers.len() > 300, "the corpus lost its numbers");
    for answer in corpus.numbers {
        assert_eq!(number_to_ip(answer.number), answer.ip, "{}", answer.number);
    }
}

#[test]
fn every_cidr_is_parsed_as_javascript_parses_it() {
    let corpus = corpus!();
    assert!(corpus.cidrs.len() > 1000, "the corpus lost its inputs");
    for answer in corpus.cidrs {
        let input = &answer.input;
        let parsed = parse_cidr(input).map(|parsed| (parsed.ip.to_owned(), parsed.prefix_length));
        let expected = answer
            .parsed
            .map(|parsed| (parsed.ip, parsed.prefix_length));
        assert_eq!(parsed, expected, "{input:?}");
    }
}

#[test]
fn every_subnet_is_calculated_as_javascript_calculates_it() {
    let corpus = corpus!();
    assert!(
        corpus.calculations.len() > 700,
        "the corpus lost its inputs"
    );
    for answer in corpus.calculations {
        let result = calculate_subnet(&answer.ip, answer.prefix);
        assert!(
            answer.subnet.matches(&result),
            "{}/{}: {result:?}",
            answer.ip,
            answer.prefix
        );
    }
}

#[test]
fn every_box_is_computed_as_javascript_computes_it() {
    let corpus = corpus!();
    assert!(corpus.boxes.len() > 2500, "the corpus lost its inputs");
    let mut results = 0;
    let mut errors = 0;
    for answer in corpus.boxes {
        let input = answer.inputs.input();
        let computation = input.compute();
        let message = computation.error().map_or("", |error| error.message());
        assert_eq!(message, answer.output.error, "error of {input:?}");
        match (&computation, &answer.output.result) {
            (Computation::Subnet(result), Some(expected)) => {
                results += 1;
                assert!(expected.matches(result), "{input:?}: {result:?}");
            }
            (Computation::Subnet(_), None) | (_, Some(_)) => panic!("result of {input:?}"),
            _ => errors += usize::from(!message.is_empty()),
        }
    }
    assert!(
        results > 300 && errors > 300,
        "{results} results, {errors} errors"
    );
}

#[test]
fn every_mode_change_rewrites_the_boxes_as_javascript_does() {
    let corpus = corpus!();
    assert!(corpus.transitions.len() > 600, "the corpus lost its inputs");
    for answer in corpus.transitions {
        let input = answer.inputs.input();
        assert!(
            answer.to_cidr.is(&input.switched_to(Mode::Cidr)),
            "{input:?} to cidr"
        );
        assert!(
            answer.to_ip_mask.is(&input.switched_to(Mode::IpMask)),
            "{input:?} to ip-mask"
        );
    }
}

#[test]
fn every_preset_rewrites_the_boxes_as_javascript_does() {
    let corpus = corpus!();
    assert!(corpus.presets.len() > 1000, "the corpus lost its inputs");
    for answer in corpus.presets {
        let input = answer.inputs.input();
        assert!(
            answer.after.is(&input.with_prefix(answer.prefix)),
            "{input:?} with /{}",
            answer.prefix
        );
    }
}

#[test]
fn every_binary_row_is_cut_as_javascript_cuts_it() {
    let corpus = corpus!();
    assert!(corpus.binaries.len() > 2000, "the corpus lost its inputs");
    for answer in corpus.binaries {
        let parts = split_binary(&ip_to_binary(&answer.ip), answer.prefix);
        assert_eq!(parts, answer.parts, "{}/{}", answer.ip, answer.prefix);
        let note = bits_note(answer.prefix);
        assert!(note.contains(&format!("{} host bits", 32 - answer.prefix)));
    }
}

#[test]
fn every_count_is_grouped_as_javascript_groups_it() {
    let corpus = corpus!();
    assert!(corpus.counts.len() > 100, "the corpus lost its inputs");
    for answer in corpus.counts {
        assert_eq!(group_digits(answer.count), answer.text, "{}", answer.count);
    }
}
