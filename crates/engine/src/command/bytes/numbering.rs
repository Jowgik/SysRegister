//! The numbers a stored command gives the personal values it seals.

use crate::command::changing::Changed;
use crate::keys::{Sealed, ValueId, WrapKey};
use crate::refusal::Refusal;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The numbers one stored command gives the personal values it seals: the copies of each fact's value, and the places of the values
/// no fact row holds sealed. A copy's nonce and a place's key are taken from its number, so no number is given twice: a count past
/// its range refuses the command. The values are the wall's whose key seals them.
#[derive(Debug)]
pub struct Numbering<'k> {
    wrap: &'k WrapKey,
    tx: Uuid,
    /// How many copies of each fact's value are sealed so far: the number of the next copy.
    copies: BTreeMap<ValueId, u64>,
    /// How many values no fact row holds are sealed so far: the place of the next one.
    places: u64,
}

impl<'k> Numbering<'k> {
    /// The numbers of the command of `tx` in the wall `wrap` is the key of, none given yet.
    pub(super) const fn of(wrap: &'k WrapKey, tx: Uuid) -> Self {
        Self { wrap, tx, copies: BTreeMap::new(), places: 0 }
    }

    /// `value`, sealed as the next copy of the value `id` names.
    fn copy(&mut self, id: &ValueId, value: &FactValue) -> Result<Sealed, Refusal> {
        let next = self.copies.entry(id.clone()).or_insert(0);
        let copy = *next;
        *next = copy.checked_add(1).ok_or(Refusal::ValueSealFailed)?;
        Sealed::copy(self.wrap, id, copy, value)
    }

    /// `value`, a fact of `attribute` the act states of `holder`, sealed under that fact's own key.
    ///
    /// # Errors
    /// The key service's refusal of a value it cannot seal; `ValueSealFailed` when no number is left for the copy.
    pub(super) fn stated(&mut self, holder: &Changed, attribute: Uuid, value: &FactValue) -> Result<Sealed, Refusal> {
        self.copy(&holder.value_id(self.wrap.wall(), self.tx, attribute), value)
    }

    /// `value`, a fact of `attribute` of the act's own trigger, action or transaction, sealed under the wall-owned key of that fact.
    ///
    /// # Errors
    /// As `stated`.
    pub(super) fn act_fact(&mut self, attribute: Uuid, value: &FactValue) -> Result<Sealed, Refusal> {
        self.copy(&ValueId::command_fact(self.wrap.wall(), self.tx, attribute), value)
    }

    /// `value`, a personal value a call gives: sealed as a fact of `owner`, the attribute the kind binds it to, or, when no attribute
    /// owns it, under the key of its place among the values no fact row holds.
    ///
    /// # Errors
    /// As `stated`; `ValueSealFailed` when no place is left for the value.
    pub(super) fn given(&mut self, owner: Option<Uuid>, value: &FactValue) -> Result<Sealed, Refusal> {
        if let Some(attribute) = owner {
            self.act_fact(attribute, value)
        } else {
            let place = self.places;
            self.places = place.checked_add(1).ok_or(Refusal::ValueSealFailed)?;
            Sealed::of(self.wrap, &ValueId::command(self.wrap.wall(), self.tx, place), value)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BTreeMap, Changed, FactValue, Numbering, Refusal, Sealed, ValueId, WrapKey};
    use base::id::issue;
    use support::failure::Failure;

    /// `got` is the refusal of a value with no number left.
    fn refused(what: &str, got: Result<Sealed, Refusal>) -> Result<(), Failure> {
        match got {
            Err(Refusal::ValueSealFailed) => Ok(()),
            Err(other) => Err(Failure::unequal("the refusal of a value with no number left", &"ValueSealFailed", &other).within(&what)),
            Ok(_sealed) => Err(Failure::missing("the refusal of a value with no number left, sealed instead under a number given before", &what)),
        }
    }

    /// A copy and a place whose count is at its end are refused, each time they are asked for: the last number is never given again.
    #[test]
    fn correct_a_value_with_no_number_left_is_refused_and_never_sealed_under_a_number_given() -> Result<(), Failure> {
        let (wrap, tx, unit, attribute) = (WrapKey::derived(issue(), [7_u8; 32]), issue(), issue(), issue());
        let plain = FactValue::text("a name")?;
        let stated = ValueId::fact(wrap.wall(), tx, unit, attribute);
        let act = ValueId::command_fact(wrap.wall(), tx, attribute);
        let mut ended = Numbering { wrap: &wrap, tx, copies: BTreeMap::from([(stated, u64::MAX), (act, u64::MAX)]), places: u64::MAX };
        for _asked in 0_i32..2_i32 {
            refused("a stated fact", ended.stated(&Changed::Unit(unit), attribute, &plain))?;
            refused("a fact of the act", ended.act_fact(attribute, &plain))?;
            refused("an owned value of a call", ended.given(Some(attribute), &plain))?;
            refused("a value of a call no attribute owns", ended.given(None, &plain))?;
        }
        Ok(())
    }
}
