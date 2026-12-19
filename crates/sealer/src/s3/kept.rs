//! What the store holds first written at a key.

/// The first version written at a key, as a listing of its versions finds it, or none listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Earliest {
    /// No version of the key is listed.
    Unlisted,
    /// The id of the first version written.
    Version(String),
}

/// What the store holds first written at a key: nothing, or the body of the version written under the lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    /// No version of the key is written.
    Unwritten,
    /// The body of the first version written.
    Body(Vec<u8>),
}
