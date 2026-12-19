//! A fact a kind marks unique, held by the writer's memory by value (docs/design.md 4.3: "the writer refuses two of its units that
//! hold one value (JG1213)", "with no claim table and no store index"; docs/defects.md row 38). The index is memory read the other
//! way, so each test asks the writer itself for the refusal and for the good case beside it, at every point the index is made or
//! changed: a start, a value left for another, a value taken back, a version that marks a fact its kind did not, a batch that fails,
//! and a wall read again by a second engine.

use crate::common::{Lane, World, denied, ok, one, recorded, run, shown, unsigned};
use base::fact::FactValue;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::kind_rules::refusal::Rule;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use std::sync::Arc;
use unit::access::Access;
use unit::mods::Mod;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Shelf, Version};
use unit::unique::Comparison;

/// The kind of the tests: a record in the state "active" that states the world's attribute.
fn plain(world: &World) -> Result<Entity, String> {
    Entity::new(world.state_attribute(), "active", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(world.attribute, Sensitivity::NotSensitive)).map_err(shown)
}

/// The same kind with the world's attribute unique, ignoring case.
fn marked(world: &World) -> Result<Entity, String> {
    plain(world)?.unique_by(world.attribute, Comparison::ignoring_case()).map_err(shown)
}

/// The wall moved to the first version of the kind "account" with the body `body`.
async fn moved(world: &World, writer: &Writer, body: Entity) -> Result<(Shelf<Entity>, Version<Entity>), String> {
    let (shelf, version) = Shelf::<Entity>::of(world.project).declared("account", body).map_err(shown)?;
    ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the account kind").await?).await, "the wall moves to the account kind")?;
    Ok((shelf, version))
}

/// The start of a unit of `version` that states `name`.
fn named(world: &World, version: &Version<Entity>, name: &str) -> Result<Starting, String> {
    Ok(Starting::of_version(version).map_err(shown)?.stating(world.active()?).stating(world.fact(name)?))
}

/// The refusal of a second unit of one declaration that holds one value.
fn repeated() -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::FactValueRepeated))
}

/// The command by which `starting`'s unit states or takes back `name`.
fn states(world: &World, starting: &Starting, name: &str, stance: Stance) -> Result<Command, String> {
    let ask = FactAsk::new(world.attribute, FactValue::text(name).map_err(shown)?, stance);
    Ok(world.command("changes the unique fact", Vec::new())?.changing(Changing::new(starting.unit()).stating(ask)))
}

/// The lane's one wall read again by a second engine, once `writer` closed.
async fn read_again(lane: &Lane, writer: &Writer) -> Result<Writer, String> {
    let header = recorded(&lane.walls, writer).await?;
    let _unheard = writer.close().await.map_err(shown)?;
    let service: Arc<dyn engine::keys::KeyService> = Arc::clone(&lane.keys);
    let second = Walls::connect(&lane.url, 4, service, unsigned()).await.map_err(shown)?;
    second.open(&header, Clock::System).await.map_err(shown)
}

#[test]
fn enforced_a_unique_value_left_or_taken_back_is_free_and_every_other_is_refused_before_and_after_a_load() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, marked(&world)?).await?;
        let (first, second) = (named(&world, &version, "Alice")?, named(&world, &version, "Bob")?);
        ok(writer.apply(world.starts(&first)?).await, "the first account")?;
        ok(writer.apply(world.starts(&second)?).await, "an account of another name")?;
        denied(writer.apply(world.starts(&named(&world, &version, "ALICE")?)?).await, repeated(), "the same name in another case")?;
        ok(writer.apply(states(&world, &first, "alice", Stance::Assert)?).await, "the unit that holds a name states it again")?;
        denied(writer.apply(states(&world, &second, "Alice", Stance::Assert)?).await, repeated(), "a change to a name another unit holds")?;
        // The first unit leaves its name for another: the name it left is free, and the one it took is not.
        ok(writer.apply(states(&world, &first, "Carol", Stance::Assert)?).await, "the first account is renamed")?;
        let third = named(&world, &version, "Alice")?;
        ok(writer.apply(world.starts(&third)?).await, "the name left is free")?;
        denied(writer.apply(world.starts(&named(&world, &version, "carol")?)?).await, repeated(), "the name taken is held")?;
        // The second takes its name back: the name is free.
        ok(writer.apply(states(&world, &second, "Bob", Stance::Retract)?).await, "the second account takes its name back")?;
        ok(writer.apply(world.starts(&named(&world, &version, "BOB")?)?).await, "the name taken back is free")?;
        // The wall read again from its rows holds the same names, and frees and refuses as the writer that wrote them did.
        let again = read_again(&lane, &writer).await?;
        for held in ["ALICE", "CAROL", "bob"] {
            denied(again.apply(world.starts(&named(&world, &version, held)?)?).await, repeated(), "a name held, after a load")?;
        }
        ok(again.apply(states(&world, &third, "Dora", Stance::Assert)?).await, "a rename after a load")?;
        ok(again.apply(world.starts(&named(&world, &version, "Alice")?)?).await, "the name left after a load is free")?;
        denied(again.apply(world.starts(&named(&world, &version, "dora")?)?).await, repeated(), "the name taken after a load is held")
    })
}

