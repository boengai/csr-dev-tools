//! A field, an argument, an input field and an enum value, as the viewer shows
//! them.

use apollo_compiler::ast::{
    DirectiveList, EnumValueDefinition, FieldDefinition, InputValueDefinition, Type,
};
use apollo_compiler::{Name, Node};

use super::Context;
use super::deprecation::reason;
use crate::error::ParseError;
use crate::model::{ArgInfo, EnumValueInfo, FieldInfo};
use crate::print;

fn description(text: Option<&Node<str>>) -> Option<String> {
    text.map(ToString::to_string)
}

/// What the viewer reads of a type reference: whether it is a list, whether it
/// is non-null, and the name under them.
fn parts(ty: &Type) -> (bool, bool, &Name) {
    let is_list = matches!(ty, Type::List(_) | Type::NonNullList(_));
    let is_non_null = matches!(ty, Type::NonNullNamed(_) | Type::NonNullList(_));
    let mut inner = ty;
    loop {
        match inner {
            Type::Named(name) | Type::NonNullNamed(name) => return (is_list, is_non_null, name),
            Type::List(next) | Type::NonNullList(next) => inner = next,
        }
    }
}

/// What every field-like thing has: a name, a type, a description and a
/// reason it is deprecated.
struct Common<'a> {
    description: Option<&'a Node<str>>,
    directives: &'a DirectiveList,
    name: &'a Name,
    ty: &'a Type,
}

impl Common<'_> {
    /// The field it is, with `args` as its arguments.
    fn field(&self, args: Vec<ArgInfo>, context: &Context) -> Result<FieldInfo, ParseError> {
        let (is_list, is_non_null, type_name) = parts(self.ty);
        Ok(FieldInfo {
            args,
            deprecation_reason: reason(self.directives, context.source)?,
            description: description(self.description),
            formatted_type: self.ty.to_string(),
            is_list,
            is_non_null,
            name: self.name.to_string(),
            type_kind: context.kind(type_name),
            type_name: type_name.to_string(),
        })
    }
}

/// An argument.
fn argument(arg: &InputValueDefinition, context: &Context) -> Result<ArgInfo, ParseError> {
    let (is_list, is_non_null, type_name) = parts(&arg.ty);
    reason(&arg.directives, context.source)?;
    Ok(ArgInfo {
        default_value: arg
            .default_value
            .as_ref()
            .map(|default| print::value(default, context.source)),
        description: description(arg.description.as_ref()),
        formatted_type: arg.ty.to_string(),
        is_list,
        is_non_null,
        name: arg.name.to_string(),
        type_name: type_name.to_string(),
    })
}

pub(super) fn field(field: &FieldDefinition, context: &Context) -> Result<FieldInfo, ParseError> {
    let args = field
        .arguments
        .iter()
        .map(|arg| argument(arg, context))
        .collect::<Result<_, _>>()?;
    Common {
        description: field.description.as_ref(),
        directives: &field.directives,
        name: &field.name,
        ty: &field.ty,
    }
    .field(args, context)
}

/// An input field has no arguments, and the viewer does not show its default.
pub(super) fn input_field(
    field: &InputValueDefinition,
    context: &Context,
) -> Result<FieldInfo, ParseError> {
    Common {
        description: field.description.as_ref(),
        directives: &field.directives,
        name: &field.name,
        ty: &field.ty,
    }
    .field(Vec::new(), context)
}

pub(super) fn enum_value(
    value: &EnumValueDefinition,
    context: &Context,
) -> Result<EnumValueInfo, ParseError> {
    Ok(EnumValueInfo {
        deprecation_reason: reason(&value.directives, context.source)?,
        description: description(value.description.as_ref()),
        name: value.value.to_string(),
    })
}
