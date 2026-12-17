//! HTTP Status Codes' table and its search, `main`'s `src/utils/http-status.ts`.
//!
//! The table is data, copied from `main` by the script that wrote the five
//! files under `table/`, and held to it by `tests/javascript.rs`. A row sits
//! with the rows of its category, and the categories in the order of their
//! first digit: the Tool starts a section where the category changes.

use logic_aspect_ratio::is_blank;

mod table;

/// The class of a status code, by its first digit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Informational,
    Success,
    Redirection,
    ClientError,
    ServerError,
}

impl Category {
    /// Every category, in the order of the table.
    pub const ALL: [Self; 5] = [
        Self::Informational,
        Self::Success,
        Self::Redirection,
        Self::ClientError,
        Self::ServerError,
    ];

    /// The name `main` gives a category: its first digit, `xx` and a word.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Informational => "1xx Informational",
            Self::Success => "2xx Success",
            Self::Redirection => "3xx Redirection",
            Self::ClientError => "4xx Client Error",
            Self::ServerError => "5xx Server Error",
        }
    }

    /// The first digit and `xx`: what the filter button says.
    pub const fn short(self) -> &'static str {
        match self {
            Self::Informational => "1xx",
            Self::Success => "2xx",
            Self::Redirection => "3xx",
            Self::ClientError => "4xx",
            Self::ServerError => "5xx",
        }
    }
}

/// One row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub category: Category,
    pub code: u16,
    pub name: &'static str,
    pub description: &'static str,
    pub use_case: &'static str,
}

/// Every row, in the order of `main`'s `HTTP_STATUS_CODES`.
pub fn all() -> impl Iterator<Item = &'static Status> + Clone {
    table::GROUPS.iter().flat_map(|rows| rows.iter())
}

/// The rows of `category` (every row for `None`) whose code, name,
/// description or use case holds `query`, as `main`'s `filterHttpStatusCodes`
/// finds them, in table order.
///
/// A query that is blank once JavaScript's `trim` has run keeps every row of
/// the category. Otherwise the query, as it was typed, is lowercased and
/// looked for in the code written in decimal and in the other three fields
/// lowercased, so a space at either end of a query is part of it.
pub fn filter(query: &str, category: Option<Category>) -> Vec<&'static Status> {
    let rows = all().filter(|row| category.is_none_or(|wanted| row.category == wanted));
    if is_blank(query) {
        return rows.collect();
    }
    let needle = query.to_lowercase();
    rows.filter(|row| {
        row.code.to_string().contains(&needle)
            || row.name.to_lowercase().contains(&needle)
            || row.description.to_lowercase().contains(&needle)
            || row.use_case.to_lowercase().contains(&needle)
    })
    .collect()
}

#[cfg(test)]
mod tests;
