//! The DBML codec (`src/diagram/codecs/dbml.ts`): a schema as DBML text, and DBML
//! text as a schema. The parser is line by line, as `main`'s is, and each of its
//! regular expressions is a matcher (`scan`) that reads what the expression
//! reads.

mod column;
mod generate;
mod parse;
mod scan;

pub use generate::generate_dbml;
pub use parse::parse_dbml;
