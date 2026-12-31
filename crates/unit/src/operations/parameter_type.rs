//! What a parameter of an operation is typed by.

use crate::refusal::Refusal;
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

/// What types an optional parameter or a list's field, as a body numbers it. A parameter every call gives has no such number: a body
/// holds the fact parameters and the unit parameters as two lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeCase {
    /// `ParameterType::Fact`, its fact type following.
    Fact,
    /// `ParameterType::Unit`, its kind following.
    Unit,
}

base::numbered!(TypeCase, number, Refusal::BodyMalformed, Fact = 1, Unit = 2);
