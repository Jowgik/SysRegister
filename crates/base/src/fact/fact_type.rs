//! The types of a fact's value.

use crate::refusal::Refusal;

/// The seven types of a fact's value, numbered once, here (founder-rulings.md#atoms-and-units: "add number."; the seventh,
/// a decimal, docs/research/decimal-facts.md). The one number
/// table: the record, the declarations and every atom that holds a fact read a type from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactType {
    /// A moment, such as an invoice date.
    Time,
    /// A quantity in whole minor units.
    Amount,
    /// A yes or no.
    YesNo,
    /// Text.
    Text,
    /// Bytes.
    Bytes,
    /// A whole number.
    Number,
    /// An exact decimal: whole units and a scale.
    Decimal,
}

crate::numbered!(FactType, number, Refusal::FactTypeUnknown, Time = 1, Amount = 2, YesNo = 3, Text = 4, Bytes = 5, Number = 6, Decimal = 7);
