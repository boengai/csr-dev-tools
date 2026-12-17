//! The storage-key table (ADR-0035 §6): every `localStorage` key and key
//! pattern the Dioxus build may write, hand-written because `tool-routes.ts`
//! has none. Keys stay literal. A Tool's `port` PR adds its rows; the keys no
//! single Tool owns come with the code that writes them.

/// A key or key pattern from this table. Only this module can build one, so a
/// shell cannot be handed a key that is missing from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageKey(&'static str);

impl StorageKey {
    /// Base64 Codec's open mode (`"encode"` or `"decode"`).
    pub const BASE64_MODE: Self = Self("csr-dev-tools-base64-mode");
    /// Base64 Codec's source in Encode mode (a string).
    pub const BASE64_ENCODE_SOURCE: Self = Self("csr-dev-tools-base64-encode-source");
    /// Base64 Codec's source in Decode mode (a string).
    pub const BASE64_DECODE_SOURCE: Self = Self("csr-dev-tools-base64-decode-source");
    /// GraphQL Schema Viewer's SDL (a string).
    pub const GRAPHQL_SCHEMA_VIEWER: Self = Self("csr-dev-tools-graphql-schema-viewer-input");
    /// HTML Entity Converter's open mode (`"encode"` or `"decode"`).
    pub const HTML_ENTITY_MODE: Self = Self("csr-dev-tools-html-entity-mode");
    /// HTML Entity Converter's source in Encode mode (a string).
    pub const HTML_ENTITY_ENCODE_SOURCE: Self = Self("csr-dev-tools-html-entity-encode-source");
    /// HTML Entity Converter's source in Decode mode (a string).
    pub const HTML_ENTITY_DECODE_SOURCE: Self = Self("csr-dev-tools-html-entity-decode-source");
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

/// The keys no single Tool owns.
impl StorageKey {
    /// The dashboard layout (`{"state": {"value": {"0": …}}, "version": 2}`).
    pub const FEATURE_LAYOUT: Self = Self("feature_layout");
    /// The app's settings
    /// (`{"state": {"value": {"showBackgroundAnimation": …}}, "version": 0}`).
    pub const SETTINGS: Self = Self("settings");
}

/// A Tool's key is a row here: an associated constant, so that a port adds its
/// row to this file and to nothing else.
impl StorageKey {
    /// AES Encrypt/Decrypt's open mode (`"encrypt"` or `"decrypt"`). Its text
    /// and its password are secrets and have no key.
    pub const AES_MODE: Self = Self("csr-dev-tools-aes-encrypt-decrypt-mode");
    /// Cron Parser's source (`{"source": …}`).
    pub const CRON_EXPRESSION_PARSER: Self = Self("csr-dev-tools-cron-expression-parser");
    /// CSS Formatter's source, mode and indent
    /// (`{"source": …, "mode": …, "indent": …}`).
    pub const CSS_FORMATTER: Self = Self("csr-dev-tools-css-formatter");
    /// DB Diagram's saved diagrams and their list, in one value.
    pub const DB_DIAGRAMS: Self = Self("csr-dev-tools-db-diagrams");
    /// A copy of a DB Diagram store that could not be read, made once before
    /// the first save replaces it.
    pub const DB_DIAGRAMS_BACKUP: Self = Self("csr-dev-tools-db-diagrams-corrupt-backup");
    /// Escaped JSON Stringifier's open mode (`"stringify"` or `"parse"`).
    pub const ESCAPED_JSON_MODE: Self = Self("csr-dev-tools-escaped-json-mode");
    /// Escaped JSON Stringifier's source in Stringify mode (a string).
    pub const ESCAPED_JSON_STRINGIFY_SOURCE: Self =
        Self("csr-dev-tools-escaped-json-stringify-source");
    /// Escaped JSON Stringifier's source in Parse mode (a string).
    pub const ESCAPED_JSON_PARSE_SOURCE: Self = Self("csr-dev-tools-escaped-json-parse-source");
    /// HTML to PDF's source (a string).
    pub const HTML_TO_PDF: Self = Self("csr-dev-tools-html-to-pdf");
    /// HTML Formatter's source, mode and indent
    /// (`{"source": …, "mode": …, "indent": …}`).
    pub const HTML_FORMATTER: Self = Self("csr-dev-tools-html-formatter");
    /// JavaScript Minifier's source, mode and indent
    /// (`{"source": …, "mode": …, "indent": …}`).
    pub const JAVASCRIPT_MINIFIER: Self = Self("csr-dev-tools-javascript-minifier");
    /// JSON Diff's two texts (`{"original": …, "modified": …}`).
    pub const JSON_DIFF: Self = Self("csr-dev-tools-json-diff");
    /// JSON Formatter's source (`{"source": …}`).
    pub const JSON_FORMATTER: Self = Self("csr-dev-tools-json-formatter");
    /// JSON Schema Validator's data and schema
    /// (`{"schema": …, "source": …}`).
    pub const JSON_SCHEMA_VALIDATOR: Self = Self("csr-dev-tools-json-schema-validator");
    /// `JSONPath` Evaluator's document and expression
    /// (`{"expression": …, "source": …}`).
    pub const JSONPATH_EVALUATOR: Self = Self("csr-dev-tools-jsonpath-evaluator-v2");
    /// What `JSONPath` Evaluator once saved (`{"expression": …, "jsonInput": …}`),
    /// moved to [`JSONPATH_EVALUATOR`](Self::JSONPATH_EVALUATOR) when the Tool
    /// opens, and written only to put it back when that move fails.
    pub const JSONPATH_EVALUATOR_OLDER: Self = Self("csr-dev-tools-jsonpath-evaluator");
    /// JSON to TypeScript's source and controls (`{"optionalProps": …,
    /// "rootName": …, "source": …, "useInterface": …}`).
    pub const JSON_TO_TYPESCRIPT: Self = Self("csr-dev-tools-json-to-typescript");
    /// JSON ↔ CSV's open mode (`"json-to-csv"` or `"csv-to-json"`).
    pub const JSON_TO_CSV_MODE: Self = Self("csr-dev-tools-json-to-csv-mode");
    /// JSON ↔ CSV's source in JSON → CSV mode (a string).
    pub const JSON_TO_CSV_SOURCE: Self = Self("csr-dev-tools-json-to-csv-source");
    /// JSON ↔ CSV's source in CSV → JSON mode (a string).
    pub const CSV_TO_JSON_SOURCE: Self = Self("csr-dev-tools-csv-to-json-source");
    /// JSON ↔ YAML's open mode (`"json-to-yaml"` or `"yaml-to-json"`).
    pub const JSON_TO_YAML_MODE: Self = Self("csr-dev-tools-json-to-yaml-mode");
    /// JSON ↔ YAML's source in JSON → YAML mode (a string).
    pub const JSON_TO_YAML_SOURCE: Self = Self("csr-dev-tools-json-to-yaml-source");
    /// JSON ↔ YAML's source in YAML → JSON mode (a string).
    pub const YAML_TO_JSON_SOURCE: Self = Self("csr-dev-tools-yaml-to-json-source");
    /// Color Palette Generator's colour and harmony (`{"harmony": …, "hex": …}`).
    pub const COLOR_PALETTE_GENERATOR: Self = Self("csr-dev-tools-color-palette-generator");
    /// ENV File Converter's open mode (`"env-to-json"`, `"env-to-yaml"`,
    /// `"json-to-env"` or `"yaml-to-env"`).
    pub const ENV_FILE_CONVERTER_MODE: Self = Self("csr-dev-tools-env-file-converter-mode");
    /// ENV File Converter's source in .env → JSON mode (a string).
    pub const ENV_TO_JSON_SOURCE: Self = Self("csr-dev-tools-env-to-json-source");
    /// ENV File Converter's source in .env → YAML mode (a string).
    pub const ENV_TO_YAML_SOURCE: Self = Self("csr-dev-tools-env-to-yaml-source");
    /// ENV File Converter's source in JSON → .env mode (a string).
    pub const JSON_TO_ENV_SOURCE: Self = Self("csr-dev-tools-json-to-env-source");
    /// ENV File Converter's source in YAML → .env mode (a string).
    pub const YAML_TO_ENV_SOURCE: Self = Self("csr-dev-tools-yaml-to-env-source");
    /// Crontab Generator's choices for each field (`{"dayOfMonth": {"mode": …}, …}`).
    pub const CRONTAB_GENERATOR: Self = Self("csr-dev-tools-crontab-generator");
    /// Lorem Ipsum Generator's options (`{"count": …, "startWithLorem": …,
    /// "unit": …}`).
    pub const LOREM_IPSUM_GENERATOR: Self = Self("csr-dev-tools-lorem-ipsum-generator");
    /// Markdown to PDF's source (a string).
    pub const MARKDOWN_TO_PDF: Self = Self("csr-dev-tools-markdown-to-pdf");
    /// Mermaid Renderer's source (`{"source": …}`). DB Diagram's handoff to the
    /// Tool is saved here too.
    pub const MERMAID_RENDERER: Self = Self("csr-dev-tools-mermaid-renderer");
    /// What Mermaid Renderer once saved (the source, a string), moved to
    /// [`MERMAID_RENDERER`](Self::MERMAID_RENDERER) when the Tool opens, and
    /// then removed.
    pub const MERMAID_RENDERER_OLDER: Self = Self("csr-dev-tools-mermaid-renderer-code");
    /// Markdown Table Generator's grid (`{"alignments": …, "cols": …, "data": …,
    /// "rows": …}`).
    pub const MARKDOWN_TABLE_GENERATOR: Self = Self("csr-dev-tools-markdown-table-generator");
    /// JSON ↔ TOML's open mode (`"toml-to-json"` or `"json-to-toml"`).
    pub const JSON_TO_TOML_MODE: Self = Self("csr-dev-tools-json-to-toml-mode");
    /// JSON ↔ TOML's source in TOML → JSON mode (a string).
    pub const TOML_TO_JSON_SOURCE: Self = Self("csr-dev-tools-toml-to-json-source");
    /// JSON ↔ TOML's source in JSON → TOML mode (a string).
    pub const JSON_TO_TOML_SOURCE: Self = Self("csr-dev-tools-json-to-toml-source");
    /// JSON ↔ XML's open mode (`"xml-to-json"` or `"json-to-xml"`).
    pub const JSON_TO_XML_MODE: Self = Self("csr-dev-tools-json-to-xml-mode");
    /// JSON ↔ XML's source in XML → JSON mode (a string).
    pub const XML_TO_JSON_SOURCE: Self = Self("csr-dev-tools-xml-to-json-source");
    /// JSON ↔ XML's source in JSON → XML mode (a string).
    pub const JSON_TO_XML_SOURCE: Self = Self("csr-dev-tools-json-to-xml-source");
    /// HTML ↔ Markdown's open mode (`"html-to-markdown"` or `"markdown-to-html"`).
    pub const HTML_TO_MARKDOWN_MODE: Self = Self("csr-dev-tools-html-to-markdown-mode");
    /// HTML ↔ Markdown's source in HTML → Markdown mode (a string).
    pub const HTML_TO_MARKDOWN_SOURCE: Self = Self("csr-dev-tools-html-to-markdown-source");
    /// HTML ↔ Markdown's source in Markdown → HTML mode (a string).
    pub const MARKDOWN_TO_HTML_SOURCE: Self = Self("csr-dev-tools-markdown-to-html-source");
    /// Password Generator's options (`{"digits": …, "length": …, "lowercase": …,
    /// "symbols": …, "uppercase": …, "count": …}`).
    pub const PASSWORD_GENERATOR: Self = Self("csr-dev-tools-password-generator");
    /// Placeholder Image Generator's boxes (`{"bgColor": …, "bgHexInput": …,
    /// "height": …, "text": …, "textColor": …, "textHexInput": …, "width": …}`).
    pub const PLACEHOLDER_IMAGE_GENERATOR: Self = Self("csr-dev-tools-placeholder-image-generator");
    /// Protobuf Codec's schema, and the source and format of each direction
    /// (`{"decodeFormat": …, "decodeSource": …, "encodeFormat": …,
    /// "encodeSource": …, "schema": …}`).
    pub const PROTOBUF_CODEC: Self = Self("csr-dev-tools-protobuf-codec-input");
    /// Protobuf to JSON's `.proto` source (a string).
    pub const PROTOBUF_TO_JSON: Self = Self("csr-dev-tools-protobuf-to-json-input");
    /// RSA Key Generator's key size (`{"keySize": …}`). The keys are never saved.
    pub const RSA_KEY_GENERATOR: Self = Self("csr-dev-tools-rsa-key-generator");
    /// SQL Formatter's source, dialect and indent
    /// (`{"source": …, "dialect": …, "indent": …}`).
    pub const SQL_FORMATTER: Self = Self("csr-dev-tools-sql-formatter");
    /// YAML Formatter's source, indent and Sort Keys box
    /// (`{"source": …, "indent": …, "sortKeys": …}`).
    pub const YAML_FORMATTER: Self = Self("csr-dev-tools-yaml-formatter");
    /// String Escape/Unescape's open mode (`"escape"` or `"unescape"`).
    pub const STRING_ESCAPE_MODE: Self = Self("csr-dev-tools-string-escape-unescape-mode");
    /// String Escape/Unescape's source in Escape mode (a string).
    pub const STRING_ESCAPE_ESCAPE_SOURCE: Self = Self("csr-dev-tools-string-escape-escape-source");
    /// String Escape/Unescape's source in Unescape mode (a string).
    pub const STRING_ESCAPE_UNESCAPE_SOURCE: Self =
        Self("csr-dev-tools-string-escape-unescape-source");
    /// Text Case Converter's source (`{"source": …}`).
    pub const TEXT_CASE_CONVERTER: Self = Self("csr-dev-tools-text-case-converter");
    /// Text Diff's two texts (`{"original": …, "modified": …}`).
    pub const TEXT_DIFF: Self = Self("csr-dev-tools-text-diff");
    /// Text Sort & Dedupe's source and controls (`{"removeDuplicates": …,
    /// "removeEmpty": …, "sortMode": …, "source": …, "trimLines": …}`).
    pub const TEXT_SORT_DEDUPE: Self = Self("csr-dev-tools-text-sort-dedupe");
    /// Timezone Converter's source and zones (`{"source": …, "sourceTz": …,
    /// "targetTzIds": […]}`).
    pub const TIMEZONE_CONVERTER: Self = Self("csr-dev-tools-timezone-converter");
    /// Timezone Converter's starred zones (a list of ids).
    pub const TIMEZONE_FAVORITES: Self = Self("csr-dev-tools-timezone-favorites");
    /// URL Encoder/Decoder's open mode (`"encode"` or `"decode"`).
    pub const URL_ENCODER_MODE: Self = Self("csr-dev-tools-url-encoder-mode");
    /// URL Encoder/Decoder's source in Encode mode (a string).
    pub const URL_ENCODER_ENCODE_SOURCE: Self = Self("csr-dev-tools-url-encoder-encode-source");
    /// URL Encoder/Decoder's source in Decode mode (a string).
    pub const URL_ENCODER_DECODE_SOURCE: Self = Self("csr-dev-tools-url-encoder-decode-source");
    /// User Agent Parser's source (`{"source": …}`).
    pub const USER_AGENT_PARSER: Self = Self("csr-dev-tools-user-agent-parser");
    /// UUID Generator's count (`{"count": …}`).
    pub const UUID_GENERATOR: Self = Self("csr-dev-tools-uuid-generator");
    /// Word Counter's source (`{"source": …}`).
    pub const WORD_COUNTER: Self = Self("csr-dev-tools-word-counter");
}

/// Every row of the table. ADR-0032's test compares it with the key list. A
/// slice, not an array: a hand-written length is a line two ports both touch
/// (#671), so two rows added apart would leave it wrong and `develop` uncompiled.
pub const STORAGE_KEYS: &[StorageKey] = &[
    StorageKey::AES_MODE,
    StorageKey::BASE64_MODE,
    StorageKey::BASE64_ENCODE_SOURCE,
    StorageKey::BASE64_DECODE_SOURCE,
    StorageKey::CRON_EXPRESSION_PARSER,
    StorageKey::CSS_FORMATTER,
    StorageKey::DB_DIAGRAMS,
    StorageKey::DB_DIAGRAMS_BACKUP,
    StorageKey::ESCAPED_JSON_MODE,
    StorageKey::ESCAPED_JSON_STRINGIFY_SOURCE,
    StorageKey::ESCAPED_JSON_PARSE_SOURCE,
    StorageKey::FEATURE_LAYOUT,
    StorageKey::GRAPHQL_SCHEMA_VIEWER,
    StorageKey::HTML_ENTITY_MODE,
    StorageKey::HTML_ENTITY_ENCODE_SOURCE,
    StorageKey::HTML_ENTITY_DECODE_SOURCE,
    StorageKey::HTML_FORMATTER,
    StorageKey::HTML_TO_PDF,
    StorageKey::JAVASCRIPT_MINIFIER,
    StorageKey::JSON_DIFF,
    StorageKey::JSON_FORMATTER,
    StorageKey::JSON_SCHEMA_VALIDATOR,
    StorageKey::JSONPATH_EVALUATOR,
    StorageKey::JSONPATH_EVALUATOR_OLDER,
    StorageKey::JSON_TO_TYPESCRIPT,
    StorageKey::JSON_TO_CSV_MODE,
    StorageKey::JSON_TO_CSV_SOURCE,
    StorageKey::CSV_TO_JSON_SOURCE,
    StorageKey::JSON_TO_YAML_MODE,
    StorageKey::JSON_TO_YAML_SOURCE,
    StorageKey::YAML_TO_JSON_SOURCE,
    StorageKey::COLOR_PALETTE_GENERATOR,
    StorageKey::ENV_FILE_CONVERTER_MODE,
    StorageKey::ENV_TO_JSON_SOURCE,
    StorageKey::ENV_TO_YAML_SOURCE,
    StorageKey::JSON_TO_ENV_SOURCE,
    StorageKey::YAML_TO_ENV_SOURCE,
    StorageKey::CRONTAB_GENERATOR,
    StorageKey::LOREM_IPSUM_GENERATOR,
    StorageKey::MARKDOWN_TABLE_GENERATOR,
    StorageKey::MARKDOWN_TO_PDF,
    StorageKey::MERMAID_RENDERER,
    StorageKey::MERMAID_RENDERER_OLDER,
    StorageKey::JSON_TO_TOML_MODE,
    StorageKey::TOML_TO_JSON_SOURCE,
    StorageKey::JSON_TO_TOML_SOURCE,
    StorageKey::JSON_TO_XML_MODE,
    StorageKey::XML_TO_JSON_SOURCE,
    StorageKey::JSON_TO_XML_SOURCE,
    StorageKey::HTML_TO_MARKDOWN_MODE,
    StorageKey::HTML_TO_MARKDOWN_SOURCE,
    StorageKey::MARKDOWN_TO_HTML_SOURCE,
    StorageKey::PASSWORD_GENERATOR,
    StorageKey::PLACEHOLDER_IMAGE_GENERATOR,
    StorageKey::PROTOBUF_CODEC,
    StorageKey::PROTOBUF_TO_JSON,
    StorageKey::RSA_KEY_GENERATOR,
    StorageKey::SETTINGS,
    StorageKey::SQL_FORMATTER,
    StorageKey::YAML_FORMATTER,
    StorageKey::STRING_ESCAPE_MODE,
    StorageKey::STRING_ESCAPE_ESCAPE_SOURCE,
    StorageKey::STRING_ESCAPE_UNESCAPE_SOURCE,
    StorageKey::TEXT_CASE_CONVERTER,
    StorageKey::TEXT_DIFF,
    StorageKey::TEXT_SORT_DEDUPE,
    StorageKey::TIMEZONE_CONVERTER,
    StorageKey::TIMEZONE_FAVORITES,
    StorageKey::URL_ENCODER_MODE,
    StorageKey::URL_ENCODER_ENCODE_SOURCE,
    StorageKey::URL_ENCODER_DECODE_SOURCE,
    StorageKey::USER_AGENT_PARSER,
    StorageKey::UUID_GENERATOR,
    StorageKey::WORD_COUNTER,
];
