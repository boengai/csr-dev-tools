//! Formatting and minifying of CSS, HTML and JavaScript, and formatting of
//! SQL: the work of the `formatter` crate.

pub mod css;
pub mod html;
pub mod js;
mod regex;
mod scan;
pub mod sql;
mod syntax;
mod words;
