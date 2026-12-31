//! One step of a call, expanded.

use crate::operations::joins::Joins;
use crate::operations::place::Place;
use action::operation::Operation as Primitive;
use base::fact::FactValue;
use base::id::Uuid;

/// One step of a call, expanded: the step's parts with each parameter replaced by the call's argument for it. A name a step makes is
/// one name in its scope: the call itself, one item of an `each`, or one nested call, each a scope of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// A unit made, named `unit`, under `kind`, stating each fact.
    Start {
        /// The scope the name is of.
        scope: usize,
        /// The name later parts call the unit by.
        unit: String,
        /// The unit kind.
        kind: String,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// `members` join the node `into`: one begun with them, the first of them its first member, or one that stands.
    Join {
        /// The node.
        into: Joins,
        /// The units that join, in order.
        members: Vec<Place>,
    },
    /// `minor` of `measure` moves from the unit `from` to the unit `to`.
    Path {
        /// The measure.
        measure: Uuid,
        /// The amount, in whole minor units.
        minor: i64,
        /// The unit it leaves.
        from: Place,
        /// The unit it reaches.
        to: Place,
    },
    /// The unit `unit` states each fact.
    State {
        /// The unit.
        unit: Place,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// The unit `unit` takes back each fact.
    Retract {
        /// The unit.
        unit: Place,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// The unit `unit` leaves the node an earlier part began under the name `node`.
    Leave {
        /// The unit.
        unit: Place,
        /// The scope the node's name is of.
        scope: usize,
        /// The name of the node.
        node: String,
    },
}

impl Part {
    /// The primitive the part is.
    #[must_use]
    pub const fn primitive(&self) -> Primitive {
        match self {
            Self::Start { .. } => Primitive::Start,
            Self::Join { .. } => Primitive::Join,
            Self::Path { .. } => Primitive::Move,
            Self::State { .. } => Primitive::State,
            Self::Retract { .. } => Primitive::Retract,
            Self::Leave { .. } => Primitive::Leave,
        }
    }

    /// The primitives whose grants the part needs when it is an act's own, as a mixed act of the same parts needs them: the part's own,
    /// and State for a node begun stating facts, since a node's fact is stated by State however the act states it.
    #[must_use]
    pub const fn needs(&self) -> &'static [Primitive] {
        match self {
            Self::Start { .. } => &[Primitive::Start],
            Self::Join { into: Joins::Standing(_), .. } => &[Primitive::Join],
            Self::Join { into: Joins::Begun { facts, .. }, .. } if facts.is_empty() => &[Primitive::Join],
            Self::Join { into: Joins::Begun { .. }, .. } => &[Primitive::Join, Primitive::State],
            Self::Path { .. } => &[Primitive::Move],
            Self::State { .. } => &[Primitive::State],
            Self::Retract { .. } => &[Primitive::Retract],
            Self::Leave { .. } => &[Primitive::Leave],
        }
    }
}
