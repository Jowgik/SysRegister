//! Holds one tuple a declaration holds unique, as its claim.

use crate::kind_rules::act_plan::Declarer;
use unit::unique::{UniqueKey, UniqueValue};

/// One tuple a declaration holds unique, as its claim: the declaration that owns it, the ordered key, and the tuple each fact of
/// the key states under its comparison. A named struct, not a tuple and not an alias, so the compile proof can name it and the
/// fields say what they hold. The declarer is a case, never the kind alone, so a mod's key cannot be keyed onto the kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Claim {
    pub(super) declarer: Declarer,
    pub(super) key: UniqueKey,
    pub(super) tuple: Vec<UniqueValue>,
}
