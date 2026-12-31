//! Which spans an operand is made of.

use crate::refusal::Refusal;

/// Which spans an operand is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpanType {
    /// Two facts of time.
    Time,
    /// Two facts of amount.
    Amount,
}

base::numbered!(SpanType, number, Refusal::SpanTypeUnknown | SentSpanTypeUnknown, Time = 1, Amount = 2);
