//! Start (rule 3, founder-rulings.md#start): a start states any number of facts (the core sets no least count; founder, 2026-11-12, on
//! JG314: "retire? update."), and a value only where its unit holds one; zero is a stated
//! value. A unit's required properties are its id, time, hash, seal, state and facts, not value
//! (founder-rulings.md#atoms-and-units, 2026-11-12). Rule 4's two sides are
//! set at the start and never changed. Each refusal is asserted by its exact variant beside the good start. The rows of a
//! start are made by the start itself, so none can be of another unit, wall or transaction: there is no refusal to assert
//! for that, and the compile proof holds it (programs/record).

mod checked;
mod opened;
#[path = "../../../record/tests/common/mod.rs"]
mod common;
mod transacted;

use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::declaration::{Declarations, Terms};
use base::text;
use base::id as measure;
use base::id as attribute;
use common::{fine, want};
use base::fact::FactValue;
use record::fact::{Stance, Statement};
use record::line::Lines;
use record::refusal::Refusal;
use record::start::{Start, Started};
use record::state::Changes;
use record::value::{Permit, Sides};
use std::collections::BTreeMap;
use base::id::{self, Uuid};


struct World {
    wall: Uuid,
    unit: Uuid,
    tx: Uuid,
}

fn world() -> World {
    World { wall: id::issue(), unit: id::issue(), tx: id::issue() }
}

fn fact(stance: Stance) -> Result<Statement, String> {
    let text = fine("a text", text::parse("a name"))?;
    let value = FactValue::text(text).map_err(|r| format!("{r:?}"))?;
    let fact = checked::checked(attribute::issue(), &value)?;
    Ok(Statement::of(stance, fact))
}

fn open() -> Sides {
    Sides::declare(Permit::Allowed, Permit::Allowed)
}

/// A start of one fact whose unit is given `minor` by a path from a unit that may owe (design.md, section 5): the start's own
/// result, inside the result of building its inputs.
fn begin(w: &World, sides: Sides, minor: i64) -> Result<Result<Started, Refusal>, String> {
    let by = transacted::by(w.wall, w.tx, 0)?;
    let facts = [fact(Stance::Assert)?];
    let made = opened::holdings(by.header(), w.unit, sides.clone(), measure::issue(), &[minor], &BTreeMap::new())?;
    Ok(made.and_then(|holdings| { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1)?), &mut Lines::begin(), &facts, &holdings) }))
}

#[test]
fn correct_a_start_states_a_fact_and_a_value_and_zero_is_a_value() -> Result<(), String> {
    let w = world();
    let started = fine("a start with a fact and a zero", begin(&w, open(), 0)?)?;
    let start = started.start();
    if start.unit() == w.unit && start.tx() == w.tx && start.wall() == w.wall && start.sides() == open() {
        Ok(())
    } else {
        Err(String::from("the start does not name what it was begun with"))
    }
}

/// The core sets no least count of facts (founder, 2026-11-12, on JG314: "retire? update."): a start with no fact, or
/// with a retraction only, starts and makes the rows it states. A start missing a fact its declaration requires is
/// refused by the engine, which holds the declaration, under JG314; its test is the engine's.
#[test]
fn correct_a_start_without_a_fact_is_applied() -> Result<(), String> {
    let measure = measure::issue();
    for (name, stated, want_facts) in [
        ("no fact", Vec::new(), 0),
        ("a retraction only", vec![fact(Stance::Retract)?], 1),
        ("a retraction beside an assertion", vec![fact(Stance::Retract)?, fact(Stance::Assert)?], 2),
    ] {
        let w = world();
        let by = transacted::by(w.wall, w.tx, 0)?;
        let held = fine(name, opened::holdings(by.header(), w.unit, open(), measure, &[0], &BTreeMap::new())?)?;
        let started = fine(name, { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(open(), record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &stated, &held) })?;
        let (facts, holdings) = started.into_parts().1.into_rows();
        if facts.len() != want_facts || !holdings.is_empty() {
            return Err(format!("{name}: {} facts and {} lines, not {want_facts} and none: a path of zero changes nothing (design.md, section 5)", facts.len(), holdings.len()));
        }
    }
    Ok(())
}

#[test]
fn connected_every_row_a_start_makes_is_of_its_wall_unit_and_transaction() -> Result<(), String> {
    let w = world();
    let started = fine("a start", begin(&w, open(), 3)?)?;
    if started.changes().wall() != w.wall || started.changes().unit() != w.unit || started.changes().tx() != w.tx {
        return Err(String::from("the changes a start made do not name its wall, unit and transaction"));
    }
    let (_start, changes) = started.into_parts();
    let (facts, holdings) = changes.into_rows();
    if facts.len() != 1 || holdings.len() != 1 {
        return Err(format!("{} facts and {} lines, not 1 and 1", facts.len(), holdings.len()));
    }
    if facts.iter().any(|row| row.wall() != w.wall || row.unit() != w.unit || row.tx() != w.tx)
        || holdings.iter().any(|row| row.wall() != w.wall || row.unit() != w.unit || row.tx() != w.tx)
    {
        return Err(String::from("a row of a start is of another wall, unit or transaction"));
    }
    Ok(())
}

