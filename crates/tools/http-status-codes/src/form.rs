//! What the Tool holds, and how each thing the visitor does changes it: the
//! two `useState`s of `main`'s `HttpStatusCodes.tsx`, apart from the drawing.

use logic_http_status_codes::{Category, Status, filter};

/// The search box as typed, and the class the rows are narrowed to (`None`
/// for All). The rows shown follow from the two at every moment, as `main`'s
/// `useMemo` has it, so nothing waits.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Form {
    query: String,
    category: Option<Category>,
}

impl Form {
    pub(crate) fn query(&self) -> &str {
        &self.query
    }

    pub(crate) const fn category(&self) -> Option<Category> {
        self.category
    }

    /// The search box was typed in.
    pub(crate) fn type_query(&mut self, value: String) {
        self.query = value;
    }

    /// A class button was pressed: `None` for All.
    pub(crate) const fn pick(&mut self, category: Option<Category>) {
        self.category = category;
    }

    /// The rows to show, in the order of the table.
    pub(crate) fn rows(&self) -> Vec<&'static Status> {
        filter(&self.query, self.category)
    }
}

#[cfg(test)]
mod tests;
