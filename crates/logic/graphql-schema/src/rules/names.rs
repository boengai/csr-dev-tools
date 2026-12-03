//! The rules about names: one `schema`, one type of each operation, one type,
//! enum value, field, argument or directive of each name, and an extension only
//! of a type the document defines, of the same kind.

use std::collections::{HashMap, HashSet};

use apollo_compiler::Node;
use apollo_compiler::ast::{Definition, Document, FieldDefinition};

use super::Invalid;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Enum,
    Input,
    Interface,
    Object,
    Scalar,
    Union,
}

pub(super) fn check(document: &Document) -> Result<(), Invalid> {
    schema(document)?;
    types(document)?;
    members(document)
}

/// `LoneSchemaDefinition` and `UniqueOperationTypes`.
fn schema(document: &Document) -> Result<(), Invalid> {
    let mut definitions = 0;
    let mut operations = HashSet::new();
    for definition in &document.definitions {
        let roots = match definition {
            Definition::SchemaDefinition(def) => {
                definitions += 1;
                &def.root_operations
            }
            Definition::SchemaExtension(ext) => &ext.root_operations,
            _ => continue,
        };
        let repeated = roots.iter().any(|root| !operations.insert(root.0));
        if definitions > 1 || repeated {
            return Err(Invalid);
        }
    }
    Ok(())
}

/// The name and kind of what a definition defines.
fn defined(definition: &Definition) -> Option<(&str, Kind)> {
    Some(match definition {
        Definition::ScalarTypeDefinition(def) => (def.name.as_str(), Kind::Scalar),
        Definition::ObjectTypeDefinition(def) => (def.name.as_str(), Kind::Object),
        Definition::InterfaceTypeDefinition(def) => (def.name.as_str(), Kind::Interface),
        Definition::UnionTypeDefinition(def) => (def.name.as_str(), Kind::Union),
        Definition::EnumTypeDefinition(def) => (def.name.as_str(), Kind::Enum),
        Definition::InputObjectTypeDefinition(def) => (def.name.as_str(), Kind::Input),
        _ => return None,
    })
}

/// The name and kind of what an extension extends.
fn extended(definition: &Definition) -> Option<(&str, Kind)> {
    Some(match definition {
        Definition::ScalarTypeExtension(ext) => (ext.name.as_str(), Kind::Scalar),
        Definition::ObjectTypeExtension(ext) => (ext.name.as_str(), Kind::Object),
        Definition::InterfaceTypeExtension(ext) => (ext.name.as_str(), Kind::Interface),
        Definition::UnionTypeExtension(ext) => (ext.name.as_str(), Kind::Union),
        Definition::EnumTypeExtension(ext) => (ext.name.as_str(), Kind::Enum),
        Definition::InputObjectTypeExtension(ext) => (ext.name.as_str(), Kind::Input),
        _ => return None,
    })
}

/// `UniqueTypeNames` and `PossibleTypeExtensions`.
fn types(document: &Document) -> Result<(), Invalid> {
    let mut kinds = HashMap::new();
    for (name, kind) in document.definitions.iter().filter_map(defined) {
        if kinds.insert(name, kind).is_some() {
            return Err(Invalid);
        }
    }
    for (name, kind) in document.definitions.iter().filter_map(extended) {
        if kinds.get(name) != Some(&kind) {
            return Err(Invalid);
        }
    }
    Ok(())
}

/// Whether every name is new to `seen`, which takes them.
fn all_new<'a>(seen: &mut HashSet<&'a str>, names: impl Iterator<Item = &'a str>) -> bool {
    names.into_iter().all(|name| seen.insert(name))
}

/// The arguments of each field are named once.
fn arguments_unique(fields: &[Node<FieldDefinition>]) -> bool {
    fields.iter().all(|field| {
        all_new(
            &mut HashSet::new(),
            field.arguments.iter().map(|arg| arg.name.as_str()),
        )
    })
}

/// `UniqueEnumValueNames`, `UniqueFieldDefinitionNames`,
/// `UniqueArgumentDefinitionNames` and `UniqueDirectiveNames`. A type's values
/// and fields are named once across its definition and its extensions.
fn members(document: &Document) -> Result<(), Invalid> {
    let mut values: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut fields: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut directives = HashSet::new();
    for definition in &document.definitions {
        let fine = match definition {
            Definition::EnumTypeDefinition(def) => all_new(
                values.entry(def.name.as_str()).or_default(),
                def.values.iter().map(|value| value.value.as_str()),
            ),
            Definition::EnumTypeExtension(ext) => all_new(
                values.entry(ext.name.as_str()).or_default(),
                ext.values.iter().map(|value| value.value.as_str()),
            ),
            Definition::ObjectTypeDefinition(def) => {
                arguments_unique(&def.fields) && fields_unique(&mut fields, &def.name, &def.fields)
            }
            Definition::ObjectTypeExtension(ext) => {
                arguments_unique(&ext.fields) && fields_unique(&mut fields, &ext.name, &ext.fields)
            }
            Definition::InterfaceTypeDefinition(def) => {
                arguments_unique(&def.fields) && fields_unique(&mut fields, &def.name, &def.fields)
            }
            Definition::InterfaceTypeExtension(ext) => {
                arguments_unique(&ext.fields) && fields_unique(&mut fields, &ext.name, &ext.fields)
            }
            Definition::InputObjectTypeDefinition(def) => all_new(
                fields.entry(def.name.as_str()).or_default(),
                def.fields.iter().map(|field| field.name.as_str()),
            ),
            Definition::InputObjectTypeExtension(ext) => all_new(
                fields.entry(ext.name.as_str()).or_default(),
                ext.fields.iter().map(|field| field.name.as_str()),
            ),
            Definition::DirectiveDefinition(def) => {
                directives.insert(def.name.as_str())
                    && all_new(
                        &mut HashSet::new(),
                        def.arguments.iter().map(|arg| arg.name.as_str()),
                    )
            }
            _ => true,
        };
        if !fine {
            return Err(Invalid);
        }
    }
    Ok(())
}

fn fields_unique<'a>(
    seen: &mut HashMap<&'a str, HashSet<&'a str>>,
    type_name: &'a str,
    fields: &'a [Node<FieldDefinition>],
) -> bool {
    all_new(
        seen.entry(type_name).or_default(),
        fields.iter().map(|field| field.name.as_str()),
    )
}
