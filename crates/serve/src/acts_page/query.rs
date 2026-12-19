//! The query of a page of acts.

use super::cursor::Cursor;
use super::pairs::pairs;
use crate::ops::parse_utc;
use base::id::{self, Uuid};
use contract::refusal::Refusal;

/// The most acts one page holds, and the page's size when a query names none.
const MOST: i64 = 100;

/// The query of a page of acts: the filters, the page's size and where it starts.
#[derive(Debug)]
pub struct ActsQuery {
    pub(super) agent: Option<Uuid>,
    pub(super) code: Option<String>,
    pub(super) from: Option<i64>,
    pub(super) to: Option<i64>,
    pub(super) limit: i64,
    pub(super) after: Option<Cursor>,
}

impl ActsQuery {
    /// The query of `GET /v1/walls/{wall}/acts`: each filter, `limit` from 1 to 100 and `after` a cursor this route gave for `wall`.
    ///
    /// # Errors
    /// `QueryValueWrong` for a pair that is not `key=value`, an agent that is no id or a time that is not an ISO 8601 UTC second;
    /// `QueryLimitOutside` for a limit outside 1 to 100; `QueryCursorUnread` for a cursor this route did not give for the wall.
    pub(super) fn parse(text: Option<&str>, wall: Uuid) -> Result<Self, Refusal> {
        let mut query = Self { agent: None, code: None, from: None, to: None, limit: MOST, after: None };
        for (key, value) in pairs(text)? {
            if key == "agent" {
                query.agent = Some(id::parse(&value)?);
            } else if key == "code" {
                query.code = Some(value);
            } else if key == "from" {
                query.from = Some(parse_utc(&value)?);
            } else if key == "to" {
                query.to = Some(parse_utc(&value)?);
            } else if key == "limit" {
                query.limit = value.parse().map_err(|_unwhole| Refusal::QueryLimitOutside)?;
            } else if key == "after" {
                query.after = Some(Cursor::read(&value, wall)?);
            }
        }
        if !(1..=MOST).contains(&query.limit) {
            return Err(Refusal::QueryLimitOutside);
        }
        Ok(query)
    }
}
