//! The parts of a clause, in the order its stored bytes hold them.

use crate::grant::clause::Clause;
use base::codec::{Part as _, Put as _};
use base::id::Uuid;
use operators::rule::Rule as Guard;
use std::collections::BTreeSet;

/// One part of a clause as its stored bytes hold it. The bytes of a clause are its number and then its parts (`Clause::parts`), so the
/// layout is stated once: `Clauses::encode` writes from it, and the SDKs' writers are made from it (`contract::sdk_scope`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClausePart<'held> {
    /// The name of a kind, as text.
    Name(&'held str),
    /// Attributes: their count, then each once, in the order of their ids.
    Attributes(&'held BTreeSet<Uuid>),
    /// A rule, in the operators crate's own encoding.
    Rule(&'held Guard),
    /// The id of a measure.
    Measure(Uuid),
    /// The most an act moves, in minor units.
    Most(i64),
}

impl ClausePart<'_> {
    /// The part, appended to `out`.
    pub(super) fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Name(name) => out.text(name),
            Self::Attributes(attributes) => {
                out.count(attributes.len());
                for attribute in *attributes {
                    out.id(*attribute);
                }
            }
            Self::Rule(rule) => rule.put(out),
            Self::Measure(measure) => out.id(*measure),
            Self::Most(at_most) => out.number(*at_most),
        }
    }
}

impl Clause {
    /// The clause's parts, in the order its bytes hold them after its number.
    #[must_use]
    pub fn parts(&self) -> Vec<ClausePart<'_>> {
        match self {
            Self::Kind(name) => vec![ClausePart::Name(name)],
            Self::Fields(attributes) => vec![ClausePart::Attributes(attributes)],
            Self::Holds(rule) => vec![ClausePart::Rule(rule)],
            Self::Moves { measure, at_most } => vec![ClausePart::Measure(*measure), ClausePart::Most(*at_most)],
        }
    }
}
