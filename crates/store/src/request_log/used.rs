//! The use of a key's limit a proven request made, as the front counts it and as the request log keeps it.

use base::refusal::Refusal;

/// The use of a key's limit a proven request made in its second.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Used {
    /// The request is within the limit: the key's requests in the second, this one counted, and the limit.
    Within {
        /// The key's requests in the second, this one counted.
        count: u32,
        /// Requests a second the key's environment allows.
        limit: u32,
    },
    /// The key had made its limit in the second: the request is refused.
    Over {
        /// Requests a second the key's environment allows.
        limit: u32,
    },
    /// The key's environment states no limit.
    Unlimited {
        /// The key's requests in the second, this one counted.
        count: u32,
    },
}

/// What the limit's column holds for a request under no limit (founder, 2026-12-30: "ok. 0"). A limit is one or more, so no limit is stored as it. The column is never
/// null: a line's tag covers its columns (design.md E4) and an earlier engine refuses a null there, so this is the one form both read.
const UNLIMITED: i64 = 0;

impl Used {
    /// The key's requests in the second, this one counted, when the request was let in; none when the key had made its limit.
    #[must_use]
    pub const fn count(&self) -> Option<u32> {
        match self {
            Self::Within { count, .. } | Self::Unlimited { count } => Some(*count),
            Self::Over { .. } => None,
        }
    }

    /// Requests a second the key's environment allows; none when it states no limit.
    #[must_use]
    pub const fn limit(&self) -> Option<u32> {
        match self {
            Self::Within { limit, .. } | Self::Over { limit } => Some(*limit),
            Self::Unlimited { .. } => None,
        }
    }

    /// The limit as a line of the request log keeps it: `UNLIMITED` for a request under no limit.
    ///
    /// # Errors
    /// `StoredKindMismatch` for a stated limit of zero, which would be read back as no limit.
    pub(super) fn limit_kept(&self) -> Result<i64, Refusal> {
        match self.limit().map(i64::from) {
            Some(UNLIMITED) => Err(Refusal::StoredKindMismatch),
            Some(limit) => Ok(limit),
            None => Ok(UNLIMITED),
        }
    }

    /// The use a line of the request log keeps: its count, absent for a request over the limit, and its limit, `UNLIMITED` for none.
    ///
    /// # Errors
    /// `StoredKindMismatch` for a count or a limit no `u32` holds, or a request over no limit.
    pub fn stored(count: Option<i64>, limit: i64) -> Result<Self, Refusal> {
        let whole = |number: i64| u32::try_from(number).map_err(|_beyond| Refusal::StoredKindMismatch);
        match (count, limit) {
            (Some(count), UNLIMITED) => Ok(Self::Unlimited { count: whole(count)? }),
            (None, UNLIMITED) => Err(Refusal::StoredKindMismatch),
            (Some(count), limit) => Ok(Self::Within { count: whole(count)?, limit: whole(limit)? }),
            (None, limit) => Ok(Self::Over { limit: whole(limit)? }),
        }
    }
}
