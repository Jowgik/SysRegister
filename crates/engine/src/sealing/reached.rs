//! What a table's rows hang on.

/// What a table's rows hang on, so a commit finds them: the key its rows carry.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reached {
    /// The commit's transaction.
    Transaction,
    /// The transaction's trigger.
    Trigger,
    /// The actions the transaction made.
    Action,
    /// The acts' nodes.
    Node,
    /// A repeat's trigger: a repeat's row is reached by its own block, never by an act's.
    Repeat,
}
