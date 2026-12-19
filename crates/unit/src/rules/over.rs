//! What a kind's rules are over.

/// What a kind's rules are over, which decides the one check a rule meets before it is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Over {
    /// The facts of the unit itself (an Entity's, an Agent's): a fact of the unit read is one the kind describes; a fact of a
    /// member is a member kind's, not checked here.
    Unit,
    /// A Membership kind's node: a fact of the node is one the kind declares; a fact of a unit or of one member is refused.
    Node,
    /// An operation's time guards: each reads the act's time.
    Time,
}
