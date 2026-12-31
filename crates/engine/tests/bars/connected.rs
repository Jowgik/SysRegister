//! Connected (bar 4): a path or a change naming a unit with no start is refused with its code and the refusal is recorded; a
//! fact of a unit with no start is refused through the engine's typed path and writes no row. A write outside its starting transaction cannot be made: no command carries a row of an earlier
//! transaction (N/A, nothing to refuse).

use crate::common::{Failure, Mounting as _, World, count, ok, one, refused, rows, run};
use engine::command::Changing;
use record::refusal::Refusal as RecordRefusal;
use engine::cause::Cause;
use transaction::refusal::Refusal as TransactionRefusal;
use store::transaction::Column;
use base::id;
use transaction::outcome::Outcome;
use transaction::Header;

#[test]
fn connected_a_path_naming_no_unit_is_refused_with_its_code_and_recorded() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let shop = world.began(&writer, open.clone(), 0, "the shop").await?;
        let till = world.began(&writer, open, 0, "the till").await?;
        let known = vec![world.path(5, shop, till)?, world.path(-5, till, shop)?];
        ok(writer.apply(world.command("a sale", known)?).await, "paths between units that exist")?;
        let stranger = id::issue();
        let unknown = vec![world.path(5, shop, stranger)?, world.path(-5, stranger, shop)?];
        let refusal = refused(
            writer.apply(world.command("a sale", unknown)?).await,
            &Cause::Transaction(TransactionRefusal::PathUnitUnknown),
            "a path to a unit that has no start",
        )?;
        if refusal.cause().code() != "JG511" {
            return Err(Failure::unequal("the refusal's code", "JG511", refusal.cause().code()));
        }
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&lane.walls, &writer, Column::Table).await?;
        let recorded = headers.iter().find(|header| header.id() == refusal.transaction());
        match recorded {
            Some(header) if header.outcome() == Outcome::<Cause>::Refused(Cause::Transaction(TransactionRefusal::PathUnitUnknown)) => Ok(()),
            other => Err(Failure::unrefused(&TransactionRefusal::PathUnitUnknown, &other).within("the refusal recorded as a transaction with its cause")),
        }
    })
}

#[test]
fn connected_a_unit_started_in_a_command_is_known_to_its_own_paths() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let shop = world.began(&writer, open.clone(), 0, "the shop").await?;
        let starting = world.valued_start(open)?.stating(world.active()?).stating(world.fact("till")?);
        let till = starting.unit();
        // A start and a path are two operations, so two acts (design.md 4.2): the path of the next command knows the unit the first started.
        ok(writer.apply(world.starts(&starting)?).await, "the till is started")?;
        let both = vec![world.path(5, shop, till)?, world.path(-5, till, shop)?];
        ok(writer.apply(world.command("move to the till", both)?).await, "a path to a unit a command started")?;
        Ok(())
    })
}

#[test]
fn connected_a_fact_of_a_unit_with_no_start_is_refused_through_the_typed_path_and_no_row_is_written() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let _started = world.began(&writer, World::sides(true, true), 0, "a start").await?;
        let before = count(&lane.walls, &writer, store::record::fact::FactColumn::Table).await?;
        // The fact is attempted only through the engine's typed path: a change that names a unit with no start.
        let orphan = Changing::new(id::issue()).stating(world.fact("an orphan")?);
        let refusal = refused(
            writer.apply(world.command("an orphan fact", Vec::new())?.changing(orphan)).await,
            &Cause::Record(RecordRefusal::UnitUnknown),
            "a fact of a unit that has no start",
        )?;
        if refusal.cause().code() != "JG321" {
            return Err(Failure::unequal("the refusal's code", "JG321", refusal.cause().code()));
        }
        let after = count(&lane.walls, &writer, store::record::fact::FactColumn::Table).await?;
        if after == before { Ok(()) } else { Err(Failure::unequal("the facts after the refusal", &before, &after)) }
    })
}
