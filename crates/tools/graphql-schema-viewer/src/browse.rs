//! What the browser does with the types: which the filter leaves, and where a
//! type reference leads.

use logic_graphql_schema::TypeInfo;

/// The types the filter leaves, in the order they are in. A type stays if its
/// name, or the name of one of its fields, input fields or enum values, has
/// the filter in it, in any case. No filter leaves them all.
pub(crate) fn filtered<'a>(types: &'a [TypeInfo], filter: &str) -> Vec<&'a TypeInfo> {
    if filter.is_empty() {
        return types.iter().collect();
    }
    let filter = filter.to_lowercase();
    let has = |name: &str| name.to_lowercase().contains(&filter);
    types
        .iter()
        .filter(|info| {
            has(&info.name)
                || info.fields.iter().flatten().any(|field| has(&field.name))
                || info
                    .input_fields
                    .iter()
                    .flatten()
                    .any(|field| has(&field.name))
                || info
                    .enum_values
                    .iter()
                    .flatten()
                    .any(|value| has(&value.name))
        })
        .collect()
}

/// The name of the type a reference such as `[Post!]!` leads to, if the schema
/// defines it. A built-in scalar, which it does not list, leads nowhere.
pub(crate) fn navigate<'a>(types: &'a [TypeInfo], reference: &str) -> Option<&'a str> {
    let name: String = reference
        .chars()
        .filter(|c| !matches!(c, '[' | ']' | '!'))
        .collect();
    types
        .iter()
        .find(|info| info.name == name)
        .map(|info| info.name.as_str())
}
