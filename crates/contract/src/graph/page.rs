//! The rows one hop of a graph read asks.

use super::bounded::HOP_ROWS;
use crate::refusal::Refusal;

/// Where a page begins: at the first row, or past the row of a cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After<C> {
    /// At the first row.
    First,
    /// Past the row whose key is the cursor.
    Past(C),
}

/// The page one hop asks: how many rows, from 1 to the ceiling's rows of one hop (`HOP_ROWS`), and where it begins. Made
/// only by `Page::of`, so no hop asks more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<C> {
    rows: usize,
    after: After<C>,
}

/// A page cut from rows ordered by a cursor key: the rows kept and the cursor of the next page when rows are left after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut<T, C> {
    rows: Vec<T>,
    next: Option<C>,
}

impl<T, C> Cut<T, C> {
    /// The rows kept.
    #[must_use]
    pub fn rows(&self) -> &[T] {
        &self.rows
    }

    /// The cursor of the next page, when rows are left after this one.
    #[must_use]
    pub fn next(&self) -> Option<&C> {
        self.next.as_ref()
    }
}

impl<C> Page<C> {
    /// The page of `limit` rows beginning `after`.
    ///
    /// # Errors
    /// `QueryLimitOutside` below 1; `GraphOverCeiling` above `HOP_ROWS`.
    pub fn of(limit: i64, after: After<C>) -> Result<Self, Refusal> {
        let rows = usize::try_from(limit).map_err(|_below| Refusal::QueryLimitOutside)?;
        if rows < 1 {
            return Err(Refusal::QueryLimitOutside);
        }
        if rows > HOP_ROWS {
            return Err(Refusal::GraphOverCeiling);
        }
        Ok(Self { rows, after })
    }

    /// The rows asked.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }
}

impl<C: Ord + Clone> Page<C> {
    /// The page of `rows`, ordered by `key`: those past the cursor, at most the rows asked, and the cursor of the last one given when
    /// rows are left after it.
    pub fn cut<T>(&self, rows: Vec<T>, key: impl Fn(&T) -> C) -> Cut<T, C> {
        let mut past: Vec<T> = rows
            .into_iter()
            .filter(|row| match &self.after {
                After::First => true,
                After::Past(cursor) => key(row) > *cursor,
            })
            .collect();
        past.sort_by_key(|row| key(row));
        let left = past.len() > self.rows;
        past.truncate(self.rows);
        let next = left.then(|| past.last().map(&key)).flatten();
        Cut { rows: past, next }
    }
}
