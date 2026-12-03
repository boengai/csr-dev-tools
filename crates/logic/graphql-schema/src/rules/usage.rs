//! The rules about what a definition uses: types that exist, directives that
//! are known, at a place they allow, with arguments they take, once where they
//! are not repeatable, and objects that name a field once
//! (`KnownTypeNames`, `KnownDirectives`, `UniqueDirectivesPerLocation`,
//! `KnownArgumentNamesOnDirectives`, `ProvidedRequiredArgumentsOnDirectives`,
//! `UniqueArgumentNames` and `UniqueInputFieldNames`).

use std::collections::{HashMap, HashSet};

use apollo_compiler::ast::{
    Argument, Definition, DirectiveList, DirectiveLocation, Document, FieldDefinition,
    InputValueDefinition, OperationType, Type, Value,
};
use apollo_compiler::{Name, Node};

use super::Invalid;
use super::known::Known;

mod executable;

/// The directives a type has been seen with, which a type's definition and its
/// extensions share: `UniqueDirectivesPerLocation` counts them together.
type Seen<'a> = HashSet<&'a str>;

pub(super) fn check<'a>(document: &'a Document, known: &Known<'a>) -> Result<(), Invalid> {
    let mut schema = Seen::new();
    let mut types: HashMap<&str, Seen> = HashMap::new();
    for definition in &document.definitions {
        match definition {
            Definition::SchemaDefinition(def) => {
                roots(known, &def.root_operations)?;
                directives(
                    known,
                    &def.directives,
                    DirectiveLocation::Schema,
                    &mut schema,
                )?;
            }
            Definition::SchemaExtension(ext) => {
                roots(known, &ext.root_operations)?;
                directives(
                    known,
                    &ext.directives,
                    DirectiveLocation::Schema,
                    &mut schema,
                )?;
            }
            Definition::DirectiveDefinition(def) => def.arguments.iter().try_for_each(|arg| {
                input_value(known, arg, DirectiveLocation::ArgumentDefinition)
            })?,
            Definition::OperationDefinition(def) => executable::operation(known, def)?,
            Definition::FragmentDefinition(def) => executable::fragment(known, def)?,
            _ => type_system(known, definition, &mut types)?,
        }
    }
    Ok(())
}

/// The types of a `schema`'s operations.
fn roots(known: &Known, roots: &[Node<(OperationType, Name)>]) -> Result<(), Invalid> {
    roots
        .iter()
        .try_for_each(|root| named(known, &root.1, true))
}

/// A type definition or an extension of one.
fn type_system<'a>(
    known: &Known<'a>,
    definition: &'a Definition,
    types: &mut HashMap<&'a str, Seen<'a>>,
) -> Result<(), Invalid> {
    use DirectiveLocation::{Enum, InputObject, Interface, Object, Scalar, Union};
    let (name, location, list) = match definition {
        Definition::ScalarTypeDefinition(def) => (&def.name, Scalar, &def.directives),
        Definition::ScalarTypeExtension(ext) => (&ext.name, Scalar, &ext.directives),
        Definition::ObjectTypeDefinition(def) => {
            members(known, &def.implements_interfaces, &def.fields)?;
            (&def.name, Object, &def.directives)
        }
        Definition::ObjectTypeExtension(ext) => {
            members(known, &ext.implements_interfaces, &ext.fields)?;
            (&ext.name, Object, &ext.directives)
        }
        Definition::InterfaceTypeDefinition(def) => {
            members(known, &def.implements_interfaces, &def.fields)?;
            (&def.name, Interface, &def.directives)
        }
        Definition::InterfaceTypeExtension(ext) => {
            members(known, &ext.implements_interfaces, &ext.fields)?;
            (&ext.name, Interface, &ext.directives)
        }
        Definition::UnionTypeDefinition(def) => {
            names(known, &def.members)?;
            (&def.name, Union, &def.directives)
        }
        Definition::UnionTypeExtension(ext) => {
            names(known, &ext.members)?;
            (&ext.name, Union, &ext.directives)
        }
        Definition::EnumTypeDefinition(def) => {
            enum_values(known, &def.values)?;
            (&def.name, Enum, &def.directives)
        }
        Definition::EnumTypeExtension(ext) => {
            enum_values(known, &ext.values)?;
            (&ext.name, Enum, &ext.directives)
        }
        Definition::InputObjectTypeDefinition(def) => {
            input_fields(known, &def.fields)?;
            (&def.name, InputObject, &def.directives)
        }
        Definition::InputObjectTypeExtension(ext) => {
            input_fields(known, &ext.fields)?;
            (&ext.name, InputObject, &ext.directives)
        }
        _ => return Ok(()),
    };
    directives(
        known,
        list,
        location,
        types.entry(name.as_str()).or_default(),
    )
}

