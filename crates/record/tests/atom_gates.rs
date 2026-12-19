//! Both record doors refuse two facts of one attribute with the record's own code (JG311): a start (`Start::begin`) and a
//! change (`Changes::of`) hold their facts in the one order of `base::fact::ordered`, each attribute once.

use base::fact::{Fact, FactValue};
use base::id::Uuid;
use record::fact::Statement;
use record::line::Lines;
use record::path::Nets;
use record::refusal::Refusal;
use record::start::{Born, Start};
use record::state::Changes;
use record::value::{Holdings, Permit, Sides};
use std::collections::BTreeMap;
use support::row::{good, want_coded};

const WALL: u128 = 1;

fn no_holdings(wall: Uuid, tx: Uuid, lines: &mut Lines) -> Result<Holdings, String> {
    let nets = Nets::of(wall, tx, &[]).map_err(|failure| format!("{failure:?}"))?;
    Holdings::of(&nets, &BTreeMap::new(), &BTreeMap::new(), lines).map_err(|failure| format!("{failure:?}"))
}

fn kind() -> Result<record::start::Under, String> {
    record::start::Under::of("listing", 1).map_err(|failure| format!("{failure:?}"))
}

/// Two statements of one attribute, with different values.
fn twice() -> Result<[Statement; 2], String> {
    let attribute = Uuid::from_u128(4);
    let one = FactValue::text("one").map_err(|failure| format!("{failure:?}"))?;
    let two = FactValue::text("two").map_err(|failure| format!("{failure:?}"))?;
    Ok([Statement::assert(Fact::of(attribute, one)), Statement::assert(Fact::of(attribute, two))])
}

fn sides() -> Sides {
    Sides::declare(Permit::Refused, Permit::Refused)
}

#[test]
fn correct_two_facts_of_one_attribute_are_refused_at_a_start_jg311() -> Result<(), String> {
    let (wall, tx, unit) = (Uuid::from_u128(WALL), Uuid::from_u128(1_000), Uuid::from_u128(3));
    let mut lines = Lines::begin();
    let held = no_holdings(wall, tx, &mut lines)?;
    let facts = twice()?;
    want_coded("two facts of one attribute at a start", Start::begin(wall, tx, unit, Born::of(sides(), kind()?), &mut lines, &facts, &held).map(|_started| ()), Refusal::FactAttributeRepeated, "JG311")
}

#[test]
fn correct_two_facts_of_one_attribute_are_refused_at_a_change_jg311() -> Result<(), String> {
    let (wall, first, unit) = (Uuid::from_u128(WALL), Uuid::from_u128(1_000), Uuid::from_u128(3));
    let (mut start_lines, mut change_lines) = (Lines::begin(), Lines::begin());
    let start_held = no_holdings(wall, first, &mut start_lines)?;
    let one = Statement::assert(Fact::of(Uuid::from_u128(4), FactValue::text("open").map_err(|failure| format!("{failure:?}"))?));
    let started = good("a start", Start::begin(wall, first, unit, Born::of(sides(), kind()?), &mut start_lines, &[one], &start_held))?;
    let (start, _rows) = started.into_parts();
    let second = Uuid::from_u128(2_000);
    let held = no_holdings(wall, second, &mut change_lines)?;
    let facts = twice()?;
    want_coded("two facts of one attribute at a change", Changes::of(&start, wall, second, &mut change_lines, &facts, &held).map(|_rows| ()), Refusal::FactAttributeRepeated, "JG311")
}
