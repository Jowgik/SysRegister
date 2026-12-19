//! Holds one value a declaration holds unique, as its claim.

use crate::kind_rules::act_plan::Declarer;
use base::id::Uuid;

/// One value a declaration holds unique, as its claim: the declaration that owns it, the attribute, the value's type number and the
/// bytes its comparison makes. A named struct, not a tuple and not an alias, so the compile proof can name it and the fields say what
/// they hold. The declarer is a case, never the kind alone, so a mod's mark cannot be keyed onto the kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Claim {
    pub(super) declarer: Declarer,
    pub(super) attribute: Uuid,
    pub(super) tag: i64,
    pub(super) bytes: Vec<u8>,
}
