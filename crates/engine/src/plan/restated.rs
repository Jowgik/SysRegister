//! The refusal of facts stated again as they stand.

use crate::command::{FactAsk, Starting};
use crate::halt::Halt;
use crate::keys::WrapKey;
use crate::kind_rules::act_plan::{Standing as KindStanding, Stated, Unopened};
use crate::memory::Memory;
use crate::plan::group::Group;
use crate::plan::whole::Plan;
use base::id::Uuid;
use record::effect::{Effect, Held};
use std::collections::BTreeMap;
use transaction::Required;

impl Plan {
    /// A change of one unit's or one node's facts changes them (rule 1): each attribute it states is judged by what the
    /// change leaves of it against what `held` gives it held before (`Effect::between`), so statements that end where they
    /// began change nothing. A change whose facts all stay as they were is a restatement, refused with JG512 and writing no
    /// version, whatever else the act does (founder-rulings.md, Decided 2026-11-14b, 64).
    pub(super) fn changed(facts: &[FactAsk], held: impl Fn(Uuid) -> Result<Held, Halt>) -> Result<(), Halt> {
        let mut asked: BTreeMap<Uuid, Vec<&FactAsk>> = BTreeMap::new();
        for ask in facts {
            match asked.entry(ask.attribute()) {
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push(ask),
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _list = first.insert(vec![ask]);
                }
            }
        }
        let mut effect = Effect::Nothing;
        for (attribute, own) in asked {
            let before = held(attribute)?;
            let after = before.clone().after_all(own.into_iter().map(|ask| (ask.stance(), ask.value())));
            effect = effect.with(Effect::between(&before, &after));
        }
        Ok(effect.required()?)
    }

    /// Each unit the command changes by a fact is held to change it (`Self::changed`): the act's own rule 1 is held by the transaction
    /// unit's constructor (`Bounded::of`), this is the restatement of one unit's facts.
    ///
    /// What the unit holds is read opened (`Opening`), so a sensitive value an act states again is compared as the plain value it
    /// is, never as the sealed bytes its row holds. A value whose key is gone is no value held, so the act that states it anew is a
    /// change; a value that cannot be read for another reason refuses the act. A unit the act starts, one of `starts`, stood nowhere
    /// before the act: what it holds before the change is what its start states.
    pub(super) fn restated(memory: &Memory, wrap: &WrapKey, starts: &[Starting], groups: &[Group]) -> Result<(), Halt> {
        let standing = crate::opening::Opening::of(memory, wrap);
        let started: BTreeMap<Uuid, &Starting> = starts.iter().map(|starting| (starting.unit(), starting)).collect();
        for group in groups.iter().filter(|group| !group.facts.is_empty()) {
            match started.get(&group.id) {
                Some(starting) => Self::changed(&group.facts, |attribute| {
                    let begun = starting.facts().iter().filter(|ask| ask.attribute() == attribute).map(|ask| (ask.stance(), ask.value()));
                    Ok(Held::Never.after_all(begun))
                }),
                None => Self::changed(&group.facts, |attribute| match KindStanding::fact(&standing, group.id, attribute) {
                    Stated::Holds(value) => Ok(Held::Asserted(value)),
                    Stated::TakenBack => Ok(Held::Retracted),
                    Stated::NeverStated | Stated::Sealed(Unopened::Erased) => Ok(Held::Never),
                    Stated::Sealed(Unopened::Unreadable) => Err(Halt::Rule(Unopened::Unreadable.cause())),
                }),
            }?;
        }
        Ok(())
    }
}
