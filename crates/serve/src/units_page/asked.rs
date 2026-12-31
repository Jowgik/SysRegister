//! The request of a page of a kind's units.

use crate::acts_page::pairs;
use crate::page_asked::PageAsked;
use contract::refusal::Refusal;

/// The request of a page of a kind's units: the kind and the page.
#[derive(Debug)]
pub struct UnitsAsked {
    pub(super) kind: String,
    pub(super) page: PageAsked,
}

impl UnitsAsked {
    /// The query `kind={name}&limit={n}&after={cursor}`, the pairs in any order, `limit` and `after` each optional.
    ///
    /// # Errors
    /// `KindUnnamed` when no `kind` is named; `QueryValueWrong` for a pair that is not `key=value` or a key the route does not read;
    /// `QueryLimitOutside` for a limit outside 1 to 100.
    pub(super) fn parse(text: Option<&str>) -> Result<Self, Refusal> {
        let (mut kind, mut limit, mut after) = (None, PageAsked::most(), None);
        for (key, value) in pairs(text)? {
            if key == contract::wire::KIND {
                kind = Some(value);
            } else if key == "limit" {
                limit = PageAsked::limit(&value)?;
            } else if key == "after" {
                after = Some(value);
            } else {
                return Err(Refusal::QueryValueWrong);
            }
        }
        let page = PageAsked::of(limit, after)?;
        Ok(Self { kind: kind.ok_or(Refusal::KindUnnamed)?, page })
    }
}
