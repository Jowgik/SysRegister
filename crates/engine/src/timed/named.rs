//! The trigger kind a command names.

/// The trigger kind a command names, by its name and version: a signed command's by its typed field, a caused one's by its cause, or
/// none, for a command under the generic Trigger kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named<'a> {
    /// A signed command names this kind.
    Signed(&'a str, i64),
    /// A caused command's cause names this kind.
    Caused(&'a str, i64),
    /// The command names none.
    Generic,
}
