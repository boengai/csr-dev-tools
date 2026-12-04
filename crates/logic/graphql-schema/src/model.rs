//! What the viewer shows of a schema: `main`'s `GraphqlSchemaInfo`, with the
//! fields its view never reads left out.

/// The kind of a type, which is the badge it is listed with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind {
    Enum,
    Input,
    Interface,
    Object,
    Scalar,
    Union,
}

/// An argument of a field: `main`'s `GraphqlArgInfo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgInfo {
    /// The default, printed as `graphql-js` prints a value.
    pub default_value: Option<String>,
    pub description: Option<String>,
    /// The type as written: `[User!]!`.
    pub formatted_type: String,
    /// Whether the type is a list, `[User]`, or a non-null one, `[User]!`.
    pub is_list: bool,
    pub is_non_null: bool,
    pub name: String,
    /// The type's name, with no list or non-null around it: `User`.
    pub type_name: String,
}

/// A field of an object, interface or input type: `main`'s `GraphqlFieldInfo`.
/// An input field has no arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInfo {
    pub args: Vec<ArgInfo>,
    /// The reason of `@deprecated`, `None` if the field is not.
    pub deprecation_reason: Option<String>,
    pub description: Option<String>,
    pub formatted_type: String,
    pub is_list: bool,
    pub is_non_null: bool,
    pub name: String,
    /// The kind of the type it refers to: `Scalar` for one the SDL does not
    /// define.
    pub type_kind: TypeKind,
    pub type_name: String,
}

/// A value of an enum: `main`'s `GraphqlEnumValue`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumValueInfo {
    pub deprecation_reason: Option<String>,
    pub description: Option<String>,
    pub name: String,
}

/// A type of the schema: `main`'s `GraphqlTypeInfo`. Of the lists, only the
/// ones its kind has are `Some`, even when empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub description: Option<String>,
    pub enum_values: Option<Vec<EnumValueInfo>>,
    pub fields: Option<Vec<FieldInfo>>,
    pub input_fields: Option<Vec<FieldInfo>>,
    /// The interfaces of an object type.
    pub interfaces: Option<Vec<String>>,
    pub kind: TypeKind,
    pub name: String,
    /// The members of a union.
    pub possible_types: Option<Vec<String>>,
}

/// The types an SDL defines, in the order the browser lists them, and the names
/// of its root types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaInfo {
    pub mutation_type_name: Option<String>,
    pub query_type_name: Option<String>,
    pub subscription_type_name: Option<String>,
    pub types: Vec<TypeInfo>,
}
