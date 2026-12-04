//! What a document may refer to: the types it defines or the standard ones,
//! and the directives it defines or the specified ones.

use std::collections::{HashMap, HashSet};

use crate::standard::TYPES;
use apollo_compiler::ast::{Definition, DirectiveLocation, Document, InputValueDefinition, Type};

/// What the rules ask of a directive.
pub(super) struct DirectiveInfo<'a> {
    pub(super) args: HashSet<&'a str>,
    pub(super) locations: Vec<DirectiveLocation>,
    pub(super) repeatable: bool,
    pub(super) required: Vec<&'a str>,
}

pub(super) struct Known<'a> {
    directives: HashMap<&'a str, DirectiveInfo<'a>>,
    types: HashSet<&'a str>,
}

impl<'a> Known<'a> {
    pub(super) fn of(document: &'a Document) -> Self {
        let mut types = HashSet::new();
        let mut directives = specified();
        for definition in &document.definitions {
            match definition {
                Definition::ScalarTypeDefinition(def) => types.insert(def.name.as_str()),
                Definition::ObjectTypeDefinition(def) => types.insert(def.name.as_str()),
                Definition::InterfaceTypeDefinition(def) => types.insert(def.name.as_str()),
                Definition::UnionTypeDefinition(def) => types.insert(def.name.as_str()),
                Definition::EnumTypeDefinition(def) => types.insert(def.name.as_str()),
                Definition::InputObjectTypeDefinition(def) => types.insert(def.name.as_str()),
                Definition::DirectiveDefinition(def) => {
                    directives.insert(
                        def.name.as_str(),
                        DirectiveInfo {
                            args: def.arguments.iter().map(|arg| arg.name.as_str()).collect(),
                            locations: def.locations.clone(),
                            repeatable: def.repeatable,
                            required: def
                                .arguments
                                .iter()
                                .filter(|arg| is_required(arg))
                                .map(|arg| arg.name.as_str())
                                .collect(),
                        },
                    );
                    false
                }
                _ => false,
            };
        }
        Self { directives, types }
    }

    /// Whether a reference to `name` resolves. A type system definition may also
    /// name a standard type, an executable one only a type the document defines.
    pub(super) fn has_type(&self, name: &str, in_type_system: bool) -> bool {
        self.types.contains(name) || (in_type_system && TYPES.contains(&name))
    }

    pub(super) fn directive(&self, name: &str) -> Option<&DirectiveInfo<'a>> {
        self.directives.get(name)
    }
}

/// An argument with a non-null type and no default must be given.
fn is_required(arg: &InputValueDefinition) -> bool {
    matches!(*arg.ty, Type::NonNullNamed(_) | Type::NonNullList(_)) && arg.default_value.is_none()
}

/// `specifiedDirectives`: `@include`, `@skip`, `@deprecated`, `@specifiedBy`
/// and `@oneOf`.
fn specified<'a>() -> HashMap<&'a str, DirectiveInfo<'a>> {
    use DirectiveLocation::{
        ArgumentDefinition, EnumValue, Field, FieldDefinition, FragmentSpread, InlineFragment,
        InputFieldDefinition, InputObject, Scalar,
    };
    let info =
        |args: &[&'a str], required: &[&'a str], locations: &[DirectiveLocation]| DirectiveInfo {
            args: args.iter().copied().collect(),
            locations: locations.to_vec(),
            repeatable: false,
            required: required.to_vec(),
        };
    let conditional = [Field, FragmentSpread, InlineFragment];
    HashMap::from([
        ("include", info(&["if"], &["if"], &conditional)),
        ("skip", info(&["if"], &["if"], &conditional)),
        (
            "deprecated",
            info(
                &["reason"],
                &[],
                &[
                    FieldDefinition,
                    ArgumentDefinition,
                    InputFieldDefinition,
                    EnumValue,
                ],
            ),
        ),
        ("specifiedBy", info(&["url"], &["url"], &[Scalar])),
        ("oneOf", info(&[], &[], &[InputObject])),
    ])
}
