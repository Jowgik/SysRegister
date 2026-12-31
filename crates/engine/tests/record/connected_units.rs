//! Connected (rule 2, rule 3): a fact, a line of value or a version names a unit that has a start in its wall, and a unit
//! starts once. Each refusal is asserted by its exact variant beside the good case.

mod checked;
mod opened;
#[path = "../../../record/tests/common/mod.rs"]
mod common;
mod transacted;

use base::id as measure;
use base::text;
use base::id as attribute;
use common::{fine, want};
use base::fact::FactValue;
use record::fact::Statement;
use record::line::Lines;
use record::refusal::Refusal;
use record::start::Start;
use record::value::{Holdings, Permit, Sides};
use base::id::{self, Uuid};
use std::collections::BTreeMap;
use support::failure::Failure;
use transaction::Header;


fn started(wall: Uuid, unit: Uuid) -> Result<Start<base::mark::Read>, Failure> {
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    let text = fine("a text", text::parse("a name"))?;
    let fact = Statement::assert(checked::checked(attribute::issue(), &FactValue::text(text)?)?);
    let by = transacted::by(wall, id::issue(), 0)?;
    let made = fine("a start", { let hd = (by.header()).clone(); Start::begin(hd.wall(), hd.id(), unit, record::start::Born::of(sides, record::start::Under::of("Agent", 1)?), &mut Lines::begin(), &[fact], &no_holdings(by.header())?) })?;
    Ok(made.into_parts().0.kept())
}

#[test]
fn connected_a_unit_is_found_only_by_its_start_in_its_own_wall() -> Result<(), Failure> {
    let wall = id::issue();
    let unit = id::issue();
    let starts = fine("the starts", Start::held(wall, vec![started(wall, unit)?, started(wall, id::issue())?]))?;
    let found = fine("a unit with a start", starts.found(wall, unit))?;
    if found.unit() != unit {
        return Err(Failure::unequal("the unit whose start was found", &unit, &found.unit()));
    }
    want("a unit with no start", starts.found(wall, id::issue()), &Refusal::UnitUnknown)?;
    want("the unit of another wall", starts.found(id::issue(), unit), &Refusal::UnitUnknown)?;
    want("no starts at all", fine("no starts", Start::held(wall, Vec::new()))?.found(wall, unit), &Refusal::UnitUnknown)
}

#[test]
fn connected_a_unit_starts_once() -> Result<(), Failure> {
    let wall = id::issue();
    let unit = id::issue();
    let starts = fine("the starts", Start::held(wall, vec![started(wall, unit)?]))?;
    fine("a unit with no start", starts.vacant(wall, &[id::issue()]))?;
    fine("no starts at all", fine("no starts", Start::held(wall, Vec::new()))?.vacant(wall, &[unit]))?;
    fine("the same id in another wall", starts.vacant(id::issue(), &[unit]))?;
    want("a unit that has started", starts.vacant(wall, &[unit]), &Refusal::UnitAlreadyStarted)?;
    let new = id::issue();
    want("a unit named twice", starts.vacant(wall, &[new, new]), &Refusal::UnitAlreadyStarted)
}

#[test]
fn connected_the_starts_read_of_a_wall_are_its_own_and_one_a_unit() -> Result<(), Failure> {
    let wall = id::issue();
    let unit = id::issue();
    fine("two units' starts of the wall", Start::held(wall, vec![started(wall, unit)?, started(wall, id::issue())?])).map(|_starts| ())?;
    want("a start of another wall", Start::held(wall, vec![started(wall, unit)?, started(id::issue(), id::issue())?]), &Refusal::RowForeign)?;
    want("two starts of one unit", Start::held(wall, vec![started(wall, unit)?, started(wall, unit)?]), &Refusal::UnitAlreadyStarted)
}

#[test]
fn correct_every_refusal_has_its_own_code() -> Result<(), Failure> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../record/src/refusal.rs");
    let refusals = ban::table(&source, "Refusal", |code| Ok(Refusal::from_number(base::code_number(code)?)?),Refusal::code)?;
    let mut codes: Vec<&str> = refusals.iter().map(Refusal::code).collect();
    let own = codes.len();
    if codes.iter().any(|code| !code.starts_with("JG3") || code.len() != 5) {
        return Err(Failure::unequal("the codes of the record unit's refusals", &"JG300 to JG399", &codes));
    }
    codes.sort_unstable();
    codes.dedup();
    if codes.len() == own { Ok(()) } else { Err(Failure::unequal("the count of codes, one a refusal", &own, &codes.len())) }
}

/// The holdings of a transaction whose paths move nothing: none.
pub(crate) fn no_holdings(by: &Header<engine::cause::Cause, base::mark::Lent>) -> Result<Holdings, Failure> {
    let sides = Sides::declare(Permit::Allowed, Permit::Allowed);
    Ok(opened::holdings(by, id::issue(), sides, measure::issue(), &[], &BTreeMap::new())??)
}
