//! A grant node as the record holds it.

/// A grant node as the record holds it (`Walls::grants`): its row (the operation it grants and its scope) and the last change of each
/// member it has had.
#[derive(Debug, Clone)]
pub struct Granted {
    pub(super) row: crate::grant::Row<base::mark::Read>,
    pub(super) holders: Vec<node::change::Change<base::mark::Read>>,
}

impl Granted {
    /// The grant's row: its node, the operation it grants and its scope.
    #[must_use]
    pub const fn row(&self) -> &crate::grant::Row<base::mark::Read> {
        &self.row
    }

    /// The last change of each member the grant has had, by member; a join holds the grant now, a leave does not.
    #[must_use]
    pub fn holders(&self) -> &[node::change::Change<base::mark::Read>] {
        &self.holders
    }
}
