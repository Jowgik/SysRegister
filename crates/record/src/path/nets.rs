//! What the paths of one transaction come to.

use super::numbered::Path;
use crate::effect::Effect;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// What the paths of one transaction come to: in each measure, each unit gains the amounts of the paths that reach it and
/// loses those of the paths that leave it. This is the one source of a holding's change (design.md, principle 4 and section
/// 5): a holding changes by these nets and by nothing else, and the nets are made only from paths. A path from a unit to
/// itself, a path of zero and two paths that undo each other leave a net of zero, so they move nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nets {
    wall: Uuid,
    transaction: Uuid,
    by_unit: BTreeMap<Uuid, BTreeMap<Uuid, i128>>,
}

impl Nets {
    /// The nets of `paths`, the paths of `transaction` in `wall`.
    ///
    /// # Errors
    /// `AmountOverflow` when a unit's net in a measure does not fit 128 bits.
    pub fn of(wall: Uuid, transaction: Uuid, paths: &[Path]) -> Result<Self, Refusal> {
        Ok(Self { wall, transaction, by_unit: Self::tally(paths)? })
    }

    /// What `paths` do to value (rule 1): something changes exactly when some unit's net in some measure is not zero.
    ///
    /// # Errors
    /// `AmountOverflow` when a unit's net does not fit 128 bits.
    pub fn effect_of(paths: &[Path]) -> Result<Effect, Refusal> {
        let by_unit = Self::tally(paths)?;
        Ok(if by_unit.values().any(|nets| nets.values().any(|net| *net != 0)) { Effect::Changes } else { Effect::Nothing })
    }

    fn tally(paths: &[Path]) -> Result<BTreeMap<Uuid, BTreeMap<Uuid, i128>>, Refusal> {
        let mut by_unit: BTreeMap<Uuid, BTreeMap<Uuid, i128>> = BTreeMap::new();
        for path in paths {
            let gained = i128::from(path.amount());
            let lost = gained.checked_neg().ok_or(Refusal::AmountOverflow)?;
            Self::add(&mut by_unit, path.to(), path.measure(), gained)?;
            Self::add(&mut by_unit, path.from(), path.measure(), lost)?;
        }
        Ok(by_unit)
    }

    fn add(by_unit: &mut BTreeMap<Uuid, BTreeMap<Uuid, i128>>, unit: Uuid, measure: Uuid, by: i128) -> Result<(), Refusal> {
        let nets = match by_unit.entry(unit) {
            Entry::Vacant(vacant) => vacant.insert(BTreeMap::new()),
            Entry::Occupied(occupied) => occupied.into_mut(),
        };
        match nets.entry(measure) {
            Entry::Vacant(vacant) => {
                let _first = vacant.insert(by);
            }
            Entry::Occupied(mut occupied) => {
                let next = occupied.get().checked_add(by).ok_or(Refusal::AmountOverflow)?;
                let _before = occupied.insert(next);
            }
        }
        Ok(())
    }

    /// The units some net of which takes value out: a unit with a measure in which the paths leave it more than they reach it.
    /// A path out of a unit that a path into it in the same measure makes good lowers nothing, so it is not here (the
    /// individual wall, docs/design/individual-wall.md: lowering a unit is the act an owner alone, or one it gave authority
    /// to, may do).
    #[must_use]
    pub fn lowered(&self) -> Vec<Uuid> {
        self.by_unit.iter().filter(|(_unit, nets)| nets.values().any(|net| *net < 0)).map(|(unit, _nets)| *unit).collect()
    }

    /// The wall of the transaction.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction the paths belong to.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// Every net that is not zero, as (unit, measure, net), in unit and then measure order: no unit is looked up, so none
    /// is absent.
    pub fn measured(&self) -> impl Iterator<Item = (Uuid, Uuid, i128)> + '_ {
        self.by_unit
            .iter()
            .flat_map(|(unit, nets)| nets.iter().map(|(measure, net)| (*unit, *measure, *net)))
            .filter(|(_unit, _measure, net)| *net != 0)
    }

    /// The units that have a net that is not zero in some measure, in unit order.
    #[must_use]
    pub fn units(&self) -> Vec<Uuid> {
        self.by_unit.iter().filter(|(_unit, nets)| nets.values().any(|net| *net != 0)).map(|(unit, _nets)| *unit).collect()
    }
}
