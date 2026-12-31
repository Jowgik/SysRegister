//! Rows a hop listed before the read grant is laid over them.

use crate::grant::ReadScope;
use base::id::Uuid;
use base::mark::Read as Marked;
use node::change::Change;
use record::start::Start;

/// A row a hop lists, by the id of the unit or node the read grant must reach for it to be returned.
pub trait Listed {
    /// The id the read grant must reach.
    fn listed(&self) -> Uuid;
}

impl Listed for Start<Marked> {
    fn listed(&self) -> Uuid {
        self.unit()
    }
}

impl Listed for Change<Marked> {
    fn listed(&self) -> Uuid {
        self.member().id()
    }
}

/// The rows one hop read, not yet held to the read grant: their ids are given to the reader's scope (`Unreached::listed`), and the
/// rows come out only through `within`, which keeps those the scope reaches, so no hop's row is returned past the grant.
#[derive(Debug)]
pub struct Unreached<T> {
    rows: Vec<T>,
    /// Every row's id, once each, in order: what the reader's scope is asked over.
    listed: Vec<Uuid>,
}

impl<T: Listed> Unreached<T> {
    /// The rows one hop read.
    #[must_use]
    pub(super) fn of(rows: Vec<T>) -> Self {
        let mut listed: Vec<Uuid> = rows.iter().map(Listed::listed).collect();
        listed.sort_unstable();
        listed.dedup();
        Self { rows, listed }
    }

    /// The ids the reader's scope is asked over: every row's, once each, in order.
    #[must_use]
    pub fn listed(&self) -> Vec<Uuid> {
        self.listed.clone()
    }

    /// Whether the hop read no row at all, before the grant: what tells a unit the wall does not hold from one the grant does not reach.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The rows `scope` reaches (`ReadScope::reaches`), the rest left out.
    #[must_use]
    pub fn within(self, scope: &ReadScope) -> Vec<T> {
        self.rows.into_iter().filter(|row| scope.reaches(row.listed())).collect()
    }
}
