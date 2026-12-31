//! Bar 5, correct, at the judge: a modded unit is judged in every act by its kind as its mod modifies it (founder-rulings.md,
//! 2026-11-19, "do A"; design.md, Mods: "A unit's mod may add, tighten or loosen while the promises hold"). Its pin is made from its
//! kind property (`Pin::under`) and every rule the judge reads of its kind, its steps, the attributes it describes and the measures it
//! holds value in, is the mod's. Each rule has its good case beside its refusal case; no database.

use std::collections::BTreeMap;
use unit::records::Stateful;
use super::{KIND, NOTE, STATE, classed_under, closing, first, kinds_of, listing, modded_under, no_hold, plain};
use support::failure::Failure;
use base::fact::FactValue;
use base::id::Uuid;
use engine::cause::Cause;
use engine::kind_rules::act_plan::{ActPlan, Under};
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::refusal::Rule;
use record::start::Modded;
use record::value::{Permit, Sides};
use unit::membership::Membership;
use unit::mods::Mod;
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Shelf, Version};

const ONE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01);
const TWO: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b02);
const EXTRA: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b03);
const HELD_IN: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b04);
const ADDED_IN: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b05);

/// A plan of a later act on the unit `ONE` under the kind property `under`.
fn on(under: &Under) -> ActPlan {
    ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(ONE, under.clone())
}

/// The plan's judgment, as the cause and code it is refused with, or "applies".
fn told(kinds: &WallKinds, plan: &ActPlan) -> String {
    match kinds.judge(plan) {
        Ok(()) => String::from("applies"),
        Err(cause) => format!("{cause:?} {}", cause.code()),
    }
}

fn want(got: &str, cause: &Cause) -> bool {
    got == format!("{cause:?} {}", cause.code())
}

#[test]
fn correct_a_later_step_a_units_mod_drops_is_refused_for_it_beside_the_unit_of_no_mod_and_a_step_the_mod_keeps() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let modded = modded_under(&base, no_hold()?)?;
    let dropped = told(&kinds, &on(&modded).step(ONE, "open", "held"));
    let kept = told(&kinds, &on(&modded).step(ONE, "open", "sold"));
    let plain_held = told(&kinds, &on(&plain()?).step(ONE, "open", "held"));
    support::say!("[correct] a modded unit's step to held, which its mod drops: {dropped}; its step to sold: {kept}; a unit of no mod to held: {plain_held}");
    if want(&dropped, &Cause::Kind(Rule::StateStepNotAllowed)) && kept == "applies" && plain_held == "applies" { Ok(()) } else { Err(Failure::unequal("the step the mod drops, the step it keeps, and the dropped step for a unit of no mod", &(Cause::Kind(Rule::StateStepNotAllowed), "applies", "applies"), &(dropped, kept, plain_held))) }
}

#[test]
fn correct_a_later_step_a_units_mod_adds_applies_for_it_beside_the_unit_of_no_mod_refused_it() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let modded = modded_under(&base, closing()?)?;
    let added = told(&kinds, &on(&modded).step(ONE, "sold", "closed"));
    let plain_closed = told(&kinds, &on(&plain()?).step(ONE, "sold", "closed"));
    support::say!("[correct] a modded unit's step sold to closed, which its mod adds: {added}; a unit of no mod: {plain_closed}");
    if added == "applies" && want(&plain_closed, &Cause::Kind(Rule::StateStepNotAllowed)) { Ok(()) } else { Err(Failure::unequal("the step the mod adds, and the same step for a unit of no mod", &("applies", Cause::Kind(Rule::StateStepNotAllowed)), &(added, plain_closed))) }
}

#[test]
fn correct_a_fact_of_an_attribute_a_units_mod_adds_is_described_for_it_at_its_start_and_later_beside_the_unit_of_no_mod_refused() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let modded = modded_under(&base, listing()?.with(EXTRA, Sensitivity::NotSensitive)?)?;
    let open = FactValue::text("open")?;
    let extra = FactValue::text("extra")?;
    let later = |under: &Under| on(under).facts(ONE, BTreeMap::from([(EXTRA, extra.clone())]));
    let start = |under: &Under| on(under).began(ONE).facts(ONE, BTreeMap::from([(STATE, open.clone()), (EXTRA, extra.clone())]));
    let (modded_later, plain_later) = (told(&kinds, &later(&modded)), told(&kinds, &later(&plain()?)));
    let (modded_start, plain_start) = (told(&kinds, &start(&modded)), told(&kinds, &start(&plain()?)));
    let refused = Cause::Kind(Rule::Unit(KindRefusal::AttributeNotInKind));
    support::say!("[correct] a fact the mod adds, later: modded {modded_later}, no mod {plain_later}; at the start: modded {modded_start}, no mod {plain_start}");
    let right = modded_later == "applies" && want(&plain_later, &refused) && modded_start == "applies" && want(&plain_start, &refused);
    if right { Ok(()) } else { Err(Failure::unequal("a fact the mod adds: later with the mod, later with none, at the start with the mod, at the start with none", &("applies", &refused, "applies", &refused), &(modded_later, plain_later, modded_start, plain_start))) }
}

