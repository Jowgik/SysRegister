//! The request of a page of a kind's units.

use crate::acts_page::pairs;
use contract::refusal::Refusal;

/// The most units one page holds, and the page's size when a request names none.
const MOST: i64 = 100;

/// The request of a page of a kind's units: the kind, the page's size and where it starts.
#[derive(Debug)]
pub struct UnitsAsked {
    pub(super) kind: String,
    pub(super) limit: i64,
    pub(super) after: Option<String>,
}

impl UnitsAsked {
    /// The query `kind={name}&limit={n}&after={cursor}`, the pairs in any order, `limit` and `after` each optional.
    ///
    /// # Errors
    /// `KindUnnamed` when no `kind` is named; `QueryValueWrong` for a pair that is not `key=value` or a key the route does not read;
    /// `QueryLimitOutside` for a limit outside 1 to 100.
    pub(super) fn parse(text: Option<&str>) -> Result<Self, Refusal> {
        let (mut kind, mut limit, mut after) = (None, MOST, None);
        for (key, value) in pairs(text)? {
            if key == contract::wire::KIND {
                kind = Some(value);
            } else if key == "limit" {
                limit = value.parse().map_err(|_unwhole| Refusal::QueryLimitOutside)?;
            } else if key == "after" {
                after = Some(value);
            } else {
                return Err(Refusal::QueryValueWrong);
            }
        }
        if !(1..=MOST).contains(&limit) {
            return Err(Refusal::QueryLimitOutside);
        }
        Ok(Self { kind: kind.ok_or(Refusal::KindUnnamed)?, limit, after })
    }
}
