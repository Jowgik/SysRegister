//! What a failure that may be met again is.

use super::policy::Policy;

/// The failures one site tries again after, as a closed enum of that site: each case is one cause, with what it carries. Its policy is
/// named here, so no failure is tried again without one.
pub trait Retryable {
    /// How often the thing is tried, and how far apart.
    const POLICY: Policy;
}
