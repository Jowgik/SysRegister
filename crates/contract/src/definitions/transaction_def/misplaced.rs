//! Finds the field of a kind that its atom does not take.

use crate::definitions::atom_word::AtomWord;
use crate::definitions::kind_file::KindFile;

impl KindFile {
    /// The field of the kind that its atom does not take, when it writes one: `effects` is a transaction's alone and a transaction writes
    /// it, `value` is an entity's alone, `trigger` is a trigger's alone.
    pub(crate) fn misplaced(&self) -> Option<&'static str> {
        let (effects, value, trigger) = (Place::unasked(self.effects.as_ref()), Place::unasked(self.value.as_ref()), Place::unasked(self.trigger.as_ref()));
        match self.atom {
            AtomWord::Transaction => Self::first_of(&Place::asked(self.effects.as_ref()), &value, &trigger),
            AtomWord::Entity => Self::first_of(&effects, &Place::Right, &trigger),
            AtomWord::Trigger => Self::first_of(&effects, &value, &Place::Right),
            AtomWord::Agent | AtomWord::Membership | AtomWord::Operation => Self::first_of(&effects, &value, &trigger),
        }
    }

    /// The first field of the three a kind writes in the wrong place: `effects` when `effects` is wrong, else `value` when `value` is,
    /// else `trigger` when `trigger` is.
    const fn first_of(effects: &Place, value: &Place, trigger: &Place) -> Option<&'static str> {
        match (effects, value, trigger) {
            (Place::Wrong, Place::Right | Place::Wrong, Place::Right | Place::Wrong) => Some("effects"),
            (Place::Right, Place::Wrong, Place::Right | Place::Wrong) => Some("value"),
            (Place::Right, Place::Right, Place::Wrong) => Some("trigger"),
            (Place::Right, Place::Right, Place::Right) => None,
        }
    }
}

/// Whether a kind writes a field where its atom takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The atom takes the field as the kind writes it.
    Right,
    /// The kind writes a field its atom does not take, or leaves out one it asks for.
    Wrong,
}

impl Place {
    /// The place of a field the atom asks for.
    const fn asked<T>(field: Option<&T>) -> Self {
        match field {
            Some(_written) => Self::Right,
            None => Self::Wrong,
        }
    }

    /// The place of a field the atom does not take.
    const fn unasked<T>(field: Option<&T>) -> Self {
        match field {
            Some(_written) => Self::Wrong,
            None => Self::Right,
        }
    }
}
