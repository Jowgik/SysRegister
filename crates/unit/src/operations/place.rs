//! Where a unit of an expanded step is.

use base::id::Uuid;

/// Where a unit of an expanded step is: a unit an earlier step of the call makes, named, or an existing unit the caller handed in as the
/// argument of a unit parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The unit an earlier step makes under this name.
    Made(String),
    /// The existing unit a unit parameter's argument names.
    Held(Uuid),
}
