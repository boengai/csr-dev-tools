//! The `1xx Informational` rows of the table.

use crate::{Category, Status};

pub(super) const ROWS: &[Status] = &[
    Status {
        category: Category::Informational,
        code: 100,
        name: "Continue",
        description: "The server has received the request headers and the client should proceed to send the request body.",
        use_case: "Large file uploads with Expect: 100-continue header",
    },
    Status {
        category: Category::Informational,
        code: 101,
        name: "Switching Protocols",
        description: "The server is switching protocols as requested by the client.",
        use_case: "WebSocket upgrade handshake",
    },
    Status {
        category: Category::Informational,
        code: 102,
        name: "Processing",
        description: "The server has received and is processing the request, but no response is available yet.",
        use_case: "WebDAV long-running operations",
    },
    Status {
        category: Category::Informational,
        code: 103,
        name: "Early Hints",
        description: "Used to return some response headers before the final HTTP message.",
        use_case: "Preloading resources while server prepares response",
    },
];
