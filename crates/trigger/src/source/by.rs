//! By what a kind caused a trigger.

use base::id::Uuid;

/// By what a kind caused a trigger: the time it was due, the time it was due on one node, or the act that applied. A cause's key
/// names its target (ADR 0004): a cause that aims at a node names the node, so two firings of one kind and version at one time
/// aimed at different nodes are two causes, and a firing aimed at one node twice is one cause twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum By {
    /// The due time of a scheduled trigger, in microseconds since 1970.
    Time(i64),
    /// The due time, in microseconds since 1970, of a node: the node the cause aims at is held here, once.
    TimeOn {
        /// The time the node was due.
        due: i64,
        /// The node the cause aims at.
        node: Uuid,
    },
    /// The transaction of the act whose applying caused the trigger.
    Act(Uuid),
    /// The transaction of the act whose applying caused the trigger, and the one unit of that act it is about: a reacting firing is
    /// one act for each unit the act changed, so two firings of one kind and version on one act are two causes.
    ActOn {
        /// The transaction of the act.
        act: Uuid,
        /// The unit the firing is about.
        unit: Uuid,
    },
}