/// The interfaces an object or interface type implements, and its fields.
fn members(
    known: &Known,
    interfaces: &[Name],
    fields: &[Node<FieldDefinition>],
) -> Result<(), Invalid> {
    names(known, interfaces)?;
    fields.iter().try_for_each(|field| {
        named(known, base(&field.ty), true)?;
        field
            .arguments
            .iter()
            .try_for_each(|arg| input_value(known, arg, DirectiveLocation::ArgumentDefinition))?;
        directives(
            known,
            &field.directives,
            DirectiveLocation::FieldDefinition,
            &mut Seen::new(),
        )
    })
}

fn names(known: &Known, names: &[Name]) -> Result<(), Invalid> {
    names.iter().try_for_each(|name| named(known, name, true))
}

fn enum_values(
    known: &Known,
    values: &[Node<apollo_compiler::ast::EnumValueDefinition>],
) -> Result<(), Invalid> {
    values.iter().try_for_each(|value| {
        directives(
            known,
            &value.directives,
            DirectiveLocation::EnumValue,
            &mut Seen::new(),
        )
    })
}

fn input_fields(known: &Known, fields: &[Node<InputValueDefinition>]) -> Result<(), Invalid> {
    fields
        .iter()
        .try_for_each(|field| input_value(known, field, DirectiveLocation::InputFieldDefinition))
}

/// An argument or an input field: its type, its default and its directives.
fn input_value(
    known: &Known,
    input: &InputValueDefinition,
    at: DirectiveLocation,
) -> Result<(), Invalid> {
    named(known, base(&input.ty), true)?;
    if input
        .default_value
        .as_ref()
        .is_some_and(|default| !value_fine(default))
    {
        return Err(Invalid);
    }
    directives(known, &input.directives, at, &mut Seen::new())
}

/// The type a reference names, under its lists and non-nulls.
fn base(mut ty: &Type) -> &Name {
    loop {
        match ty {
            Type::Named(name) | Type::NonNullNamed(name) => return name,
            Type::List(inner) | Type::NonNullList(inner) => ty = inner,
        }
    }
}

/// `KnownTypeNames`. A type system definition may name a standard type without
/// defining it; an executable one may not.
fn named(known: &Known, name: &Name, in_type_system: bool) -> Result<(), Invalid> {
    known
        .has_type(name.as_str(), in_type_system)
        .then_some(())
        .ok_or(Invalid)
}

/// The directives of one place. `seen` holds the ones a repeatable-less
/// directive was already applied with.
fn directives<'a>(
    known: &Known,
    list: &'a DirectiveList,
    at: DirectiveLocation,
    seen: &mut Seen<'a>,
) -> Result<(), Invalid> {
    for directive in list {
        let info = known.directive(&directive.name).ok_or(Invalid)?;
        let given: HashSet<&str> = directive
            .arguments
            .iter()
            .map(|arg| arg.name.as_str())
            .collect();
        let fine = info.locations.contains(&at)
            && arguments_fine(&directive.arguments)
            && given.iter().all(|arg| info.args.contains(*arg))
            && info.required.iter().all(|arg| given.contains(arg))
            && (info.repeatable || seen.insert(directive.name.as_str()));
        if !fine {
            return Err(Invalid);
        }
    }
    Ok(())
}

/// `UniqueArgumentNames`, and `UniqueInputFieldNames` in the values.
fn arguments_fine(arguments: &[Node<Argument>]) -> bool {
    let mut seen = HashSet::new();
    arguments
        .iter()
        .all(|arg| seen.insert(arg.name.as_str()) && value_fine(&arg.value))
}

/// `UniqueInputFieldNames`: no object in the value names a field twice.
fn value_fine(value: &Value) -> bool {
    match value {
        Value::List(items) => items.iter().all(|item| value_fine(item)),
        Value::Object(fields) => {
            let mut seen = HashSet::new();
            fields
                .iter()
                .all(|(name, item)| seen.insert(name.as_str()) && value_fine(item))
        }
        _ => true,
    }
}
