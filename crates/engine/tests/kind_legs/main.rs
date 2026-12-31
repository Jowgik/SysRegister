//! The legs of an act are balanced per measure across the act, whatever kinds the units that hold the value are (design.md
//! section 5: "Each measure sums to zero per act"). The judge is a function of the wall's kinds and the act's plan
//! (`engine::kind_rules::judge`); no database is needed. Each good case has its refusal beside it, checked by variant.

use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::kind_rules::act_plan::{ActPlan, Under};
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use record::value::{Permit, Sides};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf};
use engine::kind_rules::kinds::HeldKind;
use support::failure::Failure;

#[track_caller]
fn refused_with(got: Result<(), Cause>, rule: Rule) -> Result<(), Failure> {
    let want = Cause::Kind(rule);
    match got {
        Err(found) if found == want => Ok(()),
        other => Err(Failure::unrefused(&want, &other)),
    }
}

/// A wall whose kinds are a "buyer" and a "cash drawer", two Entity kinds that both hold value in gold.
fn wall(gold: Uuid) -> Result<WallKinds, Failure> {
    let wall = id::issue();
    let mut kinds = WallKinds::of(wall);
    for name in ["buyer", "cash drawer"] {
        let body = Entity::new(id::issue(), "open", Sensitivity::NotSensitive, unit::access::Access::Open)?.valued(Sides::declare(Permit::Allowed, Permit::Allowed)).measuring(gold)?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared(name, body)?;
        let row = Declaration::of(wall, id::issue(), engine::kind_rules::kinds::Held::stored(<Entity as Body>::CLASS.number(), version.name(), version.version(), &version.encoded())?);
        kinds = kinds.declared(&row)?;
    }
    Ok(kinds)
}

#[test]
fn a_path_between_units_of_two_kinds_balances_in_its_measure_and_an_unbalanced_one_is_refused_jg1251() -> Result<(), Failure> {
    let (gold, silver) = (id::issue(), id::issue());
    let kinds = wall(gold)?;
    let (payer, till) = (id::issue(), id::issue());
    let (buyer, drawer) = (Under::of("buyer", 1)?, Under::of("cash drawer", 1)?);
    let both = || ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(payer, buyer.clone()).unit(till, drawer.clone());
    kinds.judge(&both().leg(payer, gold, -5).leg(till, gold, 5))?;
    refused_with(kinds.judge(&both().leg(payer, gold, -5).leg(till, gold, 4)), Rule::LegsNotBalanced)?;
    refused_with(kinds.judge(&both().leg(payer, gold, -5)), Rule::LegsNotBalanced)?;
    refused_with(kinds.judge(&both().leg(payer, silver, -5).leg(till, silver, 5)), Rule::Unit(unit::refusal::Refusal::MeasureNotInKind))
}
