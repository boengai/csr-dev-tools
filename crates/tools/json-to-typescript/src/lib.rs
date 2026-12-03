//! JSON to TypeScript, `main`'s `src/components/feature/code/JsonToTypeScript.tsx`:
//! the types a JSON text has, as interfaces or type aliases, under a root
//! name, with every property optional if asked. It saves its source and its
//! controls, as `main` does.

use logic_json_tools::{JsonToTsOptions, get_json_parse_error, json_to_typescript};
use registry::{StorageKey, ToolKey};
use serde::{Deserialize, Serialize};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{
    NameField, NameToggles, Picked, Press, Stored, Toggle, TransformerNameTogglesShellProps,
};
use ui::text::trim_js;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JsonToTypescript,
    extern "json_to_typescript" fn JsonToTypescriptEntry() -> ToolView<Transformer>
);

/// The flags the row holds, in the order it encodes them.
const INTERFACE: usize = 0;
const OPTIONAL: usize = 1;

/// What the controls row joins the name to the flags with.
const SEPARATOR: char = '\u{1f}';

/// What `main` names the root when the field is blank.
const ROOT: &str = "Root";

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonToTypescriptEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_name_toggles_saved::<Fields>(
        TransformerNameTogglesShellProps {
            title: ToolKey::JsonToTypescript.tool().name.to_owned(),
            description: Some(ToolKey::JsonToTypescript.tool().description.to_owned()),
            trigger_label: "Convert JSON to TypeScript",
            source_label: "JSON Input".to_owned(),
            source_placeholder: "{\n  \"name\": \"John\",\n  \"age\": 30\n}".to_owned(),
            result_label: "TypeScript Output",
            result_placeholder: "Paste JSON to generate TypeScript types".to_owned(),
            controls: NameToggles {
                name: NameField {
                    label: "Root Name",
                    name: "root-name",
                    placeholder: ROOT,
                    initial: ROOT,
                },
                toggles: &[
                    Toggle {
                        label: "interface",
                        aria_label: "Emit interface declarations",
                        press: Press::Set(INTERFACE, true),
                    },
                    Toggle {
                        label: "type",
                        aria_label: "Emit type aliases",
                        press: Press::Set(INTERFACE, false),
                    },
                    Toggle {
                        label: "optional?",
                        aria_label: "Make properties optional",
                        press: Press::Flip(OPTIONAL),
                    },
                ],
                initial: &[true, false],
            },
            compute: |source, chosen| convert(source, Picked::of(chosen)),
        },
        StorageKey::JSON_TO_TYPESCRIPT,
    )
}

/// The types of the source, or why there are none. As `main` does it: the
/// reason a text does not parse is read first, from the trimmed text, and then
/// the text as it is is converted. A text that parses trimmed but not as it is
/// (one with a non-breaking space around it) gets the second message, and so
/// the reasons stay `main`'s own.
fn convert(source: &str, picked: Picked) -> Result<String, String> {
    if let Some(reason) = get_json_parse_error(source) {
        return Err(format!("Invalid JSON: {reason}"));
    }
    let root = trim_js(picked.option());
    let options = JsonToTsOptions {
        optional_properties: picked.is_on(OPTIONAL),
        root_name: if root.is_empty() { ROOT } else { root }.to_owned(),
        use_interface: picked.is_on(INTERFACE),
    };
    json_to_typescript(source, &options)
        .map_err(|_| "Unable to generate TypeScript from this JSON".to_owned())
}

/// What the Tool saves: `main`'s `JsonTsInput`, in the order it saves it.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Fields {
    optional_props: bool,
    root_name: String,
    source: String,
    use_interface: bool,
}

/// `main`'s `INITIAL`: the interface form, named `Root`, nothing optional.
impl Default for Fields {
    fn default() -> Self {
        Self {
            optional_props: false,
            root_name: ROOT.to_owned(),
            source: String::new(),
            use_interface: true,
        }
    }
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        let on = [self.use_interface, self.optional_props];
        // The row joins the name to the flags with U+001F, so a saved name that
        // holds one would hand its tail to the flags. A typed name has none.
        let name: String = self
            .root_name
            .chars()
            .filter(|&ch| ch != SEPARATOR)
            .collect();
        (self.source, Some(Picked::encode(&name, &on)))
    }

    fn of(source: &str, chosen: &str) -> Self {
        let picked = Picked::of(chosen);
        Self {
            optional_props: picked.is_on(OPTIONAL),
            root_name: picked.option().to_owned(),
            source: source.to_owned(),
            use_interface: picked.is_on(INTERFACE),
        }
    }
}

#[cfg(test)]
mod tests;
