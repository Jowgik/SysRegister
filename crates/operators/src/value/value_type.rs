//! The types an operand has.

use base::fact::FactType;

/// The types an operand has: the types of a fact (`base::fact::FactType`, their one home), an id, and the two spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueType {
    /// A fact's type.
    Fact(FactType),
    /// An id.
    Id,
    /// A span of time.
    TimeSpan,
    /// A span of amounts.
    AmountSpan,
}
