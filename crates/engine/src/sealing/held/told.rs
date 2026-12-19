//! What the store keeps of the failing acts besides their rows.

use super::failing::Failing;
use super::why::Why;
use base::id::Uuid;
use std::collections::BTreeMap;

/// What the store keeps of the failing acts besides the rows `Rows` reads: each act's command, stored whole, and the origin keys
/// it ended, read as they stand, tags unchecked: what they name is held out, never used. A key an act began needs no hold: a
/// key row that fails its tag or is gone leaves its key unknown, which proves nothing; an end row that fails or is gone would
/// leave its key open, so the key it ended is held out.
#[derive(Debug)]
pub struct Told {
    /// Every failing act the audit asked of, by its transaction, each in its own case: none is looked up, so none is missing.
    pub(super) acts: BTreeMap<Uuid, Failing>,
    /// The failing acts whose stored command or key end row does not read or is not stored, each with why, a row's refusal whole.
    pub(super) unread: BTreeMap<Uuid, Why>,
}
