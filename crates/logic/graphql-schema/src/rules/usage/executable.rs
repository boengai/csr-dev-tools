//! The same rules over an operation or a fragment. `buildSchema` leaves them
//! out of the schema, but its rules still read them: a type they name must be
//! one the document defines, and a directive must be one it knows.

use std::collections::HashSet;

use apollo_compiler::ast::{
    DirectiveLocation, FragmentDefinition, OperationDefinition, OperationType, Selection,
};

use super::{Invalid, Known, Seen, arguments_fine, base, directives, named, value_fine};

pub(super) fn operation<'a>(
    known: &Known<'a>,
    def: &'a OperationDefinition,
) -> Result<(), Invalid> {
    let at = match def.operation_type {
        OperationType::Query => DirectiveLocation::Query,
        OperationType::Mutation => DirectiveLocation::Mutation,
        OperationType::Subscription => DirectiveLocation::Subscription,
    };
    directives(known, &def.directives, at, &mut Seen::new())?;
    for variable in &def.variables {
        named(known, base(&variable.ty), false)?;
        if variable
            .default_value
            .as_ref()
            .is_some_and(|default| !value_fine(default))
        {
            return Err(Invalid);
        }
        directives(
            known,
            &variable.directives,
            DirectiveLocation::VariableDefinition,
            &mut Seen::new(),
        )?;
    }
    selections(known, &def.selection_set)
}

pub(super) fn fragment<'a>(known: &Known<'a>, def: &'a FragmentDefinition) -> Result<(), Invalid> {
    named(known, &def.type_condition, false)?;
    directives(
        known,
        &def.directives,
        DirectiveLocation::FragmentDefinition,
        &mut Seen::new(),
    )?;
    selections(known, &def.selection_set)
}

fn selections<'a>(known: &Known<'a>, set: &'a [Selection]) -> Result<(), Invalid> {
    for selection in set {
        match selection {
            Selection::Field(field) => {
                if !arguments_fine(&field.arguments) {
                    return Err(Invalid);
                }
                directives(
                    known,
                    &field.directives,
                    DirectiveLocation::Field,
                    &mut HashSet::new(),
                )?;
                selections(known, &field.selection_set)?;
            }
            Selection::FragmentSpread(spread) => directives(
                known,
                &spread.directives,
                DirectiveLocation::FragmentSpread,
                &mut HashSet::new(),
            )?,
            Selection::InlineFragment(inline) => {
                if let Some(condition) = &inline.type_condition {
                    named(known, condition, false)?;
                }
                directives(
                    known,
                    &inline.directives,
                    DirectiveLocation::InlineFragment,
                    &mut HashSet::new(),
                )?;
                selections(known, &inline.selection_set)?;
            }
        }
    }
    Ok(())
}
