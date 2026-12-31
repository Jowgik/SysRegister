//! One bound step of an expansion.

use crate::operations::node_name::NodeName;
use crate::refusal::Refusal;
use action::operation::Operation as Primitive;
use base::id::Uuid;
use base::text::named;

/// What a step needs, each part named by the one place it comes from. A fact is an attribute the declaration names and the
/// parameter that supplies its value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bound {
    /// A unit is made, named `unit` among the steps, under the kind `kind` (the version the wall holds), stating each fact.
    Start {
        /// The name the later steps call the unit by.
        unit: String,
        /// The unit kind it is made under.
        kind: String,
        /// Each fact's attribute and the parameter that gives its value.
        facts: Vec<(Uuid, String)>,
    },
    /// A node of the membership kind `kind` is begun with `members` (units made by earlier steps), the first of them its first
    /// member, stating each fact.
    Join {
        /// Whether the later steps call the node by a name.
        node: NodeName,
        /// The membership kind the node is begun under.
        kind: String,
        /// The units that join, in order.
        members: Vec<String>,
        /// Each fact's attribute and the parameter that gives its value.
        facts: Vec<(Uuid, String)>,
    },
    /// Value of `measure` moves from the unit `from` to the unit `to` by the amount the parameter `amount` gives.
    Path {
        /// The measure.
        measure: Uuid,
        /// The parameter that gives the amount.
        amount: String,
        /// The unit the amount leaves.
        from: String,
        /// The unit the amount reaches.
        to: String,
    },
    /// The unit `unit` states each fact with the value of its parameter.
    State {
        /// The unit: a unit parameter, or a unit an earlier step makes.
        unit: String,
        /// Each fact's attribute and the parameter that gives its value.
        facts: Vec<(Uuid, String)>,
    },
    /// The unit `unit` takes back each fact, with the value of its parameter.
    Retract {
        /// The unit: a unit parameter, or a unit an earlier step makes.
        unit: String,
        /// Each fact's attribute and the parameter that gives its value.
        facts: Vec<(Uuid, String)>,
    },
    /// The unit `unit` leaves the node an earlier step began under the name `node`.
    Leave {
        /// The unit: a unit parameter, or a unit an earlier step makes.
        unit: String,
        /// The name of the node.
        node: String,
    },
    /// The units `members` join the node the unit parameter `node` hands in, a node that stands (ADR 0020).
    JoinInto {
        /// The unit parameter, typed by the node's membership kind.
        node: String,
        /// The units that join, in order: each a unit parameter, or a unit an earlier step makes.
        members: Vec<String>,
    },
}

/// The case of a step as a stored body numbers it, at whatever level the step stands: the one table of those numbers, read of a step by
/// its own `case` (`step_case.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepCase {
    /// `Bound::Start`.
    Start,
    /// `Bound::Join`, its node not named.
    Join,
    /// `Bound::Path`.
    Path,
    /// `Bound::State`.
    State,
    /// `Bound::Retract`.
    Retract,
    /// `Bound::Leave`.
    Leave,
    /// `Bound::Join`, its node named.
    JoinNamed,
    /// `Action::Call`.
    Call,
    /// `Once::When`, its action following.
    When,
    /// `Step::Each`, its steps following.
    Each,
    /// `Bound::JoinInto`.
    JoinInto,
}

// A step's number is given once and never moved: 1 to 7 are the primitives every kind stored before ADR 0018 holds.
base::numbered!(StepCase, number, Refusal::BodyMalformed, Start = 1, Join = 2, Path = 3, State = 4, Retract = 5, Leave = 6, JoinNamed = 7, Call = 8, When = 9, Each = 10, JoinInto = 11);

/// Each fact with its parameter named.
fn bound_facts(facts: &[(Uuid, &str)]) -> Result<Vec<(Uuid, String)>, Refusal> {
    let mut kept = Vec::with_capacity(facts.len());
    for (attribute, parameter) in facts {
        kept.push((*attribute, named(parameter)?));
    }
    Ok(kept)
}

/// The members of a step that joins units, each named: `first`, then `others` in order, so a join has one at least.
fn members_named(first: &str, others: &[&str]) -> Result<Vec<String>, Refusal> {
    let mut members = vec![named(first)?];
    for other in others {
        members.push(named(other)?);
    }
    Ok(members)
}

