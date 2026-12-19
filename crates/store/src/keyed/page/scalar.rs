//! What a test or a cursor holds of a value.

/// What a test or a cursor holds of a value: a whole number (a time, an amount or a number), a yes or no, or a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scalar {
    /// A time, an amount or a number, as its whole number.
    Whole(i64),
    /// A yes or no.
    Flag(bool),
    /// A text.
    Words(String),
}
