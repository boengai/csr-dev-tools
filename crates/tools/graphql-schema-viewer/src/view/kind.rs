//! How a kind of type is worded and badged: `main`'s `getTypeKindLabel` and
//! `KIND_STYLES`.

use logic_graphql_schema::{TypeInfo, TypeKind};
use ui::components::schema_browser::{Badge, BadgeTone, Entry};

/// The name of a kind, as the list and the detail say it.
pub(super) fn label(kind: TypeKind) -> &'static str {
    match kind {
        TypeKind::Enum => "Enum",
        TypeKind::Input => "Input Object",
        TypeKind::Interface => "Interface",
        TypeKind::Object => "Object",
        TypeKind::Scalar => "Scalar",
        TypeKind::Union => "Union",
    }
}

/// The badge of a kind: its glyph, its colour, and the name it is read as.
pub(super) fn badge(kind: TypeKind) -> Badge {
    let (glyph, tone) = match kind {
        TypeKind::Enum => ("E", BadgeTone::Green),
        TypeKind::Input => ("In", BadgeTone::Teal),
        TypeKind::Interface => ("I", BadgeTone::Purple),
        TypeKind::Object => ("T", BadgeTone::Blue),
        TypeKind::Scalar => ("S", BadgeTone::Gray),
        TypeKind::Union => ("U", BadgeTone::Orange),
    };
    Badge {
        glyph,
        label: format!("{} type", label(kind)),
        tone,
    }
}

/// A type as the list shows it.
pub(crate) fn entry(info: &TypeInfo) -> Entry {
    Entry {
        badge: badge(info.kind),
        id: info.name.clone(),
        label: format!("{} - {} type", info.name, label(info.kind)),
        name: info.name.clone(),
    }
}
