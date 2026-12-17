//! The ported-Tool list (ADR-0035 §7): one Tool key per line, added by the
//! Tool's `port` PR. The gates read it for the four-set check and for the
//! check that every ported Tool emits its own wasm module.
//!
//! The Tool entry match below comes out of that list. A listed key also needs
//! an arm in a macro beside it, `entry_view`, which takes the key and gives
//! the view that loads the Tool's lazy entry: a key is a string, so no macro
//! can build the Tool crate's path from it. A listed key with no arm does not
//! compile.

use dioxus::prelude::*;
use registry::ToolKey;
use ui::entry::LazyTool;

/// Takes the ported Tools' keys, and emits `tool_view`: a ported Tool's view,
/// or `None` for a Tool still on React alone.
macro_rules! ported_tools {
    ($($key:tt),* $(,)?) => {
        pub(crate) fn tool_view(key: ToolKey) -> Option<Element> {
            match key.as_str() {
                $($key => Some(entry_view!($key)),)*
                _ => None,
            }
        }
    };
}

/// A ported Tool's view: its Tool entry, loaded when it first renders. One
/// arm per ported Tool, sorted by key.
macro_rules! entry_view {
    ("aes-encrypt-decrypt") => {
        rsx! {
            LazyTool { entry: tool_aes_encrypt_decrypt::ENTRY.later() }
        }
    };
    ("aspect-ratio-calculator") => {
        rsx! {
            LazyTool { entry: tool_aspect_ratio_calculator::ENTRY.later() }
        }
    };
    ("background-remover") => {
        rsx! {
            LazyTool { entry: tool_background_remover::ENTRY.later() }
        }
    };
    ("base64-codec") => {
        rsx! {
            LazyTool { entry: tool_base64_codec::ENTRY.later() }
        }
    };
    ("base64-to-image") => {
        rsx! {
            LazyTool { entry: tool_base64_to_image::ENTRY.later() }
        }
    };
    ("bcrypt-hasher") => {
        rsx! {
            LazyTool { entry: tool_bcrypt_hasher::ENTRY.later() }
        }
    };
    ("box-shadow-generator") => {
        rsx! {
            LazyTool { entry: tool_box_shadow_generator::ENTRY.later() }
        }
    };
    ("certificate-decoder") => {
        rsx! {
            LazyTool { entry: tool_certificate_decoder::ENTRY.later() }
        }
    };
    ("chmod-calculator") => {
        rsx! {
            LazyTool { entry: tool_chmod_calculator::ENTRY.later() }
        }
    };
    ("color-converter") => {
        rsx! {
            LazyTool { entry: tool_color_converter::ENTRY.later() }
        }
    };
    ("color-palette-generator") => {
        rsx! {
            LazyTool { entry: tool_color_palette_generator::ENTRY.later() }
        }
    };
    ("combine-pdf") => {
        rsx! {
            LazyTool { entry: tool_combine_pdf::ENTRY.later() }
        }
    };
    ("cron-expression-parser") => {
        rsx! {
            LazyTool { entry: tool_cron_expression_parser::ENTRY.later() }
        }
    };
    ("crontab-generator") => {
        rsx! {
            LazyTool { entry: tool_crontab_generator::ENTRY.later() }
        }
    };
    ("css-animation-builder") => {
        rsx! {
            LazyTool { entry: tool_css_animation_builder::ENTRY.later() }
        }
    };
    ("css-border-radius-generator") => {
        rsx! {
            LazyTool { entry: tool_css_border_radius_generator::ENTRY.later() }
        }
    };
    ("css-flexbox-playground") => {
        rsx! {
            LazyTool { entry: tool_css_flexbox_playground::ENTRY.later() }
        }
    };
    ("css-formatter") => {
        rsx! {
            LazyTool { entry: tool_css_formatter::ENTRY.later() }
        }
    };
    ("css-gradient-generator") => {
        rsx! {
            LazyTool { entry: tool_css_gradient_generator::ENTRY.later() }
        }
    };
    ("css-grid-playground") => {
        rsx! {
            LazyTool { entry: tool_css_grid_playground::ENTRY.later() }
        }
    };
    ("data-uri-generator") => {
        rsx! {
            LazyTool { entry: tool_data_uri_generator::ENTRY.later() }
        }
    };
    ("db-diagram") => {
        rsx! {
            LazyTool { entry: tool_db_diagram::ENTRY.later() }
        }
    };
    ("env-file-converter") => {
        rsx! {
            LazyTool { entry: tool_env_file_converter::ENTRY.later() }
        }
    };
    ("escaped-json-stringifier") => {
        rsx! {
            LazyTool { entry: tool_escaped_json_stringifier::ENTRY.later() }
        }
    };
    ("favicon-generator") => {
        rsx! {
            LazyTool { entry: tool_favicon_generator::ENTRY.later() }
        }
    };
    ("graphql-schema-viewer") => {
        rsx! {
            LazyTool { entry: tool_graphql_schema_viewer::ENTRY.later() }
        }
    };
    ("hash-generator") => {
        rsx! {
            LazyTool { entry: tool_hash_generator::ENTRY.later() }
        }
    };
    ("hmac-generator") => {
        rsx! {
            LazyTool { entry: tool_hmac_generator::ENTRY.later() }
        }
    };
    ("html-entity-converter") => {
        rsx! {
            LazyTool { entry: tool_html_entity_converter::ENTRY.later() }
        }
    };
    ("html-formatter") => {
        rsx! {
            LazyTool { entry: tool_html_formatter::ENTRY.later() }
        }
    };
    ("html-to-markdown-converter") => {
        rsx! {
            LazyTool { entry: tool_html_to_markdown_converter::ENTRY.later() }
        }
    };
    ("html-to-pdf") => {
        rsx! {
            LazyTool { entry: tool_html_to_pdf::ENTRY.later() }
        }
    };
    ("http-status-codes") => {
        rsx! {
            LazyTool { entry: tool_http_status_codes::ENTRY.later() }
        }
    };
    ("image-color-picker") => {
        rsx! {
            LazyTool { entry: tool_image_color_picker::ENTRY.later() }
        }
    };
    ("image-compressor") => {
        rsx! {
            LazyTool { entry: tool_image_compressor::ENTRY.later() }
        }
    };
    ("image-converter") => {
        rsx! {
            LazyTool { entry: tool_image_converter::ENTRY.later() }
        }
    };
    ("image-cropper") => {
        rsx! {
            LazyTool { entry: tool_image_cropper::ENTRY.later() }
        }
    };
    ("image-resizer") => {
        rsx! {
            LazyTool { entry: tool_image_resizer::ENTRY.later() }
        }
    };
    ("image-to-base64") => {
        rsx! {
            LazyTool { entry: tool_image_to_base64::ENTRY.later() }
        }
    };
    ("image-to-pdf") => {
        rsx! {
            LazyTool { entry: tool_image_to_pdf::ENTRY.later() }
        }
    };
    ("ip-subnet-calculator") => {
        rsx! {
            LazyTool { entry: tool_ip_subnet_calculator::ENTRY.later() }
        }
    };
    ("javascript-minifier") => {
        rsx! {
            LazyTool { entry: tool_javascript_minifier::ENTRY.later() }
        }
    };
    ("json-diff-checker") => {
        rsx! {
            LazyTool { entry: tool_json_diff_checker::ENTRY.later() }
        }
    };
    ("json-formatter") => {
        rsx! {
            LazyTool { entry: tool_json_formatter::ENTRY.later() }
        }
    };
    ("json-schema-validator") => {
        rsx! {
            LazyTool { entry: tool_json_schema_validator::ENTRY.later() }
        }
    };
    ("json-to-csv-converter") => {
        rsx! {
            LazyTool { entry: tool_json_to_csv_converter::ENTRY.later() }
        }
    };
    ("json-to-toml-converter") => {
        rsx! {
            LazyTool { entry: tool_json_to_toml_converter::ENTRY.later() }
        }
    };
    ("json-to-typescript") => {
        rsx! {
            LazyTool { entry: tool_json_to_typescript::ENTRY.later() }
        }
    };
    ("json-to-xml-converter") => {
        rsx! {
            LazyTool { entry: tool_json_to_xml_converter::ENTRY.later() }
        }
    };
    ("json-to-yaml-converter") => {
        rsx! {
            LazyTool { entry: tool_json_to_yaml_converter::ENTRY.later() }
        }
    };
    ("jsonpath-evaluator") => {
        rsx! {
            LazyTool { entry: tool_jsonpath_evaluator::ENTRY.later() }
        }
    };
    ("jwt-decoder") => {
        rsx! {
            LazyTool { entry: tool_jwt_decoder::ENTRY.later() }
        }
    };
    ("lorem-ipsum-generator") => {
        rsx! {
            LazyTool { entry: tool_lorem_ipsum_generator::ENTRY.later() }
        }
    };
    ("markdown-preview") => {
        rsx! {
            LazyTool { entry: tool_markdown_preview::ENTRY.later() }
        }
    };
    ("markdown-table-generator") => {
        rsx! {
            LazyTool { entry: tool_markdown_table_generator::ENTRY.later() }
        }
    };
    ("markdown-to-pdf") => {
        rsx! {
            LazyTool { entry: tool_markdown_to_pdf::ENTRY.later() }
        }
    };
    ("mermaid-renderer") => {
        rsx! {
            LazyTool { entry: tool_mermaid_renderer::ENTRY.later() }
        }
    };
    ("number-base-converter") => {
        rsx! {
            LazyTool { entry: tool_number_base_converter::ENTRY.later() }
        }
    };
    ("og-preview") => {
        rsx! {
            LazyTool { entry: tool_og_preview::ENTRY.later() }
        }
    };
    ("password-generator") => {
        rsx! {
            LazyTool { entry: tool_password_generator::ENTRY.later() }
        }
    };
    ("placeholder-image-generator") => {
        rsx! {
            LazyTool { entry: tool_placeholder_image_generator::ENTRY.later() }
        }
    };
    ("protobuf-codec") => {
        rsx! {
            LazyTool { entry: tool_protobuf_codec::ENTRY.later() }
        }
    };
    ("protobuf-to-json") => {
        rsx! {
            LazyTool { entry: tool_protobuf_to_json::ENTRY.later() }
        }
    };
    ("px-to-rem") => {
        rsx! {
            LazyTool { entry: tool_px_to_rem::ENTRY.later() }
        }
    };
    ("qr-code-generator") => {
        rsx! {
            LazyTool { entry: tool_qr_code_generator::ENTRY.later() }
        }
    };
    ("regex-tester") => {
        rsx! {
            LazyTool { entry: tool_regex_tester::ENTRY.later() }
        }
    };
    ("rsa-key-generator") => {
        rsx! {
            LazyTool { entry: tool_rsa_key_generator::ENTRY.later() }
        }
    };
    ("splash-screen-generator") => {
        rsx! {
            LazyTool { entry: tool_splash_screen_generator::ENTRY.later() }
        }
    };
    ("sql-formatter") => {
        rsx! {
            LazyTool { entry: tool_sql_formatter::ENTRY.later() }
        }
    };
    ("ssh-key-fingerprint") => {
        rsx! {
            LazyTool { entry: tool_ssh_key_fingerprint::ENTRY.later() }
        }
    };
    ("string-escape-unescape") => {
        rsx! {
            LazyTool { entry: tool_string_escape_unescape::ENTRY.later() }
        }
    };
    ("svg-viewer") => {
        rsx! {
            LazyTool { entry: tool_svg_viewer::ENTRY.later() }
        }
    };
    ("text-case-converter") => {
        rsx! {
            LazyTool { entry: tool_text_case_converter::ENTRY.later() }
        }
    };
    ("text-diff-checker") => {
        rsx! {
            LazyTool { entry: tool_text_diff_checker::ENTRY.later() }
        }
    };
    ("text-sort-dedupe") => {
        rsx! {
            LazyTool { entry: tool_text_sort_dedupe::ENTRY.later() }
        }
    };
    ("timezone-converter") => {
        rsx! {
            LazyTool { entry: tool_timezone_converter::ENTRY.later() }
        }
    };
    ("typescript-playground") => {
        rsx! {
            LazyTool { entry: tool_typescript_playground::ENTRY.later() }
        }
    };
    ("unix-timestamp") => {
        rsx! {
            LazyTool { entry: tool_unix_timestamp::ENTRY.later() }
        }
    };
    ("url-encoder-decoder") => {
        rsx! {
            LazyTool { entry: tool_url_encoder_decoder::ENTRY.later() }
        }
    };
    ("url-parser") => {
        rsx! {
            LazyTool { entry: tool_url_parser::ENTRY.later() }
        }
    };
    ("user-agent-parser") => {
        rsx! {
            LazyTool { entry: tool_user_agent_parser::ENTRY.later() }
        }
    };
    ("uuid-generator") => {
        rsx! {
            LazyTool { entry: tool_uuid_generator::ENTRY.later() }
        }
    };
    ("word-counter") => {
        rsx! {
            LazyTool { entry: tool_word_counter::ENTRY.later() }
        }
    };
    ("yaml-formatter") => {
        rsx! {
            LazyTool { entry: tool_yaml_formatter::ENTRY.later() }
        }
    };
}

