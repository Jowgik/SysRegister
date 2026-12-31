//! A fact a kind marks unique, held by the writer's memory by value (docs/design.md 4.3: "the writer refuses two of its units that
//! hold one value (JG1213)", "with no claim table and no store index"; docs/defects.md row 38). The index is memory read the other
//! way, so each test asks the writer itself for the refusal and for the good case beside it, at every point the index is made or
//! changed: a start, a value left for another, a value taken back, a version that marks a fact its kind did not, a batch that fails,
//! and a wall read again by a second engine.

use crate::common::{Failure, Lane, World, denied, ok, one, recorded, run, unsigned};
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
use base::id::Uuid;

/// The kind of the tests: a record in the state "active" that states the world's attribute.
fn plain(world: &World) -> Result<Entity, Failure> {
    Ok(Entity::new(world.state_attribute(), "active", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(world.attribute, Sensitivity::NotSensitive))?)
}

/// The same kind with the world's attribute unique, ignoring case.
fn marked(world: &World) -> Result<Entity, Failure> {
    Ok(plain(world)?.unique_by(world.attribute, Comparison::ignoring_case())?)
}

/// The wall moved to the first version of the kind "account" with the body `body`.
async fn moved(world: &World, writer: &Writer, body: Entity) -> Result<(Shelf<Entity>, Version<Entity>), Failure> {
    let (shelf, version) = Shelf::<Entity>::of(world.project).declared("account", body)?;
    ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the account kind").await?).await, "the wall moves to the account kind")?;
    Ok((shelf, version))
}

/// The start of a unit of `version` that states `name`.
fn named(world: &World, version: &Version<Entity>, name: &str) -> Result<Starting, Failure> {
    Ok(Starting::of_version(version)?.stating(world.active()?).stating(world.fact(name)?))
}

/// The refusal of a second unit of one declaration that holds one value.
fn repeated() -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::FactValueRepeated))
}

/// The command by which `starting`'s unit states or takes back `name`.
fn states(world: &World, starting: &Starting, name: &str, stance: Stance) -> Result<Command, Failure> {
    let ask = FactAsk::new(world.attribute, FactValue::text(name)?, stance);
    Ok(world.command("changes the unique fact", Vec::new())?.changing(Changing::new(starting.unit()).stating(ask)))
}

/// The lane's one wall read again by a second engine, once `writer` closed.
async fn read_again(lane: &Lane, writer: &Writer) -> Result<Writer, Failure> {
    let header = recorded(&lane.walls, writer).await?;
    let _unheard = writer.close().await?;
    let service: Arc<dyn engine::keys::KeyService> = Arc::clone(&lane.keys);
    let second = Walls::connect(&lane.url, 4, service, unsigned()).await?;
    Ok(second.open(&header, Clock::System).await?)
}

#[test]
fn enforced_a_unique_value_left_or_taken_back_is_free_and_every_other_is_refused_before_and_after_a_load() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, marked(&world)?).await?;
        let (first, second) = (named(&world, &version, "Alice")?, named(&world, &version, "Bob")?);
        ok(writer.apply(world.starts(&first)?).await, "the first account")?;
        ok(writer.apply(world.starts(&second)?).await, "an account of another name")?;
        denied(writer.apply(world.starts(&named(&world, &version, "ALICE")?)?).await, &repeated(), "the same name in another case")?;
        ok(writer.apply(states(&world, &first, "alice", Stance::Assert)?).await, "the unit that holds a name states it again")?;
        denied(writer.apply(states(&world, &second, "Alice", Stance::Assert)?).await, &repeated(), "a change to a name another unit holds")?;
        // The first unit leaves its name for another: the name it left is free, and the one it took is not.
        ok(writer.apply(states(&world, &first, "Carol", Stance::Assert)?).await, "the first account is renamed")?;
        let third = named(&world, &version, "Alice")?;
        ok(writer.apply(world.starts(&third)?).await, "the name left is free")?;
        denied(writer.apply(world.starts(&named(&world, &version, "carol")?)?).await, &repeated(), "the name taken is held")?;
        // The second takes its name back: the name is free.
        ok(writer.apply(states(&world, &second, "Bob", Stance::Retract)?).await, "the second account takes its name back")?;
        ok(writer.apply(world.starts(&named(&world, &version, "BOB")?)?).await, "the name taken back is free")?;
        // The wall read again from its rows holds the same names, and frees and refuses as the writer that wrote them did.
        let again = read_again(&lane, &writer).await?;
        for held in ["ALICE", "CAROL", "bob"] {
            denied(again.apply(world.starts(&named(&world, &version, held)?)?).await, &repeated(), "a name held, after a load")?;
        }
        ok(again.apply(states(&world, &third, "Dora", Stance::Assert)?).await, "a rename after a load")?;
        ok(again.apply(world.starts(&named(&world, &version, "Alice")?)?).await, "the name left after a load is free")?;
        denied(again.apply(world.starts(&named(&world, &version, "dora")?)?).await, &repeated(), "the name taken after a load is held")
    })
}

