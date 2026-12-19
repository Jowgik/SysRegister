//! Refuses a judged mod that changes nothing.

use crate::kind_rules::judge::judged::Judged;
use crate::kind_rules::judge::unmodded::Unmodded;
use unit::mods::{ModRefusal, Shifted};

impl Judged {
    /// The judged mod when it changes something: refused `ChangesNothing` when it adds, tightens and loosens nothing.
    pub(super) fn changing(self) -> Result<Self, Unmodded> {
        if self.shift().is_none() { Err(Unmodded::Mod(ModRefusal::ChangesNothing)) } else { Ok(self) }
    }
}
