//! One failing act as the audit holds it.

use super::commanded::Commanded;
use super::why::Why;
use base::id::Uuid;
use std::collections::BTreeSet;

/// One failing act as the audit holds it: why it fails, what its stored command tells, and the origin keys its end rows end
/// (none for an act that ended none).
#[derive(Debug)]
pub struct Failing {
    pub(super) why: Why,
    pub(super) command: Commanded,
    pub(super) ended: BTreeSet<Uuid>,
}

impl Failing {
    /// What the act touched as its command and its end rows tell: the command's own (`touched`, the keys it ends among them), and
    /// every origin key its end rows end.
    pub(super) fn touched(&self) -> BTreeSet<Uuid> {
        let mut named = match &self.command {
            Commanded::Read(command) => command.touched(),
            Commanded::Unread => BTreeSet::new(),
        };
        named.extend(self.ended.iter().copied());
        named
    }
}
