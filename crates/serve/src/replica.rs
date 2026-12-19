//! What can be done to a replay's database.

/// What is done to a replay's database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replica {
    /// The database is made, empty.
    Made,
    /// The database is taken away.
    Gone,
}
