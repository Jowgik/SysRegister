//! A query's parts as the store's keyed page holds them.

use super::scalar::Scalar;
use super::test::Test;
use contract::refusal::Refusal;
use std::ops::Bound;
use store::keyed::page::{Place, Scalar as KeyScalar, Test as KeyTest, Unkeyed};

impl Test {
    /// The test as the store's keyed page holds it: an equal of any type, and the ranges of a whole number, each bound included,
    /// excluded or none.
    ///
    /// # Errors
    /// `QueryValueWrong` for a range over a yes or no or a text, which `tests_of` refuses before any test is made.
    pub(super) fn keyed(&self) -> Result<KeyTest, Refusal> {
        let whole = |low: Bound<i64>, high: Bound<i64>| KeyTest::Whole { low, high };
        Ok(match self {
            Self::Eq(Scalar::Whole(value)) => whole(Bound::Included(*value), Bound::Included(*value)),
            Self::Eq(Scalar::Flag(flag)) => KeyTest::Flag(*flag),
            Self::Eq(Scalar::Words(words)) => KeyTest::Words(words.clone()),
            Self::Below(Scalar::Whole(value)) => whole(Bound::Unbounded, Bound::Excluded(*value)),
            Self::AtMost(Scalar::Whole(value)) => whole(Bound::Unbounded, Bound::Included(*value)),
            Self::Above(Scalar::Whole(value)) => whole(Bound::Excluded(*value), Bound::Unbounded),
            Self::AtLeast(Scalar::Whole(value)) => whole(Bound::Included(*value), Bound::Unbounded),
            Self::Between(Scalar::Whole(low), Scalar::Whole(high)) => whole(Bound::Included(*low), Bound::Included(*high)),
            Self::Below(Scalar::Flag(_) | Scalar::Words(_))
            | Self::AtMost(Scalar::Flag(_) | Scalar::Words(_))
            | Self::Above(Scalar::Flag(_) | Scalar::Words(_))
            | Self::AtLeast(Scalar::Flag(_) | Scalar::Words(_))
            | Self::Between(Scalar::Flag(_) | Scalar::Words(_), _)
            | Self::Between(Scalar::Whole(_), Scalar::Flag(_) | Scalar::Words(_)) => return Err(Refusal::QueryValueWrong),
        })
    }
}

impl Scalar {
    /// The value as the store's keyed page holds a cursor's value.
    fn keyed(&self) -> KeyScalar {
        match self {
            Self::Whole(whole) => KeyScalar::Whole(*whole),
            Self::Flag(flag) => KeyScalar::Flag(*flag),
            Self::Words(words) => KeyScalar::Words(words.clone()),
        }
    }
}

/// Why the store cannot make a page of a query, as the query's own refusal: an order by bytes or a decimal names no value order, and a
/// cursor that does not stand where the query's order does was not made by this query.
pub(crate) const fn unkeyed(why: &Unkeyed) -> Refusal {
    match why {
        Unkeyed::SizeNone => Refusal::QueryLimitOutside,
        Unkeyed::OrderNotKeyed => Refusal::QueryValueWrong,
        Unkeyed::CursorWithoutOrder | Unkeyed::CursorValueWrong => Refusal::QueryCursorUnread,
    }
}

/// Where a cursor stands on the page: at the ordered fact's value, or on a unit that holds none (and on every unit of a page with no
/// order).
pub(super) fn place(value: Option<&Scalar>) -> Place {
    match value {
        Some(held) => Place::Held(held.keyed()),
        None => Place::Lacking,
    }
}
