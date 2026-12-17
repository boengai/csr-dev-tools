//! The schema types of `main`'s `src/types/diagram/schema.ts`, as our own.
//! They are what a diagram is saved as, and what the codecs read and write.
//!
//! A column's type and a relation's kind are kept as the text they were stored
//! as when it is none of the known ones, as `main`'s restore keeps it: the
//! store is only checked to hold a string there.

use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

/// The fields of a stored object that its type does not name, kept and written
/// back with it (ADR-0032 decision 1).
pub type Extra = Map<String, Value>;

pub type TableId = String;
pub type ColumnId = String;
pub type RelationId = String;

/// A column's type. `Other` holds a stored type that is none of the thirteen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnType {
    Bigint,
    Blob,
    Boolean,
    Date,
    Decimal,
    Float,
    Int,
    Json,
    Serial,
    Text,
    Timestamp,
    Uuid,
    Varchar,
    Other(String),
}

impl ColumnType {
    /// The thirteen types, in the order of `COLUMN_TYPES` (the type select).
    pub const ALL: [Self; 13] = [
        Self::Int,
        Self::Bigint,
        Self::Serial,
        Self::Varchar,
        Self::Text,
        Self::Boolean,
        Self::Date,
        Self::Timestamp,
        Self::Float,
        Self::Decimal,
        Self::Uuid,
        Self::Json,
        Self::Blob,
    ];

    pub fn as_str(&self) -> &str {
        match self {
            Self::Bigint => "BIGINT",
            Self::Blob => "BLOB",
            Self::Boolean => "BOOLEAN",
            Self::Date => "DATE",
            Self::Decimal => "DECIMAL",
            Self::Float => "FLOAT",
            Self::Int => "INT",
            Self::Json => "JSON",
            Self::Serial => "SERIAL",
            Self::Text => "TEXT",
            Self::Timestamp => "TIMESTAMP",
            Self::Uuid => "UUID",
            Self::Varchar => "VARCHAR",
            Self::Other(text) => text,
        }
    }

    /// The type a text names. A text that is none of the thirteen is kept.
    pub fn from_text(text: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|known| known.as_str() == text)
            .unwrap_or_else(|| Self::Other(text.to_owned()))
    }
}

impl Serialize for ColumnType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// How two tables relate (`RelationshipType`). `Other` holds a stored kind
/// that is none of the three.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelationKind {
    OneToOne,
    OneToMany,
    ManyToMany,
    Other(String),
}

impl RelationKind {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OneToOne => "1:1",
            Self::OneToMany => "1:N",
            Self::ManyToMany => "N:M",
            Self::Other(text) => text,
        }
    }

    pub fn from_text(text: &str) -> Self {
        match text {
            "1:1" => Self::OneToOne,
            "1:N" => Self::OneToMany,
            "N:M" => Self::ManyToMany,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl Serialize for RelationKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqlDialect {
    Mysql,
    Postgresql,
    Sqlite,
}

impl SqlDialect {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mysql => "mysql",
            Self::Postgresql => "postgresql",
            Self::Sqlite => "sqlite",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the four flags main stores, each a checkbox"
)]
pub struct ColumnConstraint {
    pub is_foreign_key: bool,
    pub is_nullable: bool,
    pub is_primary_key: bool,
    pub is_unique: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TableColumn {
    pub constraints: ColumnConstraint,
    pub id: ColumnId,
    pub name: String,
    #[serde(rename = "type")]
    pub column_type: ColumnType,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A point on the canvas. A whole number is written as one (`100`, not
/// `100.0`), as `JSON.stringify` writes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

/// A whole number up to 2^53, which a double holds exactly.
#[expect(clippy::cast_possible_truncation, reason = "whole and within 2^53")]
const fn exact(value: f64) -> i64 {
    value as i64
}

/// A number as `JSON.stringify` writes it: a whole one within the range of
/// doubles that count exactly (up to 2^53) has no fraction.
fn coordinate<S: Serializer>(value: f64, serializer: S) -> Result<S::Ok, S::Error> {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    if value.fract() == 0.0 && value.abs() <= EXACT {
        serializer.serialize_i64(exact(value))
    } else {
        serializer.serialize_f64(value)
    }
}

impl Serialize for Position {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        struct Coordinate(f64);
        impl Serialize for Coordinate {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                coordinate(self.0, serializer)
            }
        }
        let mut position = serializer.serialize_struct("Position", 2)?;
        position.serialize_field("x", &Coordinate(self.x))?;
        position.serialize_field("y", &Coordinate(self.y))?;
        position.end()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SchemaTable {
    pub id: TableId,
    pub name: String,
    pub columns: Vec<TableColumn>,
    pub position: Position,
    /// Fields the types do not name, kept as stored (ADR-0032 decision 1).
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaRelationship {
    pub id: RelationId,
    pub relation_type: RelationKind,
    pub source_column_id: ColumnId,
    pub source_table_id: TableId,
    pub target_column_id: ColumnId,
    pub target_table_id: TableId,
    /// Fields the types do not name, kept as stored (ADR-0032 decision 1).
    #[serde(flatten)]
    pub extra: Extra,
}

/// A diagram as it is saved, and as the codecs read and write it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DiagramSchema {
    pub tables: Vec<SchemaTable>,
    pub relationships: Vec<SchemaRelationship>,
}

/// One row of the list of saved diagrams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagramIndexEntry {
    pub created_at: String,
    pub id: String,
    pub name: String,
    pub table_count: u32,
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Why a storage write failed: `Full` is a quota error, `Unavailable` is
/// storage that is blocked or disabled (private mode, a sandboxed frame, site
/// data blocked).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageFailure {
    Full,
    Unavailable,
}

/// `Ok` until a storage write fails, and again after the next one succeeds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StorageStatus {
    #[default]
    Ok,
    Full,
    Unavailable,
}

impl From<StorageFailure> for StorageStatus {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::Full => Self::Full,
            StorageFailure::Unavailable => Self::Unavailable,
        }
    }
}
