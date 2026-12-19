//! A page as it is asked for.

use crate::keyed::page::after::After;
use crate::keyed::page::filter::Filter;
use crate::keyed::page::reach::Reach;
use crate::keyed::page::sort::Sort;
use crate::keyed::page::unkeyed::Unkeyed;
use base::id::Uuid;

/// A page of the units of a kind: the wall, the kind, what it may list, the filters, the order, the cursor and the size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub(super) wall: Uuid,
    pub(super) kind: String,
    pub(super) reach: Reach,
    pub(super) filters: Vec<Filter>,
    pub(super) sort: Option<Sort>,
    pub(super) after: Option<After>,
    size: u64,
}

impl Page {
    /// The first page of the units of `kind` in `wall`, `size` rows, in the order of their id, with no filter.
    ///
    /// # Errors
    /// `Unkeyed::SizeNone` for a size of no rows.
    pub fn of(wall: Uuid, kind: &str, size: u64) -> Result<Self, Unkeyed> {
        if size == 0 {
            return Err(Unkeyed::SizeNone);
        }
        Ok(Self { wall, kind: kind.to_owned(), reach: Reach::Wall, filters: Vec::new(), sort: None, after: None, size })
    }

    /// The page held to the units the grant reaches.
    #[must_use]
    pub fn within(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    /// The page held to one more filter.
    #[must_use]
    pub fn filtered(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    /// The page in this order.
    #[must_use]
    pub fn sorted(mut self, sort: Sort) -> Self {
        self.sort = Some(sort);
        self
    }

    /// The page after this cursor.
    #[must_use]
    pub fn after(mut self, after: After) -> Self {
        self.after = Some(after);
        self
    }

    /// The rows the page holds at most.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }
}
