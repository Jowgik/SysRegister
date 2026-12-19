//! The window a count of acts is over.

use super::pairs::pairs;
use crate::ops::parse_utc;
use contract::refusal::Refusal;

/// The last microsecond of an ISO 8601 UTC second: a window's `to` includes its whole second.
pub(super) const SECOND_LAST: i64 = 999_999;

/// The window of `GET /v1/walls/{wall}/acts/count`: both ends named, each an ISO 8601 UTC second, the window holding both seconds.
#[derive(Debug)]
pub struct Window {
    pub(super) from: i64,
    pub(super) to: i64,
}

impl Window {
    /// The window of the query's `from` and `to`.
    ///
    /// # Errors
    /// `QueryValueWrong` for a pair that is not `key=value`, an end left out, a time that is not an ISO 8601 UTC second, or a `to`
    /// before `from`.
    pub(crate) fn parse(text: Option<&str>) -> Result<Self, Refusal> {
        let (mut from, mut to) = (None, None);
        for (key, value) in pairs(text)? {
            if key == "from" {
                from = Some(parse_utc(&value)?);
            } else if key == "to" {
                to = Some(parse_utc(&value)?);
            }
        }
        match (from, to) {
            (Some(from), Some(to)) if from <= to => Ok(Self { from, to }),
            (Some(_), Some(_)) | (None, _) | (_, None) => Err(Refusal::QueryValueWrong),
        }
    }

    /// The window's first second, in microseconds.
    pub(crate) const fn from(&self) -> i64 {
        self.from
    }

    /// The window's last second, in microseconds.
    pub(crate) const fn to(&self) -> i64 {
        self.to
    }

    /// The instants just outside the window: the last before its first second and the first after its last second, so an act of the window
    /// is past the one and before the other.
    ///
    /// # Errors
    /// `TimeBeyondRange` for a window with no instant beside it.
    pub(crate) fn around(&self) -> Result<(i64, i64), Refusal> {
        let after = self.from.checked_sub(1).ok_or(Refusal::TimeBeyondRange)?;
        let before = self.to.checked_add(SECOND_LAST).and_then(|last| last.checked_add(1)).ok_or(Refusal::TimeBeyondRange)?;
        Ok((after, before))
    }
}
