//! The types `graphql-js` defines itself, which a schema's own definition of
//! the same name does not replace.

/// The five scalars and the eight introspection types. A document that defines
/// one of them gets the standard type, and a reference to one needs no
/// definition in a type system definition.
pub(crate) const TYPES: [&str; 13] = [
    "Boolean",
    "Float",
    "ID",
    "Int",
    "String",
    "__Directive",
    "__DirectiveLocation",
    "__EnumValue",
    "__Field",
    "__InputValue",
    "__Schema",
    "__Type",
    "__TypeKind",
];

/// Whether the browser lists a type: not one whose name starts with `__`, and
/// not a built-in scalar.
pub(crate) fn is_listed(name: &str) -> bool {
    !name.starts_with("__") && !TYPES[..5].contains(&name)
}

/// The kind of a standard type: a scalar, or one of the introspection types.
pub(crate) fn kind(name: &str) -> Option<crate::model::TypeKind> {
    use crate::model::TypeKind::{Enum, Object, Scalar};
    Some(match name {
        "Boolean" | "Float" | "ID" | "Int" | "String" => Scalar,
        "__DirectiveLocation" | "__TypeKind" => Enum,
        "__Directive" | "__EnumValue" | "__Field" | "__InputValue" | "__Schema" | "__Type" => {
            Object
        }
        _ => return None,
    })
}
