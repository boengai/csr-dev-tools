//! The `2xx Success` rows of the table.

use crate::{Category, Status};

pub(super) const ROWS: &[Status] = &[
    Status {
        category: Category::Success,
        code: 200,
        name: "OK",
        description: "The request has succeeded.",
        use_case: "Standard successful GET/POST response",
    },
    Status {
        category: Category::Success,
        code: 201,
        name: "Created",
        description: "The request has been fulfilled and a new resource has been created.",
        use_case: "After successful POST creating a resource",
    },
    Status {
        category: Category::Success,
        code: 202,
        name: "Accepted",
        description: "The request has been accepted for processing, but processing is not complete.",
        use_case: "Async job queued for background processing",
    },
    Status {
        category: Category::Success,
        code: 203,
        name: "Non-Authoritative Information",
        description: "The returned metadata is not from the origin server but a local or third-party copy.",
        use_case: "Proxy returning modified headers",
    },
    Status {
        category: Category::Success,
        code: 204,
        name: "No Content",
        description: "The server successfully processed the request but is not returning any content.",
        use_case: "Successful DELETE or PUT with no response body",
    },
    Status {
        category: Category::Success,
        code: 205,
        name: "Reset Content",
        description: "The server successfully processed the request and asks the client to reset the document view.",
        use_case: "Form submission — clear the form after success",
    },
    Status {
        category: Category::Success,
        code: 206,
        name: "Partial Content",
        description: "The server is delivering only part of the resource due to a range header.",
        use_case: "Video streaming, resumable downloads",
    },
    Status {
        category: Category::Success,
        code: 207,
        name: "Multi-Status",
        description: "Conveys information about multiple resources where multiple status codes might be appropriate.",
        use_case: "WebDAV batch operations with mixed results",
    },
    Status {
        category: Category::Success,
        code: 208,
        name: "Already Reported",
        description: "Used inside a DAV:propstat element to avoid enumerating members repeatedly.",
        use_case: "WebDAV binding members already listed",
    },
    Status {
        category: Category::Success,
        code: 226,
        name: "IM Used",
        description: "The server has fulfilled a GET request and the response is a representation of one or more instance-manipulations.",
        use_case: "Delta encoding — sending only changes",
    },
];
