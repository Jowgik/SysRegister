//! The class of a refusal: what kind of answer it is. Each code names its class on its own line of the table (`every_code!`).

/// The class of a refusal. It holds no HTTP status: the contract crate gives each class its own, in one place
/// (`contract::refusal::Answered::status`), whichever server answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalClass {
    /// The request's bytes, fields or path are not what the route takes.
    Malformed,
    /// An order to a host or to the control plane carries no proof that holds.
    Unproven,
    /// The request's proof, authority or token does not hold.
    Forbidden,
    /// The product an order names is closed.
    Closed,
    /// An order's body is longer than the control plane reads.
    TooLong,
    /// A host did not answer the control plane within the deadline of an order.
    Silent,
    /// The request's body was not sent whole within the read deadline.
    Slow,
    /// The gate asks the caller to come again: no room, a wake past its deadline or one that failed.
    Unavailable,
    /// The wall holds no record of the id or name the request gives.
    Unknown,
    /// An upstream answer could not be read.
    Upstream,
    /// The request is refused by the record's rules: a conflict, a stopped product, an ended key.
    Refused,
    /// The key asked more requests in this second than its environment allows.
    Rate,
    /// The product's database is at or over its cap.
    Storage,
    /// The front or the engine failed while it served the request, or a stored row was changed outside the engine.
    Internal,
}

impl RefusalClass {
    /// The class word the reply body's `class` field carries.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::Unproven => "unproven",
            Self::Forbidden => "forbidden",
            Self::Closed => "closed",
            Self::TooLong => "too_long",
            Self::Silent => "silent",
            Self::Slow => "slow",
            Self::Unavailable => "unavailable",
            Self::Unknown => "unknown",
            Self::Upstream => "upstream",
            Self::Refused => "refused",
            Self::Rate => "rate",
            Self::Storage => "storage",
            Self::Internal => "internal",
        }
    }
}
