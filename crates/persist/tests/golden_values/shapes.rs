//! A model of each saving Tool's fields struct, as its port will declare it:
//! the field order and defaults are React's, and a part with a fixed set of
//! values is an enum. Each Tool's own struct arrives with its port.

use serde::{Deserialize, Serialize};

/// A struct whose `Default` is the one written here.
macro_rules! bag {
    ($name:ident { $($field:ident: $type:ty = $default:expr),+ $(,)? }) => {
        #[derive(Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub(crate) struct $name { $(pub(crate) $field: $type),+ }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $default),+ }
            }
        }
    };
}

/// A fixed set of values; the first is the default.
macro_rules! choice {
    ($name:ident { $first:ident = $first_text:literal $(, $variant:ident = $text:literal)* }) => {
        #[derive(Default, Serialize, Deserialize)]
        pub(crate) enum $name {
            #[default]
            #[serde(rename = $first_text)]
            $first,
            $(#[serde(rename = $text)] $variant),*
        }
    };
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Indent {
    Spaces(u8),
    Tab(Tab),
}

choice!(Tab { Tab = "tab" });
choice!(Format { Beautify = "beautify", Minify = "minify" });
choice!(Minify { Minify = "minify", Beautify = "beautify" });
choice!(Dialect { Sql = "sql", Bigquery = "bigquery", Mysql = "mysql", Postgresql = "postgresql", Sqlite = "sqlite" });
choice!(SortMode { Az = "az", Za = "za", LengthAsc = "length-asc", LengthDesc = "length-desc", Numeric = "numeric" });
choice!(Harmony {
    Analogous = "analogous", Complementary = "complementary", Monochromatic = "monochromatic",
    SplitComplementary = "split-complementary", Triadic = "triadic"
});
choice!(Unit { Paragraphs = "paragraphs", Sentences = "sentences", Words = "words" });
choice!(Align { Left = "left", Center = "center", Right = "right" });
choice!(Bytes { Base64 = "base64", Hex = "hex", Binary = "binary" });
choice!(CronMode { Every = "every", Interval = "interval", Range = "range", Specific = "specific" });

choice!(Base64Mode { Encode = "encode", Decode = "decode" });
choice!(StringifyMode { Stringify = "stringify", Parse = "parse" });
choice!(EscapeMode { Escape = "escape", Unescape = "unescape" });
choice!(CsvMode { JsonToCsv = "json-to-csv", CsvToJson = "csv-to-json" });
choice!(TomlMode { TomlToJson = "toml-to-json", JsonToToml = "json-to-toml" });
choice!(XmlMode { XmlToJson = "xml-to-json", JsonToXml = "json-to-xml" });
choice!(YamlMode { JsonToYaml = "json-to-yaml", YamlToJson = "yaml-to-json" });
choice!(MarkdownMode { HtmlToMarkdown = "html-to-markdown", MarkdownToHtml = "markdown-to-html" });
choice!(EnvMode { EnvToJson = "env-to-json", EnvToYaml = "env-to-yaml", JsonToEnv = "json-to-env", YamlToEnv = "yaml-to-env" });
choice!(AesMode { Encrypt = "encrypt", Decrypt = "decrypt" });

bag!(Source {
    source: String = String::new()
});
bag!(Diff {
    original: String = String::new(),
    modified: String = String::new()
});
bag!(CssLike {
    source: String = String::new(),
    mode: Format = Format::Beautify,
    indent: Indent = Indent::Spaces(2)
});
bag!(Javascript {
    source: String = String::new(),
    mode: Minify = Minify::Minify,
    indent: Indent = Indent::Spaces(2)
});
bag!(Sql {
    source: String = String::new(),
    dialect: Dialect = Dialect::Sql,
    indent: u8 = 2
});
bag!(Yaml {
    source: String = String::new(),
    indent: u8 = 2,
    sort_keys: bool = false
});
bag!(JsonToTypescript {
    optional_props: bool = false,
    root_name: String = "Root".into(),
    source: String = String::new(),
    use_interface: bool = true,
});
bag!(JsonSchema {
    schema: String = String::new(),
    source: String = String::new()
});
bag!(TextSort {
    remove_duplicates: bool = false,
    remove_empty: bool = false,
    sort_mode: SortMode = SortMode::Az,
    source: String = String::new(),
    trim_lines: bool = false,
});
bag!(Timezone {
    source: String = String::new(), source_tz: String = "Asia/Bangkok".into(),
    target_tz_ids: Vec<String> = ["UTC", "America/New_York", "Europe/London"].map(String::from).into(),
});
bag!(JsonPath {
    expression: String = "$.store.book[*].author".into(),
    source: String = String::new()
});
bag!(ColorPalette {
    harmony: Harmony = Harmony::Analogous,
    hex: String = "#3b82f6".into()
});
bag!(LoremIpsum {
    count: f64 = 3.0,
    start_with_lorem: bool = true,
    unit: Unit = Unit::Paragraphs
});
bag!(MarkdownTable {
    alignments: Vec<Align> = vec![Align::Left, Align::Left, Align::Left], cols: u32 = 3,
    data: Vec<Vec<String>> = vec![
        ["Header 1", "Header 2", "Header 3"].map(String::from).into(),
        vec![String::new(); 3],
        vec![String::new(); 3],
    ],
    rows: u32 = 3,
});
bag!(Password {
    digits: bool = true,
    length: f64 = 16.0,
    lowercase: bool = true,
    symbols: bool = true,
    uppercase: bool = true,
    count: f64 = 1.0,
});
bag!(PlaceholderImage {
    bg_color: String = "#cccccc".into(),
    bg_hex_input: String = "#cccccc".into(),
    height: String = "600".into(),
    text: String = String::new(),
    text_color: String = "#666666".into(),
    text_hex_input: String = "#666666".into(),
    width: String = "800".into(),
});
bag!(Rsa {
    key_size: u32 = 2048
});
bag!(Uuid { count: f64 = 1.0 });
bag!(ProtobufCodec {
    decode_format: Bytes = Bytes::Base64,
    decode_source: String = String::new(),
    encode_format: Bytes = Bytes::Base64,
    encode_source: String = String::new(),
    schema: String = String::new(),
});

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CronField {
    pub(crate) mode: CronMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) interval: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) values: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) range_start: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) range_end: Option<f64>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Crontab {
    pub(crate) day_of_month: CronField,
    pub(crate) day_of_week: CronField,
    pub(crate) hour: CronField,
    pub(crate) minute: CronField,
    pub(crate) month: CronField,
}

bag!(Settings {
    show_background_animation: bool = false
});
bag!(SettingsState {
    value: Settings = Settings::default()
});