#[test]
fn atomic_a_failed_batch_holds_no_unique_value_of_its_own_and_frees_none_it_found() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, marked(&world)?).await?;
        let first = named(&world, &version, "Alice")?;
        let old = world.starts(&first)?;
        ok(writer.apply(old.clone()).await, "the first account")?;
        // Two commands the writer decides and keeps in memory, under a transaction id the record already holds, so the database refuses
        // each batch: one starts an account of a new name, one renames the first account.
        let starts = Command::beside(&old, world.received()?, String::from("a start that is not committed"), Vec::new())?.starting(named(&world, &version, "Bob")?);
        let renaming = Changing::new(first.unit()).stating(world.fact("Carol")?);
        let renames = Command::beside(&old, world.received()?, String::from("a rename that is not committed"), Vec::new())?.changing(renaming);
        for (command, what) in [(starts, "a start"), (renames, "a rename")] {
            match writer.apply(command).await {
                Err(Refusal::UniqueViolation(_)) => {}
                other => return Err(Failure::unequal("an act under a transaction id of an earlier act", "UniqueViolation", &other).within(what)),
            }
        }
        denied(writer.apply(world.starts(&named(&world, &version, "alice")?)?).await, &repeated(), "the name the failed rename would have left")?;
        for name in ["Bob", "Carol"] {
            ok(writer.apply(world.starts(&named(&world, &version, name)?)?).await, "a name only a failed batch stated is free")?;
            denied(writer.apply(world.starts(&named(&world, &version, name)?)?).await, &repeated(), "the name once it is committed")?;
        }
        Ok(())
    })
}

#[test]
fn correct_a_mods_own_mark_binds_the_units_under_that_mod_and_leaves_the_kinds_units() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, plain(&world)?).await?;
        let made = Mod::of(&version, marked(&world)?)?;
        let modded = |name: &str| -> Result<Starting, Failure> { Ok(Starting::of_mod(&made)?.stating(world.active()?).stating(world.fact(name)?)) };
        ok(writer.apply(world.starts(&modded("Alice")?)?).await, "a unit under the mod that marks the name unique")?;
        denied(writer.apply(world.starts(&modded("ALICE")?)?).await, &repeated(), "a second unit under the same mod, one name")?;
        for what in ["a unit of the kind, which marks nothing", "a second unit of the kind, the same name"] {
            ok(writer.apply(world.starts(&named(&world, &version, "Alice")?)?).await, what)?;
        }
        let again = read_again(&lane, &writer).await?;
        denied(again.apply(world.starts(&modded("alice")?)?).await, &repeated(), "a second unit under the same mod, after a load")?;
        ok(again.apply(world.starts(&modded("Bob")?)?).await, "another name under the mod, after a load")
    })
}

#[test]
fn enforced_a_version_that_marks_a_fact_unique_holds_the_units_started_before_it() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let (shelf, before) = moved(&world, &writer, plain(&world)?).await?;
        ok(writer.apply(world.starts(&named(&world, &before, "Alice")?)?).await, "an account before the mark")?;
        let (_shelf, after) = shelf.declared("account", marked(&world)?)?;
        ok(writer.apply(world.moves_by(&after, &world.covers()?, "moves to the version that marks the name").await?).await, "the wall moves to the version that marks the name")?;
        denied(writer.apply(world.starts(&named(&world, &after, "alice")?)?).await, &repeated(), "the name of a unit started before the mark")?;
        ok(writer.apply(world.starts(&named(&world, &after, "Bob")?)?).await, "another name")
    })
}