#[test]
fn correct_a_leg_in_a_measure_a_units_mod_adds_is_balanced_for_it_beside_units_of_no_mod_refused() -> Result<(), Failure> {
    let valued = listing()?.valued(Sides::declare(Permit::Allowed, Permit::Allowed)).measuring(HELD_IN)?;
    let base: Version<Entity> = Shelf::<Entity>::of(base::id::issue()).declared(KIND, valued.clone())?.1;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let modded = modded_under(&base, valued.measuring(ADDED_IN)?)?;
    let legs = |under: &Under, measure: Uuid| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(ONE, under.clone()).unit(TWO, under.clone()).leg(ONE, measure, -5).leg(TWO, measure, 5);
    let added = told(&kinds, &legs(&modded, ADDED_IN));
    let plain_added = told(&kinds, &legs(&plain()?, ADDED_IN));
    let plain_held = told(&kinds, &legs(&plain()?, HELD_IN));
    support::say!("[correct] two modded units moving 5 in the measure their mod adds: {added}; two of no mod in it: {plain_added}; in the kind's own measure: {plain_held}");
    if added == "applies" && want(&plain_added, &Cause::Kind(Rule::Unit(KindRefusal::MeasureNotInKind))) && plain_held == "applies" { Ok(()) } else { Err(Failure::unequal("a leg in the measure the mod adds, the same with no mod, and one in the measure the kind holds", &("applies", Cause::Kind(Rule::Unit(KindRefusal::MeasureNotInKind)), "applies"), &(added, plain_added, plain_held))) }
}

#[test]
fn correct_a_later_act_on_a_unit_whose_kind_property_holds_a_mod_of_another_class_is_refused_class_mismatch_beside_its_own_class() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let misclassed = classed_under(&base, no_hold()?, <Membership as Body>::CLASS.number())?;
    let wrong = told(&kinds, &on(&misclassed).step(ONE, "open", "sold"));
    let right = told(&kinds, &on(&modded_under(&base, no_hold()?)?).step(ONE, "open", "sold"));
    support::say!("[correct] a later step of a unit whose mod is of the Membership class: {wrong}; of its own class: {right}");
    if want(&wrong, &Cause::Kind(Rule::Unit(KindRefusal::ClassMismatch))) && right == "applies" { Ok(()) } else { Err(Failure::unequal("a step under a mod of another class, and under one of its own class", &(Cause::Kind(Rule::Unit(KindRefusal::ClassMismatch)), "applies"), &(wrong, right))) }
}

#[test]
fn connected_a_later_act_on_a_modded_unit_of_a_kind_the_wall_does_not_hold_is_refused_beside_one_it_holds() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let made = Mod::of(&base, no_hold()?)?;
    let unheld = Under::modded("unheld", 1, Modded::of(made.class().number(), &made.encoded())?)?;
    let refused = told(&kinds, &on(&unheld).step(ONE, "open", "sold"));
    let held = told(&kinds, &on(&modded_under(&base, no_hold()?)?).step(ONE, "open", "sold"));
    support::say!("[connected] a later step of a modded unit of a kind the wall does not hold: {refused}; of the kind it holds: {held}");
    if want(&refused, &Cause::Kind(Rule::UnitOfNoKindInForce)) && held == "applies" { Ok(()) } else { Err(Failure::unequal("a step of a kind the wall does not hold, and of one it holds", &(Cause::Kind(Rule::UnitOfNoKindInForce), "applies"), &(refused, held))) }
}

#[test]
fn correct_a_pin_made_from_a_kind_property_carries_its_mod_and_one_of_no_mod_equals_the_plain_pin() -> Result<(), Failure> {
    let base = first()?;
    let modded = modded_under(&base, no_hold()?)?;
    let plain_pin = plain()?;
    let other = modded_under(&base, closing()?)?;
    support::say!("[correct] a pin of no mod equals Under::of: {}; a modded pin differs from it: {}; two mods give two pins: {}", plain_pin == Under::of(KIND, 1)?, modded != plain_pin, modded != other);
    if plain_pin == Under::of(KIND, 1)? && modded != plain_pin && modded != other && modded.name() == KIND && modded.version() == 1 { Ok(()) } else { Err(Failure::unequal("the modded pin, the pin of no mod and the pin of another mod", &("three pins, each its own", KIND, 1), &(modded, plain_pin, other))) }
}

/// The note attribute is described by the kind and its mods alike: a later fact of it applies for both.
#[test]
fn correct_a_fact_the_kind_and_the_mod_both_describe_applies_for_a_modded_unit_and_one_of_no_mod() -> Result<(), Failure> {
    let base = first()?;
    let kinds = kinds_of(std::slice::from_ref(&base))?;
    let note = FactValue::text("a note")?;
    let modded = told(&kinds, &on(&modded_under(&base, no_hold()?)?).facts(ONE, BTreeMap::from([(NOTE, note.clone())])));
    let plain_note = told(&kinds, &on(&plain()?).facts(ONE, BTreeMap::from([(NOTE, note)])));
    support::say!("[correct] a later note: modded {modded}; no mod {plain_note}");
    if modded == "applies" && plain_note == "applies" { Ok(()) } else { Err(Failure::unequal("a later note with the mod, and with none", &("applies", "applies"), &(modded, plain_note))) }
}
