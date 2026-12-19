//! How an act entered.

use crate::node::Used;
use crate::operation::{Called, Level};
use record::start::Under;

/// How an act entered: the operation it called, the level it entered by and the grant node it used, by its id, or none for
/// an act the engine's gate withheld (`engine::grant::decide`), and the kind each of the act's own units is realized under: its
/// trigger and its action (design.md section 4: "every unit has a kind"). The act node records the first three, and an act cannot be
/// begun without them. The transaction's kind is the transaction's own, given where the transaction is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<C> {
    pub(super) called: Called<C>,
    pub(super) level: Level,
    pub(super) used: Used,
    pub(super) trigger: Under,
    pub(super) action: Under,
}

impl<C> Entry<C> {
    /// How an act that called `called` and entered by `level` was let in, as `used` says; its trigger is realized under
    /// `trigger` and its action under `action`.
    #[must_use]
    pub const fn new(called: Called<C>, level: Level, used: Used, trigger: Under, action: Under) -> Self {
        Self { called, level, used, trigger, action }
    }
}
