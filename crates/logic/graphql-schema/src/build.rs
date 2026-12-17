//! The schema `buildSchema` makes of a document that passed the rules: each
//! type, with the fields, interfaces, values and members its extensions add
//! after its own, wherever in the document they are.
//!
//! `buildSchema` fails here for the value of `@deprecated` and `@specifiedBy`
//! (see [`deprecation`]): scalars first, then the arguments of the directives
//! the document defines, then each type in the order the document defines it,
//! so the first error is the same one.

use std::collections::HashMap;

use apollo_compiler::Node;
use apollo_compiler::ast::{
    Definition, Document, EnumTypeExtension, InputObjectTypeExtension, InterfaceTypeExtension,
    ObjectTypeExtension, OperationType, ScalarTypeExtension, UnionTypeExtension,
};

use crate::error::ParseError;
use crate::model::{SchemaInfo, TypeKind};
use crate::standard::{self, TYPES};

mod deprecation;
mod fields;
mod types;

/// What reading a document needs to know of it as a whole.
pub(crate) struct Context<'a> {
    /// The kind of each type the document defines.
    kinds: HashMap<&'a str, TypeKind>,
    /// The text, which the places of errors and the printing of values read.
    source: &'a str,
}

impl Context<'_> {
    /// The kind of the type `name` is: the standard one, or the document's, and
    /// a scalar for one that is neither.
    fn kind(&self, name: &str) -> TypeKind {
        standard::kind(name)
            .or_else(|| self.kinds.get(name).copied())
            .unwrap_or(TypeKind::Scalar)
    }
}

/// The extensions of each type, in the order the document writes them.
#[derive(Default)]
struct Extensions<'a> {
    enums: HashMap<&'a str, Vec<&'a Node<EnumTypeExtension>>>,
    inputs: HashMap<&'a str, Vec<&'a Node<InputObjectTypeExtension>>>,
    interfaces: HashMap<&'a str, Vec<&'a Node<InterfaceTypeExtension>>>,
    objects: HashMap<&'a str, Vec<&'a Node<ObjectTypeExtension>>>,
    scalars: HashMap<&'a str, Vec<&'a Node<ScalarTypeExtension>>>,
    unions: HashMap<&'a str, Vec<&'a Node<UnionTypeExtension>>>,
}

impl<'a> Extensions<'a> {
    fn of(document: &'a Document) -> Self {
        let mut all = Self::default();
        for definition in &document.definitions {
            match definition {
                Definition::EnumTypeExtension(ext) => {
                    all.enums.entry(ext.name.as_str()).or_default().push(ext);
                }
                Definition::InputObjectTypeExtension(ext) => {
                    all.inputs.entry(ext.name.as_str()).or_default().push(ext);
                }
                Definition::InterfaceTypeExtension(ext) => {
                    all.interfaces
                        .entry(ext.name.as_str())
                        .or_default()
                        .push(ext);
                }
                Definition::ObjectTypeExtension(ext) => {
                    all.objects.entry(ext.name.as_str()).or_default().push(ext);
                }
                Definition::ScalarTypeExtension(ext) => {
                    all.scalars.entry(ext.name.as_str()).or_default().push(ext);
                }
                Definition::UnionTypeExtension(ext) => {
                    all.unions.entry(ext.name.as_str()).or_default().push(ext);
                }
                _ => {}
            }
        }
        all
    }
}

/// The schema of a document, with its types listed in no order yet. `source` is
/// the text the document was parsed from.
pub(crate) fn schema(document: &Document, source: &str) -> Result<SchemaInfo, ParseError> {
    let context = Context {
        kinds: types::kinds(document),
        source,
    };
    let extensions = Extensions::of(document);
    for definition in &document.definitions {
        if let Definition::ScalarTypeDefinition(def) = definition
            && !TYPES.contains(&def.name.as_str())
        {
            deprecation::check_specified_by(&def.directives, source)?;
            for ext in extensions
                .scalars
                .get(def.name.as_str())
                .into_iter()
                .flatten()
            {
                deprecation::check_specified_by(&ext.directives, source)?;
            }
        }
    }
    for definition in &document.definitions {
        if let Definition::DirectiveDefinition(def) = definition {
            for arg in &def.arguments {
                deprecation::reason(&arg.directives, source)?;
            }
        }
    }
    let mut listed = Vec::new();
    for definition in &document.definitions {
        if let Some(info) = types::info(definition, &extensions, &context)?
            && standard::is_listed(&info.name)
        {
            listed.push(info);
        }
    }
    let [query, mutation, subscription] = roots(document);
    Ok(SchemaInfo {
        mutation_type_name: mutation,
        query_type_name: query,
        subscription_type_name: subscription,
        types: listed,
    })
}

/// The names of the query, mutation and subscription types. The `schema`
/// definition names them, an extension of it may name more, and a document with
/// no `schema` definition has them be the types it names `Query`, `Mutation`
/// and `Subscription`, which wins over an extension.
fn roots(document: &Document) -> [Option<String>; 3] {
    let mut names: [Option<String>; 3] = [None, None, None];
    let place = |operation: OperationType| match operation {
        OperationType::Query => 0,
        OperationType::Mutation => 1,
        OperationType::Subscription => 2,
    };
    let mut defined = false;
    for definition in &document.definitions {
        if let Definition::SchemaDefinition(def) = definition {
            defined = true;
            for root in &def.root_operations {
                names[place(root.0)] = Some(root.1.to_string());
            }
        }
    }
    for definition in &document.definitions {
        if let Definition::SchemaExtension(ext) = definition {
            for root in &ext.root_operations {
                names[place(root.0)] = Some(root.1.to_string());
            }
        }
    }
    if !defined {
        for name in document.definitions.iter().filter_map(types::defined_name) {
            match name {
                "Query" => names[0] = Some(name.to_owned()),
                "Mutation" => names[1] = Some(name.to_owned()),
                "Subscription" => names[2] = Some(name.to_owned()),
                _ => {}
            }
        }
    }
    names
}
