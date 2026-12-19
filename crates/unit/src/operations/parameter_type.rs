//! What a parameter of an operation is typed by.

use base::fact::FactType;

/// What a parameter of an operation is typed by: a fact type, or a unit of a named unit kind. A sealed pair of cases, matched
/// exhaustively wherever it is read. A unit parameter holds the id of an existing unit of that kind in a call; the id is never a fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterType {
    /// A fact's value of this type.
    Fact(FactType),
    /// An existing unit of the unit kind of this name.
    Unit(String),
}
