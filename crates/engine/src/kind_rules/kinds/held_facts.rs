//! Reads the facts a held kind version describes for its units.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::unit_facts::UnitFacts;
use base::id::Uuid;
use unit::records::{Describes, Stateful};

/// The facts a held kind version describes for its units, in their own trait so a caller that reads no fact set does not take these methods.
pub trait HeldFacts {
    /// The attributes the kind describes for the facts of its units, by its case: an entity's, an agent's and a trigger's units
    /// state facts of the attributes it describes; a membership kind's facts are its nodes' (judged as `Subject::Nodes`) and an
    /// operation and a transaction kind have no units, so their units state no fact of their own (`UnitFacts::NoneOwn`).
    #[must_use]
    fn unit_facts(&self) -> UnitFacts;

    /// The attributes whose facts the kind declares unique among its units, in order (founder, 2026-11-26: "fact is also kind
    /// property"). A record-like kind reads its own declaration; a kind that declares no fact of its own, or whose node facts a
    /// later slice carries (`Membership`), names none here.
    #[must_use]
    fn unique_attributes(&self) -> Vec<Uuid>;

    /// The comparison the kind holds the unique fact of `attribute` by, when it declares it unique (design.md 4.3;
    /// founder-rulings.md, 2026-11-29, "B"): exact or ignoring case, with the folding table pinned in this version. A kind that
    /// declares no such fact names none.
    #[must_use]
    fn unique_comparison(&self, attribute: Uuid) -> Option<unit::unique::Comparison>;
}

impl HeldFacts for Held {
    fn unit_facts(&self) -> UnitFacts {
        match self {
            Self::Entity(kind) => UnitFacts::Described(kind.body().attributes().collect()),
            Self::Agent(kind) => UnitFacts::Described(kind.body().attributes().collect()),
            Self::Trigger(kind) => UnitFacts::Described(kind.body().attributes().collect()),
            Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) => UnitFacts::NoneOwn,
        }
    }

    fn unique_attributes(&self) -> Vec<Uuid> {
        match self {
            Self::Entity(kind) => kind.body().unique_attributes().collect(),
            Self::Agent(kind) => kind.body().unique_attributes().collect(),
            Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => Vec::new(),
        }
    }

    fn unique_comparison(&self, attribute: Uuid) -> Option<unit::unique::Comparison> {
        match self {
            Self::Entity(kind) => kind.body().unique_comparison(attribute),
            Self::Agent(kind) => kind.body().unique_comparison(attribute),
            Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => None,
        }
    }
}
