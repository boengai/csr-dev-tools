//! The Auto-fix for a source Mermaid refused: the first rule that recognises
//! it, in `main`'s order.

use crate::arrows::{has_bare_arrow, to_messages};
use crate::boxes::{box_holds_arrow, is_box_error, to_rects};
use crate::text::{after_word, declares_sequence, is_space, is_word, line_starts, trim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    BoxWithMessages,
    MissingDiagramType,
    DiagramTypeTypo,
    GraphToFlowchart,
    WrongArrowInSequence,
    SemicolonLineSeparator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub rule: Rule,
    /// The source as the fix rewrites it.
    pub source: String,
}

/// The diagram types a first line may start with, in either letter case.
const KNOWN_TYPES: [&str; 23] = [
    "flowchart",
    "graph",
    "sequenceDiagram",
    "classDiagram",
    "stateDiagram",
    "stateDiagram-v2",
    "erDiagram",
    "gantt",
    "pie",
    "gitGraph",
    "journey",
    "mindmap",
    "timeline",
    "sankey-beta",
    "xychart-beta",
    "block-beta",
    "quadrantChart",
    "requirementDiagram",
    "C4Context",
    "C4Container",
    "C4Component",
    "C4Dynamic",
    "C4Deployment",
];

/// A misspelled first line, in lower case, and the declaration it means.
const CORRECTIONS: [(&str, &str); 21] = [
    ("classdiagram", "classDiagram"),
    ("class diagram", "classDiagram"),
    ("erdiagram", "erDiagram"),
    ("er diagram", "erDiagram"),
    ("git graph", "gitGraph"),
    ("gitgraph", "gitGraph"),
    ("mind map", "mindmap"),
    ("pie chart", "pie"),
    ("piechart", "pie"),
    ("quadrant chart", "quadrantChart"),
    ("quadrantchart", "quadrantChart"),
    ("requirement diagram", "requirementDiagram"),
    ("requirementdiagram", "requirementDiagram"),
    ("sankey", "sankey-beta"),
    ("sequence", "sequenceDiagram"),
    ("sequence diagram", "sequenceDiagram"),
    ("sequencediagram", "sequenceDiagram"),
    ("state diagram", "stateDiagram-v2"),
    ("statediagram", "stateDiagram-v2"),
    ("statediagram-v2", "stateDiagram-v2"),
    ("xychart", "xychart-beta"),
];

impl Rule {
    const IN_ORDER: [Self; 6] = [
        Self::BoxWithMessages,
        Self::MissingDiagramType,
        Self::DiagramTypeTypo,
        Self::GraphToFlowchart,
        Self::WrongArrowInSequence,
        Self::SemicolonLineSeparator,
    ];

    /// What the button that applies it says.
    pub fn description(self) -> &'static str {
        match self {
            Self::BoxWithMessages => {
                "Convert \"box...end\" blocks containing messages to \"rect...end\" (box is only for participant grouping)"
            }
            Self::MissingDiagramType => "Add missing diagram type declaration",
            Self::DiagramTypeTypo => "Fix diagram type spelling",
            Self::GraphToFlowchart => {
                "Replace deprecated \"graph\" with modern \"flowchart\" syntax"
            }
            Self::WrongArrowInSequence => {
                "Fix arrow syntax: sequence diagrams use \"->>\" not \"-->\""
            }
            Self::SemicolonLineSeparator => "Replace semicolons with newlines",
        }
    }

    fn recognises(self, code: &str, error: &str) -> bool {
        match self {
            Self::BoxWithMessages => {
                declares_sequence(code) && (is_box_error(error) || box_holds_arrow(code))
            }
            Self::MissingDiagramType => lacks_type(code, error),
            Self::DiagramTypeTypo => {
                correction(first_line(code)).is_some_and(|meant| meant != first_line(code))
            }
            Self::GraphToFlowchart => after_word(first_line(code), "graph").is_some(),
            Self::WrongArrowInSequence => declares_sequence(code) && has_bare_arrow(code),
            Self::SemicolonLineSeparator => {
                trim(code).split('\n').count() <= 3 && has_semicolon_statement(code)
            }
        }
    }

    fn apply(self, code: &str) -> String {
        match self {
            Self::BoxWithMessages => to_rects(code),
            Self::MissingDiagramType => with_type(code),
            Self::DiagramTypeTypo => respelled(code),
            Self::GraphToFlowchart => without_graph(code),
            Self::WrongArrowInSequence => to_messages(code),
            Self::SemicolonLineSeparator => split_at_semicolons(code),
        }
    }
}

/// The fix to offer for `code`, which the engine refused with `error`.
pub fn suggest_fix(code: &str, error: &str) -> Option<Fix> {
    if trim(code).is_empty() || error.is_empty() {
        return None;
    }
    Rule::IN_ORDER
        .into_iter()
        .find(|rule| rule.recognises(code, error))
        .map(|rule| Fix {
            rule,
            source: rule.apply(code),
        })
}

/// The first line that is not blank, trimmed.
fn first_line(code: &str) -> &str {
    trim(trim(code).split('\n').next().unwrap_or_default())
}

fn correction(line: &str) -> Option<&'static str> {
    let lower = line.to_lowercase();
    CORRECTIONS
        .iter()
        .find(|(typed, _)| *typed == lower)
        .map(|(_, meant)| *meant)
}

fn lacks_type(code: &str, error: &str) -> bool {
    let line = first_line(code);
    if KNOWN_TYPES
        .iter()
        .any(|name| after_word(line, name).is_some())
        || correction(line).is_some()
    {
        return false;
    }
    let error = error.to_ascii_lowercase();
    [
        "no diagram type detected",
        "unknown diagram type",
        "parse error on line 1",
    ]
    .iter()
    .any(|said| error.contains(said))
}

fn with_type(code: &str) -> String {
    let code = trim(code);
    let declaration = if code.contains("->>") {
        "sequenceDiagram"
    } else if code.contains("<|--") {
        "classDiagram"
    } else {
        "flowchart TD"
    };
    format!("{declaration}\n{code}")
}

fn respelled(code: &str) -> String {
    let mut done = false;
    code.split('\n')
        .map(|line| {
            let typed = trim(line);
            if done || typed.is_empty() {
                return line.to_owned();
            }
            done = true;
            correction(typed)
                .map_or_else(|| line.to_owned(), |meant| line.replacen(typed, meant, 1))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `code` with the first line-opening `graph` written `flowchart`.
fn without_graph(code: &str) -> String {
    let found = line_starts(code).find_map(|at| {
        let rest = code.get(at..)?.trim_start_matches(is_space);
        let after = after_word(rest, "graph")?;
        Some((code.len() - rest.len(), after))
    });
    match found {
        Some((at, after)) => {
            let before = code.get(..at).unwrap_or_default();
            format!("{before}flowchart{after}")
        }
        None => code.to_owned(),
    }
}

/// `/;\s*\w/`.
fn has_semicolon_statement(code: &str) -> bool {
    code.split(';')
        .skip(1)
        .any(|part| after_space(part).starts_with(is_word))
}

fn after_space(text: &str) -> &str {
    text.trim_start_matches(is_space)
}

/// Each `;`, with the space after it, becomes a new indented line.
fn split_at_semicolons(code: &str) -> String {
    let mut parts = code.split(';');
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |mut fixed, part| {
        fixed.push_str("\n    ");
        fixed.push_str(after_space(part));
        fixed
    })
}
