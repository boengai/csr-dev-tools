//! A type of the document, with what its extensions add.

use std::collections::HashMap;

use apollo_compiler::Node;
use apollo_compiler::ast::{Definition, Document};

use super::{Context, Extensions, fields};
use crate::error::ParseError;
use crate::model::{TypeInfo, TypeKind};
use crate::standard::TYPES;

/// The kind of each type the document defines but a scalar, which is the kind
/// of a name that is not here.
pub(super) fn kinds(document: &Document) -> HashMap<&str, TypeKind> {
    let mut kinds = HashMap::new();
    for definition in &document.definitions {
        let kind = match definition {
            Definition::ObjectTypeDefinition(_) => TypeKind::Object,
            Definition::InterfaceTypeDefinition(_) => TypeKind::Interface,
            Definition::UnionTypeDefinition(_) => TypeKind::Union,
            Definition::EnumTypeDefinition(_) => TypeKind::Enum,
            Definition::InputObjectTypeDefinition(_) => TypeKind::Input,
            _ => continue,
        };
        if let Some(name) = defined_name(definition) {
            kinds.insert(name, kind);
        }
    }
    kinds
}

pub(super) fn defined_name(definition: &Definition) -> Option<&str> {
    match definition {
        Definition::ScalarTypeDefinition(def) => Some(def.name.as_str()),
        Definition::ObjectTypeDefinition(def) => Some(def.name.as_str()),
        Definition::InterfaceTypeDefinition(def) => Some(def.name.as_str()),
        Definition::UnionTypeDefinition(def) => Some(def.name.as_str()),
        Definition::EnumTypeDefinition(def) => Some(def.name.as_str()),
        Definition::InputObjectTypeDefinition(def) => Some(def.name.as_str()),
        _ => None,
    }
}

/// A type with nothing but a name, a description and a kind.
fn bare(name: &str, description: Option<&Node<str>>, kind: TypeKind) -> TypeInfo {
    TypeInfo {
        description: description.map(ToString::to_string),
        enum_values: None,
        fields: None,
        input_fields: None,
        interfaces: None,
        kind,
        name: name.to_owned(),
        possible_types: None,
    }
}

/// What a definition defines. A name `graphql-js` defines itself is its own
/// type, so a definition of it is none.
pub(super) fn info(
    definition: &Definition,
    extensions: &Extensions,
    context: &Context,
) -> Result<Option<TypeInfo>, ParseError> {
    if defined_name(definition).is_none_or(|name| TYPES.contains(&name)) {
        return Ok(None);
    }
    Ok(match definition {
        Definition::ScalarTypeDefinition(def) => {
            Some(bare(&def.name, def.description.as_ref(), TypeKind::Scalar))
        }
        Definition::ObjectTypeDefinition(def) => Some(object(def, extensions, context)?),
        Definition::InterfaceTypeDefinition(def) => Some(interface(def, extensions, context)?),
        Definition::UnionTypeDefinition(def) => {
            let exts = extensions
                .unions
                .get(def.name.as_str())
                .map_or(&[][..], Vec::as_slice);
            let mut info = bare(&def.name, def.description.as_ref(), TypeKind::Union);
            info.possible_types = Some(
                def.members
                    .iter()
                    .chain(exts.iter().flat_map(|ext| &ext.members))
                    .map(ToString::to_string)
                    .collect(),
            );
            Some(info)
        }
        Definition::EnumTypeDefinition(def) => {
            let exts = extensions
                .enums
                .get(def.name.as_str())
                .map_or(&[][..], Vec::as_slice);
            let mut info = bare(&def.name, def.description.as_ref(), TypeKind::Enum);
            info.enum_values = Some(
                def.values
                    .iter()
                    .chain(exts.iter().flat_map(|ext| &ext.values))
                    .map(|value| fields::enum_value(value, context))
                    .collect::<Result<_, _>>()?,
            );
            Some(info)
        }
        Definition::InputObjectTypeDefinition(def) => {
            let exts = extensions
                .inputs
                .get(def.name.as_str())
                .map_or(&[][..], Vec::as_slice);
            let mut info = bare(&def.name, def.description.as_ref(), TypeKind::Input);
            info.input_fields = Some(
                def.fields
                    .iter()
                    .chain(exts.iter().flat_map(|ext| &ext.fields))
                    .map(|field| fields::input_field(field, context))
                    .collect::<Result<_, _>>()?,
            );
            Some(info)
        }
        _ => None,
    })
}

fn object(
    def: &apollo_compiler::ast::ObjectTypeDefinition,
    extensions: &Extensions,
    context: &Context,
) -> Result<TypeInfo, ParseError> {
    let exts = extensions
        .objects
        .get(def.name.as_str())
        .map_or(&[][..], Vec::as_slice);
    let mut info = bare(&def.name, def.description.as_ref(), TypeKind::Object);
    info.fields = Some(
        def.fields
            .iter()
            .chain(exts.iter().flat_map(|ext| &ext.fields))
            .map(|field| fields::field(field, context))
            .collect::<Result<_, _>>()?,
    );
    info.interfaces = Some(
        def.implements_interfaces
            .iter()
            .chain(exts.iter().flat_map(|ext| &ext.implements_interfaces))
            .map(ToString::to_string)
            .collect(),
    );
    Ok(info)
}

fn interface(
    def: &apollo_compiler::ast::InterfaceTypeDefinition,
    extensions: &Extensions,
    context: &Context,
) -> Result<TypeInfo, ParseError> {
    let exts = extensions
        .interfaces
        .get(def.name.as_str())
        .map_or(&[][..], Vec::as_slice);
    let mut info = bare(&def.name, def.description.as_ref(), TypeKind::Interface);
    info.fields = Some(
        def.fields
            .iter()
            .chain(exts.iter().flat_map(|ext| &ext.fields))
            .map(|field| fields::field(field, context))
            .collect::<Result<_, _>>()?,
    );
    Ok(info)
}
