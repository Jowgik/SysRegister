//! What making a login came to.

/// What making a login came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Made {
    /// It was made now.
    New,
    /// The server has one by its name already, and it is as it was.
    There,
}
