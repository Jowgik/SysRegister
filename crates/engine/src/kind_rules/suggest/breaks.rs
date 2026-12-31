//! What breaks one unit or node against the version moved to.

use crate::kind_rules::suggest::limit::Limit;
use crate::kind_rules::suggest::said::Said;
use base::id::Uuid;
use operators::refusal::Refusal as OperatorRefusal;
use unit::refusal::Refusal as KindRefusal;

/// What breaks one unit or node against the version moved to, or against the end of its kind, and so what to change. One case for each
/// cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Breaks {
    /// A unit stands in a state the version moved to does not name. `named` is every state the version names; `reachable` is the
    /// named states a step of the version left, or of the version moved to, takes the unit to from where it stands.
    StateNotNamed {
        /// The attribute the unit states its state by.
        attribute: Uuid,
        /// The state the unit stands in.
        state: Said,
        /// Every state the version moved to names.
        named: Vec<String>,
        /// The states among them that one step takes the unit to.
        reachable: Vec<String>,
    },
    /// A node stands in a state the version moved to does not name for its nodes.
    NodeStateNotNamed {
        /// The attribute the node states its state by.
        attribute: Uuid,
        /// The state the node stands in.
        state: Said,
        /// Every state the version names for its nodes.
        named: Vec<String>,
    },
    /// A member of a node stands in a state the version moved to does not name for its members.
    MemberStateNotNamed {
        /// The member.
        member: Uuid,
        /// The state the member stands in.
        state: Said,
        /// Every state the version names for its members.
        named: Vec<String>,
    },
    /// A node holds a number of members in one state that the version moved to does not allow for a node in its state.
    NodeHoldsOutsideLimit {
        /// The state the node stands in.
        node_state: String,
        /// The state of the members counted.
        member_state: String,
        /// How many such members the node holds.
        held: usize,
        /// The limit the version moved to declares.
        limit: Limit,
    },
    /// A member is in a number of nodes of one state that the version moved to does not allow for a member in its state.
    MemberInOutsideLimit {
        /// The member.
        member: Uuid,
        /// The state of the nodes counted.
        node_state: String,
        /// The state the member stands in.
        member_state: String,
        /// How many such nodes the member is in.
        held: usize,
        /// The limit the version moved to declares.
        limit: Limit,
    },
    /// Two of the nodes hold one pair of members, which the version moved to allows once.
    PairRepeated,
    /// Two of the nodes hold exactly the same members, which the version moved to refuses.
    NodesAlike,
    /// A rule the version moved to declares over a node and its members does not hold, or cannot be read: the operators' refusal.
    RuleNotHeld(OperatorRefusal),
    /// A unit holds a value of the fact `attribute` that another unit of the kind holds under the version moved to, which declares
    /// it unique: the value is named only by its attribute, never by its value.
    FactValueRepeated {
        /// The attribute the two units hold one value of.
        attribute: Uuid,
    },
    /// The version moved to refuses the node with a refusal of its own that no finer case of this enum names: the refusal, whole, with its code.
    Refused(KindRefusal),
    /// The act starts or changes the unit or node, whose kind is retired on the wall (design.md 4.7); or, for the act itself, named by its
    /// transaction, the kind it calls, is caused by or ends is.
    KindRetired {
        /// The kind's name.
        kind: String,
        /// When it retired, in microseconds.
        at: i64,
    },
}
