//! Is an operator as the file writes it.

use operators::rule::Operator;
use serde::Deserialize;

/// An operator as the file writes it: one word for each operator of the operators crate's closed set.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatorWord {
    /// `equal`.
    Equal,
    /// `not_equal`.
    NotEqual,
    /// `less_than`.
    LessThan,
    /// `less_than_or_equal`.
    LessThanOrEqual,
    /// `greater_than`.
    GreaterThan,
    /// `greater_than_or_equal`.
    GreaterThanOrEqual,
    /// `between`.
    Between,
    /// `overlaps`.
    Overlaps,
    /// `disjoint`.
    Disjoint,
    /// `contains`.
    Contains,
    /// `adjacent`.
    Adjacent,
    /// `implies`.
    Implies,
}

impl OperatorWord {
    /// The operator the word names.
    #[must_use]
    pub const fn operator(&self) -> Operator {
        match self {
            Self::Equal => Operator::Equal,
            Self::NotEqual => Operator::NotEqual,
            Self::LessThan => Operator::LessThan,
            Self::LessThanOrEqual => Operator::LessThanOrEqual,
            Self::GreaterThan => Operator::GreaterThan,
            Self::GreaterThanOrEqual => Operator::GreaterThanOrEqual,
            Self::Between => Operator::Between,
            Self::Overlaps => Operator::Overlaps,
            Self::Disjoint => Operator::Disjoint,
            Self::Contains => Operator::Contains,
            Self::Adjacent => Operator::Adjacent,
            Self::Implies => Operator::Implies,
        }
    }
}
