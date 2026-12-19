//! What an act asks beside the operation it calls.

use crate::grant::created::Created;
use crate::grant::read_grant::ReadGrant;
use node::fact::Ask;

/// What the act asks beside the operation it calls: the grants it gives from nodes the wall holds, each with its scope, the facts of
/// the nodes it begins, the grants it creates, and the read grants its agent holds (from the writer's memory).
#[derive(Debug, Clone)]
pub struct Request<'a> {
    pub(crate) given: &'a [Created],
    pub(crate) begun: &'a [Ask],
    pub(crate) created: &'a [Created],
    pub(crate) reads: &'a [ReadGrant],
}

impl<'a> Request<'a> {
    /// The request of an act.
    #[must_use]
    pub const fn of(given: &'a [Created], begun: &'a [Ask], created: &'a [Created], reads: &'a [ReadGrant]) -> Self {
        Self { given, begun, created, reads }
    }
}
