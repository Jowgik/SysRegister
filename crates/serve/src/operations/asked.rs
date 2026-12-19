//! The request of a page of the environments' acts.

use crate::acts_page::{Window, pairs};
use crate::page_asked::PageAsked;
use base::id::{self, Uuid};
use contract::refusal::Refusal;

/// How many environments a page holds when a request names no limit.
const FEW: usize = 20;

/// The request of a page of the environments' acts: the window they are counted over, the page and the wall it starts past.
#[derive(Debug)]
pub struct OperationsAsked {
    pub(super) window: Window,
    pub(super) page: PageAsked,
    pub(super) after: Option<Uuid>,
}

impl OperationsAsked {
    /// The query `from={time}&to={time}&limit={n}&after={wall}`, `limit` and `after` each optional, in any order.
    ///
    /// # Errors
    /// `QueryValueWrong` for a pair that is not `key=value`, a key the route does not read, an end of the window left out or one that is no
    /// window; `QueryLimitOutside` for a limit outside 1 to 100; `QueryCursorUnread` for an `after` that is no id.
    pub(super) fn parse(text: Option<&str>) -> Result<Self, Refusal> {
        let (mut limit, mut after) = (FEW, None);
        for (key, value) in pairs(text)? {
            if key == "limit" {
                limit = value.parse().map_err(|_unwhole| Refusal::QueryLimitOutside)?;
            } else if key == "after" {
                after = Some(id::parse(&value).map_err(|_unread| Refusal::QueryCursorUnread)?);
            } else if key != "from" && key != "to" {
                return Err(Refusal::QueryValueWrong);
            }
        }
        Ok(Self { window: Window::parse(text)?, page: PageAsked::of(limit, None)?, after })
    }
}
