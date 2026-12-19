//! Which units of the wall a page may list.

use base::id::Uuid;

/// Which units of the wall a page may list: the grant's reach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// Every unit of the wall.
    Wall,
    /// These units only.
    Units(Vec<Uuid>),
}