/// The kind of the tests with a second fact beside the world's attribute and the ordered key of both unique together.
fn keyed(world: &World, second: Uuid) -> Result<Entity, Failure> {
    Ok(plain(world)?
        .with(second, Sensitivity::NotSensitive)?
        .unique([world.attribute, second])?)
}

/// The same kind with both facts and no unique key.
fn unkeyed(world: &World, second: Uuid) -> Result<Entity, Failure> {
    Ok(plain(world)?.with(second, Sensitivity::NotSensitive)?)
}

/// The start of a unit of `version` that states `first` and `second_value` for the world's attribute and `second`.
fn keyed_start(world: &World, version: &Version<Entity>, second: Uuid, first: &str, second_value: &str) -> Result<Starting, Failure> {
    Ok(Starting::of_version(version)?
        .stating(world.active()?)
        .stating(FactAsk::new(world.attribute, FactValue::text(first)?, Stance::Assert))
        .stating(FactAsk::new(second, FactValue::text(second_value)?, Stance::Assert)))
}

/// The command by which `unit` states or takes back `value` of `attribute`.
fn states_one(world: &World, unit: Uuid, attribute: Uuid, value: &str, stance: Stance) -> Result<Command, Failure> {
    let ask = FactAsk::new(attribute, FactValue::text(value)?, stance);
    Ok(world.command("changes a fact of the ordered key", Vec::new())?.changing(Changing::new(unit).stating(ask)))
}

/// A unique key over two facts together refuses only the whole tuple: the same first with another second, and another first with the
/// same second, are free; a retract leaves the tuple, a change frees the tuple left, and a re-assert of a tuple only one unit left is
/// applied. A second engine reads the same tuples.
#[test]
fn enforced_an_ordered_unique_key_holds_its_whole_tuple_across_retract_change_and_reload() -> Result<(), Failure> {
    run(async {
        let second = base::id::issue();
        let mut world = World::mounting().describes(vec![(second, World::any_text())]);
        let (lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, keyed(&world, second)?).await?;
        let first = keyed_start(&world, &version, second, "A", "1")?;
        let same = keyed_start(&world, &version, second, "A", "1")?;
        ok(writer.apply(world.starts(&first)?).await, "the first account holding A and 1")?;
        denied(writer.apply(world.starts(&same)?).await, &repeated(), "a second account holding A and 1")?;
        ok(writer.apply(world.starts(&keyed_start(&world, &version, second, "A", "2")?)?).await, "a second account holding A and another value")?;
        ok(writer.apply(world.starts(&keyed_start(&world, &version, second, "B", "1")?)?).await, "a second account holding another value and 1")?;
        // The first account takes its second fact back: A holds no second value, so A and 1 is free.
        ok(writer.apply(states_one(&world, first.unit(), second, "1", Stance::Retract)?).await, "the first account takes its second fact back")?;
        let fourth = keyed_start(&world, &version, second, "A", "1")?;
        ok(writer.apply(world.starts(&fourth)?).await, "the account holding the tuple the first account left")?;
        // The first account states the tuple the fourth holds now: refused. It takes another second value and holds A and 3.
        denied(writer.apply(states_one(&world, first.unit(), second, "1", Stance::Assert)?).await, &repeated(), "the first account stating the tuple the fourth holds")?;
        ok(writer.apply(states_one(&world, first.unit(), second, "3", Stance::Assert)?).await, "the first account takes A and 3")?;
        denied(writer.apply(world.starts(&keyed_start(&world, &version, second, "A", "3")?)?).await, &repeated(), "another account holding A and 3")?;
        // The fourth account changes its first fact: B and 1 is held, so it is refused, and C and 1 is applied, leaving A and 1 free.
        denied(writer.apply(states_one(&world, fourth.unit(), world.attribute, "B", Stance::Assert)?).await, &repeated(), "changing the fourth account to the tuple B and 1 held")?;
        ok(writer.apply(states_one(&world, fourth.unit(), world.attribute, "C", Stance::Assert)?).await, "the fourth account changes to C and 1")?;
        ok(writer.apply(world.starts(&keyed_start(&world, &version, second, "A", "1")?)?).await, "the tuple the fourth account left is free")?;
        // A second engine reads the same tuples from the wall's rows.
        let again = read_again(&lane, &writer).await?;
        denied(again.apply(world.starts(&keyed_start(&world, &version, second, "A", "1")?)?).await, &repeated(), "a tuple held before the reload")?;
        denied(again.apply(world.starts(&keyed_start(&world, &version, second, "C", "1")?)?).await, &repeated(), "another held tuple before the reload")?;
        ok(again.apply(world.starts(&keyed_start(&world, &version, second, "D", "1")?)?).await, "a free tuple after the reload")
    })
}

