//! The values a yes/no declaration allows.

use super::span::Span;
use crate::declaration::refusal::FactRefusal as Refusal;

/// The values a yes/no declaration allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Allowed {
    /// Only no.
    No,
    /// Only yes.
    Yes,
    /// Yes or no.
    Either,
}

impl Allowed {
    /// The allowed values stated or stored as a span over no (0) and yes (1): the one case whose span it is, read by one match
    /// over the spans `span` gives, so no list of the cases is searched.
    pub(super) fn of(least: i64, most: i64) -> Result<Self, Refusal> {
        let span = Span::of(least, most)?;
        match (Bound::from_number(span.least)?, Bound::from_number(span.most)?) {
            (Bound::No, Bound::No) => Ok(Self::No),
            (Bound::Yes, Bound::Yes) => Ok(Self::Yes),
            (Bound::No, Bound::Yes) => Ok(Self::Either),
            (Bound::Yes, Bound::No) => Err(Refusal::LimitOutOfType),
        }
    }
}

/// An end of a yes/no span: no (0) or yes (1). Any other number is no end of a yes/no span (`LimitOutOfType`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    /// No.
    No,
    /// Yes.
    Yes,
}

base::numbered!(Bound, number, Refusal::LimitOutOfType, No = 0, Yes = 1);

impl Allowed {
    /// The span over no (0) and yes (1), as the store takes it: each end the number of its `Bound`.
    pub(super) const fn span(&self) -> (i64, i64) {
        match self {
            Self::No => (Bound::No.number(), Bound::No.number()),
            Self::Yes => (Bound::Yes.number(), Bound::Yes.number()),
            Self::Either => (Bound::No.number(), Bound::Yes.number()),
        }
    }
}
