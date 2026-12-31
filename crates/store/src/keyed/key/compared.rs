//! How a fact's value is compared.

use base::fact::FactType;

/// How a fact's value is held to a test and put in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A time, an amount or a number: by the signed whole number its 8 bytes hold.
    Whole,
    /// A yes or no: by its one byte.
    Flag,
    /// A text: by its bytes, which are its UTF-8, so by the order a string has in Rust.
    Words,
}

impl Key {
    /// The key of a fact type, none for bytes and a decimal, whose values no filter or order names.
    #[must_use]
    pub const fn of(fact_type: &FactType) -> Option<Self> {
        match fact_type {
            FactType::Time | FactType::Amount | FactType::Number => Some(Self::Whole),
            FactType::YesNo => Some(Self::Flag),
            FactType::Text => Some(Self::Words),
            FactType::Bytes | FactType::Decimal => None,
        }
    }
}
