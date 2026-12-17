//! The table, one file for the rows of each category.

use crate::Status;

mod client_error;
mod informational;
mod redirection;
mod server_error;
mod success;

/// The rows of each category, in the order of the table.
pub(crate) const GROUPS: [&[Status]; 5] = [
    informational::ROWS,
    success::ROWS,
    redirection::ROWS,
    client_error::ROWS,
    server_error::ROWS,
];
