//! `JSONPath` Evaluator, `main`'s
//! `src/components/feature/code/JsonpathEvaluator.tsx`: a JSON document and an
//! expression, and a row for each match with its path and its value. Copy all
//! takes every match as one JSON array. The jsonpath-plus bridge parses and
//! evaluates (ADR-0033 §1). It saves the document and the expression, and moves
//! a value saved as `{expression, jsonInput}` under the older key, as `main`
//! does.

mod evaluate;

use std::future::Future;

use logic_jsonpath::{CHEATSHEET, DEFAULT_EXPRESSION, SAMPLE};
use registry::{StorageKey, ToolKey};
use serde::{Deserialize, Serialize};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{
    Answer, Queried, Query, SourceButton, Stored, TransformerQueryShellProps,
};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JsonpathEvaluator,
    extern "jsonpath_evaluator" fn JsonpathEvaluatorEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonpathEvaluatorEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_query_saved::<Evaluator, Fields>(
        TransformerQueryShellProps {
            title: ToolKey::JsonpathEvaluator.tool().name.to_owned(),
            description: Some(ToolKey::JsonpathEvaluator.tool().description.to_owned()),
            trigger_label: "Evaluate",
            source_label: "JSON Input".to_owned(),
            source_placeholder: "Paste JSON here...".to_owned(),
            result_label: "Matches",
            result_placeholder: "Paste JSON and enter a JSONPath expression to see what it matches"
                .to_owned(),
        },
        StorageKey::JSONPATH_EVALUATOR,
    )
}

struct Evaluator;

impl Queried for Evaluator {
    const QUERY: Query = Query {
        label: "JSONPath Expression",
        name: "jsonpath-expression",
        placeholder: DEFAULT_EXPRESSION,
        initial: DEFAULT_EXPRESSION,
        sample: SourceButton {
            label: "Load sample",
            source: || Some(SAMPLE.to_owned()),
        },
        cheatsheet_label: "JSONPath Cheatsheet",
        cheatsheet: CHEATSHEET,
    };

    const OLDER_KEY: StorageKey = StorageKey::JSONPATH_EVALUATOR_OLDER;

    fn answer(source: String, expression: String) -> impl Future<Output = Result<Answer, String>> {
        evaluate::on_the_page(source, expression)
    }

    fn closed() {
        evaluate::forget();
    }
}

/// What the Tool saves: `main`'s `JsonPathEvalInput`.
#[derive(Deserialize, Serialize)]
struct Fields {
    expression: String,
    source: String,
}

impl Default for Fields {
    fn default() -> Self {
        Self {
            expression: DEFAULT_EXPRESSION.to_owned(),
            source: String::new(),
        }
    }
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        (self.source, Some(self.expression))
    }

    fn of(source: &str, expression: &str) -> Self {
        Self {
            expression: expression.to_owned(),
            source: source.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
