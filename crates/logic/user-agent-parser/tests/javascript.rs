//! The differential test for the parser: `parse_user_agent` against what
//! `main`'s `src/utils/user-agent.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's regular expressions and Rust's strings differ:
//! which letters match without regard to case, which characters are `\d`,
//! `\s` and `.`, and which of several matches is read.

use logic_user_agent_parser::{Named, parse_user_agent};
use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    agents: Vec<Answer>,
}

#[derive(Deserialize)]
struct Part {
    name: String,
    version: String,
}

#[derive(Deserialize)]
struct Answer {
    input: String,
    browser: Part,
    device: String,
    engine: Part,
    os: Part,
}

fn same(found: &Named, answer: &Part, what: &str, input: &str) {
    assert_eq!(found.name, answer.name, "{what} name of {input:?}");
    assert_eq!(found.version, answer.version, "{what} version of {input:?}");
}

#[test]
fn every_user_agent_parses_as_javascript_parses_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.agents.len() > 700, "the corpus lost its inputs");
    for answer in corpus.agents {
        let found = parse_user_agent(&answer.input);
        let input = &answer.input;
        same(&found.browser, &answer.browser, "browser", input);
        same(&found.engine, &answer.engine, "engine", input);
        same(&found.os, &answer.os, "OS", input);
        assert_eq!(found.device, answer.device, "device of {input:?}");
    }
}
