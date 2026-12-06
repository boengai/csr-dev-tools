//! The SQL codec (`src/diagram/codecs/sql.ts`): `CREATE TABLE` text out of a
//! schema for one of three dialects, and a schema out of `CREATE TABLE` text.
//!
//! `main` reads SQL with regular expressions; here each is a small matcher
//! (`scan`) that reads what the expression reads, so that a statement is read
//! the same way and the same text comes out.

mod columns;
mod create;
mod generate;
mod order;
mod parse;
mod scan;
mod types;

pub use create::{generate_create_table, generate_foreign_keys};
pub use generate::generate_sql;
pub use parse::parse_sql_ddl;
pub use types::map_column_type;
