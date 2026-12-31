//! The query of a page of acts.

use super::cursor::Cursor;
use super::pairs::pairs;
use crate::ops::parse_utc;
use crate::page_asked::PageAsked;
use base::id::{self, Uuid};
use contract::refusal::Refusal;

/// The query of a page of acts: the filters, the page and where it starts.
#[derive(Debug)]
pub struct ActsQuery {
    pub(super) agent: Option<Uuid>,
    pub(super) code: Option<String>,
    pub(super) from: Option<i64>,
    pub(super) to: Option<i64>,
    pub(super) page: PageAsked,
    pub(super) after: Option<Cursor>,
}

impl ActsQuery {
    /// The query of `GET /v1/walls/{wall}/acts`: each filter, `limit` from 1 to 100 and `after` a cursor this route gave for `wall`.
    ///
    /// # Errors
    /// `QueryValueWrong` for a pair that is not `key=value`, an agent that is no id or a time that is not an ISO 8601 UTC second;
    /// `QueryLimitOutside` for a limit outside 1 to 100; `QueryCursorUnread` for a cursor this route did not give for the wall.
    pub(super) fn parse(text: Option<&str>, wall: Uuid) -> Result<Self, Refusal> {
        let (mut agent, mut code, mut from, mut to, mut limit, mut after) = (None, None, None, None, PageAsked::most(), None);
        for (key, value) in pairs(text)? {
            if key == "agent" {
                agent = Some(id::parse(&value)?);
            } else if key == "code" {
                code = Some(value);
            } else if key == "from" {
                from = Some(parse_utc(&value)?);
            } else if key == "to" {
                to = Some(parse_utc(&value)?);
            } else if key == "limit" {
                limit = PageAsked::limit(&value)?;
            } else if key == "after" {
                after = Some(Cursor::read(&value, wall)?);
            }
        }
        Ok(Self { agent, code, from, to, page: PageAsked::of(limit, None)?, after })
    }
}