impl Bound {
    /// A step that makes the unit `unit` under the kind `kind`, stating each fact with the value of its parameter. The unit's two sides
    /// and its first state are its kind's.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn start(unit: &str, kind: &str, facts: &[(Uuid, &str)]) -> Result<Self, Refusal> {
        let facts = bound_facts(facts)?;
        Ok(Self::Start { unit: named(unit)?, kind: named(kind)?, facts })
    }

    /// A step that begins a node of the membership kind `kind`, the unit `first` its first member and `others` joining it, stating each
    /// fact with the value of its parameter.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn join(kind: &str, first: &str, others: &[&str], facts: &[(Uuid, &str)]) -> Result<Self, Refusal> {
        Self::joining(NodeName::Unnamed, kind, first, others, facts)
    }

    /// The one maker of a Join step, its node named or not.
    fn joining(node: NodeName, kind: &str, first: &str, others: &[&str], facts: &[(Uuid, &str)]) -> Result<Self, Refusal> {
        let facts = bound_facts(facts)?;
        let members = members_named(first, others)?;
        Ok(Self::Join { node, kind: named(kind)?, members, facts })
    }

    /// A step by which the unit `first`, and `others` after it, join the node the unit parameter `node` hands in: a node that stands.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn join_into(node: &str, first: &str, others: &[&str]) -> Result<Self, Refusal> {
        Ok(Self::JoinInto { node: named(node)?, members: members_named(first, others)? })
    }

    /// As `join`, the node named `node` so that a later step can name it (a Leave).
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn join_named(node: &str, kind: &str, first: &str, others: &[&str], facts: &[(Uuid, &str)]) -> Result<Self, Refusal> {
        Self::joining(NodeName::Named(named(node)?), kind, first, others, facts)
    }

    /// A step that moves `measure` from the unit `from` to the unit `to` by the amount the parameter `amount` gives.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn path(measure: Uuid, amount: &str, from: &str, to: &str) -> Result<Self, Refusal> {
        Ok(Self::Path { measure, amount: named(amount)?, from: named(from)?, to: named(to)? })
    }

    /// A step that states each fact on the unit `unit`, with the value of its parameter.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn state(unit: &str, facts: &[(Uuid, &str)]) -> Result<Self, Refusal> {
        let facts = bound_facts(facts)?;
        Ok(Self::State { unit: named(unit)?, facts })
    }

    /// A step that takes back each fact on the unit `unit`, with the value of its parameter.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn retract(unit: &str, facts: &[(Uuid, &str)]) -> Result<Self, Refusal> {
        let facts = bound_facts(facts)?;
        Ok(Self::Retract { unit: named(unit)?, facts })
    }

    /// A step by which the unit `unit` leaves the node an earlier step began under the name `node` (`join_named`).
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn leave(unit: &str, node: &str) -> Result<Self, Refusal> {
        Ok(Self::Leave { unit: named(unit)?, node: named(node)? })
    }

    /// The primitive the step calls.
    #[must_use]
    pub const fn operation(&self) -> Primitive {
        match self {
            Bound::Start { .. } => Primitive::Start,
            Bound::Join { .. } | Bound::JoinInto { .. } => Primitive::Join,
            Bound::Path { .. } => Primitive::Move,
            Bound::State { .. } => Primitive::State,
            Bound::Retract { .. } => Primitive::Retract,
            Bound::Leave { .. } => Primitive::Leave,
        }
    }

    /// The facts the step states or takes back, each attribute with the parameter that gives its value; a path, a leave and a join of a
    /// node that stands have none.
    #[must_use]
    pub fn facts(&self) -> &[(Uuid, String)] {
        match self {
            Bound::Start { facts, .. } | Bound::Join { facts, .. } | Bound::State { facts, .. } | Bound::Retract { facts, .. } => facts,
            Bound::Path { .. } | Bound::Leave { .. } | Bound::JoinInto { .. } => &[],
        }
    }

    /// The parameters the step reads, in order: derived from what it binds, never held beside it.
    #[must_use]
    pub fn uses(&self) -> Vec<&str> {
        match self {
            Bound::Start { .. } | Bound::Join { .. } | Bound::State { .. } | Bound::Retract { .. } | Bound::Leave { .. } | Bound::JoinInto { .. } => {
                self.facts().iter().map(|(_attribute, parameter)| parameter.as_str()).collect()
            }
            Bound::Path { amount, .. } => vec![amount.as_str()],
        }
    }
}