/// A mod's ordered key binds the units under that mod alone; another kind unit holding the same tuple is applied.
#[test]
fn correct_a_mods_ordered_unique_key_binds_the_units_under_that_mod_and_leaves_the_kinds_units() -> Result<(), Failure> {
    run(async {
        let second = base::id::issue();
        let mut world = World::mounting().describes(vec![(second, World::any_text())]);
        let (_lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, unkeyed(&world, second)?).await?;
        let made = Mod::of(&version, keyed(&world, second)?)?;
        let modded = |first: &str, second_value: &str| -> Result<Starting, Failure> {
            Ok(Starting::of_mod(&made)?
                .stating(world.active()?)
                .stating(FactAsk::new(world.attribute, FactValue::text(first)?, Stance::Assert))
                .stating(FactAsk::new(second, FactValue::text(second_value)?, Stance::Assert)))
        };
        ok(writer.apply(world.starts(&modded("A", "1")?)?).await, "a unit under the mod holding A and 1")?;
        denied(writer.apply(world.starts(&modded("A", "1")?)?).await, &repeated(), "a second unit under the mod holding A and 1")?;
        for what in ["a unit of the kind, which holds no key", "a second unit of the kind, the same pair"] {
            ok(writer.apply(world.starts(&keyed_start(&world, &version, second, "A", "1")?)?).await, what)?;
        }
        ok(writer.apply(world.starts(&modded("A", "2")?)?).await, "another pair under the mod")
    })
}

/// A version that newly marks an ordered pair unique is refused while two units already hold that pair together.
#[test]
fn correct_a_move_that_newly_marks_an_ordered_pair_unique_is_refused_while_two_units_hold_it() -> Result<(), Failure> {
    run(async {
        let second = base::id::issue();
        let mut world = World::mounting().describes(vec![(second, World::any_text())]);
        let (_lane, writer) = one(&mut world).await?;
        let (shelf, before) = moved(&world, &writer, unkeyed(&world, second)?).await?;
        ok(writer.apply(world.starts(&keyed_start(&world, &before, second, "A", "1")?)?).await, "the first account under a kind with no key")?;
        ok(writer.apply(world.starts(&keyed_start(&world, &before, second, "A", "1")?)?).await, "a second account holding the pair")?;
        let (_shelf, after) = shelf.declared("account", keyed(&world, second)?)?;
        let moving = world.moves_by(&after, &world.covers()?, "moves to the version that marks the pair").await?;
        denied(writer.apply(moving).await, &Cause::Kind(Rule::MoveBreaksUnit), "a move to the version that marks the pair while two units hold it")
    })
}

#[test]
fn correct_a_unit_is_found_by_its_declared_unique_value_from_memory_in_its_own_comparison() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let (_shelf, version) = moved(&world, &writer, marked(&world)?).await?;
        let first = named(&world, &version, "Alice")?;
        ok(writer.apply(world.starts(&first)?).await, "the account")?;
        let found = writer.unique_unit("account", world.attribute, FactValue::text("alice")?).await?;
        let absent = writer.unique_unit("account", world.attribute, FactValue::text("Bob")?).await?;
        if found != Some(first.unit()) || absent.is_some() {
            return Err(Failure::unequal("the unit found by its unique value and the absent one", &(Some(first.unit()), None::<Uuid>), &(found, absent)));
        }
        let not_unique = writer.unique_unit("account", world.state_attribute(), FactValue::text("active")?).await;
        match not_unique {
            Err(Refusal::Kind(Rule::Unit(KindRefusal::AttributeNotInKind))) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::Kind(Rule::Unit(KindRefusal::AttributeNotInKind)), &other)),
        }
    })
}
