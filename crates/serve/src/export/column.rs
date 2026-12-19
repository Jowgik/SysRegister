//! What one fact column holds.

use base::fact::FactType;

/// What one fact column holds: values of one fact type, or of several, each then as the engine's encoding of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Column {
    /// Every value is of this type.
    Typed(FactType),
    /// The values are of more than one type.
    Encoded,
}
