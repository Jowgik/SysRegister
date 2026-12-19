//! The use of a key's limit a proven request made.

/// The use of a key's limit a proven request made in its second.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Used {
    /// The request is within the limit: the key's requests in the second, this one counted, and the limit.
    Within {
        /// The key's requests in the second, this one counted.
        count: u32,
        /// Requests a second the key's environment allows.
        limit: u32,
    },
    /// The key had made its limit in the second: the request is refused.
    Over {
        /// Requests a second the key's environment allows.
        limit: u32,
    },
}
