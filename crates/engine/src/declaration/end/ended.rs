//! A stored end of a declaration.

use super::ending::Ending;
use base::id::Uuid;

/// An end stored: its place and the declaration it names.
pub trait Ended {
    /// The wall.
    fn wall(&self) -> Uuid;

    /// The declaration it ends.
    fn ends(&self) -> Ending;
}
