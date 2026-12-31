//! The gate for a read.

use crate::grant::reach::Reach;
use crate::grant::read_grant::ReadGrant;
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeMap;

/// The gate for a read, from the read grants the agent holds (`held`) and the attributes it asks for (`wanted`; none asked means
/// every attribute it is cleared for): each attribute the reader may read, with the widest reach its grants give it. An agent that
/// holds no grant, or asks for an attribute none of its grants opens, is refused with `NotGranted` alone: the refusal holds no
/// attribute, no kind and no count, so it shows nothing the agent may not read.
///
/// # Errors
/// `NotGranted` when the agent holds no grant, or asks for an attribute no grant opens.
pub(crate) fn decide_read(held: &[ReadGrant], wanted: &[Uuid]) -> Result<BTreeMap<Uuid, Reach>, NodeRefusal> {
    let mut opens: BTreeMap<Uuid, Reach> = BTreeMap::new();
    for grant in held {
        for attribute in &grant.attributes {
            let wider = match opens.get(attribute) {
                Some(held) => held.clone().max(grant.reach.clone()),
                None => grant.reach.clone(),
            };
            let _kept = opens.insert(*attribute, wider);
        }
    }
    let cleared = if wanted.is_empty() {
        opens
    } else {
        let mut asked: BTreeMap<Uuid, Reach> = BTreeMap::new();
        for attribute in wanted {
            match opens.get(attribute) {
                Some(reach) => {
                    let _kept = asked.insert(*attribute, reach.clone());
                }
                None => return Err(NodeRefusal::NotGranted),
            }
        }
        asked
    };
    if cleared.is_empty() {
        return Err(NodeRefusal::NotGranted);
    }
    Ok(cleared)
}

#[cfg(test)]
mod tests {
    use super::decide_read;
    use crate::grant::{ReadGrant, ReadScope, Reach};
    use base::id::{self, Uuid};
    use node::refusal::Refusal as NodeRefusal;
    use std::collections::BTreeSet;
    use support::failure::{Failure, same};

    #[test]
    fn correct_a_read_gate_returns_only_covered_attributes_and_honours_reach() -> Result<(), Failure> {
        let (walled, owned, other) = (id::issue(), id::issue(), id::issue());
        let wide = ReadGrant::of(id::issue(), vec![walled], Reach::Wall);
        let narrow = ReadGrant::of(id::issue(), vec![owned], Reach::Units);
        let held = [wide, narrow];
        let opens = decide_read(&held, &[])?;
        let stranger = ReadScope::of(opens.clone(), BTreeSet::new());
        same("a wall-wide grant opens its attribute on a unit the reader does not own", &stranger.reads(walled, other), &true)?;
        same("a units grant opens its attribute on a unit the reader does not own", &stranger.reads(owned, other), &false)?;
        let holder = ReadScope::of(opens, BTreeSet::from([owned]));
        same("a units grant opens its attribute on a unit the reader owns", &holder.reads(owned, owned), &true)?;
        same("a read returns an attribute no grant opens", &holder.reads(other, owned), &false)?;
        same("an agent holding no grant", &decide_read(&[], &[]).err(), &Some(NodeRefusal::NotGranted))?;
        same("a read of an attribute no grant opens", &decide_read(&held, &[other]).err(), &Some(NodeRefusal::NotGranted))
    }

    #[test]
    fn correct_a_narrow_grant_lists_only_reachable_units_and_only_its_attribute() -> Result<(), Failure> {
        // One read grant, one narrow: it opens one attribute over the units the reader owns, and the list holds units it owns and
        // units it does not.
        let (opened, closed, mine, theirs) = (id::issue(), id::issue(), id::issue(), id::issue());
        let narrow = ReadGrant::of(id::issue(), vec![opened], Reach::Units);
        let opens = decide_read(&[narrow], &[])?;
        let scope = ReadScope::of(opens, BTreeSet::from([mine]));
        let listed: Vec<Uuid> = [mine, theirs].into_iter().filter(|unit| scope.reaches(*unit)).collect();
        same("the units a narrow grant lists, only the owned one", &listed, &vec![mine])?;
        same("a narrow grant opens its one attribute on the unit it reaches", &scope.reads(opened, mine), &true)?;
        same("a narrow grant opens an attribute it does not name", &scope.reads(closed, mine), &false)?;
        same("a narrow grant opens its attribute on a unit it does not reach", &scope.reads(opened, theirs), &false)?;
        // A wall-wide grant reaches every unit; a units grant that owns none reaches none.
        let wide = ReadGrant::of(id::issue(), vec![opened], Reach::Wall);
        let everywhere = ReadScope::of(decide_read(&[wide], &[])?, BTreeSet::new());
        same("a wall-wide grant reaches and reads a unit the reader does not own", &(everywhere.reaches(theirs), everywhere.reads(opened, theirs)), &(true, true))?;
        let nowhere = ReadScope::of(decide_read(&[ReadGrant::of(id::issue(), vec![opened], Reach::Units)], &[])?, BTreeSet::new());
        same("a units grant reaches or reads a unit the reader owns none of", &(nowhere.reaches(mine), nowhere.reads(opened, mine)), &(false, false))
    }
}
