//! The `3xx Redirection` rows of the table.

use crate::{Category, Status};

pub(super) const ROWS: &[Status] = &[
    Status {
        category: Category::Redirection,
        code: 300,
        name: "Multiple Choices",
        description: "The request has more than one possible response. The user or user agent should choose one.",
        use_case: "Content negotiation — multiple formats available",
    },
    Status {
        category: Category::Redirection,
        code: 301,
        name: "Moved Permanently",
        description: "The resource has been permanently moved to a new URL.",
        use_case: "Domain migration, permanent URL change",
    },
    Status {
        category: Category::Redirection,
        code: 302,
        name: "Found",
        description: "The resource is temporarily located at a different URL.",
        use_case: "Temporary redirect (e.g., login → dashboard)",
    },
    Status {
        category: Category::Redirection,
        code: 303,
        name: "See Other",
        description: "The response can be found at another URI using a GET request.",
        use_case: "Redirect after POST to a GET results page",
    },
    Status {
        category: Category::Redirection,
        code: 304,
        name: "Not Modified",
        description: "The resource has not been modified since the last request.",
        use_case: "Browser cache validation with ETag/If-Modified-Since",
    },
    Status {
        category: Category::Redirection,
        code: 305,
        name: "Use Proxy",
        description: "The requested resource must be accessed through the specified proxy.",
        use_case: "Deprecated — proxy access required",
    },
    Status {
        category: Category::Redirection,
        code: 307,
        name: "Temporary Redirect",
        description: "Temporary redirect that preserves the HTTP method.",
        use_case: "POST redirect that must stay POST",
    },
    Status {
        category: Category::Redirection,
        code: 308,
        name: "Permanent Redirect",
        description: "Permanent redirect that preserves the HTTP method.",
        use_case: "HTTPS migration preserving POST method",
    },
];
