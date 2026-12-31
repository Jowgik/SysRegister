//! Builds the expression of each key.

use crate::keyed::key::compared::Key;
use crate::record::fact::FactColumn;
use base::fact::FactType;
use sea_query::{DynIden, Expr, ExprTrait, Func, SimpleExpr};

/// Whether a fact type's value is at most 8 bytes: a time, an amount, a yes or no and a number are; text, bytes and a decimal are
/// not.
const fn bounded(fact_type: &FactType) -> bool {
    match fact_type {
        FactType::Time | FactType::Amount | FactType::YesNo | FactType::Number => true,
        FactType::Text | FactType::Bytes | FactType::Decimal => false,
    }
}

/// Whether the number is the number of a type whose value is at most 8 bytes.
fn bounded_number(number: i64) -> bool {
    match FactType::from_number(number) {
        Ok(fact_type) => bounded(&fact_type),
        Err(_unnumbered) => false,
    }
}

impl Key {
    /// The bounded key of the facts read as `line`: the value's bytes of a fact whose type holds at most 8, and absent for any other.
    /// The one expression of it, in a statement and in `Self::ordered_lookup`.
    #[must_use]
    pub fn bounded_of(line: &DynIden) -> SimpleExpr {
        let tag = Expr::col((line.clone(), FactColumn::Tag));
        let numbers = (1_i64..).take_while(|number| FactType::from_number(*number).is_ok()).filter(|number| bounded_number(*number));
        Expr::case(tag.is_in(numbers), Expr::col((line.clone(), FactColumn::Value))).into()
    }

    /// The bytes of the facts read as `line`.
    #[must_use]
    pub fn words_of(line: &DynIden) -> SimpleExpr {
        Expr::col((line.clone(), FactColumn::Value))
    }

    /// The equal key of the facts read as `line`: the md5 of the value's bytes, in a statement and in `Self::equal_lookup`.
    #[must_use]
    pub fn equal_of(line: &DynIden) -> SimpleExpr {
        Func::md5(Expr::col((line.clone(), FactColumn::Value))).into()
    }

    /// The key of the facts read as `line`, by this key.
    #[must_use]
    pub fn of_line(&self, line: &DynIden) -> SimpleExpr {
        match self {
            Self::Whole | Self::Flag => Self::bounded_of(line),
            Self::Words => Self::words_of(line),
        }
    }
}
