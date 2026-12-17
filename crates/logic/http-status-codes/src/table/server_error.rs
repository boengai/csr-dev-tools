//! The `5xx Server Error` rows of the table.

use crate::{Category, Status};

pub(super) const ROWS: &[Status] = &[
    Status {
        category: Category::ServerError,
        code: 500,
        name: "Internal Server Error",
        description: "The server encountered an unexpected condition.",
        use_case: "Unhandled exception, bug in server code",
    },
    Status {
        category: Category::ServerError,
        code: 501,
        name: "Not Implemented",
        description: "The server does not support the functionality required to fulfill the request.",
        use_case: "Server does not recognize the HTTP method",
    },
    Status {
        category: Category::ServerError,
        code: 502,
        name: "Bad Gateway",
        description: "The server received an invalid response from an upstream server.",
        use_case: "Reverse proxy cannot reach backend",
    },
    Status {
        category: Category::ServerError,
        code: 503,
        name: "Service Unavailable",
        description: "The server is not ready to handle the request.",
        use_case: "Server overloaded, maintenance mode",
    },
    Status {
        category: Category::ServerError,
        code: 504,
        name: "Gateway Timeout",
        description: "The server did not receive a timely response from an upstream server.",
        use_case: "Backend took too long to respond",
    },
    Status {
        category: Category::ServerError,
        code: 505,
        name: "HTTP Version Not Supported",
        description: "The server does not support the HTTP protocol version used in the request.",
        use_case: "Client using unsupported HTTP version",
    },
    Status {
        category: Category::ServerError,
        code: 506,
        name: "Variant Also Negotiates",
        description: "The server has an internal configuration error during content negotiation.",
        use_case: "Circular reference in transparent content negotiation",
    },
    Status {
        category: Category::ServerError,
        code: 507,
        name: "Insufficient Storage",
        description: "The server cannot store the representation needed to complete the request.",
        use_case: "WebDAV server out of disk space",
    },
    Status {
        category: Category::ServerError,
        code: 508,
        name: "Loop Detected",
        description: "The server detected an infinite loop while processing the request.",
        use_case: "WebDAV infinite binding loop",
    },
    Status {
        category: Category::ServerError,
        code: 510,
        name: "Not Extended",
        description: "Further extensions to the request are required for the server to fulfill it.",
        use_case: "Missing required HTTP extension",
    },
    Status {
        category: Category::ServerError,
        code: 511,
        name: "Network Authentication Required",
        description: "The client needs to authenticate to gain network access.",
        use_case: "Captive portal (hotel/airport WiFi login)",
    },
];
