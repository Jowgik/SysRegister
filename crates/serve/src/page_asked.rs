//! The request of a page of a list: the one reading and the one check of its limit.

use crate::acts_page::pairs;
use base::id;
use base::limits::PAGE_ENTRIES;
use contract::refusal::Refusal;
use engine::read::AfterNode;

/// The request of a page: how many entries it holds and the entry the page before ended on. `next` names that entry as it is, so a page
/// that starts past one the list does not hold starts at the entry that would follow it. Made only by `of`, so its size is from 1 to
/// `PageAsked::most` and no route checks a limit again.
#[derive(Debug)]
pub struct PageAsked {
    size: usize,
    after: Option<String>,
}

impl PageAsked {
    /// The most entries one page holds, `PAGE_ENTRIES`, and the page's size when a request names none.
    pub(crate) fn most() -> usize {
        usize::from(PAGE_ENTRIES)
    }

    /// The query `limit={n}&after={entry}`, each optional, in any order.
    ///
    /// # Errors
    /// `QueryValueWrong` for a pair that is not `key=value` or a key a page does not read; `QueryLimitOutside` for a limit outside 1 to
    /// 100.
    pub(crate) fn parse(text: Option<&str>) -> Result<Self, Refusal> {
        let (mut size, mut after) = (Self::most(), None);
        for (key, value) in pairs(text)? {
            if key == "limit" {
                size = Self::limit(&value)?;
            } else if key == "after" {
                after = Some(value);
            } else {
                return Err(Refusal::QueryValueWrong);
            }
        }
        Self::of(size, after)
    }

    /// The number the pair `limit={n}` of a query states; `of` holds it to a page's sizes.
    ///
    /// # Errors
    /// `QueryLimitOutside` for a text that is no whole number from 0.
    pub(crate) fn limit(text: &str) -> Result<usize, Refusal> {
        text.parse().map_err(|_unwhole| Refusal::QueryLimitOutside)
    }

    /// A page of the entries a JSON query's `limit` states, `PageAsked::most` when it states none.
    ///
    /// # Errors
    /// `QueryLimitOutside` for a limit outside 1 to 100.
    pub(crate) fn stated(limit: Option<i64>) -> Result<Self, Refusal> {
        let size = match limit {
            Some(stated) => usize::try_from(stated).map_err(|_below| Refusal::QueryLimitOutside)?,
            None => Self::most(),
        };
        Self::of(size, None)
    }

    /// A page of `size` entries past `after`.
    ///
    /// # Errors
    /// `QueryLimitOutside` for a size outside 1 to 100.
    pub(crate) fn of(size: usize, after: Option<String>) -> Result<Self, Refusal> {
        if (1..=Self::most()).contains(&size) { Ok(Self { size, after }) } else { Err(Refusal::QueryLimitOutside) }
    }

    /// How many entries a read asks: one more than the page holds, so whether the list goes on is read, not guessed.
    ///
    /// # Errors
    /// `QueryLimitOutside` when it does not fit, which no page's size is.
    pub(crate) fn wanted(&self) -> Result<usize, Refusal> {
        self.size.checked_add(1).ok_or(Refusal::QueryLimitOutside)
    }

    /// `wanted` as the count of rows a statement asks.
    ///
    /// # Errors
    /// As `wanted`.
    pub(crate) fn wanted_rows(&self) -> Result<u64, Refusal> {
        u64::try_from(self.wanted()?).map_err(|_outside| Refusal::QueryLimitOutside)
    }

    /// Whether `held` entries fill the page.
    pub(crate) const fn filled_by(&self, held: usize) -> bool {
        held >= self.size
    }

    /// The entry the page before ended on, as its text.
    pub(crate) fn after(&self) -> Option<&str> {
        self.after.as_deref()
    }

    /// The node the page starts past.
    ///
    /// # Errors
    /// `QueryCursorUnread` for an `after` that is no id.
    pub(crate) fn node(&self) -> Result<AfterNode, Refusal> {
        match self.after() {
            Some(text) => Ok(AfterNode::Past(id::parse(text).map_err(|_unread| Refusal::QueryCursorUnread)?)),
            None => Ok(AfterNode::First),
        }
    }

    /// The entries `read`, of which the page holds the first, and the name `named` gives the last it holds when the list goes on past it;
    /// empty when the list ends here.
    pub(crate) fn cut<T>(&self, mut read: Vec<T>, named: impl Fn(&T) -> String) -> (Vec<T>, String) {
        let next = match self.kept(&mut read) {
            Some(last) => named(last),
            None => String::new(),
        };
        (read, next)
    }

    /// Leaves in `read` the entries the page holds, and gives the last of them when the list goes on past it.
    pub(crate) fn kept<'r, T>(&self, read: &'r mut Vec<T>) -> Option<&'r T> {
        let more = read.len() > self.size;
        read.truncate(self.size);
        if more { read.last() } else { None }
    }
}
