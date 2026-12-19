//! One step of a call, expanded.

use crate::operations::node_name::NodeName;
use crate::operations::place::Place;
use base::fact::FactValue;
use base::id::Uuid;

/// One step of a call, expanded: the step's parts with each parameter replaced by the call's argument for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// A unit made, named `unit`, under `kind`, stating each fact.
    Start {
        /// The name later parts call the unit by.
        unit: String,
        /// The unit kind.
        kind: String,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// A node begun under `kind` with `members`, the first of them its first member, stating each fact.
    Join {
        /// Whether later parts call the node by a name.
        node: NodeName,
        /// The membership kind.
        kind: String,
        /// The units that join, in order.
        members: Vec<Place>,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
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
    /// The existing unit `unit` states each fact.
    State {
        /// The unit.
        unit: Uuid,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// The existing unit `unit` takes back each fact.
    Retract {
        /// The unit.
        unit: Uuid,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// The existing unit `unit` leaves the node an earlier part began under the name `node`.
    Leave {
        /// The unit.
        unit: Uuid,
        /// The name of the node.
        node: String,
    },
}
