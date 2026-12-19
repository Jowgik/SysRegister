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
    use std::collections::BTreeSet;

    #[test]
    fn correct_a_read_gate_returns_only_covered_attributes_and_honours_reach() -> Result<(), String> {
        let (walled, owned, other) = (id::issue(), id::issue(), id::issue());
        let wide = ReadGrant::of(id::issue(), vec![walled], Reach::Wall);
        let narrow = ReadGrant::of(id::issue(), vec![owned], Reach::Units);
        let held = [wide, narrow];
        let opens = decide_read(&held, &[]).map_err(|_withheld| String::from("a reader holding grants was withheld"))?;
        let stranger = ReadScope::of(opens.clone(), BTreeSet::new());
        if !stranger.reads(walled, other) {
            return Err(String::from("a wall-wide grant did not open its attribute on a unit the reader does not own"));
        }
        if stranger.reads(owned, other) {
            return Err(String::from("a units grant opened its attribute on a unit the reader does not own"));
        }
        let owner = ReadScope::of(opens, BTreeSet::from([owned]));
        if !owner.reads(owned, owned) {
            return Err(String::from("a units grant did not open its attribute on a unit the reader owns"));
        }
        if owner.reads(other, owned) {
            return Err(String::from("a read returned an attribute no grant opens"));
        }
        if decide_read(&[], &[]).is_ok() {
            return Err(String::from("an agent holding no grant was cleared"));
        }
        if decide_read(&held, &[other]).is_ok() {
            return Err(String::from("a read of an attribute no grant opens was cleared"));
        }
        Ok(())
    }

    #[test]
    fn correct_a_narrow_grant_lists_only_reachable_units_and_only_its_attribute() -> Result<(), String> {
        // One read grant, one narrow: it opens one attribute over the units the reader owns, and the list holds units it owns and
        // units it does not.
        let (opened, closed, mine, theirs) = (id::issue(), id::issue(), id::issue(), id::issue());
        let narrow = ReadGrant::of(id::issue(), vec![opened], Reach::Units);
        let opens = decide_read(&[narrow], &[]).map_err(|_withheld| String::from("a reader holding a narrow grant was withheld"))?;
        let scope = ReadScope::of(opens, BTreeSet::from([mine]));
        let listed: Vec<Uuid> = [mine, theirs].into_iter().filter(|unit| scope.reaches(*unit)).collect();
        if listed != vec![mine] {
            return Err(format!("a narrow grant listed {listed:?}, want only the owned unit {mine}"));
        }
        if !scope.reads(opened, mine) {
            return Err(String::from("a narrow grant did not open its one attribute on the unit it reaches"));
        }
        if scope.reads(closed, mine) {
            return Err(String::from("a narrow grant opened an attribute it does not name"));
        }
        if scope.reads(opened, theirs) {
            return Err(String::from("a narrow grant opened its attribute on a unit it does not reach"));
        }
        // A wall-wide grant reaches every unit; a units grant that owns none reaches none.
        let wide = ReadGrant::of(id::issue(), vec![opened], Reach::Wall);
        let everywhere = ReadScope::of(decide_read(&[wide], &[]).map_err(|_withheld| String::from("a wall-wide grant was withheld"))?, BTreeSet::new());
        if !everywhere.reaches(theirs) || !everywhere.reads(opened, theirs) {
            return Err(String::from("a wall-wide grant did not reach a unit the reader does not own"));
        }
        let nowhere = ReadScope::of(decide_read(&[ReadGrant::of(id::issue(), vec![opened], Reach::Units)], &[]).map_err(|_withheld| String::from("a units grant was withheld"))?, BTreeSet::new());
        if nowhere.reaches(mine) || nowhere.reads(opened, mine) {
            return Err(String::from("a units grant reached a unit the reader owns none of"));
        }
        Ok(())
    }
}