ported_tools![
    "aes-encrypt-decrypt",
    "aspect-ratio-calculator",
    "background-remover",
    "base64-codec",
    "base64-to-image",
    "bcrypt-hasher",
    "box-shadow-generator",
    "certificate-decoder",
    "chmod-calculator",
    "color-converter",
    "color-palette-generator",
    "combine-pdf",
    "cron-expression-parser",
    "crontab-generator",
    "css-animation-builder",
    "css-border-radius-generator",
    "css-flexbox-playground",
    "css-formatter",
    "css-gradient-generator",
    "css-grid-playground",
    "data-uri-generator",
    "db-diagram",
    "env-file-converter",
    "escaped-json-stringifier",
    "favicon-generator",
    "graphql-schema-viewer",
    "hash-generator",
    "hmac-generator",
    "html-entity-converter",
    "html-formatter",
    "html-to-markdown-converter",
    "html-to-pdf",
    "http-status-codes",
    "image-color-picker",
    "image-compressor",
    "image-converter",
    "image-cropper",
    "image-resizer",
    "image-to-base64",
    "image-to-pdf",
    "ip-subnet-calculator",
    "javascript-minifier",
    "json-diff-checker",
    "json-formatter",
    "json-schema-validator",
    "json-to-csv-converter",
    "json-to-toml-converter",
    "json-to-typescript",
    "json-to-xml-converter",
    "json-to-yaml-converter",
    "jsonpath-evaluator",
    "jwt-decoder",
    "lorem-ipsum-generator",
    "markdown-preview",
    "markdown-table-generator",
    "markdown-to-pdf",
    "mermaid-renderer",
    "number-base-converter",
    "og-preview",
    "password-generator",
    "placeholder-image-generator",
    "protobuf-codec",
    "protobuf-to-json",
    "px-to-rem",
    "qr-code-generator",
    "regex-tester",
    "rsa-key-generator",
    "splash-screen-generator",
    "sql-formatter",
    "ssh-key-fingerprint",
    "string-escape-unescape",
    "svg-viewer",
    "text-case-converter",
    "text-diff-checker",
    "text-sort-dedupe",
    "timezone-converter",
    "typescript-playground",
    "unix-timestamp",
    "url-encoder-decoder",
    "url-parser",
    "user-agent-parser",
    "uuid-generator",
    "word-counter",
    "yaml-formatter"
];

#[cfg(test)]
mod tests {
    use dioxus::core::TemplateNode;
    use registry::ToolKey;

    mod two_ported {
        use dioxus::prelude::*;
        use registry::ToolKey;

        macro_rules! entry_view {
            ("hash-generator") => {
                rsx! { "hash" }
            };
            ("uuid-generator") => {
                rsx! { "uuid" }
            };
        }

        ported_tools!["hash-generator", "uuid-generator",];
    }

    /// The text a view's first root holds.
    fn text(key: ToolKey) -> Option<&'static str> {
        let view = two_ported::tool_view(key)?.ok()?;
        match view.template.roots.first() {
            Some(TemplateNode::Text { text }) => Some(text),
            _ => None,
        }
    }

    #[test]
    fn each_listed_key_gets_its_own_entry() {
        assert_eq!(text(ToolKey::HashGenerator), Some("hash"));
        assert_eq!(text(ToolKey::UuidGenerator), Some("uuid"));
    }

    #[test]
    fn a_key_off_the_list_has_no_entry() {
        assert!(two_ported::tool_view(ToolKey::UrlParser).is_none());
    }
}
