//! Whose Agent kind a founded wall carries.

use base::id::Uuid;

/// Whose Agent kind the wall a keeper founds carries.
#[derive(Debug, Clone)]
pub enum Under {
    /// The wall is the project itself.
    Itself,
    /// The wall is of this project.
    Project(Uuid),
}