#[test]
fn atomic_a_failed_batch_holds_no_unique_value_of_its_own_and_frees_none_it_found() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, marked(&world)?).await?;
        let first = named(&world, &version, "Alice")?;
        let old = world.starts(&first)?;
        ok(writer.apply(old.clone()).await, "the first account")?;
        // Two commands the writer decides and keeps in memory, under a transaction id the record already holds, so the database refuses
        // each batch: one starts an account of a new name, one renames the first account.
        let starts = Command::beside(&old, world.received()?, String::from("a start that is not committed"), Vec::new()).map_err(shown)?.starting(named(&world, &version, "Bob")?);
        let renaming = Changing::new(first.unit()).stating(world.fact("Carol")?);
        let renames = Command::beside(&old, world.received()?, String::from("a rename that is not committed"), Vec::new()).map_err(shown)?.changing(renaming);
        for (command, what) in [(starts, "a start"), (renames, "a rename")] {
            match writer.apply(command).await {
                Err(Refusal::UniqueViolation(_)) => {}
                other => return Err(format!("{what} under a transaction id of an earlier act: want UniqueViolation, got {other:?}")),
            }
        }
        denied(writer.apply(world.starts(&named(&world, &version, "alice")?)?).await, repeated(), "the name the failed rename would have left")?;
        for name in ["Bob", "Carol"] {
            ok(writer.apply(world.starts(&named(&world, &version, name)?)?).await, "a name only a failed batch stated is free")?;
            denied(writer.apply(world.starts(&named(&world, &version, name)?)?).await, repeated(), "the name once it is committed")?;
        }
        Ok(())
    })
}

#[test]
fn correct_a_mods_own_mark_binds_the_units_under_that_mod_and_leaves_the_kinds_units() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, plain(&world)?).await?;
        let made = Mod::of(&version, marked(&world)?).map_err(shown)?;
        let modded = |name: &str| -> Result<Starting, String> { Ok(Starting::of_mod(&made).map_err(shown)?.stating(world.active()?).stating(world.fact(name)?)) };
        ok(writer.apply(world.starts(&modded("Alice")?)?).await, "a unit under the mod that marks the name unique")?;
        denied(writer.apply(world.starts(&modded("ALICE")?)?).await, repeated(), "a second unit under the same mod, one name")?;
        for what in ["a unit of the kind, which marks nothing", "a second unit of the kind, the same name"] {
            ok(writer.apply(world.starts(&named(&world, &version, "Alice")?)?).await, what)?;
        }
        let again = read_again(&lane, &writer).await?;
        denied(again.apply(world.starts(&modded("alice")?)?).await, repeated(), "a second unit under the same mod, after a load")?;
        ok(again.apply(world.starts(&modded("Bob")?)?).await, "another name under the mod, after a load")
    })
}

#[test]
fn enforced_a_version_that_marks_a_fact_unique_holds_the_units_started_before_it() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let (shelf, before) = moved(&world, &writer, plain(&world)?).await?;
        ok(writer.apply(world.starts(&named(&world, &before, "Alice")?)?).await, "an account before the mark")?;
        let (_shelf, after) = shelf.declared("account", marked(&world)?).map_err(shown)?;
        ok(writer.apply(world.moves_by(&after, &world.covers()?, "moves to the version that marks the name").await?).await, "the wall moves to the version that marks the name")?;
        denied(writer.apply(world.starts(&named(&world, &after, "alice")?)?).await, repeated(), "the name of a unit started before the mark")?;
        ok(writer.apply(world.starts(&named(&world, &after, "Bob")?)?).await, "another name")
    })
}
