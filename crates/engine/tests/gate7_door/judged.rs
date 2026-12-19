//! The judge alone, given a plan built part by part (`engine::kind_rules::judge::judge`): a unit the act starts or changes, by a fact,
//! a state step or a path, that is pinned to no kind is refused `UnitWithoutKind` (JG1258), never skipped, and one pinned to a kind
//! the wall does not hold is refused `UnitOfNoKindInForce` (JG1253); each beside the same plan with the unit pinned to a kind in force.
//! No database is needed.

use std::collections::BTreeMap;
use unit::records::Stateful;
use super::shown;
use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::kind_rules::act_plan::{ActPlan, Under};

/// A plan's unit, pinned to the kind `pin` names, or left unpinned for none: the plan states no pin for a unit pinned to no kind.
trait Pinned {
    fn pinned(self, unit: Uuid, pin: Option<Under>) -> Self;
}

impl Pinned for ActPlan {
    fn pinned(self, unit: Uuid, pin: Option<Under>) -> Self {
        match pin {
            Some(pin) => self.unit(unit, pin),
            None => self,
        }
    }
}
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use record::value::{Permit, Sides};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf};
use engine::kind_rules::kinds::HeldKind;

/// A wall that holds version 1 of "purse": open, then capped, holding value in `gold`.
fn wall(state: Uuid, gold: Uuid) -> Result<WallKinds, String> {
    let wall = id::issue();
    let body = Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|kind| kind.then("open", "capped"))
        .map(|kind| kind.valued(Sides::declare(Permit::Allowed, Permit::Allowed)))
        .and_then(|kind| kind.measuring(gold))
        .map_err(shown)?;
    let (_shelf, version) = Shelf::<Entity>::of(wall).declared("purse", body).map_err(shown)?;
    let row = Declaration::of(wall, id::issue(), engine::kind_rules::kinds::Held::stored(<Entity as Body>::CLASS.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?);
    WallKinds::of(wall).declared(&row).map_err(shown)
}

fn said(got: &Result<(), Cause>) -> String {
    match got {
        Ok(()) => String::from("held"),
        Err(cause) => format!("refused {} ({cause:?})", cause.code()),
    }
}

/// `refused` is refused with exactly `rule` and `held` holds.
fn beside(what: &str, refused: &Result<(), Cause>, rule: Rule, held: &Result<(), Cause>) -> Result<(), String> {
    println!("correct: {what}: {}; pinned to the kind in force: {}", said(refused), said(held));
    match (refused, held) {
        (Err(Cause::Kind(found)), Ok(())) if *found == rule => Ok(()),
        other => Err(format!("{what}: want {} ({rule:?}) beside held, got {other:?}", rule.code())),
    }
}

#[test]
fn correct_a_unit_an_act_changes_by_a_fact_a_step_or_a_path_pinned_to_no_kind_is_refused_jg1258_beside_one_pinned() -> Result<(), String> {
    let (state, gold) = (base::id::issue(), base::id::issue());
    let kinds = wall(state, gold)?;
    let (unit, other) = (id::issue(), id::issue());
    let purse_pin = Under::of("purse", 1).map_err(shown)?;
    let purse = || Some(purse_pin.clone());
    let open = BTreeMap::from([(state, FactValue::text("open").map_err(shown)?)]);
    let fact = |pin: Option<Under>| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).pinned(unit, pin).facts(unit, open.clone());
    beside("a unit whose fact changes", &kinds.judge(&fact(None)), Rule::UnitWithoutKind, &kinds.judge(&fact(purse())))?;
    let step = |pin: Option<Under>| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).pinned(unit, pin).step(unit, "open", "capped");
    beside("a unit that steps", &kinds.judge(&step(None)), Rule::UnitWithoutKind, &kinds.judge(&step(purse())))?;
    let path = |pin: Option<Under>| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).pinned(unit, pin).pinned(other, purse()).leg(unit, gold, -5).leg(other, gold, 5);
    beside("the source of a path", &kinds.judge(&path(None)), Rule::UnitWithoutKind, &kinds.judge(&path(purse())))?;
    let reached = |pin: Option<Under>| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).pinned(other, purse()).pinned(unit, pin).leg(other, gold, -5).leg(unit, gold, 5);
    beside("the end of a path", &kinds.judge(&reached(None)), Rule::UnitWithoutKind, &kinds.judge(&reached(purse())))
}

#[test]
fn correct_a_unit_of_a_path_pinned_to_a_kind_or_a_version_the_wall_does_not_hold_is_refused_jg1253_beside_one_in_force() -> Result<(), String> {
    let (state, gold) = (base::id::issue(), base::id::issue());
    let kinds = wall(state, gold)?;
    let (unit, other) = (id::issue(), id::issue());
    let purse = Under::of("purse", 1).map_err(shown)?;
    let path = |pin: Under| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, pin).unit(other, purse.clone()).leg(unit, gold, -5).leg(other, gold, 5);
    let held = kinds.judge(&path(Under::of("purse", 1).map_err(shown)?));
    beside("a path from a unit of a kind never declared", &kinds.judge(&path(Under::of("never declared", 1).map_err(shown)?)), Rule::UnitOfNoKindInForce, &held)?;
    beside("a path from a unit of a version above the one in force", &kinds.judge(&path(Under::of("purse", 2).map_err(shown)?)), Rule::UnitOfNoKindInForce, &held)
}

#[test]
fn correct_a_path_whose_leg_is_in_a_measure_its_units_kind_does_not_declare_is_refused_jg1251_beside_one_in_its_measure() -> Result<(), String> {
    let (state, gold, silver) = (base::id::issue(), base::id::issue(), base::id::issue());
    let kinds = wall(state, gold)?;
    let (unit, other) = (id::issue(), id::issue());
    let purse = Under::of("purse", 1).map_err(shown)?;
    let path = |measure: Uuid| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, purse.clone()).unit(other, purse.clone()).leg(unit, measure, -5).leg(other, measure, 5);
    beside("a path in a measure the kind does not declare", &kinds.judge(&path(silver)), Rule::Unit(unit::refusal::Refusal::MeasureNotInKind), &kinds.judge(&path(gold)))
}
