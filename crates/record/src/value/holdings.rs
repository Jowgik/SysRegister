//! The holding rows one transaction makes.

use super::holding::Holding;
use super::holding_row::HoldingRow;
use super::sides::Sides;
use crate::amount;
use crate::line::Lines;
use crate::path::Nets;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// Every holding row one transaction makes, for every unit its paths change, made from nothing but the nets of its paths:
/// the one source of a holding's change (design.md, principle 4 and section 5). Each unit's sides are checked on its
/// balance after all the paths (a unit may dip below zero between two paths and be back above it, since only the net
/// counts), and value enters only through a unit whose sides let it owe (rule 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holdings {
    wall: Uuid,
    tx: Uuid,
    by_unit: BTreeMap<Uuid, Vec<HoldingRow>>,
}

impl Holdings {
    /// The holdings the transaction whose paths come to `nets` leaves: for each unit with a net that is not zero, and each
    /// measure it is in, the row of its holding after the net. `sides` is each unit's own; `before` is each unit's holding
    /// in each measure as the engine read it before the transaction (a holding that was never opened is no entry, and the
    /// net opens it). Rows are numbered from `lines`, in unit and measure order, so every reader numbers them alike.
    ///
    /// # Errors
    /// `UnitUnknown` when a unit with a net has no sides; `AmountOverflow` when a net or a balance does not fit an amount;
    /// `HoldingBelowZero` or `HoldingAboveZero` when a balance is one the unit's sides refuse (rule 4); `LineOverflow`.
    pub fn of(nets: &Nets, sides: &BTreeMap<Uuid, Sides>, before: &BTreeMap<(Uuid, Uuid), Holding>, lines: &mut Lines) -> Result<Self, Refusal> {
        let mut by_unit: BTreeMap<Uuid, Vec<HoldingRow>> = BTreeMap::new();
        for (unit, measure, net) in nets.measured() {
            let own = sides.get(&unit).ok_or(Refusal::UnitUnknown)?;
            let moved = amount::of_net(net)?;
            let holding = match before.get(&(unit, measure)) {
                Some(held) => held.after(own, moved)?,
                None => Holding::open(own, measure, moved)?,
            };
            let rows = match by_unit.entry(unit) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            rows.push(HoldingRow::recorded(nets.wall(), unit, nets.transaction(), lines.holding()?, moved, holding));
        }
        Ok(Self { wall: nets.wall(), tx: nets.transaction(), by_unit })
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// Each unit whose holdings the transaction changed, in unit order, with its rows in measure order: no unit is looked up,
    /// so none is absent.
    pub fn by_unit(&self) -> impl Iterator<Item = (Uuid, &[HoldingRow])> {
        self.by_unit.iter().map(|(unit, rows)| (*unit, rows.as_slice()))
    }

    /// The rows of `unit`, in measure order, where the transaction's paths changed it; `None` names a unit they did not
    /// change, a case each caller matches.
    pub(crate) fn rows_of(&self, unit: Uuid) -> Option<&[HoldingRow]> {
        self.by_unit.get(&unit).map(Vec::as_slice)
    }
}
