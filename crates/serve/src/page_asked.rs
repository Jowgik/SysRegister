//! The request of a page of a list that has no other query.

use crate::acts_page::pairs;
use base::id;
use contract::refusal::Refusal;
use engine::read::AfterNode;

/// The most entries one page holds, and the page's size when a request names none.
const MOST: usize = 100;

/// The request of a page: how many entries it holds and the entry the page before ended on. `next` names that entry as it is, so a page
/// that starts past one the list does not hold starts at the entry that would follow it.
#[derive(Debug)]
pub struct PageAsked {
    size: usize,
    after: Option<String>,
}

impl PageAsked {
    /// The query `limit={n}&after={entry}`, each optional, in any order.
    ///
    /// # Errors
    /// `QueryValueWrong` for a pair that is not `key=value` or a key a page does not read; `QueryLimitOutside` for a limit outside 1 to
    /// 100.
    pub(crate) fn parse(text: Option<&str>) -> Result<Self, Refusal> {
        let (mut size, mut after) = (MOST, None);
        for (key, value) in pairs(text)? {
            if key == "limit" {
                size = value.parse().map_err(|_unwhole| Refusal::QueryLimitOutside)?;
            } else if key == "after" {
                after = Some(value);
            } else {
                return Err(Refusal::QueryValueWrong);
            }
        }
        Self::of(size, after)
    }

    /// A page of `size` entries past `after`.
    ///
    /// # Errors
    /// `QueryLimitOutside` for a size outside 1 to 100.
    pub(crate) fn of(size: usize, after: Option<String>) -> Result<Self, Refusal> {
        if (1..=MOST).contains(&size) { Ok(Self { size, after }) } else { Err(Refusal::QueryLimitOutside) }
    }

    /// How many entries a read asks: one more than the page holds, so whether the list goes on is read, not guessed.
    ///
    /// # Errors
    /// `QueryLimitOutside` when it does not fit, which no page's size is.
    pub(crate) fn wanted(&self) -> Result<usize, Refusal> {
        self.size.checked_add(1).ok_or(Refusal::QueryLimitOutside)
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
        let more = read.len() > self.size;
        read.truncate(self.size);
        let next = match (more, read.last()) {
            (true, Some(last)) => named(last),
            (true, None) | (false, _) => String::new(),
        };
        (read, next)
    }
}
