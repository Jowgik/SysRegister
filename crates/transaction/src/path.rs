//! A path's row (founder-rulings.md#value, rules 2 and 5): the wall and the transaction that hold a path. The path, its numbering and
//! the nets the paths come to are the record unit's (`record::path`), below the transaction; the rules of the paths together
//! are asked of the transaction (`crate::Transaction`).

use record::path::Path;
use crate::body::Body;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::borrow::Cow;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// A path as the paths table holds it: the wall and the transaction it belongs to, and the path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<'a, M = Lent> {
    wall: Uuid,
    transaction: Uuid,
    path: Cow<'a, Path>,
    mark: PhantomData<M>,
}

impl<'a> Row<'a> {
    /// The path of the transaction whose fields are `body`, as its row, lending the path its transaction holds.
    pub(crate) const fn of<C>(body: &Body<C>, path: &'a Path) -> Self {
        Self { wall: body.wall, transaction: body.id, path: Cow::Borrowed(path), mark: PhantomData }
    }
}

impl<M> Row<'_, M> {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction the row belongs to: what the engine groups rows by.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The path the row holds.
    #[must_use]
    pub fn into_path(self) -> Path {
        self.path.into_owned()
    }

    /// The path the row holds, borrowed: what the store writes.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Row<'_, Read> {
    /// A path row read back from the store, its line and its amount through their own parsers. It is not yet held to its
    /// transaction: the transaction's `assemble` does that.
    ///
    /// # Errors
    /// `LineBelowOne`; `AmountOutOfRange` for the lowest i64.
    pub fn stored(wall: Uuid, transaction: Uuid, line: i64, measure: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Self, Refusal> {
        Ok(Self { wall, transaction, path: Cow::Owned(Path::stored(line, measure, amount, from, to)?), mark: PhantomData })
    }
}
