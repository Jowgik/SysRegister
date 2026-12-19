//! Holds the legs of an act to a sum of zero in each measure, every leg in a measure its unit's kind declares.

use crate::kind_rules::act_plan::ActPlan;
use crate::kind_rules::kinds::{HeldValue, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use std::collections::BTreeMap;

impl WallKinds {
    /// The legs of the act: each leg is in a measure the kind of its unit declares, and each measure sums to zero across the act,
    /// whatever kinds the units that hold it are (design.md section 5: "Each measure sums to zero per act"). A leg on a unit whose kind
    /// does not declare its measure is refused, for every kind: `ValueNotDeclared` for a kind that holds no value, `LegsNotBalanced` for
    /// a value kind; a leg on a unit of no kind is refused `UnitWithoutKind`.
    pub(super) fn legs(&self, act: &ActPlan) -> Result<(), Rule> {
        let mut sums: BTreeMap<Uuid, i128> = BTreeMap::new();
        for landed in act.legs() {
            let pin = act.pin_of(landed.unit()).ok_or(Rule::UnitWithoutKind)?;
            // The check at the act stays whatever type built the leg: the unit's kind is read from the wall's pin, which no type a caller
            // holds can state. The measure is asked of the kind (`Held::leg_in`), the one answer `Declared::between` asks too.
            self.resolved(pin)?.leg_in(landed.measure())?;
            // Every leg is summed, the legs on units of kinds that hold no value included: a path lowers one holding and raises another
            // (design.md section 5), so a sum that leaves out one end of a path is never zero.
            // The net of the act is what must be zero, not each running total: the sum is held in a type wider than a leg, so the legs of a
            // balanced act that pass the range of an amount on the way sum to zero all the same. A sum of at most 2^64 legs of an i64 each
            // stays inside an i128; a sum past it is refused with the record unit's `AmountOverflow`, never saturated.
            let sum = sums.entry(landed.measure()).or_insert(0);
            *sum = sum.checked_add(i128::from(landed.minor())).ok_or_else(|| Rule::from(record::refusal::Refusal::AmountOverflow))?;
        }
        if sums.values().all(|sum| *sum == 0) { Ok(()) } else { Err(Rule::LegsNotBalanced) }
    }
}