#[test]
fn correct_a_start_holds_its_value_to_its_own_sides() -> Result<(), String> {
    let w = world();
    let may_not_owe = Sides::declare(Permit::Refused, Permit::Allowed);
    want("a debt where it may not owe", begin(&w, may_not_owe, -5)?, Refusal::HoldingBelowZero)?;
    let may_not_hold = Sides::declare(Permit::Allowed, Permit::Refused);
    want("a credit where it may not hold", begin(&w, may_not_hold, 5)?, Refusal::HoldingAboveZero)?;
    fine("a debt where it may owe", begin(&w, open(), -5)?).map(|_started| ())
}

/// design.md, section 5: a path opens the holding it first reaches, and only in a measure its wall declares (JG068, the
/// refusal that replaces JG323). The good case stands beside the refusal.
#[test]
fn correct_a_path_names_only_a_measure_its_wall_declares() -> Result<(), String> {
    let w = world();
    let stated = measure::issue();
    let declaring = transacted::by(w.wall, id::issue(), 0)?;
    let mut declarations = Declarations::by(declaring.header());
    declarations.measure(Vec::new(), &std::collections::BTreeMap::new(), stated).map_err(|r| format!("a measure declaration refused: {r:?}"))?;
    let (_facts, rows, _fact_ends, _measure_ends) = declarations.parts();
    let terms = Terms::of(declaring.header().wall(), Vec::new(), &std::collections::BTreeMap::new(), rows.iter().map(|row| row.kept()).collect(), &std::collections::BTreeMap::new()).map_err(|r| format!("the terms refused: {r:?}"))?;
    terms.holds(stated).map_err(|r| format!("a declared measure refused: {r:?}"))?;
    match terms.holds(measure::issue()) {
        Err(DeclarationRefusal::MeasureNotDeclared) => {}
        other => return Err(format!("a measure no declaration stands for: want MeasureNotDeclared (JG068), got {other:?}")),
    }
    let by = transacted::by(w.wall, w.tx, 0)?;
    let held = fine("a path in the declared measure", opened::holdings(by.header(), w.unit, open(), stated, &[4], &BTreeMap::new())?)?;
    let started = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(open(), record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[fact(Stance::Assert)?], &held) })?;
    let (_facts, holdings) = started.into_parts().1.into_rows();
    match holdings.first() {
        Some(row) if row.balance() == 4 && row.measure() == stated => Ok(()),
        other => Err(format!("a path of 4 in the declared measure opened {other:?}, not a holding of 4")),
    }
}

#[test]
fn connected_a_start_and_its_changes_take_their_wall_and_transaction_from_the_transaction() -> Result<(), String> {
    let w = world();
    let stated = measure::issue();
    let by = transacted::by(w.wall, w.tx, 0)?;
    let held = fine("no holding", opened::holdings(by.header(), w.unit, open(), stated, &[0], &BTreeMap::new())?)?;
    let started = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(open(), record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[fact(Stance::Assert)?], &held) })?;
    let (start, changes) = started.into_parts();
    if start.wall() != by.header().wall() || start.tx() != by.header().id() {
        return Err(String::from("a start does not hold the wall and the id of its transaction"));
    }
    if changes.wall() != by.header().wall() || changes.tx() != by.header().id() {
        return Err(String::from("a start's changes do not hold the wall and the id of its transaction"));
    }
    let later = transacted::by(w.wall, id::issue(), 0)?;
    let adds = fine("a path to the unit in the stated measure", opened::holdings(later.header(), w.unit, open(), stated, &[4], &BTreeMap::new())?)?;
    let made = fine("changes by a transaction of the unit's wall", { let hd = (later.header()).clone(); Changes::of(&start, hd.wall(), hd.id(), &mut Lines::begin(), &[], &adds) })?;
    if made.wall() != w.wall || made.tx() != later.header().id() {
        return Err(String::from("changes do not hold the unit's wall and the id of their transaction"));
    }
    let foreign = transacted::by(id::issue(), id::issue(), 0)?;
    let foreign_adds = fine("a path of another wall", opened::holdings(foreign.header(), w.unit, open(), stated, &[4], &BTreeMap::new())?)?;
    want(
        "changes by a transaction of another wall",
        { let hd = (foreign.header()).clone(); Changes::of(&start, hd.wall(), hd.id(), &mut Lines::begin(), &[], &foreign_adds) },
        Refusal::RowForeign,
    )
}

#[test]
fn connected_changes_named_for_another_wall_than_their_unit_or_holdings_of_another_transaction_are_refused() -> Result<(), String> {
    let w = world();
    let stated = measure::issue();
    let by = transacted::by(w.wall, w.tx, 0)?;
    let held = fine("no holding", opened::holdings(by.header(), w.unit, open(), stated, &[0], &BTreeMap::new())?)?;
    let started = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), w.unit, record::start::Born::of(open(), record::start::Under::of("Agent", 1).map_err(|failure| format!("{failure:?}"))?), &mut Lines::begin(), &[fact(Stance::Assert)?], &held) })?;
    let (start, _changes) = started.into_parts();
    let later = transacted::by(w.wall, id::issue(), 0)?;
    let adds = fine("a path to the unit", opened::holdings(later.header(), w.unit, open(), stated, &[4], &BTreeMap::new())?)?;
    fine("changes by the transaction of its holdings", Changes::of(&start, w.wall, later.header().id(), &mut Lines::begin(), &[], &adds)).map(|_changes| ())?;
    want("changes named for another wall, the holdings of the unit's", Changes::of(&start, id::issue(), later.header().id(), &mut Lines::begin(), &[], &adds), Refusal::RowForeign)?;
    want("changes by another transaction than their holdings'", Changes::of(&start, w.wall, id::issue(), &mut Lines::begin(), &[], &adds), Refusal::RowForeign)
}
