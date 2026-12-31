//! Correct (bar 5) and audited (bar 10) for rule 1, "A transaction exists only when something changes": every shape of command
//! that would write a transaction with no change is refused by its own code (JG512) and the refusal is recorded as a
//! transaction that moves nothing; the good case stands beside each, so no refusal passes for the wrong reason.

use base::text;
use base::id::Uuid;
use crate::common::{Failure, Mounting as _, World, count, denied, ok, one, run};
use engine::command::{Changing, FactAsk};
use base::fact::FactValue;
use record::fact::Stance;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use engine::cause::Cause;
use transaction::refusal::Refusal as TransactionRefusal;

const NOTHING: Cause = Cause::Transaction(TransactionRefusal::ChangesNothing);
/// A command that holds no primitive calls no operation: an act calls one (design.md 4.2).
const NO_OPERATION: Cause = Cause::Node(node::refusal::Refusal::OperationNotOne);

fn text(attribute: Uuid, text: &str, stance: Stance) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(text::parse(text)?)?, stance))
}

#[test]
fn correct_a_command_whose_paths_leave_every_unit_as_it_was_changes_nothing() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let shop = world.began(&writer, open.clone(), 0, "the shop").await?;
        let till = world.began(&writer, open, 0, "the till").await?;
        let headers = count(&lane.walls, &writer, store::transaction::Column::Table).await?;
        // The world's first command (its attribute and measure) writes versions too, so the count is taken here.
        let versions_before = count(&lane.walls, &writer, VersionColumn::Table).await?;
        denied(writer.apply(world.delivered(world.command("nothing", Vec::new())?)?).await, &NO_OPERATION, "a command with no row at all calls no operation (design.md 4.2)")?;
        let to_itself = vec![world.path(5, shop, shop)?, world.path(-5, shop, shop)?];
        denied(writer.apply(world.command("round", to_itself)?).await, &NOTHING, "5 and -5 from a unit to itself")?;
        let zero = vec![world.path(0, shop, till)?, world.path(0, till, shop)?];
        denied(writer.apply(world.command("zero", zero)?).await, &NOTHING, "paths of zero")?;
        let undone = vec![world.path(5, shop, till)?, world.path(-5, shop, till)?];
        denied(writer.apply(world.command("undone", undone)?).await, &NOTHING, "a path and its opposite undoing it")?;
        // The three refusals by NOTHING come one after another from one agent: the first is recorded in full, the two after it
        // by their repeat rows (Decided 2026-11-14b, A and B); the refusal by NO_OPERATION before them is recorded in full.
        let recorded = count(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let wanted = headers.checked_add(2).ok_or(Failure::overflow("a count of transactions"))?;
        if recorded != wanted {
            return Err(Failure::unequal("the transactions after 2 refusals recorded in full", &wanted, &recorded));
        }
        let repeats = count(&lane.walls, &writer, engine::repeat::RepeatColumn::Table).await?;
        if repeats != 2 {
            return Err(Failure::unequal("the refusals recorded as repeats", &2, &repeats));
        }
        let versions = count(&lane.walls, &writer, VersionColumn::Table).await?;
        if versions != versions_before {
            return Err(Failure::unequal("the versions after a refusal that changes nothing", &versions_before, &versions));
        }
        let sale = vec![world.path(5, shop, till)?, world.path(-5, till, shop)?];
        ok(writer.apply(world.command("a sale", sale)?).await, "a sale beside the refusals")
    })
}

#[test]
fn correct_a_line_of_zero_and_a_fact_stated_again_change_nothing() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let units_before = count(&lane.walls, &writer, StartColumn::Table).await?;
        let unit = world.began(&writer, open, 5, "a unit with a name and 5").await?;
        denied(writer.apply(world.change(unit, 0)?).await, &NOTHING, "a line of zero")?;
        ok(writer.apply(world.change(unit, 1)?).await, "a line of 1 beside it")?;
        let again = world.command("again", Vec::new())?.changing(Changing::new(unit).stating(text(world.attribute, "a name", Stance::Assert)?));
        denied(writer.apply(again).await, &NOTHING, "the fact the unit already states, stated again")?;
        let other = world.command("renamed", Vec::new())?.changing(Changing::new(unit).stating(text(world.attribute, "another name", Stance::Assert)?));
        ok(writer.apply(other).await, "another value of the fact")?;
        // A retraction of a declared attribute the unit never stated (JG512) is checked in declared.rs, beside the
        // declaration of a second attribute: this world declares one, and a start must state a fact.
        let take_back = world.command("take back", Vec::new())?.changing(Changing::new(unit).stating(text(world.attribute, "another name", Stance::Retract)?));
        ok(writer.apply(take_back).await, "a retraction of the fact the unit states")?;
        let twice = world.command("twice", Vec::new())?.changing(Changing::new(unit).stating(text(world.attribute, "another name", Stance::Retract)?));
        denied(writer.apply(twice).await, &NOTHING, "a retraction of a fact already taken back")?;
        let back = world.command("state again", Vec::new())?.changing(Changing::new(unit).stating(text(world.attribute, "a name", Stance::Assert)?));
        ok(writer.apply(back).await, "an assertion after the retraction")?;
        let units = count(&lane.walls, &writer, StartColumn::Table).await?.checked_sub(units_before).ok_or(Failure::overflow("the count of units started"))?;
        if units == 1 { Ok(()) } else { Err(Failure::unequal("the units started by the test", &1_i32, &units)) }
    })
}

#[test]
fn correct_a_start_with_a_stated_zero_is_a_change_and_a_refusal_by_a_proven_agent_stays_a_transaction() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let _started = world.began(&writer, World::sides(true, true), 0, "a start whose value is a stated zero").await?;
        denied(writer.apply(world.delivered(world.command("nothing", Vec::new())?)?).await, &NO_OPERATION, "a command that holds no primitive")?;
        let headers = rows_of_headers(&lane, &writer).await?;
        match headers.iter().filter(|header| header.contains("Refused(Node(OperationNotOne))")).count() {
            1 => Ok(()),
            held => Err(Failure::unequal("the recorded refusals of JG512", &1_i32, &held).within(&headers)),
        }
    })
}

async fn rows_of_headers(lane: &crate::common::Lane, writer: &engine::writer::Writer) -> Result<Vec<String>, Failure> {
    let rows = crate::common::rows::<transaction::Header<Cause, base::mark::Read>>(&lane.walls, writer, store::transaction::Column::Table).await?;
    Ok(rows.iter().map(|row| format!("{:?}", row.outcome())).collect())
}
