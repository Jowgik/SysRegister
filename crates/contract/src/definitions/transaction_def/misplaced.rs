//! Finds the field of a kind that its atom does not take.

use crate::definitions::atom_word::AtomWord;
use crate::definitions::kind_file::KindFile;

impl KindFile {
    /// The field of the kind that its atom does not take, when it writes one: `effects` is a transaction's alone and a transaction writes
    /// it, `value` is an entity's alone, `trigger` is a trigger's alone.
    pub(crate) fn misplaced(&self) -> Option<&'static str> {
        let (effects, value, trigger) = (self.effects.is_some(), self.value.is_some(), self.trigger.is_some());
        match self.atom {
            AtomWord::Transaction => Self::first_of(!effects, value, trigger),
            AtomWord::Entity => Self::first_of(effects, false, trigger),
            AtomWord::Trigger => Self::first_of(effects, value, false),
            AtomWord::Agent | AtomWord::Membership | AtomWord::Operation => Self::first_of(effects, value, trigger),
        }
    }

    /// The first field of the three a kind writes in the wrong place: `effects` when `effects` is wrong, else `value` when `value` is,
    /// else `trigger` when `trigger` is.
    const fn first_of(effects: bool, value: bool, trigger: bool) -> Option<&'static str> {
        if effects {
            Some("effects")
        } else if value {
            Some("value")
        } else if trigger {
            Some("trigger")
        } else {
            None
        }
    }
}
