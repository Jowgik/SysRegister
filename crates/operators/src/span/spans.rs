//! What a span is.

use super::ranged::Ranged;
use crate::compare::Equatable;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use base::{amount, time};

/// Each span type, its door and its operators written once: `$span` holds its start and end, sealed, and takes them each through
/// `$parse`, the one parser of its point; its operators are `Ranged`'s. Two types, so a span of time never meets a span of amounts,
/// from one shape.
macro_rules! spans {
    ($(#[doc = $what:literal] $span:ident by $parse:path, $refused:literal;)+) => {
        $(
            #[doc = $what]
            #[derive(Debug, Clone, PartialEq, Eq, Hash)]
            pub struct $span {
                start: i64,
                end: i64,
            }

            impl $span {
                /// The span from `start` to `end`, each through the one parser of its point.
                ///
                /// # Errors
                #[doc = $refused]
                pub fn new(start: i64, end: i64) -> Result<Self, Refusal> {
                    let (start, end) = Self::ascending($parse(start).map_err(Refusal::Unit)?, $parse(end).map_err(Refusal::Unit)?)?;
                    Ok(Self { start, end })
                }
            }

            impl Equatable for $span {
                fn equal(&self, other: &Self) -> Outcome {
                    Outcome::equal(self.cmp_ends(other))
                }
            }

            impl Ranged for $span {
                fn start(&self) -> i64 {
                    self.start
                }
                fn end(&self) -> i64 {
                    self.end
                }
            }
        )+
    };
}

spans! {
    /// A span of time, in microseconds since 1970: from `start` up to, not including, `end`.
    TimeSpan by time::parse, "`Unit(TimeBeforeEpoch)` for a time before 1970; `SpanNotAscending` when `end` is not after `start`.";
    /// A span of amounts in minor units: from `start` up to, not including, `end`.
    AmountSpan by amount::parse_minor, "`Unit(AmountOutOfRange)` for the lowest i64; `SpanNotAscending` when `end` is not above `start`.";
}
