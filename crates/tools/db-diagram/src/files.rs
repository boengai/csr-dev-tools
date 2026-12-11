//! The diagram as a file: downloaded, and read back from one.

use dioxus::prelude::*;
use logic_diagram::{DiagramDocument, export_json, file_stem, imported_name, parse_text};
use platform::file::FileRef;

use crate::session::Session;

const INVALID: &str = "Invalid diagram file. Expected a CSR Dev Tools diagram JSON.";

pub(crate) fn save(text: &str, mime_type: &str, name: &str) {
    if let Err(error) = platform::download::save_bytes(text.as_bytes(), mime_type, name) {
        dioxus::logger::tracing::warn!("{error}");
    }
}

/// Downloads the diagram, unless it has no table.
pub(crate) fn export(document: &DiagramDocument) {
    if document.table_order.is_empty() {
        return;
    }
    let name = format!("{}.json", file_stem(&document.diagram_name));
    save(&export_json(document), "application/json", &name);
}

/// Loads the diagram in `file` as a new one, named after it.
pub(crate) fn import(file: FileRef, session: Session) {
    spawn(async move {
        let loaded = match file.read().await {
            Ok(bytes) => {
                // `File.text()` leaves a byte order mark out.
                let text = String::from_utf8_lossy(&bytes);
                let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
                parse_text(text).is_ok_and(|parsed| {
                    let name = file.name();
                    // The file takes the open diagram's place, and the editor
                    // saves the open diagram's edit first.
                    session.edit(|editor| {
                        editor.load_from_exported_json(&parsed, imported_name(&name))
                    })
                })
            }
            Err(_) => false,
        };
        if !loaded {
            ui::primitives::toast::error(INVALID);
        }
    });
}
