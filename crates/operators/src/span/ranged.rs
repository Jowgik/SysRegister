//! The operators of two spans of one type.

use crate::compare::Equatable;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use std::cmp::Ordering;

/// A type the span operators are defined for: its start and its end, and the operators, its own.
pub trait Ranged: Equatable + Clone {
    /// The first moment or amount the span holds.
    fn start(&self) -> i64;
    /// The first moment or amount past the span.
    fn end(&self) -> i64;

    /// A span's start and end, each already through its type's parser, held to the one rule of every span: the end is after
    /// the start, so no span is empty or backwards.
    ///
    /// # Errors
    /// `SpanNotAscending` when `end` is not after `start`.
    fn ascending(start: i64, end: i64) -> Result<(i64, i64), Refusal>
    where
        Self: Sized,
    {
        match start.cmp(&end) {
            Ordering::Less => Ok((start, end)),
            Ordering::Equal | Ordering::Greater => Err(Refusal::SpanNotAscending),
        }
    }

    /// The two spans share at least one moment or amount.
    fn overlaps(&self, other: &Self) -> Outcome {
        match (self.start().cmp(&other.end()), other.start().cmp(&self.end())) {
            (Ordering::Less, Ordering::Less) => Outcome::Holds,
            (Ordering::Equal | Ordering::Greater, Ordering::Less | Ordering::Equal | Ordering::Greater) | (Ordering::Less, Ordering::Equal | Ordering::Greater) => Outcome::Refused(Refusal::MustOverlap),
        }
    }

    /// The two spans share nothing: the pair `overlaps` refuses.
    fn disjoint(&self, other: &Self) -> Outcome {
        match self.overlaps(other) {
            Outcome::Holds => Outcome::Refused(Refusal::MustBeDisjoint),
            Outcome::Refused(_overlap_refused) => Outcome::Holds,
        }
    }

    /// The left span holds the whole right span.
    fn contains(&self, other: &Self) -> Outcome {
        match (self.start().cmp(&other.start()), other.end().cmp(&self.end())) {
            (Ordering::Less | Ordering::Equal, Ordering::Less | Ordering::Equal) => Outcome::Holds,
            (Ordering::Greater, Ordering::Less | Ordering::Equal | Ordering::Greater) | (Ordering::Less | Ordering::Equal, Ordering::Greater) => Outcome::Refused(Refusal::MustContain),
        }
    }

    /// The span holds the point: at its start or after it, before its end.
    fn contains_point(&self, point: i64) -> Outcome {
        match (self.start().cmp(&point), point.cmp(&self.end())) {
            (Ordering::Less | Ordering::Equal, Ordering::Less) => Outcome::Holds,
            (Ordering::Greater, Ordering::Less | Ordering::Equal | Ordering::Greater) | (Ordering::Less | Ordering::Equal, Ordering::Equal | Ordering::Greater) => Outcome::Refused(Refusal::MustContain),
        }
    }

    /// One span ends where the other starts, with no gap and no overlap.
    fn adjacent(&self, other: &Self) -> Outcome {
        match (self.end().cmp(&other.start()), other.end().cmp(&self.start())) {
            (Ordering::Equal, Ordering::Less | Ordering::Equal | Ordering::Greater) | (Ordering::Less | Ordering::Greater, Ordering::Equal) => Outcome::Holds,
            (Ordering::Less | Ordering::Greater, Ordering::Less | Ordering::Greater) => Outcome::Refused(Refusal::MustBeAdjacent),
        }
    }

    /// No two spans of a node's members overlap, whatever order they are given in. The spans are sorted by start on a copy, so
    /// no member is changed, and then only neighbours need meeting: if a span overlaps a later one, it overlaps the next in order.
    fn no_two_overlap(members: &[Self]) -> Outcome {
        let mut ordered = members.to_vec();
        ordered.sort_by_key(|span| (span.start(), span.end()));
        for pair in ordered.windows(2) {
            if let [first, second] = pair
                && !matches!(first.overlaps(second), Outcome::Holds)
            {
                return Outcome::Refused(Refusal::MembersOverlap);
            }
        }
        Outcome::Holds
    }

    /// How two spans stand by their ends, start first: equal only when both ends are, the one equality of a span (`Equatable`).
    fn cmp_ends(&self, other: &Self) -> Ordering {
        (self.start(), self.end()).cmp(&(other.start(), other.end()))
    }
}
